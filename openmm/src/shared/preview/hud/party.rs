//! A session-local party for the outdoor viewer. Selection and stats stay local to the map.
mod inventory;
mod sheet;

#[derive(Clone, Copy, PartialEq)]
enum PartyTab {
    Stats,
    Skills,
    Inventory,
}
use super::{Area, Layer, area};
use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Rect, TextureHandle, pos2};
use image::RgbaImage;
use openmm_data::{
    LodArchive,
    games::{Installation, presentation::icon_image},
};
use std::{collections::HashMap, error::Error};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    name: String,
    class: String,
    race: String,
    face: String,
    age: u16,
    attributes: [u16; 7],
    resistances: [u16; 6],
    hp: u16,
    sp: u16,
    armor: u16,
    attack: i16,
    damage: String,
    experience: u32,
    skills: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    members: Vec<Member>,
    stride: u32,
    portrait: (u32, u32),
    ring: Layer,
    ready: Layer,
    health: Layer,
    magic: Layer,
    gauge: Option<Layer>,
    start_food: u16,
    start_gold: u16,
    food: (u32, u32),
    gold: (u32, u32),
    sheet: Layer,
    skills_frame: String,
    stats_tab: Area,
    skills_tab: Area,
    exit: Area,
    #[serde(default)]
    buttons: Vec<Layer>,
    shields: Option<Area>,
}

impl Layout {
    fn read(game: openmm_data::games::Game) -> Result<Self> {
        let path = crate::system::screens_dir(game).join("party.ron");
        let layout: Self = ron::from_str(&std::fs::read_to_string(path)?)?;
        if !(1..=5).contains(&layout.members.len()) {
            return Err("invalid party size".into());
        }
        Ok(layout)
    }
}

fn keyed(mut image: RgbaImage) -> RgbaImage {
    for pixel in image.pixels_mut() {
        if matches!(pixel.0, [0, 252, 252, _] | [0, 255, 255, _]) {
            pixel.0[3] = 0;
        }
    }
    image
}

pub(super) struct Party<T> {
    layout: Layout,
    faces: Vec<HashMap<u16, T>>,
    ring: T,
    badge: Option<T>,
    ticks: Vec<u16>,
    sheets: sheet::Sheets,
    selected: usize,
    pub(super) open: bool,
    tab: PartyTab,
    gear: inventory::Inventory,
    companion: Option<usize>,
    cached: Option<TextureHandle>,
    recipient: usize,
    notice: Option<(f64, String)>,
}

impl Party<RgbaImage> {
    pub(super) fn read(src: &Installation, icons: &LodArchive, frame: &mut RgbaImage) -> Result<Self> {
        let layout = Layout::read(src.game)?;
        let ticks = src.portrait_glance().unwrap_or_default();
        let mut faces = Vec::new();
        for (i, member) in layout.members.iter().enumerate() {
            let mut frames = HashMap::new();
            for id in std::iter::once(1).chain(ticks.iter().copied()) {
                if let std::collections::hash_map::Entry::Vacant(slot) = frames.entry(id) {
                    let key = format!("{}{:02}", member.face, id);
                    slot.insert(keyed(icon_image(icons, &key)?));
                }
            }
            faces.push(frames);
            let mut paint = |(key, x, y): &Layer| -> Result<()> {
                let image = keyed(icon_image(icons, key)?);
                image::imageops::overlay(
                    frame,
                    &image,
                    i64::from(*x) + i as i64 * i64::from(layout.stride),
                    i64::from(*y),
                );
                Ok(())
            };
            if layout.shields.is_none() {
                paint(&layout.ready)?;
            }
            if let Some(gauge) = &layout.gauge {
                paint(gauge)?;
            }
            if member.hp > 0 {
                paint(&layout.health)?;
            }
            if member.sp > 0 {
                paint(&layout.magic)?;
            }
        }
        let badge = if layout.shields.is_some() {
            Some(keyed(icon_image(icons, &layout.ready.0)?))
        } else {
            None
        };
        let ring = keyed(icon_image(icons, &layout.ring.0)?);
        let mut gear = inventory::Inventory::read(src, icons, &layout)?;
        let sheets = sheet::Sheets::read(src, icons, &layout, frame)?;
        gear.add_roster(sheets.roster.len());
        Ok(Self {
            layout,
            faces,
            ring,
            badge,
            ticks,
            sheets,
            selected: 0,
            open: false,
            tab: PartyTab::Stats,
            gear,
            companion: None,
            cached: None,
            recipient: 0,
            notice: None,
        })
    }

    pub(super) fn upload(self, upload: impl Fn(RgbaImage) -> TextureHandle) -> Party<TextureHandle> {
        Party {
            layout: self.layout,
            faces: self
                .faces
                .into_iter()
                .map(|frames| frames.into_iter().map(|(key, img)| (key, upload(img))).collect())
                .collect(),
            badge: self.badge.map(&upload),
            ring: upload(self.ring),
            ticks: self.ticks,
            sheets: self.sheets,
            selected: 0,
            open: false,
            tab: PartyTab::Stats,
            gear: self.gear,
            companion: None,
            cached: None,
            recipient: 0,
            notice: None,
        }
    }
}

impl Party<TextureHandle> {
    pub(super) fn help(&self) -> &'static str {
        if self.sheets.roster.is_empty() {
            "1–4 select  |  C stats  |  I inventory in sheet  |  Esc close"
        } else {
            "C stats  |  I inventory in sheet  |  R roster  |  Left / Right cycle  |  Esc close"
        }
    }
    fn select(&mut self, i: usize) {
        if i >= self.faces.len() {
            return;
        }
        if self.selected == i || self.companion.is_some() {
            self.open = true;
        }
        self.notice = None;
        self.gear.cancel();
        self.gear.detail = false;
        self.selected = i;
        self.companion = None;
        self.cached = None;
    }
    fn browse(&mut self, step: isize) {
        let count = self.sheets.roster.len();
        if count == 0 {
            return;
        }
        self.open = true;
        self.notice = None;
        self.gear.cancel();
        self.gear.detail = false;

        self.recipient = self.companion.map_or(self.recipient, |i| {
            (i as isize + step).rem_euclid(count as isize) as usize
        });
        self.companion = Some(self.recipient);
        self.cached = None;
    }
    pub(super) fn close(&mut self) {
        self.open = false;
        self.tab = PartyTab::Stats;
        self.notice = None;
        self.gear.cancel();
        self.gear.detail = false;
        self.companion = None;
        self.cached = None;
    }
    pub(super) fn input(&mut self, keys: &ButtonInput<KeyCode>) -> bool {
        use KeyCode::*;
        if self.open && keys.just_pressed(Escape) && self.gear.cancel() {
            return true;
        }
        if self.open && keys.just_pressed(KeyI) {
            self.tab = PartyTab::Inventory;
            self.cached = None;
        }
        if self.open && (keys.just_pressed(Escape) || keys.just_pressed(KeyC)) {
            self.close();
            return true;
        }
        if keys.just_pressed(KeyC) {
            self.open = true;
        }
        if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5]
            .iter()
            .position(|k| keys.just_pressed(*k))
        {
            self.select(i);
        }
        if keys.just_pressed(KeyR) {
            self.browse(1);
        }
        if self.companion.is_some() {
            if keys.just_pressed(ArrowLeft) {
                self.browse(-1);
            }
            if keys.just_pressed(ArrowRight) {
                self.browse(1);
            }
        }
        self.open
    }

    pub(super) fn draw(&mut self, paint: &egui::Painter, frame: Rect, scale: f32, seconds: f64) -> Option<String> {
        let ctx = paint.ctx();
        let rect = |r| area(frame.min, scale, r);
        let (x, y) = self.layout.portrait;
        let stride = self.layout.stride;
        let face = |i: usize| rect((x + i as u32 * stride, y, 59, 79));
        let cursor = ctx.pointer_hover_pos();
        let hovered = (0..self.faces.len()).find(|&i| cursor.is_some_and(|p| face(i).contains(p)));
        let shields = self
            .layout
            .shields
            .is_some_and(|r| cursor.is_some_and(|p| rect(r).contains(p)));
        let owner = self.companion.map_or(self.selected, |id| self.faces.len() + id);
        let recipient =
            hovered.or_else(|| (shields && self.companion.is_none()).then_some(self.faces.len() + self.recipient));
        let (released, right) = ctx.input(|i| (i.pointer.primary_released(), i.pointer.secondary_clicked()));
        let mut handled = false;
        if self.open
            && self.gear.moving()
            && (released || right)
            && !ctx.is_pointer_over_egui()
            && let Some(to) = recipient
            && (!right || hovered.is_some())
        {
            let (changed, msg) = self.gear.handoff(owner, to, right);
            if changed {
                if !right && shields {
                    self.browse(1);
                } else if !right {
                    self.select(to);
                }
                self.cached = None;
            }
            self.notice = Some((seconds + 2., msg));
            handled = true;
        }
        if !handled && ctx.input(|i| i.pointer.primary_clicked()) && !ctx.is_pointer_over_egui() {
            if let Some(i) = hovered {
                self.select(i);
            } else if shields {
                self.browse(1);
            } else if self.open
                && let Some(tab) = cursor.and_then(|p| {
                    [
                        (PartyTab::Stats, self.layout.stats_tab),
                        (PartyTab::Skills, self.layout.skills_tab),
                        (PartyTab::Inventory, self.gear.tab()),
                    ]
                    .into_iter()
                    .find(|(_, r)| rect(*r).contains(p))
                    .map(|(tab, _)| tab)
                })
            {
                self.notice = None;
                self.gear.cancel();
                self.tab = tab;
                self.cached = None;
            } else if self.open
                && cursor.is_some_and(|p| {
                    rect(self.layout.exit).contains(p) || self.gear.close_button().is_some_and(|r| rect(r).contains(p))
                })
            {
                self.close();
            } else if self.companion.is_some()
                && let Some(p) = cursor
            {
                if rect((474, 302, 72, 48)).contains(p) {
                    self.browse(-1);
                }
                if rect((558, 302, 72, 48)).contains(p) {
                    self.browse(1);
                }
            }
        }
        let unit = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
        let mut inventory_message = None;
        if !handled && self.open && (self.companion.is_none() || self.tab == PartyTab::Inventory) {
            let owner = self.companion.map_or(self.selected, |id| self.faces.len() + id);
            let (dirty, msg) = self
                .gear
                .interact(paint, frame, scale, owner, self.tab == PartyTab::Inventory);
            if dirty {
                self.cached = None;
            }
            if (released || right) && !self.gear.moving() && !msg.is_empty() {
                self.notice = Some((seconds + 1.8, msg.clone()));
            }
            if !msg.is_empty() {
                inventory_message = Some(msg);
            } else if self.tab == PartyTab::Inventory {
                inventory_message = Some(
                    if self.companion.is_some() {
                        "Left / Right to browse   ·   Give to party via portrait"
                    } else {
                        "Click to move or give   ·   Right-click to equip or use"
                    }
                    .into(),
                );
            }
        }
        if self.open {
            let sheet = self.cached.get_or_insert_with(|| {
                let pixels = self
                    .sheets
                    .render(&self.layout, self.selected, self.companion, self.tab, &self.gear);
                ctx.load_texture(
                    "party sheet",
                    egui::ColorImage::from_rgba_unmultiplied([640, 480], &pixels),
                    egui::TextureOptions::NEAREST,
                )
            });
            paint.image(sheet.id(), frame, unit, Color32::WHITE);
        }
        for (i, frames) in self.faces.iter().enumerate() {
            let tick = ((seconds + i as f64 * 1.73) % 7. * 16.) as usize;
            let id = self.ticks.get(tick).unwrap_or(&1);
            paint.image(frames[id].id(), face(i), unit, Color32::WHITE);
        }
        let (_, rx, ry) = self.layout.ring;
        paint.image(
            self.ring.id(),
            Rect::from_min_size(
                rect((rx + stride * self.selected as u32, ry, 0, 0)).min,
                self.ring.size_vec2() * scale,
            ),
            unit,
            Color32::WHITE,
        );
        if let Some(badge) = &self.badge {
            let (_, x, y) = self.layout.ready;
            paint.image(
                badge.id(),
                Rect::from_min_size(rect((x, y, 0, 0)).min, badge.size_vec2() * scale),
                unit,
                Color32::WHITE,
            );
        }
        if hovered.is_some() || shields {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if self.gear.moving() {
            if let Some(to) = recipient {
                let name = if to < self.faces.len() {
                    &self.layout.members[to].name
                } else {
                    &self.sheets.roster[self.recipient].name
                };
                return Some(if hovered == Some(owner) {
                    "Right-click to drink a held potion".into()
                } else {
                    format!("Give to {name}")
                });
            }
            return inventory_message;
        }
        if let Some((until, msg)) = &self.notice
            && seconds < *until
        {
            return Some(msg.clone());
        }
        if shields && !self.open {
            return Some("Inspect the roster   ·   R".into());
        }
        if self.companion.is_some() {
            if self.tab == PartyTab::Inventory {
                return inventory_message;
            }
            return Some("Roster preview   ·   Left / Right to browse   ·   Esc to close".into());
        }
        if inventory_message.is_some() && hovered.is_none() {
            return inventory_message;
        }
        if hovered.is_some() || self.open {
            let index = hovered.unwrap_or(self.selected);
            let m = &self.layout.members[index];
            let (hp, sp) = self.gear.vitals(index);
            return Some(format!(
                "{}   ·   {} {}     HP {} / {}     SP {} / {}",
                m.name, m.race, m.class, hp, m.hp, sp, m.sp
            ));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openmm_data::games::Game;

    #[test]
    fn default_party_sheets_and_selection() {
        for (game, names) in [
            (Game::Mm7, &["Zoltan", "Roderick", "Serena", "Alexis"][..]),
            (Game::Mm8, &["Marinie"][..]),
        ] {
            let layout = Layout::read(game).unwrap();
            assert_eq!(
                layout.members.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
                names
            );
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            let src = Installation::locate(game, &root).unwrap();
            let art = Party::read(&src, &src.open("icons").unwrap(), &mut RgbaImage::new(640, 480)).unwrap();
            assert_eq!(art.ticks.len(), 18);
            let ctx = egui::Context::default();
            let mut party = art.upload(|_| {
                ctx.load_texture(
                    "test",
                    egui::ColorImage::filled([1, 1], Color32::WHITE),
                    egui::TextureOptions::NEAREST,
                )
            });
            party.select(0);
            assert!(party.open);
            party.select(names.len() - 1);
            assert_eq!(party.selected, names.len() - 1);
            party.select(4);
            assert_eq!(party.selected, names.len() - 1);
            party.browse(1);
            if game == Game::Mm8 {
                assert_eq!(party.companion, Some(0));
                party.browse(-1);
                assert_eq!(party.companion, Some(34));
                party.browse(1);
                assert_eq!(party.companion, Some(0));
            } else {
                assert_eq!(party.companion, None);
            }
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::Escape);
            assert!(party.input(&keys));
            assert!(!party.open);
            assert_eq!(party.companion, None);
        }
    }
}
