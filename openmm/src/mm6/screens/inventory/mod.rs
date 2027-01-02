//! Input is in 640x480 reference space. A press moves the item itself to the hand, as in
//! MM6.exe 0x4204D8. Dragging and double-clicking are shortcuts on top of that.
mod art;
pub(super) mod details;
mod scroll;
use super::{REF_H, REF_W, runtime::ScreenLayers};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::gear::{Action, Command},
        player::party::Party,
        save::ActiveSave,
        ui::UiState,
    },
};
use bevy::{prelude::*, window::PrimaryWindow};
use openmm_data::save::{
    character::SaveCharacter,
    inventory::{
        equipment::{InspectedItem, Location, Slot},
        use_item::mixable,
    },
};

const WIDTH: u32 = REF_W as u32;
const HEIGHT: u32 = 353;
const CELL: f32 = SaveCharacter::CELL_SIZE as f32;
const COLS: usize = SaveCharacter::COLUMNS;
#[derive(Component)]
pub(super) struct Canvas;

#[derive(Component, Default)]
pub(super) struct RewardCursor(Option<InspectedItem>);

fn set_icon(
    pic: image::DynamicImage,
    item: InspectedItem,
    images: &mut Assets<Image>,
    ghost: &mut ImageNode,
    node: &mut Node,
) {
    let mut icon = crate::mm6::assets::dynamic_to_bevy_image(pic);
    icon.sampler = bevy::image::ImageSampler::nearest();
    let size = icon.size_f32();
    ghost.image = images.add(icon);
    ghost.color = super::item_tint::color(item.identified(), item.broken());
    node.width = Val::Percent(size.x / REF_W * 100.);
    node.height = Val::Percent(size.y / REF_H * 100.);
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

/// The press that picked up the held item.
#[derive(Clone, Copy)]
struct Grab {
    at: f64,
    start: Vec2,
    worn: bool,
}
#[derive(Default)]
pub(super) struct Sheet {
    member: usize,
    rings: bool,
    hits: Vec<Option<Location>>,
    grab: Option<Grab>,
    reading: Option<scroll::Reading>,
    closing_scroll: bool,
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
const CLICK_SLOP: f32 = 4.;
const HIT_OFFSET: Vec2 = Vec2::new(-1., 1.);

impl Grab {
    fn double_click(self, p: Vec2, now: f64) -> bool {
        !self.dragged(p) && (0.0..=0.4).contains(&(now - self.at))
    }
    fn dragged(self, p: Vec2) -> bool {
        self.start.distance(p) >= CLICK_SLOP
    }
}

#[test]
fn second_click_and_drag_respect_time_and_distance() {
    let grab = Grab {
        at: 1.,
        start: Vec2::new(30., 63.),
        worn: false,
    };
    assert!(grab.double_click(grab.start + Vec2::X, 1.2));
    assert!(!grab.double_click(grab.start, 1.5));
    assert!(!grab.double_click(grab.start + Vec2::splat(10.), 1.2));
    assert!(!grab.dragged(grab.start + Vec2::X));
    assert!(grab.dragged(grab.start + Vec2::splat(10.)));
}

fn portrait_at(layers: &ScreenLayers, p: Vec2) -> Option<usize> {
    (0..4).find(|i| rect(layers, "ingame", &format!("member{i}")).is_some_and(|r| r.contains(p)))
}

/// The hand or ring under the pointer, when the held item has a choice.
fn preferred_slot(id: u16, p: Vec2, doll: Rect, rings: bool, assets: &GameAssets, c: &SaveCharacter) -> Option<Slot> {
    let item = assets.data().items_table.as_ref()?.get(id)?;
    if !rings {
        return (p.x > doll.center().x && item.can_dual_wield(c)).then_some(Slot::OffHand);
    }
    if !item.equip_stat.eq_ignore_ascii_case("ring") {
        return None;
    }
    let points = &assets.data().interface.doll.as_ref()?.rings;
    points.iter().zip(Slot::RINGS).find_map(|(&[x, y], s)| {
        let origin = Vec2::new(x as f32, y as f32);
        Rect::from_center_size(origin + Vec2::splat(CELL / 2.), Vec2::splat(47.))
            .contains(p)
            .then_some(s)
    })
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
    mut actions: InventoryActions,
) {
    let left = MouseButton::Left;
    let pos = windows.single().ok().and_then(|window| {
        let p = window.cursor_position()?;
        Some(p * Vec2::new(REF_W / window.width(), REF_H / window.height()))
    });
    let held = save.party.cursor_item();
    // 0x411419 applies the held item to a portrait outside the sheet too.
    if held.is_some()
        && mouse.just_pressed(MouseButton::Right)
        && matches!(
            layers.top_modal_id(),
            None | Some("npc_speak" | "turnbattle" | "spellbook" | "chest")
        )
        && let Some(to) = pos.and_then(|p| portrait_at(&layers, p))
    {
        actions.gear.write(Command {
            member: party.active,
            action: Action::Portrait(to),
        });
    }
    let targeting = layers.top_modal_id() == Some("item_target");
    let screen = if targeting { "item_target" } else { "chdetails" };
    if layers.input_screen(screen).is_none() {
        if !state.hits.is_empty() {
            *state = Sheet::default();
            ui.footer.clear();
        }
        return;
    }
    let (Ok((mut image, mut visible)), Some(db)) = (canvas.single_mut(), assets.data().items_table.as_ref()) else {
        return;
    };
    let mut dirty = layers.is_changed() || save.is_changed() || state.hits.is_empty() || party.active != state.member;
    if targeting || layers.input_screen("chdetails_inventory").is_none() || state.member != party.active {
        dirty |= state.reading.take().is_some();
    }
    let reset = layers.is_changed() || state.hits.is_empty() || state.member != party.active;
    if reset {
        state.member = party.active;
        state.grab = None;
    }
    if held.is_none() {
        state.grab = None;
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
    if !mouse.pressed(MouseButton::Right) {
        state.closing_scroll = false;
    }
    if let Some(book) = state.reading.as_mut() {
        // On press, so releasing the click that opened it does not turn the page.
        if mouse.just_pressed(left) {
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
        let member = state.member;
        let mut send = |action| {
            actions.gear.write(Command { member, action });
        };
        if mouse.pressed(MouseButton::Right) {
            let target = portrait_at(&layers, p).or_else(|| doll.contains(p).then_some(member));
            if state.closing_scroll {
            } else if !targeting
                && mouse.just_pressed(MouseButton::Right)
                && let Some(id) = held
                && let Some(to) = target
            {
                match scroll::Reading::open(&assets, &fonts, id) {
                    Some(message) => state.reading = Some(message),
                    None => send(Action::Portrait(to)),
                }
                state.closing_scroll = true;
                dirty = true;
            } else if !targeting
                && mouse.just_pressed(MouseButton::Right)
                && let Some(id) = held
                && let Some((Location::Pack(i), _)) = hit
                && let Some(other) = c.pack_item(i).filter(|other| mixable(id, other.id))
            {
                send(Action::Mix(other));
                state.closing_scroll = true;
            } else if let Some((location, _)) = hit
                && let Some(item) = c.inspect_item(location)
            {
                if !targeting && mouse.just_pressed(MouseButton::Right) && (!item.identified() || item.broken()) {
                    send(Action::Examine(location));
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
        } else if toggle.contains(p) && mouse.just_pressed(left) {
            state.rings = !state.rings;
            dirty = true;
        } else {
            let now = actions.time.elapsed_secs_f64();
            let pressed = mouse.just_pressed(left);
            // A press ends the gesture that picked the item up, a release only after a drag.
            let grab = if pressed || mouse.just_released(left) && state.grab.is_some_and(|g| g.dragged(p)) {
                state.grab.take()
            } else {
                None
            };
            if let Some(id) = held {
                let quick = grab.filter(|g| pressed && g.double_click(p, now));
                if quick.is_some_and(|g| g.worn) {
                    send(Action::Give(member));
                } else if quick.is_some() || (pressed || grab.is_some()) && doll.contains(p) {
                    if let Some(message) = scroll::Reading::open(&assets, &fonts, id) {
                        state.reading = Some(message);
                        ui.footer.clear();
                        dirty = true;
                    } else {
                        let slot = if quick.is_some() {
                            None
                        } else {
                            preferred_slot(id, p, doll, state.rings, &assets, c)
                        };
                        send(Action::Use(slot));
                    }
                } else if pressed || grab.is_some() {
                    // Pressing a portrait is handled with the portrait buttons.
                    if !pressed && let Some(to) = portrait_at(&layers, p) {
                        send(Action::Give(to));
                    } else if let Some(cell) = pack_cell {
                        send(Action::PutDown(cell));
                    }
                }
            } else if let Some((from, _)) = hit
                && pressed
            {
                send(Action::PickUp(from));
                state.grab = Some(Grab {
                    at: now,
                    start: p,
                    worn: matches!(from, Location::Worn(_)),
                });
            }
            match hit.and_then(|(from, info)| Some((info, c.inspect_item(from)?))) {
                Some((info, item)) => ui.footer.set(info.display_name(item.identified())),
                None => ui.footer.clear(),
            }
        }
    }
    if dirty {
        let Some(toggle) = rect(&layers, screen, if state.rings { "normal" } else { "magnify" }) else {
            return;
        };
        let painter = art::Painter::new(&assets, db, c);
        let (surface, hits) = painter.render(toggle, state.rings, grid, state.reading.as_ref().map(|r| (r, &*fonts)));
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

#[test]
#[ignore = "installed VI sheet art, item tables and a potion"]
fn clicked_item_stays_on_the_pointer_until_the_doll_or_a_pack_takes_it() {
    use crate::mm6::game::{events::gear, player::party::Party};
    let mut app = gear::inventory_app(&[164, 42]);
    let fonts = super::fonts::GameFonts::load(app.world().resource::<GameAssets>());
    let mut layers = ScreenLayers::default();
    for id in ["ingame", "chdetails", "chdetails_inventory"] {
        layers.order.push(id.into());
        layers.screens.insert(id.into(), super::load_screen(id).unwrap());
    }
    let grid = rect(&layers, "chdetails_inventory", "icons/fr_inven").unwrap().min;
    let doll = rect(&layers, "chdetails", "icons/BACKDOLL").unwrap();
    app.insert_resource(fonts)
        .insert_resource(layers)
        .init_resource::<Assets<Image>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Time<Real>>()
        .init_resource::<crate::mm6::game::events::item_magic::Selection>()
        .add_message::<super::inspection::Inspect>()
        .add_systems(Update, update.before(gear::handle));
    let w = app.world_mut();
    w.spawn((Canvas, ImageNode::default(), Visibility::Hidden));
    let mut window = Window::default();
    window.resolution.set(REF_W, REF_H);
    let window = w.spawn((window, PrimaryWindow)).id();
    w.resource_mut::<Party>().members[0].hp = 5;
    w.resource_mut::<Party>().members[0].max_hp = 40;
    app.update();

    let mouse = |app: &mut App, p: Vec2, down: bool| {
        // Leave the double-click window between gestures.
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(std::time::Duration::from_secs(1));
        app.world_mut()
            .get_mut::<Window>(window)
            .unwrap()
            .set_cursor_position(Some(p));
        let mut input = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        input.clear();
        if down {
            input.press(MouseButton::Left);
        } else {
            input.release(MouseButton::Left);
        }
        app.update();
    };
    let click = |app: &mut App, p: Vec2| {
        mouse(app, p, true);
        mouse(app, p, false);
    };
    let held = |app: &App| app.world().resource::<ActiveSave>().party.cursor_item();
    let at = |app: &App, cell| {
        app.world().resource::<ActiveSave>().party.characters[0]
            .pack_item_at(cell)
            .map(|i| i.id)
    };
    let cell = |i| grid + HIT_OFFSET + cell_offset(i) + Vec2::splat(CELL / 2.);

    // Pick up, close the inventory page and reopen it. The item stays in hand.
    click(&mut app, cell(0));
    assert_eq!((held(&app), at(&app, 0)), (Some(164), None));
    app.world_mut().resource_mut::<ScreenLayers>().order.truncate(1);
    app.update();
    app.update();
    assert_eq!(held(&app), Some(164));
    app.world_mut().resource_mut::<ScreenLayers>().order =
        vec!["ingame".into(), "chdetails".into(), "chdetails_inventory".into()];
    app.update();
    app.update();
    // A later click puts it down elsewhere, and a drag moves it in one gesture.
    click(&mut app, cell(60));
    assert_eq!((held(&app), at(&app, 60)), (None, Some(164)));
    mouse(&mut app, cell(60), true);
    mouse(&mut app, cell(64), false);
    assert_eq!((held(&app), at(&app, 60), at(&app, 64)), (None, None, Some(164)));
    // The doll drinks a held potion and leaves the hand empty.
    click(&mut app, cell(64));
    assert_eq!(held(&app), Some(164));
    click(&mut app, doll.center());
    assert_eq!(held(&app), None);
    assert_eq!(app.world().resource::<Party>().members[0].hp, 15);
    // A reward already on the pointer uses the same path.
    app.world_mut().resource_scope(|w, mut save: Mut<ActiveSave>| {
        assert!(save.party.give_item(w.resource::<GameAssets>().assets(), 0, 164));
    });
    click(&mut app, doll.center());
    assert_eq!(held(&app), None);
    assert_eq!(app.world().resource::<Party>().members[0].hp, 25);
}
