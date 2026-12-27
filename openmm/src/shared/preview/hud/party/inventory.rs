//! Map-local backpacks and paper dolls for the active preview party.
mod actions;
mod interaction;
use actions::{Owner, Resource};
pub(super) use pack::Bonus;
mod pack;
use super::{Area, Layer, Layout, Result, keyed};
use image::{RgbaImage, imageops::overlay};
use openmm_data::{
    LodArchive,
    games::{
        Installation,
        equipment::{Item, Slot},
        presentation::icon_image,
    },
};
use pack::{Cell, Location, Pack, STEP};
use std::collections::HashMap;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    tab: Area,
    grid: Cell,
    panel: String,
    background: Layer,
    border: Option<Layer>,
    close: Option<Layer>,
    counters: Option<(Cell, Cell)>,
    jewelry: Layer,
    magnifier: Layer,
    rings: [Cell; pack::RINGS],
    characters: Vec<Character>,
    bottle: u16,
    base_restore: u16,
    recipes: Vec<(u16, u16, Resource)>,
    books: Vec<(u16, String)>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Character {
    name: String,
    melee_bonus: i32,
    ring_bonus: Option<Bonus>,
    items: Vec<(u16, u32, u32)>,
    layers: Vec<Part>,
}
#[derive(serde::Deserialize)]
enum Part {
    Base(String, u32, u32),
    Armor(String, u32, u32),
    Free(String, u32, u32),
    Armed(String, u32, u32),
    Weapon(i32, i32),
    Bow(u32, u32),
}

pub(super) struct Inventory {
    config: Config,
    small: openmm_data::Font,
    packs: Vec<Pack>,
    owners: Vec<Owner>,
    items: HashMap<u16, Item>,
    images: HashMap<String, RgbaImage>,
    pub(super) detail: bool,
    held: Option<usize>,
    drag: Option<usize>,
}

impl Inventory {
    pub(super) fn read(src: &Installation, icons: &LodArchive, layout: &Layout) -> Result<Self> {
        let path = crate::system::screens_dir(src.game).join("inventory.ron");
        let config: Config = ron::from_str(&std::fs::read_to_string(path)?)?;
        if config.characters.len() != layout.members.len() {
            return Err("inventory party size mismatch".into());
        }
        let mut items = src.equipment_items()?;
        let mut images = HashMap::new();
        let mut load = |key: &str| -> Result<Cell> {
            if !images.contains_key(key) {
                images.insert(key.to_owned(), keyed(icon_image(icons, key)?));
            }
            Ok(images[key].dimensions())
        };
        for key in [
            &config.panel,
            &config.background.0,
            &config.jewelry.0,
            &config.magnifier.0,
        ] {
            load(key)?;
        }
        for (key, _, _) in config.border.iter().chain(&config.close) {
            load(key)?;
        }
        let mut packs = Vec::new();
        for (c, m) in config.characters.iter().zip(&layout.members) {
            if c.name != m.name {
                return Err(format!("inventory order mismatch for {}", m.name).into());
            }
            let mut pack = Pack::default();
            for &(id, x, y) in &c.items {
                let item = items.get(&id).ok_or_else(|| format!("missing item {id}"))?;
                if !pack.add(id, item.slot, load(&item.icon)?, (x, y)) {
                    return Err(format!("{}: item {id} does not fit", c.name).into());
                }
            }
            if let Some(bonus) = c.ring_bonus {
                let ring = pack
                    .0
                    .iter_mut()
                    .find(|e| e.slot == Some(Slot::Ring))
                    .ok_or("missing starter ring")?;
                ring.bonus = bonus;
            }
            for layer in &c.layers {
                match layer {
                    Part::Base(k, ..) | Part::Armor(k, ..) | Part::Free(k, ..) | Part::Armed(k, ..) => {
                        load(k)?;
                    }
                    _ => {}
                }
            }
            packs.push(pack);
        }
        for &(_, result, _) in &config.recipes {
            load(&items.get(&result).ok_or("missing potion")?.icon)?;
        }
        items.retain(|id, _| {
            config.recipes.iter().any(|r| r.1 == *id) || packs.iter().any(|p| p.0.iter().any(|e| e.id == *id))
        });
        let owners = layout.members.iter().map(Owner::new).collect();
        Ok(Self {
            small: openmm_data::Font::parse(&openmm_data::games::decode_member(
                icons.member("lucida.fnt").ok_or("missing HUD font")?,
            )?)?,
            config,
            packs,
            owners,
            items,
            images,
            detail: false,
            held: None,
            drag: None,
        })
    }

    pub(super) fn close_button(&self) -> Option<Area> {
        self.config
            .close
            .as_ref()
            .map(|(key, x, y)| (*x, *y, self.images[key].width(), self.images[key].height()))
    }
    pub(super) fn tab(&self) -> Area {
        self.config.tab
    }
    pub(super) fn cancel(&mut self) -> bool {
        self.drag = None;
        self.held.take().is_some()
    }

    pub(super) fn armor(&self, i: usize) -> u16 {
        // All five default characters start with Basic Leather at rank one.
        self.equipped(i, Slot::Armor)
            .and_then(|item| item.modifier.parse::<u16>().ok())
            .map_or(0, |ac| ac.saturating_add(1))
    }
    pub(super) fn damage(&self, i: usize, ranged: bool) -> Option<String> {
        let (slot, bonus) = if ranged {
            (Slot::Bow, 0)
        } else {
            (Slot::Hand, self.config.characters[i].melee_bonus)
        };
        let (min, max) = self.equipped(i, slot)?.damage(bonus)?;
        Some(format!("{min} - {max}"))
    }

    fn equipped(&self, i: usize, slot: Slot) -> Option<&Item> {
        let pack = &self.packs[i];
        pack.worn(slot).map(|j| &self.items[&pack.0[j].id])
    }

    // Painting and hit-testing traverse exactly the same ordered layers.
    fn layers(&self, i: usize, mut visit: impl FnMut(&RgbaImage, i64, i64, Option<usize>)) {
        let mut draw = |key: &str, x: u32, y: u32, slot| visit(&self.images[key], x.into(), y.into(), slot);
        let cfg = &self.config;
        let (key, x, y) = &cfg.background;
        draw(key, *x, *y, None);
        let weapon = self.equipped(i, Slot::Hand);
        let armor = self.equipped(i, Slot::Armor);
        let bow = self.equipped(i, Slot::Bow);
        for layer in &cfg.characters[i].layers {
            match layer {
                Part::Base(k, x, y) => draw(k, *x, *y, None),
                Part::Free(k, x, y) if weapon.is_none() => draw(k, *x, *y, None),
                Part::Armed(k, x, y) if weapon.is_some() => draw(k, *x, *y, None),
                Part::Armor(k, x, y) if armor.is_some() => draw(k, *x, *y, self.packs[i].worn(Slot::Armor)),
                Part::Bow(x, y) if let Some(item) = bow => draw(&item.icon, *x, *y, self.packs[i].worn(Slot::Bow)),
                Part::Weapon(x, y) if let Some(item) = weapon => {
                    draw(
                        &item.icon,
                        x.saturating_sub(item.offset.0).max(0) as u32,
                        y.saturating_sub(item.offset.1).max(0) as u32,
                        self.packs[i].worn(Slot::Hand),
                    );
                }
                _ => {}
            }
        }
        if self.detail {
            let (key, x, y) = &cfg.jewelry;
            draw(key, *x, *y, None);
            for (j, entry) in self.packs[i].0.iter().enumerate() {
                if let Location::Worn(Slot::Ring, n) = entry.location {
                    let (x, y) = cfg.rings[n];
                    draw(&self.items[&entry.id].icon, x, y, Some(j));
                }
            }
        }
        for (key, x, y) in cfg.border.iter().chain(&cfg.close) {
            draw(key, *x, *y, None);
        }
        let (key, x, y) = &cfg.magnifier;
        draw(key, *x, *y, None);
    }

    pub(super) fn render(&self, canvas: &mut RgbaImage, layout: &Layout, i: usize, show_pack: bool) {
        if i < self.config.characters.len() {
            self.layers(i, |img, x, y, _| overlay(canvas, img, x, y));
        }
        if let Some((food, gold)) = self.config.counters {
            for ((x, y), value) in [(food, layout.start_food), (gold, layout.start_gold)] {
                super::sheet::write(
                    canvas,
                    &self.small,
                    x.into(),
                    y.into(),
                    &value.to_string(),
                    [255, 250, 220, 255],
                    true,
                );
            }
        }
        if !show_pack {
            return;
        }
        let (_, ox, oy) = layout.sheet;
        let panel = &self.images[&self.config.panel];
        let h = if layout.buttons.is_empty() {
            panel.height()
        } else {
            layout.skills_tab.1 - oy
        };
        let crop = image::imageops::crop_imm(panel, 0, 0, panel.width(), h);
        overlay(canvas, &*crop, ox.into(), oy.into());
        let (gx, gy) = self.config.grid;
        for entry in &self.packs[i].0 {
            if let Location::Grid((x, y)) = entry.location {
                let icon = &self.images[&self.items[&entry.id].icon];
                let dx = gx + x * STEP + STEP.saturating_sub(icon.width()) / 2;
                overlay(canvas, icon, dx.into(), (gy + y * STEP).into());
            }
        }
    }
}

#[test]
fn installed_starter_equipment_matches_original_sheets() {
    use openmm_data::games::Game;
    for (game, expected, ranged) in [
        (Game::Mm7, &["9 - 15", "2 - 4", "1 - 7", "1 - 4"][..], "4 - 8"),
        (Game::Mm8, &["5 - 11"][..], "5 - 10"),
    ] {
        let layout = Layout::read(game).unwrap();
        let path = crate::system::screens_dir(game).join("inventory.ron");
        let cfg: Config = ron::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(cfg.characters.len(), expected.len());
        let root = game.root();
        if !root.is_dir() {
            continue;
        }
        let src = Installation::locate(game, &root).unwrap();
        let mut gear = Inventory::read(&src, &src.open("icons").unwrap(), &layout).unwrap();
        for (i, &damage) in expected.iter().enumerate() {
            let pack = &mut gear.packs[i];
            for j in 0..pack.0.len() {
                let wearable = pack.0[j].slot.is_some();
                assert_eq!(pack.toggle(j), wearable);
            }
            assert_eq!(gear.damage(i, false).as_deref(), Some(damage));
            assert_eq!(gear.armor(i), 5);
            assert_eq!(gear.damage(i, true).as_deref(), (i == 0).then_some(ranged));
            for slot in [Slot::Hand, Slot::Armor, Slot::Ring] {
                let j = gear.packs[i].worn(slot).unwrap();
                assert!(gear.packs[i].toggle(j));
            }
            assert!(gear.damage(i, false).is_none());
            assert_eq!(gear.armor(i), 0);
        }
    }
}
