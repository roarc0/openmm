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
    inventory::equipment::{Location, Slot},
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
#[derive(Clone, Copy)]
struct Drag {
    picked: bool,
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
    if d.start.distance(p) < 4. {
        return Some(match d.from {
            Location::Pack(_) => Destination::Use(None),
            Location::Worn(_) => Destination::Stow,
        });
    }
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
    let origin = grid?;
    cell_at(p - origin)?;
    cell_at(p - origin - d.offset + Vec2::splat(CELL / 2.)).map(Destination::Cell)
}
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct InventoryActions<'w> {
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
        let pack_cell = grid.and_then(|origin| cell_at(p - origin - Vec2::new(-1., 1.)));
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
                ui.footer.set(&info.name);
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
            } else if mouse.just_released(left) && !d.picked && d.start.distance(p) < 4. && use_on_portrait(d.id) {
                state.drag = Some(Drag { picked: true, ..d });
            } else if (d.picked && mouse.just_pressed(left)) || (!d.picked && mouse.just_released(left)) {
                if let Some(destination) =
                    release(d, p, grid, &Layout { toggle, doll }, &layers, state.rings, &assets, c)
                {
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
            let hidden = matches!(from,Location::Pack(i) if c.pack_item(i).is_some_and(|v|!v.identified()));
            ui.footer.set(if hidden && !info.not_identified_name.is_empty() {
                &info.not_identified_name
            } else {
                &info.name
            });
            if mouse.just_pressed(left)
                && grid.is_some()
                && let Some(pic) = assets.lod().item_icon(&info.pic_file)
            {
                let mut icon = crate::mm6::assets::dynamic_to_bevy_image(pic);
                icon.sampler = bevy::image::ImageSampler::nearest();
                let size = icon.size_f32();
                let offset = match from {
                    Location::Pack(i) => p - grid.unwrap() - cell_offset(i),
                    Location::Worn(_) => size / 2.,
                };
                ghost.image = images.add(icon);
                node.width = Val::Percent(size.x / REF_W * 100.);
                node.height = Val::Percent(size.y / REF_H * 100.);
                state.drag = Some(Drag {
                    picked: false,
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
