//! Input is in 640x480 reference space. A drag leaves the original record intact until release.
mod art;
pub(super) mod details;
mod scroll;
use super::{REF_H, REF_W, runtime::ScreenLayers};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::gear::{Command, Destination},
        player::party::Party,
        save::ActiveSave,
        ui::UiState,
    },
};
use bevy::{prelude::*, window::PrimaryWindow};
use openmm_data::save::{
    character::SaveCharacter,
    inventory::equipment::{InspectedItem, Location, Slot},
};
fn use_on_portrait(id: u16) -> bool {
    matches!(id,160..=188 | 200..=298 | openmm_data::save::inventory::use_item::MAGIC_HORSESHOE)
}

#[test]
fn horseshoe_stays_on_cursor_for_portrait_use() {
    assert!(use_on_portrait(463));
    assert!(!use_on_portrait(462));
    assert!(use_on_portrait(160));
    assert!(use_on_portrait(200));
}

const WIDTH: u32 = REF_W as u32;
const HEIGHT: u32 = 353;
const CELL: f32 = SaveCharacter::CELL_SIZE as f32;
const COLS: usize = SaveCharacter::COLUMNS;
#[derive(Component)]
pub(super) struct Canvas;
#[derive(Component)]
pub(super) struct Held;

#[derive(Component, Default)]
pub(super) struct RewardCursor(Option<InspectedItem>);

fn set_icon(
    pic: image::DynamicImage,
    item: InspectedItem,
    images: &mut Assets<Image>,
    ghost: &mut ImageNode,
    node: &mut Node,
) -> Vec2 {
    let mut icon = crate::mm6::assets::dynamic_to_bevy_image(pic);
    icon.sampler = bevy::image::ImageSampler::nearest();
    let size = icon.size_f32();
    ghost.image = images.add(icon);
    ghost.color = super::item_tint::color(item.identified(), item.broken());
    node.width = Val::Percent(size.x / REF_W * 100.);
    node.height = Val::Percent(size.y / REF_H * 100.);
    size
}

pub(super) fn reward_cursor(
    save: Res<ActiveSave>,
    assets: Res<GameAssets>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut cursor: Query<(&mut RewardCursor, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let Ok((mut shown, mut image, mut node, mut visibility)) = cursor.single_mut() else {
        return;
    };
    let Some(item) = save.party.inspect_cursor() else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    if shown.0 != Some(item) {
        let Some(pic) = assets
            .data()
            .items_table
            .as_ref()
            .and_then(|db| db.get(item.id))
            .and_then(|info| assets.lod().item_icon(&info.pic_file))
        else {
            *visibility = Visibility::Hidden;
            return;
        };
        set_icon(pic, item, &mut images, &mut image, &mut node);
        shown.0 = Some(item);
    }
    let Ok(window) = windows.single() else { return };
    let Some(pos) = window.cursor_position() else {
        *visibility = Visibility::Hidden;
        return;
    };
    node.left = Val::Px(pos.x);
    node.top = Val::Px(pos.y);
    *visibility = Visibility::Inherited;
}

#[derive(Clone, Copy)]
struct Drag {
    picked: bool,
    pressed_at: f64,
    from: Location,
    id: u16,
    start: Vec2,
    offset: Vec2,
}
#[derive(Default)]
pub(super) struct Sheet {
    member: usize,
    rings: bool,
    hits: Vec<Option<Location>>,
    drag: Option<Drag>,
    reading: Option<scroll::Reading>,
    closing_scroll: bool,
}
struct Layout {
    toggle: Rect,
    doll: Rect,
}
fn cell_offset(i: usize) -> Vec2 {
    Vec2::new((i % COLS) as f32, (i / COLS) as f32) * CELL
}
fn cell_at(point: Vec2) -> Option<usize> {
    let p = (point / CELL).floor();
    if p.x < 0. || p.y < 0. || p.x >= COLS as f32 || p.y >= (SaveCharacter::PACK_CELLS / COLS) as f32 {
        return None;
    }
    Some(p.x as usize + p.y as usize * COLS)
}
#[test]
fn dragging_at_the_right_edge_cannot_wrap_to_the_next_row() {
    assert_eq!(cell_at(Vec2::new(448., 1.)), None);
    assert_eq!(cell_at(Vec2::new(447., 287.)), Some(125));
    assert_eq!(cell_at(Vec2::new(-1., 1.)), None);
    assert_eq!(cell_at(cell_offset(57)), Some(57));
}
fn rect(layers: &ScreenLayers, screen: &str, id: &str) -> Option<Rect> {
    let img = layers
        .screens
        .get(screen)?
        .elements
        .iter()
        .find(|e| e.id() == id)?
        .as_image()?;
    let min: Vec2 = img.position.into();
    Some(Rect::from_corners(min, min + Vec2::from(img.size)))
}
impl Sheet {
    fn hit(&self, p: Vec2) -> Option<Location> {
        if p.x < 0. || p.x >= REF_W || p.y < 0. || p.y >= HEIGHT as f32 {
            return None;
        }
        *self.hits.get(p.x as usize + p.y as usize * WIDTH as usize)?
    }
}
fn quick_action(from: Location, id: u16, member: usize) -> Destination {
    match from {
        Location::Pack(_) if use_on_portrait(id) => Destination::Portrait(member),
        Location::Pack(_) => Destination::Use(None),
        Location::Worn(_) => Destination::Stow,
    }
}

#[test]
fn double_click_uses_horseshoe_on_its_owner() {
    assert!(matches!(
        quick_action(Location::Pack(8), 463, 2),
        Destination::Portrait(2)
    ));
    assert!(matches!(quick_action(Location::Pack(8), 42, 2), Destination::Use(None)));
}

const CLICK_SLOP: f32 = 4.;
const HIT_OFFSET: Vec2 = Vec2::new(-1., 1.);

impl Drag {
    fn double_click(self, p: Vec2, now: f64) -> bool {
        self.picked && self.start.distance(p) < CLICK_SLOP && (0.0..=0.4).contains(&(now - self.pressed_at))
    }

    fn drop_cell(self, p: Vec2, origin: Vec2) -> Option<usize> {
        let local = p - origin - HIT_OFFSET;
        cell_at(local)?;
        // Keep the grabbed cell of a large item under the pointer.
        let grab = match self.from {
            Location::Pack(_) => ((self.offset - HIT_OFFSET) / CELL).floor() * CELL,
            Location::Worn(_) => self.offset - Vec2::splat(CELL / 2.),
        };
        cell_at(local - grab)
    }
}

#[test]
fn second_click_and_drag_respect_time_and_grabbed_cell() {
    let mut d = Drag {
        from: Location::Pack(0),
        id: 463,
        start: Vec2::new(30., 63.),
        offset: Vec2::new(30., 63.),
        pressed_at: 1.,
        picked: false,
    };
    assert!(!d.double_click(d.start, 1.1));
    d.picked = true;
    assert!(d.double_click(d.start + Vec2::X, 1.2));
    assert!(!d.double_click(d.start, 1.5));
    assert!(!d.double_click(d.start + Vec2::splat(10.), 1.2));
    assert_eq!(d.drop_cell(Vec2::new(32., 34.), Vec2::ZERO), Some(1));
    assert_eq!(d.drop_cell(Vec2::new(32., 2.), Vec2::ZERO), None);
}

fn release(
    d: Drag,
    p: Vec2,
    grid: Option<Vec2>,
    layout: &Layout,
    layers: &ScreenLayers,
    rings: bool,
    assets: &GameAssets,
    c: &SaveCharacter,
) -> Option<Destination> {
    for i in 0..4 {
        if rect(layers, "ingame", &format!("member{i}")).is_some_and(|r| r.contains(p)) {
            return Some(Destination::Give(i));
        }
    }
    if layout.doll.contains(p) && matches!(d.from, Location::Pack(_)) {
        let item = assets.data().items_table.as_ref()?.get(d.id)?;
        let slot = if !rings && p.x > layout.doll.center().x && item.can_dual_wield(c) {
            Some(Slot::OffHand)
        } else if rings && item.equip_stat.eq_ignore_ascii_case("ring") {
            let points = &assets.data().interface.doll.as_ref()?.rings;
            points.iter().zip(Slot::RINGS).find_map(|(&[x, y], s)| {
                let origin = Vec2::new(x as f32, y as f32);
                Rect::from_center_size(origin + Vec2::splat(CELL / 2.), Vec2::splat(47.))
                    .contains(p)
                    .then_some(s)
            })
        } else {
            None
        };
        return Some(Destination::Use(slot));
    }
    d.drop_cell(p, grid?).map(Destination::Cell)
}
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct InventoryActions<'w> {
    time: Res<'w, Time<Real>>,
    gear: MessageWriter<'w, Command>,
    selection: ResMut<'w, crate::mm6::game::events::item_magic::Selection>,
    casting: MessageWriter<'w, crate::mm6::game::events::casting::Command>,
    inspect: MessageWriter<'w, super::inspection::Inspect>,
}

pub(super) fn update(
    fonts: Res<crate::mm6::screens::fonts::GameFonts>,
    layers: Res<ScreenLayers>,
    save: Res<ActiveSave>,
    party: Res<Party>,
    assets: Res<GameAssets>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: Local<Sheet>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<UiState>,
    mut canvas: Query<(&mut ImageNode, &mut Visibility), With<Canvas>>,
    mut held: Query<(&mut ImageNode, &mut Node, &mut Visibility), (With<Held>, Without<Canvas>)>,
    mut actions: InventoryActions,
) {
    let targeting = layers.top_modal_id() == Some("item_target");
    let screen = if targeting { "item_target" } else { "chdetails" };
    if layers.input_screen(screen).is_none() {
        if !state.hits.is_empty() {
            *state = Sheet::default();
            ui.footer.clear();
        }
        return;
    }
    let (Ok(window), Ok((mut image, mut visible)), Ok((mut ghost, mut node, mut ghost_vis)), Some(db)) = (
        windows.single(),
        canvas.single_mut(),
        held.single_mut(),
        assets.data().items_table.as_ref(),
    ) else {
        return;
    };
    let mut dirty = layers.is_changed() || save.is_changed() || state.hits.is_empty() || party.active != state.member;
    if targeting || layers.input_screen("chdetails_inventory").is_none() || state.member != party.active {
        dirty |= state.reading.take().is_some();
    }
    let reset = layers.is_changed()
        || state.hits.is_empty()
        || state.member != party.active
        || state.drag.is_some_and(|d| {
            save.party.characters[party.active]
                .inspect_item(d.from)
                .is_none_or(|v| v.id != d.id)
        });
    if reset {
        state.member = party.active;
        state.drag = None;
        *ghost_vis = Visibility::Hidden;
    }
    let c = &save.party.characters[party.active];
    let Some(toggle) = rect(&layers, screen, if state.rings { "normal" } else { "magnify" }) else {
        return;
    };
    let Some(doll) = rect(&layers, screen, "icons/BACKDOLL") else {
        return;
    };
    let grid = rect(
        &layers,
        if targeting { screen } else { "chdetails_inventory" },
        "icons/fr_inven",
    )
    .map(|r| r.min);
    let pos = window
        .cursor_position()
        .map(|p| p * Vec2::new(REF_W / window.width(), REF_H / window.height()));
    let left = MouseButton::Left;
    if !mouse.pressed(MouseButton::Right) {
        state.closing_scroll = false;
    }
    if let Some(book) = state.reading.as_mut() {
        if mouse.just_released(left) {
            if !book.next() {
                state.reading = None;
            }
            dirty = true;
        } else if mouse.just_pressed(MouseButton::Right) {
            state.closing_scroll = true;
            state.reading = None;
            dirty = true;
        }
    } else if let Some(p) = pos
        && !reset
    {
        // MM6 410AB1 starts its 32-pixel hit grid one pixel left and
        // one below the frame. Transparent holes still belong to the item.
        let pack_cell = grid.and_then(|origin| cell_at(p - origin - HIT_OFFSET));
        let location = match pack_cell {
            Some(cell) => c.pack_item_at(cell).map(|item| Location::Pack(item.cell)),
            None => state.hit(p),
        };
        let hit = location.and_then(|loc| {
            let id = match loc {
                Location::Pack(i) => c.pack_item(i)?.id,
                Location::Worn(slot) => c.equipped(slot)?,
            };
            Some((loc, db.get(id)?))
        });
        if mouse.pressed(MouseButton::Right) && state.drag.is_none() {
            if !state.closing_scroll
                && let Some((location, _)) = hit
                && let Some(item) = c.inspect_item(location)
            {
                if !targeting && mouse.just_pressed(MouseButton::Right) && (!item.identified() || item.broken()) {
                    actions.gear.write(Command {
                        member: state.member,
                        from: location,
                        id: item.id,
                        destination: Destination::Examine,
                    });
                }
                actions
                    .inspect
                    .write(super::inspection::Inspect(super::inspection::Subject::Item(item), p));
            }
        } else if targeting {
            if let Some((Location::Pack(i), info)) = hit
                && let Some(item) = c.pack_item(i)
            {
                ui.footer.set(info.display_name(item.identified()));
                if mouse.just_pressed(left) {
                    actions.casting.write(actions.selection.choose(item));
                }
            } else if let Some(spell) = assets
                .data()
                .spells_table
                .as_ref()
                .and_then(|table| table.get(actions.selection.id as u16))
            {
                ui.footer.set(&spell.name);
            }
        } else if let Some(d) = state.drag {
            if mouse.just_pressed(MouseButton::Right) {
                let portrait =
                    (0..4).find(|i| rect(&layers, "ingame", &format!("member{i}")).is_some_and(|r| r.contains(p)));
                let target = portrait.or_else(|| doll.contains(p).then_some(state.member));
                if let Location::Pack(_) = d.from {
                    if let Some(to) = target {
                        if let Some(message) = scroll::Reading::open(&assets, &fonts, d.id) {
                            state.reading = Some(message);
                        } else {
                            actions.gear.write(Command {
                                member: state.member,
                                from: d.from,
                                id: d.id,
                                destination: Destination::Portrait(to),
                            });
                        }
                    } else if let Some((Location::Pack(i), _)) = hit
                        && d.from != Location::Pack(i)
                        && let Some(other) = c.pack_item(i)
                    {
                        actions.gear.write(Command {
                            member: state.member,
                            from: d.from,
                            id: d.id,
                            destination: Destination::Mix(other),
                        });
                    }
                }
                state.closing_scroll = true;
                state.drag = None;
                dirty = true;
            } else if mouse.just_released(left) && !d.picked && d.start.distance(p) < CLICK_SLOP {
                state.drag = Some(Drag { picked: true, ..d });
            } else if (d.picked && mouse.just_pressed(left)) || (!d.picked && mouse.just_released(left)) {
                let destination = if d.double_click(p, actions.time.elapsed_secs_f64()) {
                    Some(quick_action(d.from, d.id, state.member))
                } else {
                    release(d, p, grid, &Layout { toggle, doll }, &layers, state.rings, &assets, c)
                };
                if let Some(destination) = destination {
                    if matches!(destination, Destination::Use(_)) && use_on_portrait(d.id) && doll.contains(p) {
                        actions.gear.write(Command {
                            member: state.member,
                            from: d.from,
                            id: d.id,
                            destination: Destination::Portrait(state.member),
                        });
                    } else if matches!(destination, Destination::Use(_))
                        && matches!(d.from, Location::Pack(_))
                        && let Some(message) = scroll::Reading::open(&assets, &fonts, d.id)
                    {
                        state.reading = Some(message);
                        ui.footer.clear();
                    } else {
                        actions.gear.write(Command {
                            member: state.member,
                            from: d.from,
                            id: d.id,
                            destination,
                        });
                    }
                }
                state.drag = None;
                dirty = true;
            }
        } else if toggle.contains(p) && mouse.just_pressed(left) {
            state.rings = !state.rings;
            dirty = true;
        } else if let Some((from, info)) = hit {
            let Some(item) = c.inspect_item(from) else { return };
            ui.footer.set(info.display_name(item.identified()));
            if mouse.just_pressed(left)
                && save.party.cursor_item().is_none()
                && grid.is_some()
                && let Some(pic) = assets.lod().item_icon(&info.pic_file)
            {
                let size = set_icon(pic, item, &mut images, &mut ghost, &mut node);
                let offset = match from {
                    Location::Pack(i) => p - grid.unwrap() - cell_offset(i),
                    Location::Worn(_) => size / 2.,
                };
                state.drag = Some(Drag {
                    picked: mouse.just_released(left),
                    pressed_at: actions.time.elapsed_secs_f64(),
                    from,
                    id: info.id,
                    start: p,
                    offset,
                });
                dirty = true;
            }
        } else {
            ui.footer.clear();
        }
    }
    if let (Some(d), Some(p)) = (state.drag, pos)
        && (mouse.pressed(left) || d.picked)
    {
        node.left = Val::Percent((p.x - d.offset.x) / REF_W * 100.);
        node.top = Val::Percent((p.y - d.offset.y) / REF_H * 100.);
        *ghost_vis = Visibility::Inherited;
    } else {
        dirty |= state.drag.take().is_some();
        *ghost_vis = Visibility::Hidden;
    }
    if dirty {
        let Some(toggle) = rect(&layers, screen, if state.rings { "normal" } else { "magnify" }) else {
            return;
        };
        let painter = art::Painter::new(&assets, db, c, state.drag.map(|d| d.from));
        let (surface, hits) = painter.render(
            &Layout { toggle, doll },
            state.rings,
            grid,
            state.reading.as_ref().map(|r| (r, &*fonts)),
        );
        state.hits = hits;
        image.image = images.add(surface);
        *visible = Visibility::Inherited;
    }
}

#[test]
#[ignore = "installed VI key, portrait and sound data"]
fn reward_follows_pointer_until_a_portrait_has_room() {
    use super::{
        ScreenButton, gamepad, interaction,
        runtime::{RuntimeElement, ScreenActions},
    };
    use crate::mm6::game::{
        save::campaign_tests::campaign,
        sound::{SoundManager, effects::PlayUiSoundEvent},
    };
    let mut app = campaign();
    let assets = app.world().resource::<GameAssets>();
    let sounds = SoundManager::from_game_assets(assets).unwrap();
    let error = sounds.dsounds.get_by_name("error").unwrap().sound_id;
    app.insert_resource(sounds)
        .init_resource::<gamepad::Focus>()
        .init_resource::<ScreenLayers>()
        .add_message::<ScreenActions>()
        .add_message::<PlayUiSoundEvent>()
        .add_systems(
            Update,
            (interaction::resolve_buttons, interaction::screen_click, reward_cursor).chain(),
        );
    let mut window = Window::default();
    window.set_cursor_position(Some(Vec2::new(240., 140.)));
    let window = app.world_mut().spawn((window, PrimaryWindow)).id();
    let icon = app
        .world_mut()
        .spawn((
            RewardCursor::default(),
            ImageNode::default(),
            Node::default(),
            Visibility::Hidden,
        ))
        .id();

    for modern in [false, true] {
        let w = app.world_mut();
        let mut hud = super::load_screen("ingame").unwrap();
        if modern {
            super::modern_hud::arrange(&mut hud);
        }
        let mut layers = w.resource_mut::<ScreenLayers>();
        layers.order = vec!["ingame".into(), "npc_speak".into()];
        layers.screens.insert("ingame".into(), hud.clone());
        layers
            .screens
            .insert("npc_speak".into(), super::load_screen("npc_speak").unwrap());
        w.resource_scope(|w, mut save: Mut<ActiveSave>| {
            let a = w.resource::<GameAssets>().assets();
            assert!(save.party.give_item(a, 0, 489));
            while save.party.characters[1].receive_item(a, 120) {}
        });
        app.update();
        assert_eq!(app.world().get::<Visibility>(icon), Some(&Visibility::Inherited));
        assert_eq!(app.world().get::<Node>(icon).unwrap().left, Val::Px(240.));
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(Vec2::new(40., 410.)));
        for member in [1, 2] {
            let name = format!("member{member}");
            let button = app
                .world_mut()
                .spawn((
                    ScreenButton,
                    bevy::ui::DeprecatedInteraction::Pressed,
                    RuntimeElement {
                        screen_id: "ingame".into(),
                        index: hud.elements.iter().position(|e| e.id() == name).unwrap(),
                        element_id: name,
                    },
                ))
                .id();
            app.update();
            let w = app.world_mut();
            assert!(w.resource::<Messages<ScreenActions>>().is_empty());
            let party = &w.resource::<ActiveSave>().party;
            if member == 1 {
                assert_eq!(party.cursor_item(), Some(489));
                assert_eq!(w.get::<Node>(icon).unwrap().left, Val::Px(40.));
                assert_eq!(
                    w.resource_mut::<Messages<PlayUiSoundEvent>>()
                        .drain()
                        .next()
                        .unwrap()
                        .sound_id,
                    error
                );
            } else {
                assert_eq!(party.cursor_item(), None);
                assert_eq!(w.get::<Visibility>(icon), Some(&Visibility::Hidden));
                assert!(w.resource_mut::<ActiveSave>().party.characters[2].surrender(489));
            }
            w.despawn(button);
        }
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(Vec2::new(240., 140.)));
    }
}
