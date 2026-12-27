//! Compose MM6 layers in painter order. Preserve a matching per-pixel pick map.
use super::*;
const GLASS: &str = "magnif-b";
use image::{RgbaImage, imageops::overlay};
use openmm_data::assets::items::ItemsTable;

pub(super) struct Painter<'a> {
    assets: &'a GameAssets,
    db: &'a ItemsTable,
    c: &'a SaveCharacter,
    canvas: RgbaImage,
    hits: Vec<Option<Location>>,
    skip: Option<Location>,
}
impl<'a> Painter<'a> {
    pub fn new(assets: &'a GameAssets, db: &'a ItemsTable, c: &'a SaveCharacter, skip: Option<Location>) -> Self {
        Self {
            assets,
            db,
            c,
            canvas: RgbaImage::new(WIDTH, HEIGHT),
            hits: vec![None; (WIDTH * HEIGHT) as usize],
            skip,
        }
    }
    fn paint(&mut self, icon: &str, pos: [i16; 2], source: Option<Location>) {
        if source.is_some() && self.skip == source {
            return;
        }
        let Some(pic) = self.assets.lod().item_icon(icon) else {
            return;
        };
        let mut pixels = pic.into_rgba8();
        if let Some(item) = source.and_then(|loc| self.c.inspect_item(loc)) {
            super::super::item_tint::apply(&mut pixels, item.identified(), item.broken());
        }
        let [x, y] = pos.map(i64::from);
        overlay(&mut self.canvas, &pixels, x, y);
        for (u, v, p) in pixels.enumerate_pixels() {
            let (x, y) = (x + u as i64, y + v as i64);
            if p[3] > 0 && (0..WIDTH as i64).contains(&x) && (0..HEIGHT as i64).contains(&y) {
                self.hits[y as usize * WIDTH as usize + x as usize] = source;
            }
        }
    }
    fn gear(&mut self, slot: Slot, at: Option<[i16; 2]>) {
        let Some(item) = self.c.equipped(slot).and_then(|id| self.db.get(id)) else {
            return;
        };
        self.paint(
            &item.doll_texture(),
            at.unwrap_or([item.equip_x, item.equip_y]),
            Some(Location::Worn(slot)),
        );
    }
    fn doll(&mut self) {
        let Some(layout) = self.assets.data().interface.doll.as_ref() else {
            return;
        };
        let Some(body) = layout.bodies.get(self.c.face as usize) else {
            return;
        };
        let weapon = self.c.equipped(Slot::MainHand).and_then(|id| self.db.get(id));
        let arm = if weapon.is_some_and(|w| w.two_handed(self.c.equipped(Slot::OffHand).is_some())) {
            2
        } else {
            1
        };
        let armor = self.c.equipped(Slot::Armor).and_then(|id| self.db.get(id));
        self.gear(Slot::Bow, None);
        self.gear(Slot::Cloak, None);
        self.paint(&body[0].0, body[0].1, None);
        if let Some((name, pos)) = armor.and_then(|a| layout.armor_piece(a, 0)) {
            self.paint(&name, pos, Some(Location::Worn(Slot::Armor)))
        }
        self.gear(Slot::Helm, None);
        self.gear(Slot::Boots, None);
        if arm == 1 {
            self.paint(&body[arm].0, body[arm].1, None)
        }
        self.gear(Slot::Belt, None);
        self.gear(Slot::MainHand, None);
        if arm == 2 {
            self.paint(&body[arm].0, body[arm].1, None)
        }
        if let Some((name, pos)) = armor.and_then(|a| layout.armor_piece(a, arm)) {
            self.paint(&name, pos, Some(Location::Worn(Slot::Armor)))
        }
        let pos = self
            .c
            .equipped(Slot::OffHand)
            .and_then(|id| layout.offhand.get(usize::from(id)))
            .copied()
            .filter(|p| p[0] != 0);
        self.gear(Slot::OffHand, pos);
    }
    fn jewelry(&mut self) {
        // 0x40a710 skips only index zero. Black is part of the shading.
        self.paint("backhand", [481, 0], None);
        self.hits.fill(None);
        if let Some(layout) = self.assets.data().interface.doll.as_ref() {
            for (slot, &point) in Slot::RINGS.into_iter().zip(&layout.rings) {
                self.gear(slot, Some(point));
            }
        }
        self.gear(Slot::Amulet, Some([493, 91]));
        self.gear(Slot::Gloves, Some([586, 88]));
    }
    pub fn render(
        mut self,
        layout: &Layout,
        rings: bool,
        grid: Option<Vec2>,
        reading: Option<(&scroll::Reading, &crate::mm6::screens::fonts::GameFonts)>,
    ) -> (Image, Vec<Option<Location>>) {
        self.doll();
        if rings {
            self.jewelry()
        }
        self.paint(if rings { "guy_up" } else { GLASS }, point(layout.toggle.min), None);
        if let Some(origin) = grid {
            for i in 0..SaveCharacter::PACK_CELLS {
                if let Some(p) = self.c.pack_item(i)
                    && let Some(info) = self.db.get(p.id)
                {
                    self.paint(&info.pic_file, point(origin + cell_offset(i)), Some(Location::Pack(i)));
                }
            }
        }
        if let Some((book, fonts)) = reading {
            book.paint(self.assets, fonts, &mut self.canvas);
        }
        let mut image = crate::mm6::assets::dynamic_to_bevy_image(image::DynamicImage::ImageRgba8(self.canvas));
        image.sampler = bevy::image::ImageSampler::nearest();
        (image, self.hits)
    }
}
fn point(p: Vec2) -> [i16; 2] {
    [p.x.round() as i16, p.y.round() as i16]
}
