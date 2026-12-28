//! MM6 inspection panels share the tiled frame but use distinct content layouts.
use super::{GameAssets, GameFonts, InspectedItem, Subject};
use crate::mm6::screens::fonts;
use image::{
    RgbaImage,
    imageops::{FilterType, overlay, resize},
};
use openmm_data::assets::{Font, items::ItemInfo};

fn damage(dice: &str, bonus: i32) -> Option<String> {
    let (count, rest) = dice.split_once(['d', 'D'])?;
    let (sides, extra) = rest.split_once('+').unwrap_or((rest, "0"));
    let count = count.parse::<u8>().ok()?;
    let sides = sides.parse::<u8>().ok()?;
    let add = i64::from(bonus) + i64::from(extra.parse::<u8>().ok()?);
    let lo = i64::from(count) + add;
    let hi = i64::from(count) * i64::from(sides) + add;
    let suffix = if add == 0 { String::new() } else { format!("{add:+}") };
    Some(format!("{count}d{sides}{suffix} ({lo}-{hi})"))
}

enum Layout {
    Actor(i16, i16),
    Member(String),
    Item {
        icon: String,
        identified: bool,
        broken: bool,
        notes: String,
        value: Option<u32>,
    },
    Help,
}
pub(super) struct Card {
    title: String,
    layout: Layout,
    lines: Vec<String>,
}

impl Card {
    fn item(info: &ItemInfo, identified: bool, broken: bool, record: Option<(InspectedItem, &GameAssets)>) -> Self {
        let mut title = info.name.clone();
        let mut lines = Vec::new();
        if broken {
            lines.push("Broken".into());
        }
        if !identified {
            title = if info.not_identified_name.is_empty() {
                "Unknown item".into()
            } else {
                info.not_identified_name.clone()
            };
            lines.push("Unidentified".into());
        } else {
            if !info.not_identified_name.is_empty() {
                lines.push(format!("Type: {}", info.not_identified_name));
            }
            if let Some(roll) = damage(&info.mod1, info.mod2) {
                lines.push(format!("{}     Attack {:+}", info.skill_group, info.mod2));
                lines.push(format!("Damage   {roll}"));
            } else if let Ok(ac) = info.mod1.parse::<u8>()
                && (ac != 0 || info.mod2 != 0)
            {
                lines.push(format!(
                    "{}     Armor Class {:+}",
                    info.equip_stat,
                    i32::from(ac) + info.mod2
                ));
            }
            if let Some((item, assets)) = record {
                if info.equip_stat.eq_ignore_ascii_case("WeaponW") {
                    lines.push(format!("Charges   {}", item.charges()));
                } else if info.equip_stat != "N / A"
                    && let Some(effect) = item.enchantment(assets.assets())
                {
                    lines.push(effect);
                }
            }
        }
        let value = identified.then(|| {
            record
                .and_then(|(item, a)| item.value(a.assets()))
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(info.value)
        });
        Self {
            title,
            layout: Layout::Item {
                icon: info.pic_file.clone(),
                identified,
                broken,
                notes: if identified { info.notes.clone() } else { String::new() },
                value,
            },
            lines,
        }
    }

    pub(super) fn paint(&self, assets: &GameAssets, fonts: &GameFonts) -> Option<RgbaImage> {
        let heading = fonts.get("arrus")?;
        let body = fonts.get("comic")?;
        let small = fonts.get("smallnum")?;
        let gold = [255, 255, 155, 255];
        let white = fonts::WHITE;
        match &self.layout {
            Layout::Actor(hp, max) => {
                let mut buf = panel(assets, 256, 256)?;
                label(&mut buf, body, &self.title, gold, None, 12);
                health(&mut buf, assets, *hp, *max)?;
                for (i, line) in self.lines.iter().enumerate() {
                    label(&mut buf, small, line, white, None, 44 + i as u32 * 14);
                }
                Some(buf)
            }
            Layout::Member(face) => {
                let mut buf = panel(assets, 400, 162 + 16 * self.lines.len().saturating_sub(5) as u32)?;
                if let Some(pic) = assets.lod().item_icon(face.trim_start_matches("icons/")) {
                    overlay(&mut buf, &pic.into_rgba8(), 24, 24);
                }
                // MM6 0x41a811 centers the 63×83 mask around the 59×79 portrait.
                let mask = assets.lod().item_icon("facemask")?.into_rgba8();
                overlay(&mut buf, &mask, 22, 22);
                label(&mut buf, heading, &self.title, gold, Some(120), 22);
                for (i, line) in self.lines.iter().take(4).enumerate() {
                    label(&mut buf, heading, line, white, Some(120), 38 + i as u32 * 16);
                }
                label(&mut buf, heading, "Active Spells:", white, Some(14), 114);
                if self.lines.len() == 4 {
                    label(&mut buf, heading, "None", white, Some(136), 114);
                }
                for (i, line) in self.lines.iter().skip(4).enumerate() {
                    label(&mut buf, heading, line, white, Some(136), 114 + i as u32 * 16);
                }
                Some(buf)
            }
            Layout::Item {
                icon,
                notes,
                value,
                identified,
                broken,
            } => {
                let picture = assets.lod().item_icon(icon).map(|p| {
                    let mut pixels = p.into_rgba8();
                    super::super::item_tint::apply(&mut pixels, *identified, *broken);
                    pixels
                });
                let mut y = 35;
                let mut rows = Vec::new();
                for line in &self.lines {
                    for part in wrap(body, line, 260) {
                        rows.push((body, part, y));
                        y += 18;
                    }
                }
                for note in wrap(small, notes, 252) {
                    rows.push((small, note, y));
                    y += 11;
                }
                if let Some(value) = value {
                    rows.push((body, format!("Value: {value}"), y + 14));
                    y += 32;
                }
                let height = (y + 15).max(picture.as_ref().map_or(0, |p| p.height() + 54));
                let mut buf = panel(assets, 384, height)?;
                label(&mut buf, heading, &self.title, gold, None, 11);
                if let Some(pic) = picture {
                    let pic = if pic.width() > 84 {
                        resize(&pic, 84, pic.height() * 84 / pic.width(), FilterType::Nearest)
                    } else {
                        pic
                    };
                    overlay(
                        &mut buf,
                        &pic,
                        50 - i64::from(pic.width() / 2),
                        i64::from((height - pic.height()) / 2),
                    );
                }
                for (font, line, y) in rows {
                    label(
                        &mut buf,
                        font,
                        &line,
                        if line == "Broken" { [255, 134, 110, 255] } else { white },
                        Some(100),
                        y,
                    );
                }
                Some(buf)
            }
            Layout::Help => {
                let rows: Vec<_> = self.lines.iter().flat_map(|l| wrap(small, l, 268)).collect();
                let titles = wrap(heading, &self.title, 268);
                let step = u32::from(small.height) + 2;
                let mut y = 12;
                let mut buf = panel(
                    assets,
                    292,
                    (26 + 20 * titles.len() as u32 + step * rows.len() as u32).max(64),
                )?;
                for t in titles {
                    label(&mut buf, heading, &t, gold, None, y);
                    y += 20;
                }
                for l in rows {
                    label(&mut buf, small, &l, white, Some(12), y);
                    y += step;
                }
                Some(buf)
            }
        }
    }
}

fn wrap(font: &Font, text: &str, width: i32) -> Vec<String> {
    let mut lines = Vec::new();
    if !text.is_empty() {
        crate::mm6::game::ui::journal::wrap(text, |s| font.measure(s) <= width, &mut lines);
    }
    lines
}
fn label(buf: &mut RgbaImage, font: &Font, text: &str, color: [u8; 4], x: Option<u32>, y: u32) {
    let (w, h, pixels) = font.render_text(text, color);
    let x = x.unwrap_or_else(|| buf.width().saturating_sub(w) / 2);
    if let Some(pic) = RgbaImage::from_raw(w, h, pixels) {
        overlay(buf, &pic, x.into(), y.into());
    }
}

// 0x40fae0 tiles the paper and clips each edge before drawing the corner caps.
fn panel(assets: &GameAssets, w: u32, h: u32) -> Option<RgbaImage> {
    let icon = |name| assets.lod().icon(name).map(|img| img.into_rgba8());
    let paper = icon("parchment")?;
    let mut buf = RgbaImage::from_fn(w, h, |x, y| *paper.get_pixel(x % paper.width(), y % paper.height()));
    for (name, right, bottom) in [
        ("edge_top", false, false),
        ("edge_btm", false, true),
        ("edge_lf", false, false),
        ("edge_rt", true, false),
        ("cornr_ul", false, false),
        ("cornr_ur", true, false),
        ("cornr_ll", false, true),
        ("cornr_lr", true, true),
    ] {
        let pic = if name.starts_with("cornr_") {
            assets.lod().item_icon(name)?.into_rgba8()
        } else {
            icon(name)?
        };
        overlay(
            &mut buf,
            &pic,
            if right { (w - pic.width()).into() } else { 0 },
            if bottom { (h - pic.height()).into() } else { 0 },
        );
    }
    Some(buf)
}

// MM6 0x417ab0 clips the fill independently of the two five-pixel end caps.
fn health(buf: &mut RgbaImage, assets: &GameAssets, hp: i16, max: i16) -> Option<()> {
    let max = i32::from(max).max(1);
    let hp = i32::from(hp).clamp(0, max);
    let width = max.clamp(25, 200);
    let left = i64::from((256 - width) / 2);
    let color = if hp * 100 <= max * 34 {
        "mhp_red"
    } else if hp * 100 <= max * 67 {
        "mhp_yel"
    } else {
        "mhp_grn"
    };
    for (name, x, y, n) in [
        ("mhp_bg", left, 32, width),
        (color, left, 34, width * hp / max),
        ("mhp_capl", left - 5, 32, 5),
        ("mhp_capr", left + i64::from(width), 32, 5),
    ] {
        let pic = assets.lod().item_icon(name)?.into_rgba8();
        let part = image::imageops::crop_imm(&pic, 0, 0, n as u32, pic.height());
        overlay(buf, &*part, x, y);
    }
    Some(())
}

impl Subject {
    pub(super) fn figure_height(&self) -> f32 {
        if let Self::Actor { exact, status, .. } = self {
            194. - 14. * (u8::from(*exact) + u8::from(!status.is_empty())) as f32
        } else {
            0.
        }
    }
    pub(super) fn card(&self, assets: &GameAssets) -> Option<Card> {
        Some(match self {
            // Loose pickups carry only an ID and enter the pack identified.
            Self::GroundItem(id) => Card::item(assets.data().items_table.as_ref()?.get(*id)?, true, false, None),
            Self::Item(item) => Card::item(
                assets.data().items_table.as_ref()?.get(item.id)?,
                item.identified(),
                item.broken(),
                Some((*item, assets)),
            ),
            Self::Shop(item, quote) => {
                let mut card = Self::Item(*item).card(assets)?;
                card.lines.push(quote.clone());
                card
            }
            Self::Help(title, lines) => Card {
                title: title.clone(),
                lines: lines.clone(),
                layout: Layout::Help,
            },
            Self::Member { title, lines, face } => Card {
                title: title.clone(),
                lines: lines.clone(),
                layout: Layout::Member(face.clone()),
            },
            Self::Actor {
                name,
                hp,
                max,
                exact,
                status,
                ..
            } => {
                let mut lines = Vec::new();
                if *exact {
                    lines.push(format!("Hit Points: {hp}"));
                }
                if !status.is_empty() {
                    lines.push(status.join(", "));
                }
                Card {
                    title: name.clone(),
                    lines,
                    layout: Layout::Actor(*hp, *max),
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspection_weapon_damage_includes_the_flat_bonus_once() {
        assert_eq!(damage("2D4", 3).as_deref(), Some("2d4+3 (5-11)"));
        assert_eq!(damage("1d6+2", 0).as_deref(), Some("1d6+2 (3-8)"));
        assert_eq!(damage("8", 1), None);
    }

    #[test]
    #[ignore = "installed portrait mask and fonts"]
    fn inspection_member_frames_the_face_and_aligns_the_title() {
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let fonts = GameFonts::load(&assets);
        let card = Card {
            title: "Roderick the Paladin".into(),
            layout: Layout::Member("icons/MALEA01".into()),
            lines: vec![String::new(); 4],
        };
        let panel = card.paint(&assets, &fonts).unwrap();
        let mask = assets.lod().item_icon("facemask").unwrap().into_rgba8();
        assert_eq!(panel.get_pixel(25, 25), mask.get_pixel(3, 3));
        let (width, _, pixels) = fonts
            .get("arrus")
            .unwrap()
            .render_text(&card.title, [255, 255, 155, 255]);
        for (i, pixel) in pixels.chunks_exact(4).enumerate() {
            if pixel[3] == 255 {
                assert_eq!(panel.get_pixel(120 + i as u32 % width, 22 + i as u32 / width).0, pixel);
            }
        }
    }

    #[test]
    #[ignore = "installed item and monster tables and bitmap fonts"]
    fn inspection_uses_live_health_and_hides_unknown_item_details() {
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let fonts = GameFonts::load(&assets);
        let mut actor = Subject::Actor {
            name: "Goblin".into(),
            hp: 3,
            max: 10,
            exact: false,
            status: vec![],
            frames: vec![],
        };
        let card = actor.card(&assets).unwrap();
        assert!(card.lines.is_empty());
        assert_eq!(card.paint(&assets, &fonts).unwrap().dimensions(), (256, 256));
        if let Subject::Actor { exact, .. } = &mut actor {
            *exact = true;
        }
        assert_eq!(actor.card(&assets).unwrap().lines, ["Hit Points: 3"]);
        let db = assets.data().items_table.as_ref().unwrap();
        let hat = Subject::GroundItem(95)
            .card(&assets)
            .unwrap()
            .paint(&assets, &fonts)
            .unwrap();
        assert_eq!(hat.dimensions(), (384, 144));
        assert!(!hat.pixels().any(|p| p.0 == [0, 255, 255, 255]));
        let sword = db.get(1).unwrap();
        let superior = db.get(2).unwrap();
        let unknown = Card::item(superior, false, false, None);
        assert_ne!(unknown.title, superior.name);
        assert_eq!(unknown.title, superior.not_identified_name);
        assert_eq!(unknown.lines, ["Unidentified"]);
        let known = Card::item(sword, true, true, None);
        assert!(known.lines.iter().any(|s| s.contains("Damage")));
        assert!(known.lines.iter().any(|s| s.contains("Broken")));
        assert_eq!(known.paint(&assets, &fonts).unwrap().width(), 384);
        let armor = Card::item(db.get(74).unwrap(), true, false, None);
        assert!(armor.lines.iter().any(|s| s.contains("Armor Class +26")));
        let superior = Card::item(superior, true, false, None);
        assert!(superior.lines.iter().any(|s| s.contains("3d3+3 (6-12)")));
        for card in [known, unknown, card, armor, superior] {
            let bitmap = card.paint(&assets, &fonts).unwrap();
            assert!(bitmap.height() <= 480);
        }
    }
}
