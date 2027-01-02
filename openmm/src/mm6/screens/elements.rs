//! Element spawning: images, text, crosshair, and music.

use super::ScreenButton;
use bevy::prelude::*;
use bevy::ui::DeprecatedInteraction as Interaction;

use super::PropertySource;
use super::bindings::{ArrowBinding, CompassBinding, CroppedImage, MinimapBinding, SkyScrollBinding, TapBinding};
use super::fonts::GameFonts;
use super::property_source::DynamicTexture;
use super::runtime::{FrameAnimation, HiddenByDefault, RuntimeElement, RuntimeText, ScreenCrosshair, ScreenLayer};
use super::video::spawn_video_element;
use super::{
    ImageElement, REF_H, REF_W, ScreenElement, TextElement, load_texture_with_transparency, resolve_image_size,
};
use crate::mm6::assets::GameAssets;
use crate::mm6::game::{sound::music::MusicVolume, ui::UiState};
use crate::mm6::screens::ui_assets::UiAssets;
use crate::system::config::GameConfig;

// MM6's creation buttons cover whole rows, independent of the visible glyphs.
// Keep them separate from the artwork so text layout and transparent pixels
// cannot shrink a target. Specific controls take precedence over a column.
fn creation_input(entity: &mut EntityCommands, layer: &ScreenLayer, actions: &[String]) -> bool {
    use crate::mm6::game::ui::party_creation::CreationAction;
    if layer.0 != "makeme" {
        return false;
    }
    let Some(action) = actions.first().and_then(|a| CreationAction::parse(a)) else {
        return false;
    };
    let Some([x, y, w, h]) = action.hit_box() else {
        return false;
    };
    let input = entity
        .commands()
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(x as f32 * 100. / REF_W),
                top: percent(y as f32 * 100. / REF_H),
                width: percent(w as f32 * 100. / REF_W),
                height: percent(h as f32 * 100. / REF_H),
                ..default()
            },
            ZIndex(if matches!(action, CreationAction::Member(_)) {
                40
            } else {
                41
            }),
            Interaction::None,
            bevy::ui::FocusPolicy::Block,
            layer.clone(),
        ))
        .id();
    entity.insert(super::interaction::InputNode(input));
    true
}

// ── Element spawning ────────────────────────────────────────────────────────

// The reference layout scales independently on each axis. Auto would
// preserve the texture aspect ratio inside the stretched hit box.
pub(super) fn screen_image(handle: Option<Handle<Image>>) -> ImageNode {
    handle
        .map(ImageNode::new)
        .unwrap_or_default()
        .with_mode(NodeImageMode::Stretch)
}

pub(super) fn spawn_runtime_element(
    commands: &mut Commands,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
    elem: &ScreenElement,
    index: usize,
    screen_id: &str,
    layer_tag: &ScreenLayer,
    audio_sources: &mut Assets<AudioSource>,
) {
    match elem {
        ScreenElement::Image(img) => {
            spawn_image_element(
                commands,
                ui_assets,
                game_assets,
                images,
                cfg,
                img,
                index,
                screen_id,
                layer_tag,
            );
        }
        ScreenElement::Video(vid) => {
            spawn_video_element(commands, images, audio_sources, vid, layer_tag, game_assets);
        }
        ScreenElement::Text(txt) => {
            spawn_text_element(commands, txt, index, screen_id, layer_tag, ui_assets.modern_hud);
        }
    }
}

impl super::HitArea {
    pub(super) fn node(self, (w, h): (f32, f32)) -> Option<Node> {
        if ![w, h, self.size.0, self.size.1]
            .into_iter()
            .all(|v| v.is_finite() && v > 0.)
            || !self.offset.0.is_finite()
            || !self.offset.1.is_finite()
        {
            return None;
        }
        Some(Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(self.offset.0 / w * 100.),
            top: Val::Percent(self.offset.1 / h * 100.),
            width: Val::Percent(self.size.0 / w * 100.),
            height: Val::Percent(self.size.1 / h * 100.),
            ..default()
        })
    }
}

pub(super) fn spawn_image_element(
    commands: &mut Commands,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
    img: &ImageElement,
    index: usize,
    screen_id: &str,
    layer_tag: &ScreenLayer,
) {
    let (w, h) = resolve_image_size(img, ui_assets);

    let default_tex = img.texture_for_state("default").unwrap_or("").to_string();
    let is_dynamic = default_tex.contains('$');
    let default_handle = if img.bindings.get("source").is_some_and(|s| s == "prologue") {
        let name = default_tex.strip_prefix("icons/").unwrap_or(&default_tex);
        ui_assets.get_or_load_transformed(name, &format!("{name}@prologue"), game_assets, images, cfg, |canvas| {
            super::prologue::compose(game_assets, canvas)
        })
    } else if !default_tex.is_empty() && !is_dynamic {
        load_texture_with_transparency(
            &default_tex,
            &img.transparent_color,
            ui_assets,
            game_assets,
            images,
            cfg,
        )
    } else {
        None
    };

    let clicked_state = img.states.get("clicked");
    let clicked_handle = clicked_state.and_then(|state| {
        if state.texture.is_empty() {
            None
        } else {
            load_texture_with_transparency(
                &state.texture,
                &img.transparent_color,
                ui_assets,
                game_assets,
                images,
                cfg,
            )
        }
    });
    let clicked_anim_data = clicked_state.and_then(|state| {
        state.animation.as_ref().map(|anim| {
            let handles = load_animation_handles(anim, &img.transparent_color, ui_assets, game_assets, images, cfg);
            (handles, anim.fps)
        })
    });

    let hover_state = img.states.get("hover");
    let hover_texture_handle = hover_state.and_then(|state| {
        if state.texture.is_empty() {
            None
        } else {
            load_texture_with_transparency(
                &state.texture,
                &img.transparent_color,
                ui_assets,
                game_assets,
                images,
                cfg,
            )
        }
    });
    let hover_anim_data = hover_state.and_then(|state| {
        state.animation.as_ref().map(|anim| {
            let handles = load_animation_handles(anim, &img.transparent_color, ui_assets, game_assets, images, cfg);
            (handles, anim.fps, anim.ping_pong)
        })
    });

    let has_interaction = !img.on_click.is_empty()
        || clicked_handle.is_some()
        || clicked_anim_data.is_some()
        || hover_texture_handle.is_some()
        || hover_anim_data.is_some()
        || !img.on_hover.is_empty();

    let initial_vis = if img.hidden || img.progress.is_some_and(|track| !track.includes(0)) {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    // Crop mode: native texture dimensions for inner image, explicit size for clip container.
    // Must be after load_texture_with_transparency — that populates ui_assets.dimensions().
    let native_size = if img.crop && img.size.0 > 0.0 && img.size.1 > 0.0 {
        img.texture_for_state("default").and_then(|name| {
            let bare = name
                .strip_prefix("icons/")
                .unwrap_or_else(|| name.split('/').next_back().unwrap_or(name));
            ui_assets
                .dimensions(bare)
                .or_else(|| ui_assets.dimensions(name))
                .map(|(tw, th)| (tw as f32, th as f32))
        })
    } else {
        None
    };

    let mut node = Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(img.position.0 / REF_W * 100.0),
        top: Val::Percent(img.position.1 / REF_H * 100.0),
        width: Val::Percent(w / REF_W * 100.0),
        height: Val::Percent(h / REF_H * 100.0),
        overflow: if native_size.is_some() || img.crop_w > 0.0 || img.crop_h > 0.0 {
            Overflow::clip()
        } else {
            Overflow::visible()
        },
        ..default()
    };

    let binding = img.bindings.get("source").map(|s| s.as_str());
    if ui_assets.modern_hud && screen_id == "ingame" && binding == Some("party.portrait") {
        node.border_radius = BorderRadius::MAX_ELLIPTICAL;
    }
    let auto_sky_crop = binding == Some("sky_scroll") && img.crop_w <= 0.0 && img.crop_h <= 0.0;
    let has_crop = (img.crop_w > 0.0 && img.crop_h > 0.0) || auto_sky_crop;

    let marker = RuntimeElement {
        screen_id: screen_id.to_string(),
        index,
        element_id: img.id.clone(),
    };

    if has_crop {
        let crop_w = if img.crop_w > 0.0 {
            img.crop_w
        } else if img.size.0 > 0.0 {
            img.size.0
        } else {
            w
        };
        let crop_h = if img.crop_h > 0.0 {
            img.crop_h
        } else if img.size.1 > 0.0 {
            img.size.1
        } else {
            h
        };

        // For minimap, texture is loaded at runtime — use a placeholder.
        let image_handle = if binding == Some("minimap") {
            None // loaded dynamically by minimap_scroll
        } else {
            default_handle.clone()
        };

        let clip_node = Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(img.position.0 / REF_W * 100.0),
            top: Val::Percent(img.position.1 / REF_H * 100.0),
            width: Val::Percent(crop_w / REF_W * 100.0),
            height: Val::Percent(crop_h / REF_H * 100.0),
            overflow: Overflow::clip(),
            ..default()
        };
        let mut clip_node_entity = commands.spawn((
            clip_node,
            ZIndex(img.z),
            marker,
            layer_tag.clone(),
            initial_vis,
            bevy::ui::FocusPolicy::Pass,
        ));

        if has_interaction {
            clip_node_entity.insert((ScreenButton, BackgroundColor(Color::NONE)));
        }
        if let Some(mask) = ui_assets.mask(&default_tex) {
            clip_node_entity.insert(super::runtime::ElementAlphaMask(mask));
        }

        clip_node_entity.with_children(|clip| {
            // Inner image fills the crop area by default (bindings scroll it).
            let tile_w_pct = if w > crop_w { w / crop_w * 100.0 } else { 100.0 };
            let inner_w = if w > crop_w {
                Val::Percent(w / crop_w * 100.0)
            } else if binding == Some("minimap") {
                Val::Percent(100.0) // minimap fills the crop area
            } else {
                Val::Percent(tile_w_pct)
            };
            let inner_h = if h > crop_h {
                Val::Percent(h / crop_h * 100.0)
            } else {
                Val::Percent(100.0)
            };

            if binding == Some("sky_scroll") {
                let mut inner = clip.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(tile_w_pct * 2.0),
                        height: inner_h,
                        ..default()
                    },
                    CroppedImage { crop_w, crop_h },
                    SkyScrollBinding,
                ));

                if let Some(handle) = image_handle {
                    inner.with_children(|parent| {
                        let tile_node = Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(0.0),
                            width: Val::Percent(50.0),
                            height: Val::Percent(100.0),
                            ..default()
                        };
                        parent.spawn((
                            Node {
                                left: Val::Percent(0.0),
                                ..tile_node.clone()
                            },
                            screen_image(Some(handle.clone())),
                        ));
                        parent.spawn((
                            Node {
                                left: Val::Percent(50.0),
                                ..tile_node
                            },
                            screen_image(Some(handle)),
                        ));
                    });
                }
            } else {
                let mut inner = clip.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: inner_w,
                        height: inner_h,
                        ..default()
                    },
                    CroppedImage { crop_w, crop_h },
                ));

                if let Some(handle) = image_handle {
                    inner.insert(screen_image(Some(handle)));
                } else if binding == Some("minimap") {
                    // Minimap gets a default ImageNode — texture set by minimap_scroll.
                    inner.insert(screen_image(None));
                }

                match binding {
                    Some("prologue") => {
                        inner.insert(super::prologue::Prologue {
                            narration: img.bindings.get("narration").cloned(),
                            height: h,
                            elapsed: default(),
                        });
                    }
                    Some("compass") => {
                        inner.insert(CompassBinding);
                    }
                    Some("minimap") => {
                        inner.insert(MinimapBinding);
                        if ui_assets.modern_hud {
                            inner.insert(super::modern_hud::map::decoration());
                        }
                    }
                    _ => {}
                }

                if let Some(anim) = load_animation(img, ui_assets, game_assets, images, cfg) {
                    inner.insert(anim);
                }
            }
        });
        return;
    }

    let z = ZIndex(img.z);

    if let Some((tw, th)) = native_size {
        // native_size is only Some if default_handle is Some.
        let handle = default_handle.clone().unwrap();
        let mut entity = commands.spawn((
            node,
            z,
            marker,
            layer_tag.clone(),
            initial_vis,
            bevy::ui::FocusPolicy::Pass,
        ));
        if has_interaction {
            entity.insert((ScreenButton, BackgroundColor(Color::NONE)));
        }
        if img.hidden {
            entity.insert(HiddenByDefault);
        }
        if let Some(mask) = ui_assets.mask(&default_tex) {
            entity.insert(super::runtime::ElementAlphaMask(mask));
        }
        entity.with_children(|parent| {
            let mut inner = parent.spawn((
                screen_image(Some(handle.clone())),
                Node {
                    width: Val::Percent(tw / w * 100.0),
                    height: Val::Percent(th / h * 100.0),
                    ..default()
                },
            ));
            if let Some(clicked) = &clicked_handle {
                inner.insert(super::runtime::ClickedTexture {
                    clicked: clicked.clone(),
                    default: Some(handle.clone()),
                });
            }
            if let Some((handles, fps)) = clicked_anim_data {
                inner.insert(super::runtime::ClickedAnimation {
                    handles,
                    fps,
                    default: Some(handle.clone()),
                    elapsed: 0.0,
                    current_frame: 0,
                });
            }
            if let Some(hover) = &hover_texture_handle {
                inner.insert(super::runtime::HoverTexture {
                    hover: hover.clone(),
                    default: Some(handle.clone()),
                });
            }
            if let Some((handles, fps, ping_pong)) = hover_anim_data {
                inner.insert(super::runtime::HoverAnimation {
                    handles,
                    fps,
                    default: Some(handle.clone()),
                    elapsed: 0.0,
                    current_frame: 0,
                    ping_pong,
                });
            }
            if let Some(anim) = load_animation(img, ui_assets, game_assets, images, cfg) {
                inner.insert(anim);
            }
            if binding == Some("arrow") {
                inner.insert(ArrowBinding);
            }
        });

        if binding == Some("tap") {
            entity.insert(TapBinding);
        }
    } else {
        let img_node = if binding == Some("loading.fraction") {
            // 0x4390de uses the framebuffer red mask for the travel panel.
            ImageNode::solid_color(Color::srgb(1., 0., 0.))
        } else {
            screen_image(default_handle.clone())
        };
        let mut entity = commands.spawn((
            img_node,
            node,
            z,
            marker,
            layer_tag.clone(),
            initial_vis,
            bevy::ui::FocusPolicy::Pass,
        ));
        if ui_assets.modern_hud && screen_id == "ingame" {
            super::modern_hud::style(&mut entity, img);
        }
        match binding {
            Some(kind @ ("party.health" | "party.mana")) => {
                if let Some(member) = img.bindings.get("member").and_then(|v| v.parse().ok())
                    && let Some(full) = default_handle.clone()
                {
                    let mut state_texture = |name: &str| {
                        img.texture_for_state(name)
                            .and_then(|path| {
                                load_texture_with_transparency(
                                    path,
                                    &img.transparent_color,
                                    ui_assets,
                                    game_assets,
                                    images,
                                    cfg,
                                )
                            })
                            .unwrap_or_else(|| full.clone())
                    };
                    entity.insert(super::portrait_meters::PortraitMeter {
                        member,
                        health: kind == "party.health",
                        bottom: img.position.1 + h,
                        height: h as u16,
                        textures: [full.clone(), state_texture("middle"), state_texture("low")],
                    });
                }
            }
            Some("house.pack") => {
                entity.insert(super::bindings::StockArt::Pack);
            }
            Some("house.pack_item") => {
                if let Some(index) = img.bindings.get("slot").and_then(|s| s.parse().ok()) {
                    entity.insert(super::bindings::StockArt::PackItem(index));
                }
            }
            Some("house.shelf") => {
                entity.insert(super::bindings::StockArt::Shelf);
            }
            Some("house.item") => {
                if let Some(index) = img.bindings.get("slot").and_then(|i| i.parse().ok()) {
                    entity.insert(super::bindings::StockArt::Item(index));
                }
            }
            Some("house.interior") => {
                entity.insert(super::bindings::HouseArt::Interior);
            }
            Some("house.panel") => {
                entity.insert(super::bindings::HouseArt::Panel);
            }
            Some("npc.portrait") => {
                entity.insert(super::bindings::HouseArt::Speaker);
            }
            Some("house.resident") => {
                if let Some(slot) = img.bindings.get("slot").and_then(|i| i.parse().ok()) {
                    entity.insert(super::bindings::HouseArt::Resident(slot));
                }
            }
            Some("house.portrait") => {
                entity.insert(super::bindings::HouseArt::Portrait);
            }
            Some(kind @ ("spell.icon" | "spell.tab")) => {
                if let Some(i) = img
                    .bindings
                    .get("slot")
                    .and_then(|s| s.parse::<usize>().ok())
                    .filter(|i| *i <= 11)
                {
                    use super::spellbook::Art;
                    entity.insert(if kind == "spell.tab" { Art::Tab(i) } else { Art::Icon(i) });
                }
            }
            Some("chest.board") => {
                entity.insert(super::chest::Board);
            }
            Some("character.held") => {
                entity.insert(super::inventory::Held);
            }
            Some("character.paper") => {
                entity.insert(super::inventory::Canvas);
            }
            Some(kind @ ("turn.ready" | "turn.waiting")) => {
                if let Some(icon) =
                    super::portrait_status::TurnIndicator::load(kind == "turn.ready", img, game_assets, images, cfg)
                {
                    entity.insert(icon);
                }
            }
            Some(kind @ ("party.active" | "party.ready" | "party.sparkle")) => {
                if let Some(marker) =
                    super::portrait_status::Marker::load(kind, img, ui_assets, game_assets, images, cfg)
                {
                    entity.insert(marker);
                }
            }
            Some("arrow" | "map.player") => {
                entity.insert(ArrowBinding);
                if binding == Some("map.player") {
                    entity.insert(super::bindings::OverviewMarker(img.size.into()));
                }
            }
            Some("map.overview") => {
                entity.insert(super::map_book::Page::default());
            }
            _ => {}
        }
        // Dynamic texture: template contains placeholders resolved each frame.
        if is_dynamic {
            entity.insert(DynamicTexture {
                template: default_tex.clone(),
                transparent_color: img.transparent_color.clone(),
                last_resolved: String::new(),
            });
        }
        if has_interaction {
            entity.insert((ScreenButton, BackgroundColor(Color::NONE)));
        }
        if has_interaction && creation_input(&mut entity, layer_tag, &img.on_click) {
            // The input node replaces both image hit areas and alpha masks.
        } else if has_interaction && let Some(node) = img.hit_area.and_then(|area| area.node((w, h))) {
            let input = entity
                .commands()
                .spawn((node, Interaction::None, bevy::ui::FocusPolicy::Block))
                .id();
            entity.add_child(input).insert(super::interaction::InputNode(input));
        } else if let Some(mask) = ui_assets.mask(&default_tex) {
            entity.insert(super::runtime::ElementAlphaMask(mask));
        }
        if let Some(clicked) = clicked_handle {
            entity.insert(super::runtime::ClickedTexture {
                clicked,
                default: default_handle.clone(),
            });
        }
        if let Some((handles, fps)) = clicked_anim_data {
            entity.insert(super::runtime::ClickedAnimation {
                handles,
                fps,
                default: default_handle.clone(),
                elapsed: 0.0,
                current_frame: 0,
            });
        }
        if let Some(hover) = hover_texture_handle {
            entity.insert(super::runtime::HoverTexture {
                hover,
                default: default_handle.clone(),
            });
        }
        if let Some((handles, fps, ping_pong)) = hover_anim_data {
            entity.insert(super::runtime::HoverAnimation {
                handles,
                fps,
                default: default_handle.clone(),
                elapsed: 0.0,
                current_frame: 0,
                ping_pong,
            });
        }
        if img.hidden {
            entity.insert(HiddenByDefault);
        }
        if let Some(anim) = load_animation(img, ui_assets, game_assets, images, cfg) {
            entity.insert(anim);
        }
    }
}

pub(super) fn load_animation(
    img: &super::ImageElement,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) -> Option<FrameAnimation> {
    let anim = img.animation.as_ref()?;
    let handles = load_animation_handles(anim, &img.transparent_color, ui_assets, game_assets, images, cfg);
    if handles.is_empty() {
        return None;
    }
    Some(FrameAnimation {
        handles,
        fps: anim.fps,
        elapsed: 0.0,
        current_frame: 0,
    })
}

pub(super) fn load_animation_handles(
    anim: &super::Animation,
    transparent_color: &str,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) -> Vec<Handle<Image>> {
    let mut handles = Vec::with_capacity(anim.frames as usize);
    for i in anim.start_frame..(anim.start_frame + anim.frames) {
        let name = format_animation_frame(&anim.pattern, i);
        match load_texture_with_transparency(&name, transparent_color, ui_assets, game_assets, images, cfg) {
            Some(handle) => handles.push(handle),
            None => {
                bevy::log::warn!("animation frame '{}' not found", name);
            }
        }
    }
    handles
}

/// Expand a printf-style pattern like `"icons/Watwalk%02d"` with a frame number.
/// Supports `%d`, `%0Nd` (zero-padded to N digits).
fn format_animation_frame(pattern: &str, frame: u32) -> String {
    // Find %d or %0Nd
    if let Some(pos) = pattern.find('%') {
        let rest = &pattern[pos + 1..];
        if let Some(suffix) = rest.strip_prefix('d') {
            return format!("{}{}{}", &pattern[..pos], frame, suffix);
        }
        if let Some(suffix) = rest.strip_prefix('c') {
            let ch = (b'a' + (frame.saturating_sub(1) % 26) as u8) as char;
            return format!("{}{}{}", &pattern[..pos], ch, suffix);
        }
        if let Some(suffix) = rest.strip_prefix('C') {
            let ch = (b'A' + (frame.saturating_sub(1) % 26) as u8) as char;
            return format!("{}{}{}", &pattern[..pos], ch, suffix);
        }
        // %02d, %03d, etc.
        if let Some(d_pos) = rest.find('d') {
            let width_str = &rest[..d_pos];
            if let Ok(width) = width_str.trim_start_matches('0').parse::<usize>() {
                return format!("{}{:0>width$}{}", &pattern[..pos], frame, &rest[d_pos + 1..]);
            }
        }
    }
    // Fallback: append frame number
    format!("{}{}", pattern, frame)
}

// ── Text elements ───────────────────────────────────────────────────────────

pub(super) fn spawn_text_element(
    commands: &mut Commands,
    txt: &TextElement,
    index: usize,
    screen_id: &str,
    layer_tag: &ScreenLayer,
    modern_hud: bool,
) {
    // Text starts hidden. Width/position set dynamically by text_update.
    let node = Node {
        position_type: PositionType::Absolute,
        top: Val::Percent(txt.position.1 / REF_H * 100.0),
        // Store the reference height as percent; text_update converts to Px for rendering.
        height: Val::Percent(txt.size.1 / REF_H * 100.0),
        width: Val::Auto,
        ..default()
    };

    let marker = RuntimeElement {
        screen_id: screen_id.to_string(),
        index,
        element_id: txt.id.clone(),
    };

    let mut entity = commands.spawn((
        screen_image(Some(Handle::default())),
        node,
        ZIndex(txt.z),
        Visibility::Hidden,
        layer_tag.clone(),
        marker,
        RuntimeText {
            fit_width: txt.fit_width,
            source: txt.source.clone(),
            value: txt.value.clone(),
            color_expr: txt.color.clone(),
            font: txt.font.clone(),
            font_size: txt.font_size,
            color: txt.color_rgba(),
            base_color: txt.color_rgba(),
            hover_color: txt.hover_rgba(),
            align: txt.align.clone(),
            bounds: (txt.position.0, txt.position.1, txt.size.0, txt.size.1),
            last_text: "\x00".to_string(), // sentinel — forces first update
            last_color: txt.color_rgba(),
            cached_measure_px: 0.0,
        },
    ));

    if modern_hud && screen_id == "ingame" && txt.source == "ui.footer" {
        super::modern_hud::message_style(&mut entity);
    }
    if screen_id == "npc_speak"
        || txt.source.starts_with("house.service_")
        || txt.source.starts_with("house.resident_")
        || matches!(
            txt.source.as_str(),
            "house.proprietor" | "house.reply" | "house.notice" | "house.balance" | "house.amount"
        )
    {
        entity.insert(super::dialogue::DialogueText);
    }
    if !txt.on_click.is_empty() || !txt.on_hover.is_empty() || txt.hover_color.is_some() {
        entity.insert((ScreenButton, Interaction::None, BackgroundColor(Color::NONE)));
        creation_input(&mut entity, layer_tag, &txt.on_click);
    }
}

/// Read data sources, re-render text when content changes, reposition when needed.
pub(super) fn text_update(
    ui: Res<UiState>,
    world_state: Option<Res<crate::mm6::game::state::WorldState>>,
    npc_profile: Option<Res<crate::mm6::game::actors::npc_dialogue::NpcProfile>>,
    house_profile: Option<Res<crate::mm6::game::ui::HouseProfile>>,
    loading_step: Option<Res<crate::mm6::prepare::loading::LoadingStep>>,
    registry: Res<crate::mm6::screens::PropertyRegistry>,
    game_fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut query: Query<
        (
            &mut RuntimeText,
            &mut ImageNode,
            &mut Visibility,
            &mut Node,
            Option<&Interaction>,
        ),
        Without<super::dialogue::DialogueText>,
    >,
) {
    let Ok(window) = windows.single() else { return };
    let win_w = window.width();
    let win_h = window.height();
    let sx = win_w / REF_W;
    let sy = win_h / REF_H;

    // Check which data sources actually changed this frame.
    let registry_changed = registry.is_changed();
    let ui_changed = ui.is_changed();
    let world_changed = world_state.as_ref().is_some_and(|ws| ws.is_changed());
    let npc_changed = npc_profile.as_ref().is_some_and(|p| p.is_changed());
    let house_changed = house_profile.as_ref().is_some_and(|p| p.is_changed());
    let loading_changed = loading_step.as_ref().is_some_and(|s| s.is_changed());
    let any_source_changed =
        registry_changed || ui_changed || world_changed || npc_changed || house_changed || loading_changed;

    for (mut rt, mut img_node, mut vis, mut node, interaction) in &mut query {
        // Resolve dynamic color only when registry changed or color uses interpolation.
        if !rt.color_expr.is_empty() && (registry_changed || rt.color_expr.contains("${")) {
            let resolved_color = crate::mm6::screens::interpolate(&rt.color_expr, &registry);
            if !resolved_color.is_empty() {
                let rgba = crate::mm6::screens::TextElement::resolve_color(&resolved_color);
                rt.base_color = rgba;
                let is_hovered = matches!(interaction, Some(Interaction::Hovered) | Some(Interaction::Pressed));
                if (!is_hovered || rt.hover_color.is_none()) && rt.color != rgba {
                    rt.color = rgba;
                }
            }
        }

        if rt.source == "ui.footer" && ui_changed {
            let footer_color = ui.footer.color();
            let rgba = crate::mm6::screens::TextElement::resolve_color(footer_color);
            rt.base_color = rgba;

            let is_hovered = matches!(interaction, Some(Interaction::Hovered) | Some(Interaction::Pressed));
            if (!is_hovered || rt.hover_color.is_none()) && rt.color != rgba {
                rt.color = rgba;
            }
        }

        // Skip source resolution if no data source changed and we already have cached text.
        // The "\x00" sentinel means "never rendered yet" — always fall through on first frame.
        if !any_source_changed && rt.last_text != "\x00" && !rt.last_text.is_empty() && rt.color == rt.last_color {
            reposition_text(&rt, &game_fonts, sx, sy, &mut node);
            continue;
        }

        // "object.property" bindings — object name dispatches to the matching resource.
        let mut current = if let Some(dot) = rt.source.find('.') {
            let (src, path) = (&rt.source[..dot], &rt.source[dot + 1..]);
            match src {
                "player" => world_state.as_ref().and_then(|ws| ws.resolve(path)).unwrap_or_default(),
                "ui" => ui.resolve(path).unwrap_or_default(),
                "npc" => npc_profile.as_ref().and_then(|p| p.resolve(path)).unwrap_or_default(),
                "house" => house_profile.as_ref().and_then(|p| p.resolve(path)).unwrap_or_default(),
                "loading" => loading_step.as_ref().map_or(String::new(), |s| s.label().to_string()),
                _ => registry.resolve(&rt.source).unwrap_or_default(),
            }
        } else {
            rt.value.clone()
        };

        if current.is_empty() && !rt.value.is_empty() {
            current = rt.value.clone();
        }

        let interpolated = crate::mm6::screens::interpolate(&current, &registry);
        if let std::borrow::Cow::Owned(s) = interpolated {
            current = s;
        }

        // Re-render when text or color changed.
        if current != rt.last_text || rt.color != rt.last_color {
            rt.last_text = current.clone();
            rt.last_color = rt.color;

            if current.is_empty() {
                *vis = Visibility::Hidden;
                // Invalidate cached width.
                rt.cached_measure_px = 0.0;
                continue;
            }

            if let Some(handle) = game_fonts.render(&current, &rt.font, rt.color, &mut images) {
                img_node.image = handle;
                *vis = Visibility::Inherited;
                // Update cached measurement.
                rt.cached_measure_px = game_fonts.measure(&current, &rt.font) as f32;
            } else {
                *vis = Visibility::Hidden;
                rt.cached_measure_px = 0.0;
                continue;
            }
        }

        if rt.last_text.is_empty() {
            continue;
        }

        reposition_text(&rt, &game_fonts, sx, sy, &mut node);
    }
}

fn scaled_text_size(width: f32, font_h: f32, glyph_h: f32, sx: f32, sy: f32) -> Vec2 {
    let font_scale = if font_h > 0.0 { glyph_h / font_h } else { 1.0 };
    Vec2::new(width * font_scale * sx, glyph_h * sy)
}

/// Reposition text using cached measurement — avoids per-frame `measure()` calls.
fn reposition_text(rt: &RuntimeText, game_fonts: &GameFonts, sx: f32, sy: f32, node: &mut Node) {
    let (bx, by, bw, bh) = rt.bounds;
    let box_x = bx * sx;
    let box_y = by * sy;
    let box_w = bw * sx;
    let box_h = bh * sy;
    let glyph_h_ref = if rt.font_size > 0.0 { rt.font_size } else { bh };
    let font_h = game_fonts.get(&rt.font).map_or(glyph_h_ref, |font| font.height as f32);
    let Vec2 {
        x: mut display_w,
        y: mut display_h,
    } = scaled_text_size(rt.cached_measure_px, font_h, glyph_h_ref, sx, sy);

    if rt.fit_width && display_w > box_w && box_w > 0. {
        display_h *= box_w / display_w;
        display_w = box_w;
    }
    let target_left = match rt.align.as_str() {
        "right" => {
            let right_edge = box_x + box_w;
            Val::Px(right_edge - display_w)
        }
        "center" => {
            let center_x = box_x + box_w / 2.0;
            Val::Px(center_x - display_w / 2.0)
        }
        _ => Val::Px(box_x),
    };
    // Vertically center rendered text in its declared bounds.
    // When text is taller than the box, pin to top to avoid negative offsets.
    let target_top = Val::Px(box_y + ((box_h - display_h).max(0.0) * 0.5));
    let target_h = Val::Px(display_h);

    if node.width != Val::Px(display_w) {
        node.width = Val::Px(display_w);
    }
    if node.height != target_h {
        node.height = target_h;
    }
    if node.top != target_top {
        node.top = target_top;
    }
    if node.left != target_left {
        node.left = target_left;
    }
    if node.right != Val::Auto {
        node.right = Val::Auto;
    }
}

/// Resolve `${...}` templates on image textures and swap the `ImageNode` handle.
/// Only entities tagged with [`DynamicTexture`] participate.
pub(super) fn dynamic_texture_update(
    registry: Res<crate::mm6::screens::PropertyRegistry>,
    game_assets: Res<GameAssets>,
    cfg: Res<GameConfig>,
    mut ui_assets: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    mut query: Query<(&mut ImageNode, &mut DynamicTexture)>,
) {
    let registry_changed = registry.is_changed();
    for (mut image_node, mut dyn_tex) in &mut query {
        // Skip when registry unchanged and this texture was already resolved once.
        if !registry_changed && !dyn_tex.last_resolved.is_empty() {
            continue;
        }
        let resolved = crate::mm6::screens::interpolate(&dyn_tex.template, &registry);
        if resolved.is_empty() || *resolved == dyn_tex.last_resolved {
            continue;
        }
        if let Some(handle) = load_texture_with_transparency(
            &resolved,
            &dyn_tex.transparent_color,
            &mut ui_assets,
            &game_assets,
            &mut images,
            &cfg,
        ) {
            image_node.image = handle;
            dyn_tex.last_resolved = resolved.into_owned();
        }
    }
}

// ── Crosshair ──────────────────────────────────────────────────────────────

/// Spawn a crosshair overlay for the ingame screen.
pub(super) fn spawn_screen_crosshair(commands: &mut Commands, layer_tag: &ScreenLayer) {
    let color = BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.9));
    commands
        .spawn((
            Name::new("screen_crosshair"),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            Visibility::Hidden,
            GlobalZIndex(50),
            ScreenCrosshair,
            layer_tag.clone(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Name::new("crosshair_h"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(9.0),
                    width: Val::Px(20.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                color,
            ));
            parent.spawn((
                Name::new("crosshair_v"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(9.0),
                    top: Val::Px(0.0),
                    width: Val::Px(2.0),
                    height: Val::Px(20.0),
                    ..default()
                },
                color,
            ));
        });
}

/// Position crosshair at viewport center, show only when cursor is grabbed.
pub(super) fn update_screen_crosshair(
    windows: Query<(&Window, &bevy::window::CursorOptions), With<bevy::window::PrimaryWindow>>,
    cfg: Res<GameConfig>,
    ui_assets: Res<UiAssets>,
    mut query: Query<(&mut Node, &mut Visibility), With<ScreenCrosshair>>,
) {
    let Ok((window, cursor)) = windows.single() else { return };
    let (vp_left, vp_top, vp_w, vp_h) = crate::mm6::game::rendering::viewport::viewport_rect(window, &cfg, &ui_assets);
    let cx = vp_left + vp_w / 2.0;
    let cy = vp_top + vp_h / 2.0;
    let cursor_free = matches!(cursor.grab_mode, bevy::window::CursorGrabMode::None);

    let target_left = Val::Px(cx - 10.0);
    let target_top = Val::Px(cy - 10.0);
    let target_vis = if cfg.crosshair && !cursor_free {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for (mut node, mut vis) in query.iter_mut() {
        if node.left != target_left {
            node.left = target_left;
        }
        if node.top != target_top {
            node.top = target_top;
        }
        vis.set_if_neq(target_vis);
    }
}

// ── Music ───────────────────────────────────────────────────────────────────

pub(super) fn spawn_screen_music(
    commands: &mut Commands,
    audio_sources: &mut Assets<AudioSource>,
    sound: &super::Sound,
    screen_id: &str,
    cfg: &GameConfig,
    game_assets: &GameAssets,
) {
    let track = sound.id();
    let start_sec = sound.start_sec();
    let looping = sound.looping();
    let bytes = if let Some(b) = game_assets.music_bytes(track) {
        b
    } else {
        warn!("screen music: track '{}' not found", track);
        return;
    };

    let handle = audio_sources.add(AudioSource { bytes: bytes.into() });
    commands.spawn((
        AudioPlayer(handle),
        MusicVolume,
        PlaybackSettings {
            mode: if looping {
                bevy::audio::PlaybackMode::Loop
            } else {
                bevy::audio::PlaybackMode::Despawn
            },
            volume: bevy::audio::Volume::Linear(cfg.music_volume),
            start_position: if start_sec > 0.0 {
                Some(std::time::Duration::from_secs_f32(start_sec))
            } else {
                None
            },
            ..default()
        },
        ScreenLayer(screen_id.to_string()),
    ));
    info!("screen music: playing track '{}'", track);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires installed MM6 menu music"]
    fn menu_music_follows_live_volume_without_affecting_effects() {
        use crate::mm6::game::sound::music::{MapMusic, sync_music_volume};
        use bevy::audio::Volume;

        let mut app = App::new();
        app.init_resource::<GameConfig>().add_systems(Update, sync_music_volume);
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let menu = crate::mm6::screens::load_screen("menu").unwrap();
        let mut sources = Assets::default();
        spawn_screen_music(
            &mut app.world_mut().commands(),
            &mut sources,
            &menu.sound,
            &menu.id,
            &GameConfig::default(),
            &assets,
        );
        let world = app.world_mut();
        world.flush();
        let menu = world
            .query_filtered::<Entity, With<AudioPlayer>>()
            .single(world)
            .unwrap();
        let sink = || AudioSink::new(rodio::Player::new().0);
        let map = world.spawn((MapMusic, sink())).id();
        let effect = world.spawn(sink()).id();
        // Bevy can attach the device sink after the last settings change.
        app.world_mut().resource_mut::<GameConfig>().music_volume = 0.;
        app.update();
        app.world_mut().entity_mut(menu).insert(sink());
        for volume in [0., 0.6, 0., 0.25] {
            if app.world().resource::<GameConfig>().music_volume != volume {
                app.world_mut().resource_mut::<GameConfig>().music_volume = volume;
            }
            app.update();
            let level = |entity| app.world().get::<AudioSink>(entity).unwrap().volume();
            assert_eq!(level(menu), Volume::Linear(volume));
            assert_eq!(level(map), Volume::Linear(volume));
            assert_eq!(level(effect), Volume::Linear(1.));
        }
    }

    #[test]
    fn hud_images_fill_their_bounds_even_when_the_texture_changes() {
        for handle in [None, Some(Handle::default())] {
            assert_eq!(screen_image(handle).image_mode, NodeImageMode::Stretch);
        }
    }

    #[test]
    fn bitmap_text_tracks_horizontal_hud_scale() {
        for (width, height, expected) in [(1920.0, 1080.0, 120.0), (1440.0, 1080.0, 90.0)] {
            let size = scaled_text_size(40.0, 12.0, 12.0, width / REF_W, height / REF_H);
            assert_eq!(size, Vec2::new(expected, 27.0));
        }
    }
}
