//! Data-driven screen bindings and frame animations.
//!
//! Components spawned from RON `bindings` field,
//! systems that update them each frame based on game state (player position,
//! yaw, current map, etc.).
//!
//! The runtime spawns the components; this module owns the update logic.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::DeprecatedInteraction as Interaction;
use bevy::window::PrimaryWindow;

use super::REF_H;
use super::REF_W;
use super::map_book::{self, Page as MapOverview};
use super::ui_assets::UiAssets;
use crate::mm6::assets::GameAssets;
use crate::mm6::game::player::Player;
use crate::system::config::GameConfig;

// ── Components ─────────────────────────────────────────────────────────────

/// Inner image inside a crop viewport — scrollable within its clip container.
#[derive(Component)]
pub struct CroppedImage {
    pub crop_w: f32,
    pub crop_h: f32,
}

/// Compass strip — scrolls horizontally by player yaw.
#[derive(Component)]
pub struct CompassBinding;

/// Slow horizontal sky strip scroll (left-to-right looping).
#[derive(Component)]
pub struct SkyScrollBinding;

/// Minimap — scrolls by player world position, texture auto-loaded from map.
#[derive(Component)]
pub struct MinimapBinding;

// Independent scales keep a dungeon visit from changing the outdoor view.
// MM6 0x42F39C and 0x42F457 double/halve the fixed-point scale.
#[derive(Resource)]
struct MapZoom {
    outdoor: u16,
    indoor: u16,
}

impl Default for MapZoom {
    fn default() -> Self {
        Self {
            outdoor: 512,
            indoor: 512,
        }
    }
}

impl MapZoom {
    fn adjust(&mut self, indoor: bool, closer: bool) {
        let (scale, min, max) = if indoor {
            (&mut self.indoor, 256, 4096)
        } else {
            (&mut self.outdoor, 512, 2048)
        };
        *scale = (if closer { *scale * 2 } else { *scale / 2 }).clamp(min, max);
    }
}

fn zoom_keys(
    input: crate::mm6::game::controls::Controls,
    mut zoom: ResMut<MapZoom>,
    indoor: Option<Res<crate::mm6::prepare::loading::PreparedIndoorWorld>>,
) {
    let plus = input.just(crate::mm6::game::controls::Action::ZoomIn);
    let minus = input.just(crate::mm6::game::controls::Action::ZoomOut);
    if plus != minus {
        zoom.adjust(indoor.is_some(), plus);
    }
}

/// Direction arrow — swaps mapdir1-8 texture by player yaw.
#[derive(Component)]
pub struct ArrowBinding;

/// Tap frame — swaps tap1-4 texture by time of day.
#[derive(Component)]
pub struct TapBinding;

/// Cached arrow texture handles (mapdir1-8 with black transparency).
#[derive(Resource)]
struct ArrowHandles {
    hud: Vec<Handle<Image>>,
    book: [Vec<Handle<Image>>; 2],
}

// 0x438448 selects red masks 15 and 31 on alternate halves of the
// 256-tick UI clock. 0x40a760 ANDs the palette, preserving the dark outline.
fn book_arrow(img: &mut image::DynamicImage, mask: u8) {
    let mut rgba = img.to_rgba8();
    for p in rgba.pixels_mut() {
        let red = u16::from((p[0] >> 3) & mask);
        let alpha = if p[0] < 8 { 0 } else { p[3] };
        p.0 = [((red * 255 + 15) / 31) as u8, 0, 0, alpha];
    }
    *img = rgba.into();
}

/// Cached tap frame handles (tap1-4 with green/red transparency).
#[derive(Resource)]
struct TapHandles(Vec<Handle<Image>>);

// ── Plugin ─────────────────────────────────────────────────────────────────

pub struct BindingsPlugin;

impl Plugin for BindingsPlugin {
    fn build(&self, app: &mut App) {
        use crate::mm6::GameState;
        app.init_resource::<super::indoor_map::MapCache>()
            .init_resource::<MapZoom>()
            .add_observer(map_book::navigate)
            .add_systems(
                Update,
                (
                    map_book::discover,
                    super::indoor_map::discover
                        .run_if(crate::mm6::game::ui::game_input_active.or_else(crate::mm6::game::ui::battle_view)),
                )
                    .before(minimap_scroll)
                    .run_if(in_state(GameState::Game)),
            );
        app.add_systems(
            Update,
            zoom_keys
                .before(minimap_scroll)
                .run_if(in_state(GameState::Game))
                .run_if(crate::mm6::game::ui::game_input_active.or_else(crate::mm6::game::ui::battle_view)),
        );
        app.add_systems(
            Update,
            super::wizard_eye::update
                .after(minimap_scroll)
                .run_if(in_state(GameState::Game)),
        );
        app.add_systems(
            Update,
            (
                compass_scroll,
                sky_scroll,
                minimap_scroll,
                house_interior,
                stock_art,
                super::portrait_meters::update,
                arrow_update,
                tap_update,
                frame_animation_tick,
            )
                .run_if(in_state(GameState::Menu).or_else(in_state(GameState::Game))),
        )
        .add_systems(
            Update,
            loading_anim_update
                .after(crate::mm6::prepare::loading::loading_step)
                .run_if(in_state(GameState::Loading)),
        );
    }
}

#[derive(Component)]
pub(super) enum HouseArt {
    Interior,
    Panel,
    Portrait,
    Resident(usize),
    Speaker,
}

pub(super) fn house_interior(
    mut commands: Commands,
    assets: Res<GameAssets>,
    fallback: Option<Res<crate::mm6::game::ui::OverlayImage>>,
    profile: Option<Res<crate::mm6::game::ui::HouseProfile>>,
    speaker: Option<Res<crate::mm6::game::actors::npc_dialogue::NpcPortrait>>,
    (cfg, mut ui, mut images): (Res<GameConfig>, ResMut<UiAssets>, ResMut<Assets<Image>>),
    mut nodes: Query<(Entity, Ref<HouseArt>, &mut Node, &mut ImageNode, &mut Visibility)>,
) {
    for (entity, art, mut bounds, mut node, mut vis) in &mut nodes {
        let changed = match *art {
            HouseArt::Speaker => speaker.as_ref().is_some_and(|s| s.is_changed()),
            HouseArt::Resident(_) | HouseArt::Portrait => profile.as_ref().is_some_and(|p| p.is_changed()),
            _ => false,
        };
        if !art.is_added() && !changed {
            continue;
        }
        let handle = match *art {
            HouseArt::Interior => {
                if let Some(bytes) = profile
                    .as_ref()
                    .and_then(|p| p.movie.as_deref())
                    .and_then(|name| assets.smk_bytes(name))
                    && let Ok(decoder) = openmm_data::assets::SmkDecoder::new(bytes)
                {
                    let playback = super::video::playback(&mut images, decoder);
                    node.image = playback.image_handle.clone();
                    commands.entity(entity).insert(playback);
                    continue;
                }
                // Exits keep the current world visible behind the side panel.
                if profile
                    .as_ref()
                    .is_some_and(|h| (h.passage.is_some() || h.journey.is_some()) && h.movie.is_none())
                {
                    *vis = Visibility::Hidden;
                    continue;
                }
                fallback.as_ref().map(|img| img.image.clone())
            }
            HouseArt::Speaker => speaker.as_ref().map(|s| s.image.clone()),
            HouseArt::Panel => profile.as_ref().and_then(|p| p.panel.clone()),
            HouseArt::Portrait => profile
                .as_ref()
                .filter(|h| h.picker_count() == 0)
                .and_then(|p| p.portrait.clone()),
            HouseArt::Resident(slot) => profile.as_ref().and_then(|house| {
                let person = house.person(slot)?;
                let (x, y) = super::dialogue::portrait_position(house.picker_count(), slot);
                let portrait = match person.npc_id {
                    None => house.portrait.clone(),
                    Some(id) => assets
                        .data()
                        .street_npcs
                        .as_ref()
                        .and_then(|table| table.get(id))
                        .filter(|npc| npc.portrait != 0)
                        .and_then(|npc| ui.get_or_load(&format!("NPC{:03}", npc.portrait), &assets, &mut images, &cfg)),
                };
                if portrait.is_some() {
                    super::dialogue::place(&mut bounds, x, y, 63., 73.);
                } else {
                    // A missing icon leaves the caption as the selection target.
                    super::dialogue::place(&mut bounds, x, y + 73., 63., 19.);
                }
                Some(portrait.unwrap_or_default())
            }),
        };
        if let Some(image) = handle {
            node.image = image;
            *vis = Visibility::Inherited;
        } else if matches!(*art, HouseArt::Portrait | HouseArt::Resident(_) | HouseArt::Speaker) {
            *vis = Visibility::Hidden;
        }
    }
}

#[derive(Component)]
pub(super) enum StockArt {
    Pack,
    PackItem(usize),
    Shelf,
    Item(usize),
}

fn stock_art(
    profile: Option<Res<crate::mm6::game::ui::HouseProfile>>,
    shelf: Option<Res<crate::mm6::game::ui::OverlayImage>>,
    layers: Res<super::runtime::ScreenLayers>,
    images: Res<Assets<Image>>,
    mut nodes: Query<(
        &StockArt,
        &super::runtime::RuntimeElement,
        &mut ImageNode,
        &mut Visibility,
        &mut Node,
    )>,
) {
    let Some(profile) = profile else {
        return;
    };
    if !profile.is_changed() && !layers.is_changed() {
        return;
    }
    for (art, element, mut node, mut vis, mut rect) in &mut nodes {
        use crate::mm6::game::ui::house::Page;
        if matches!(art, StockArt::Pack) {
            *vis = if matches!(profile.page, Page::Pack { .. }) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            continue;
        }
        let image = match art {
            StockArt::PackItem(i) => match &profile.page {
                Page::Pack { items, .. } => items.get(*i).and_then(Option::as_ref).map(|offer| {
                    node.color = super::item_tint::color(offer.item.identified(), offer.item.broken());
                    &offer.image
                }),
                _ => None,
            },
            StockArt::Shelf if matches!(profile.page, crate::mm6::game::ui::house::Page::Goods { .. }) => {
                shelf.as_ref().map(|s| &s.image)
            }
            StockArt::Item(index) => profile.offer(*index).map(|offer| &offer.image),
            _ => None,
        };
        let Some(image) = image else {
            *vis = Visibility::Hidden;
            continue;
        };
        node.image = image.clone();
        *vis = Visibility::Inherited;
        if matches!(art, StockArt::Item(_) | StockArt::PackItem(_))
            && let Some(texture) = images.get(image)
            && let Some(layout) = layers
                .screens
                .get(&element.screen_id)
                .and_then(|s| s.elements.get(element.index))
                .and_then(|e| e.as_image())
        {
            let size = texture.size().as_vec2();
            let mut pos = Vec2::from(layout.position);
            if matches!(art, StockArt::PackItem(_)) {
                let cell = Vec2::from(layout.size);
                pos += (((size / cell).ceil() * cell - size) * 0.5).floor();
            } else {
                pos.x -= (size.x / 2.).floor();
            }
            if layout.bindings.get("anchor").is_some_and(|a| a == "bottom") {
                pos.y -= size.y;
            }
            if let Some(shelf) = layers
                .screens
                .get(&element.screen_id)
                .and_then(|s| s.elements.iter().find(|e| e.id() == "shelf"))
                .and_then(|e| e.as_image())
            {
                let origin = Vec2::from(shelf.position);
                let limit = origin + Vec2::from(shelf.size) - size;
                pos = pos.max(origin).min(limit.max(origin));
            }
            let scaled = size;
            rect.left = Val::Percent(pos.x / REF_W * 100.);
            rect.top = Val::Percent(pos.y / REF_H * 100.);
            rect.width = Val::Percent(scaled.x / REF_W * 100.);
            rect.height = Val::Percent(scaled.y / REF_H * 100.);
        }
    }
}

/// Scroll a wide sky strip slowly from left to right.
/// Requires cropped image setup where inner width is wider than the crop width.
fn sky_scroll(
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    mut strip_q: Query<(&CroppedImage, &mut Node), With<SkyScrollBinding>>,
) {
    let Ok(window) = windows.single() else { return };
    let sx = window.width() / REF_W;
    let speed_px_per_sec = 4.0 * sx;

    for (crop, mut node) in &mut strip_q {
        let clip_w = crop.crop_w * sx;
        let strip_w = match node.width {
            Val::Px(px) => px,
            Val::Percent(pct) => clip_w * (pct / 100.0),
            _ => clip_w,
        };

        // Sky strip is authored as two identical tiles side-by-side.
        // Loop over exactly one tile for seamless wraparound.
        let travel = strip_w * 0.5;
        if travel <= 1.0 {
            continue;
        }

        let phase = (time.elapsed_secs() * speed_px_per_sec).rem_euclid(travel);
        let target = Val::Px((-travel + phase).round());
        if node.left != target {
            node.left = target;
        }
    }
}

// ── Compass ────────────────────────────────────────────────────────────────

/// Scroll the compass strip based on player yaw.
/// Strip layout: E(9)..SE(36)..S(68)..SW(98)..W(130)..NW(157)..N(190)..NE(216)..E(249)..SE(276)
/// First E at pixel ~28, cycle = 240px = 360 degrees.
fn compass_scroll(
    player_q: Query<&Transform, With<Player>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut strip_q: Query<(&CroppedImage, &mut Node), With<CompassBinding>>,
) {
    let Ok(player_tf) = player_q.single() else { return };
    let Ok(window) = windows.single() else { return };

    let (yaw, _, _) = player_tf.rotation.to_euler(EulerRot::YXZ);
    let cw_angle = (-yaw).rem_euclid(std::f32::consts::TAU);

    let sx = window.width() / REF_W;

    let e_start = 28.0 * sx;
    let cycle_w = 240.0 * sx;
    let angle_from_east = (cw_angle - std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
    let pixel_pos = e_start + (angle_from_east / std::f32::consts::TAU) * cycle_w;

    for (crop, mut node) in &mut strip_q {
        let clip_w = crop.crop_w * sx;
        // Round to nearest pixel to avoid floating-point jitter triggering UI layout every frame.
        let target = Val::Px((clip_w / 2.0 - pixel_pos).round());
        if node.left != target {
            node.left = target;
        }
    }
}

// ── Minimap ────────────────────────────────────────────────────────────────

type OverviewOnly = (With<MapOverview>, Without<MinimapBinding>);
type MarkerOnly = (Without<MinimapBinding>, Without<MapOverview>);

#[derive(SystemParam)]
struct MapNodes<'w, 's> {
    hud: Query<
        'w,
        's,
        (
            &'static CroppedImage,
            &'static mut Node,
            &'static mut ImageNode,
            Option<&'static mut super::modern_hud::map::RoundMap>,
        ),
        With<MinimapBinding>,
    >,
    overview: Query<
        'w,
        's,
        (
            &'static mut ImageNode,
            &'static mut Visibility,
            &'static mut MapOverview,
        ),
        OverviewOnly,
    >,
    markers: Query<'w, 's, (&'static OverviewMarker, &'static mut Node, &'static mut Visibility), MarkerOnly>,
}

#[derive(SystemParam)]
struct MapSource<'w> {
    save: Option<Res<'w, crate::mm6::game::save::ActiveSave>>,
    clock: Option<Res<'w, crate::mm6::game::state::GameTime>>,
    world_state: Option<Res<'w, crate::mm6::game::state::WorldState>>,
    game_assets: Res<'w, GameAssets>,
    images: ResMut<'w, Assets<Image>>,
    cfg: Res<'w, GameConfig>,
    indoor: Option<Res<'w, crate::mm6::prepare::loading::PreparedIndoorWorld>>,
}

/// Load minimap texture and scroll based on player position.
fn minimap_scroll(
    player_q: Query<&Transform, With<Player>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    source: MapSource,
    zoom: Res<MapZoom>,
    mut nodes: MapNodes,
    layers: Res<super::runtime::ScreenLayers>,
    mut map: ResMut<super::indoor_map::MapCache>,
) {
    let MapSource {
        save,
        clock,
        world_state,
        game_assets,
        mut images,
        cfg,
        indoor,
    } = source;
    let Ok(window) = windows.single() else { return };
    let sx = window.width() / REF_W;
    let sy = window.height() / REF_H;

    let master = save.zip(clock).is_some_and(|(save, clock)| {
        save.party
            .buff(openmm_data::save::buffs::PartyBuff::Eye, clock.total_minutes())
            .is_some_and(|buff| buff.mastery >= 3)
    });
    map.resolve(
        master,
        world_state.as_deref(),
        indoor.as_deref(),
        &game_assets,
        &mut images,
        &cfg,
    );

    let mut marker_location = None;
    for (mut node, mut visibility, mut page) in &mut nodes.overview {
        *visibility = Visibility::Hidden;
        if let Some(handle) = map.overview.as_ref()
            && let Some(world) = world_state.as_deref()
            && let Ok(player) = player_q.single()
            && let Some(size) = images.get(handle).map(|image| image.size().as_vec2())
        {
            let location = map.projection.locate(player.translation);
            let viewport = page.view(location, indoor.is_some());
            node.image = page.texture(handle, world, &mut images);
            node.rect = Some(Rect::from_corners(viewport.min * size, viewport.max * size));
            *visibility = Visibility::Inherited;
            if viewport.contains(location) {
                marker_location = Some((location - viewport.min) / viewport.size());
            }
        }
    }

    let overview_layout = layers
        .screens
        .values()
        .flat_map(|screen| &screen.elements)
        .filter_map(|element| element.as_image())
        .find(|img| img.bindings.get("source").is_some_and(|s| s == "map.overview"));
    for (marker, mut node, mut vis) in &mut nodes.markers {
        *vis = Visibility::Hidden;
        if let Some(location) = marker_location
            && let Some(layout) = overview_layout
        {
            let pos = Vec2::from(layout.position) + map_marker(location, layout.size.into(), marker.0);
            node.left = Val::Percent(pos.x / REF_W * 100.);
            node.top = Val::Percent(pos.y / REF_H * 100.);
            *vis = Visibility::Inherited;
        }
    }
    let Some(handle) = map.hud.as_ref() else {
        // No usable map — hide the minimap.
        let offscreen = Val::Px(-9999.0);
        for (_, mut node, _, _) in &mut nodes.hud {
            if node.left != offscreen {
                node.left = offscreen;
            }
        }
        return;
    };

    let Ok(player_tf) = player_q.single() else { return };

    let Vec2 { x: nx, y: nz } = map.projection.locate(player_tf.translation);

    let scale = if indoor.is_some() { zoom.indoor } else { zoom.outdoor };
    for (crop, mut node, mut img_node, round) in &mut nodes.hud {
        let crop_w_px = crop.crop_w * sx;
        let crop_h_px = crop.crop_h * sy;
        // Square map image sized to crop width (matches original HUD behavior).
        let map_img_size = crop_w_px * 3. * f32::from(scale) / 512.;

        if img_node.image != *handle {
            img_node.image = handle.clone();
        }
        if let Some(mut map) = round {
            if let Some(texture) = images.get(handle) {
                map.update(
                    &mut node,
                    &mut img_node,
                    Vec2::new(crop_w_px, crop_h_px),
                    Vec2::new(nx, nz),
                    crop_w_px / map_img_size,
                    texture.size_f32(),
                );
            }
            continue;
        }
        // Center player in viewport, offset to match TAP transparent window.
        // Round to avoid subpixel jitter triggering UI layout every frame.
        // 0x43524c passes (480,25)..(632,140), centered at (556,82).
        let offset_x = 2.0 * sx;
        let offset_y = 11.0 * sy;
        let target_left = Val::Px((crop_w_px / 2.0 + offset_x - nx * map_img_size).round());
        let target_top = Val::Px((crop_h_px / 2.0 + offset_y - nz * map_img_size).round());
        let target_w = Val::Px(map_img_size);
        let target_h = Val::Px(map_img_size);

        if node.left != target_left {
            node.left = target_left;
        }
        if node.top != target_top {
            node.top = target_top;
        }
        if node.width != target_w {
            node.width = target_w;
        }
        if node.height != target_h {
            node.height = target_h;
        }
    }
}

// ── Arrow ──────────────────────────────────────────────────────────────────

#[derive(SystemParam)]
struct HudTextures<'w> {
    game_assets: Res<'w, GameAssets>,
    ui_assets: ResMut<'w, UiAssets>,
    images: ResMut<'w, Assets<Image>>,
    cfg: Res<'w, GameConfig>,
}

impl HudTextures<'_> {
    fn frames(
        &mut self,
        prefix: &str,
        count: usize,
        variant: &str,
        transform: fn(&mut image::DynamicImage),
    ) -> Option<Vec<Handle<Image>>> {
        (1..=count)
            .map(|i| {
                let name = format!("{prefix}{i}");
                let key = format!("{name}_{variant}");
                self.ui_assets.get_or_load_transformed(
                    &name,
                    &key,
                    &self.game_assets,
                    &mut self.images,
                    &self.cfg,
                    transform,
                )
            })
            .collect()
    }
}

/// Swap arrow texture based on player yaw direction.
/// mapdir assets: 1=NE, 2=N, 3=NW, 4=W, 5=SW, 6=S, 7=SE, 8=E (counterclockwise)
fn arrow_update(
    player_q: Query<&Transform, With<Player>>,
    mut query: Query<(&mut ImageNode, Has<OverviewMarker>), With<ArrowBinding>>,
    arrow_handles: Option<Res<ArrowHandles>>,
    time: Res<Time<Real>>,
    mut textures: HudTextures,
    mut commands: Commands,
    mut initialized: Local<bool>,
) {
    // Load arrow textures once (mapdir1-8 with black transparency).
    if !*initialized {
        *initialized = true;
        if let Some(hud) = textures.frames("mapdir", 8, "transparent", super::ui_assets::make_black_transparent)
            && let Some(dim) = textures.frames("mapdir", 8, "dim", |img| book_arrow(img, 15))
            && let Some(bright) = textures.frames("mapdir", 8, "bright", |img| book_arrow(img, 31))
        {
            commands.insert_resource(ArrowHandles {
                hud,
                book: [dim, bright],
            });
        }
        return;
    }
    let Some(arrows) = arrow_handles else { return };
    let Ok(player_tf) = player_q.single() else { return };

    let (yaw, _, _) = player_tf.rotation.to_euler(EulerRot::YXZ);
    let cw_angle = (-yaw).rem_euclid(std::f32::consts::TAU);

    // Map clockwise sector (0=N,1=NE,2=E...) to counterclockwise mapdir index
    let sector = ((cw_angle / (std::f32::consts::TAU / 8.0) + 0.5) as usize) % 8;
    let idx = (9 - sector) % 8;

    let phase = (time.elapsed().as_secs() % 2) as usize;
    for (mut img, book) in &mut query {
        let target = if book {
            &arrows.book[phase][idx]
        } else {
            &arrows.hud[idx]
        };
        if img.image != *target {
            img.image = target.clone();
        }
    }
}

// ── Tap frame ──────────────────────────────────────────────────────────────

/// Swap tap frame texture based on time of day.
/// tap1=morning (6am-noon), tap2=day (noon-6pm), tap3=evening (6pm-midnight), tap4=night (midnight-6am).
fn tap_update(
    mut query: Query<&mut ImageNode, With<TapBinding>>,
    tap_handles: Option<Res<TapHandles>>,
    game_time: Option<Res<crate::mm6::game::state::time::GameTime>>,
    mut textures: HudTextures,
    mut commands: Commands,
    mut initialized: Local<bool>,
) {
    if !*initialized {
        *initialized = true;
        if let Some(handles) = textures.frames("tap", 4, "transparent", super::ui_assets::make_tap_key_transparent) {
            commands.insert_resource(TapHandles(handles));
        }
        return;
    }

    let Some(taps) = tap_handles else { return };
    if taps.0.len() != 4 {
        return;
    }

    // time_of_day: 0.0=midnight, 0.25=6am, 0.5=noon, 0.75=6pm
    let tod = game_time.as_ref().map(|gt| gt.time_of_day()).unwrap_or(0.35);
    let idx = if tod < 0.25 {
        3 // night (tap4)
    } else if tod < 0.5 {
        0 // morning (tap1)
    } else if tod < 0.75 {
        1 // day (tap2)
    } else {
        2 // evening (tap3)
    };

    let target = &taps.0[idx];
    for mut img in &mut query {
        if img.image != *target {
            img.image = target.clone();
        }
    }
}

// ── Loading animation ─────────────────────────────────────────────────────

/// Sample the RON tracks for the current load. Absolute reference positions
/// avoid accumulating rounding errors across window resizes and map changes.
fn loading_anim_update(
    progress: Option<Res<crate::mm6::prepare::loading::LoadingProgress>>,
    timeline: Option<Res<crate::mm6::prepare::loading::LoadingTimeline>>,
    layers: Res<super::runtime::ScreenLayers>,
    mut images: Query<(&super::runtime::RuntimeElement, &mut Visibility, &mut Node)>,
) {
    for (marker, mut visibility, mut node) in &mut images {
        let Some(img) = layers
            .screens
            .get(&marker.screen_id)
            .and_then(|screen| screen.elements.get(marker.index))
            .and_then(|element| element.as_image())
        else {
            continue;
        };
        if img.bindings.get("source").is_some_and(|s| s == "loading.fraction") {
            let fraction = progress.as_ref().map_or(1., |p| p.fraction());
            node.width = Val::Percent((img.size.0 * fraction.clamp(0., 1.)).trunc() * 100. / REF_W);
            continue;
        }
        let (Some(track), Some(timeline)) = (img.progress, timeline.as_ref()) else {
            continue;
        };
        if !track.includes(timeline.tick) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        if track.to.is_some() {
            let (x, y) = track.position(img.position, timeline.tick);
            node.left = Val::Percent(x / REF_W * 100.);
            node.top = Val::Percent(y / REF_H * 100.);
        }
    }
}

// ── Frame animation ────────────────────────────────────────────────────────

type AnimatedImage = (
    &'static mut super::runtime::FrameAnimation,
    &'static mut ImageNode,
    Option<&'static Interaction>,
    Option<&'static super::runtime::ClickFlash>,
    Option<&'static super::runtime::HoverAnimation>,
    Option<&'static super::runtime::HoverTexture>,
);

/// Tick frame animations — cycles through pre-loaded texture handles at the configured FPS.
pub(super) fn frame_animation_tick(time: Res<Time>, mut query: Query<AnimatedImage>) {
    for (mut anim, mut image_node, interaction, flash, hover_anim, hover_tex) in &mut query {
        anim.elapsed += time.delta_secs();
        let frame_duration = 1.0 / anim.fps;
        if anim.elapsed >= frame_duration {
            anim.elapsed -= frame_duration;
            anim.current_frame = (anim.current_frame + 1) % anim.handles.len();

            // Only update image if not flashing and not hovering with an override.
            let flashing = flash.is_some();
            let hovering = interaction == Some(&Interaction::Hovered) || interaction == Some(&Interaction::Pressed);
            let has_hover_override = hover_anim.is_some() || hover_tex.is_some();

            if !flashing && !(hovering && has_hover_override) {
                image_node.image = anim.handles[anim.current_frame].clone();
            }
        }
    }
}

#[test]
fn overview_centers_marker_and_clamps_it_to_the_page() {
    let size = Vec2::new(265., 264.);
    let arrow = Vec2::splat(7.);
    assert_eq!(map_marker(Vec2::splat(0.5), size, arrow), Vec2::new(129., 129.));
    assert_eq!(map_marker(Vec2::new(-1., 1.), size, arrow), Vec2::new(0., 257.));
}
fn map_marker(location: Vec2, size: Vec2, arrow: Vec2) -> Vec2 {
    (location * size - arrow * 0.5)
        .round()
        .clamp(Vec2::ZERO, (size - arrow).max(Vec2::ZERO))
}
#[derive(Component)]
pub(super) struct OverviewMarker(pub Vec2);

#[test]
fn book_arrow_blinks_without_dimming_the_outline() {
    for (mask, red) in [(15, 123), (31, 255)] {
        let mut icon = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(3, 1, |x, _| {
            image::Rgb([[0, 252, 113][x as usize]; 3])
        }));
        book_arrow(&mut icon, mask);
        assert_eq!(
            icon.into_rgba8().into_raw(),
            [0, 0, 0, 0, red, 0, 0, 255, 115, 0, 0, 255]
        );
    }
}

#[test]
#[ignore = "requires installed MM6"]
fn travel_progress_is_a_solid_red_strip() {
    use super::{elements::spawn_image_element, loader::load_screen_in, runtime::ScreenLayer};
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    let screen = load_screen_in(&dir, "map_loading").unwrap();
    let img = screen.elements[1].as_image().unwrap();
    assert_eq!(img.position, (174., 164.));
    assert_eq!(img.size, (113., 16.));
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut world = World::new();
    spawn_image_element(
        &mut world.commands(),
        &mut UiAssets::default(),
        &assets,
        &mut Assets::default(),
        &GameConfig::default(),
        img,
        1,
        "map_loading",
        &ScreenLayer("map_loading".into()),
    );
    world.flush();
    let strip = world.query::<&ImageNode>().single(&world).unwrap();
    assert_eq!(strip.color, Color::srgb(1., 0., 0.));
    assert_eq!(strip.image, Handle::default());
}

#[test]
#[ignore = "requires installed MM6 MAPDIR icons"]
fn map_arrows_follow_player_on_hud_and_in_book() {
    use super::{elements::spawn_image_element, loader::load_screen_in, runtime::ScreenLayer};
    use crate::mm6::game::map::coords::mm6_to_bevy_yaw;

    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut ui = UiAssets::default();
    let mut images = Assets::<Image>::default();
    let cfg = GameConfig::default();
    let mut app = App::new();
    let player = app.world_mut().spawn((Player, Transform::default())).id();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    for (id, source) in [("ingame", "arrow"), ("ingame_menu_map", "map.player")] {
        let screen = load_screen_in(&dir, id).unwrap();
        let img = screen
            .elements
            .iter()
            .filter_map(|e| e.as_image())
            .find(|img| img.bindings.get("source").is_some_and(|s| s == source))
            .unwrap();
        spawn_image_element(
            &mut app.world_mut().commands(),
            &mut ui,
            &assets,
            &mut images,
            &cfg,
            img,
            0,
            id,
            &ScreenLayer(id.into()),
        );
    }
    app.insert_resource(assets)
        .insert_resource(ui)
        .insert_resource(images)
        .insert_resource(cfg)
        .init_resource::<Time<Real>>()
        .add_systems(Update, arrow_update);
    app.update();
    for (sector, icon) in [8, 1, 2, 3, 4, 5, 6, 7].into_iter().enumerate() {
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_to(std::time::Duration::from_secs(sector as u64));
        let yaw = mm6_to_bevy_yaw(sector as i32 * 256);
        app.world_mut().get_mut::<Transform>(player).unwrap().rotation = Quat::from_rotation_y(yaw);
        app.update();
        let world = app.world_mut();
        let mut arrows = world.query::<(&ScreenLayer, &ImageNode)>();
        let handles = world.resource::<ArrowHandles>();
        assert_eq!(arrows.iter(world).count(), 2);
        for (layer, image) in arrows.iter(world) {
            let expected = if layer.0 == "ingame" {
                &handles.hud
            } else {
                &handles.book[sector % 2]
            };
            assert_eq!(image.image, expected[icon - 1], "{} should show MAPDIR{icon}", layer.0);
        }
    }
}

#[test]
fn map_zoom_clamps_independently_for_each_map_type() {
    let mut zoom = MapZoom::default();
    for _ in 0..6 {
        zoom.adjust(true, false);
        zoom.adjust(false, true);
    }
    assert_eq!((zoom.indoor, zoom.outdoor), (256, 2048));
    for step in [512, 1024, 2048, 4096, 4096] {
        zoom.adjust(true, true);
        zoom.adjust(false, false);
        assert_eq!(zoom.indoor, step);
    }
    assert_eq!(zoom.outdoor, 512);
}
