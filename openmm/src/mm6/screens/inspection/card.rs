//! Stats and bitmap layout for the two hold-to-inspect panels.
use super::{GameAssets, GameFonts, InspectedItem, Subject};
use crate::mm6::screens::fonts;
use image::{
    Rgba, RgbaImage,
    imageops::{FilterType, overlay, resize},
};
use openmm_data::assets::{items::ItemInfo, monsters::MonsterStats};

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

pub(super) struct Card {
    title: String,
    portrait: bool,
    health: Option<(i16, i16, bool)>,
    lines: Vec<String>,
}

impl Card {
    fn monster(name: &str, hp: i16, max: i16, stats: Option<&MonsterStats>) -> Self {
        let mut lines = Vec::new();
        if let Some(m) = stats {
            lines.push(format!("Level {}     Armor Class {}", m.level, m.armor_class));
            lines.push(format!("Attack   {} {}", m.atk1_damage, m.atk1_type));
            if m.atk2_chance > 0 {
                lines.push(format!("Secondary   {} {}", m.atk2_damage, m.atk2_type));
            }
            if let Some(spell) = m.spell.split(',').next().filter(|s| !s.is_empty() && *s != "0") {
                lines.push(format!("Spell   {spell}"));
            }
            let resistances = [
                ("Fire", m.resist_fire),
                ("Cold", m.resist_cold),
                ("Electricity", m.resist_elec),
                ("Poison", m.resist_poison),
                ("Physical", m.resist_phys),
                ("Magic", m.resist_magic),
            ]
            .into_iter()
            .filter(|(_, r)| *r > 0)
            .map(|(name, r)| {
                if r == 200 {
                    format!("{name} immune")
                } else {
                    format!("{name} {r}")
                }
            })
            .collect::<Vec<_>>();
            if !resistances.is_empty() {
                lines.push(format!("Resists   {}", resistances.join(", ")));
            }
        }
        Self {
            title: name.into(),
            portrait: false,
            health: Some((hp, max, false)),
            lines,
        }
    }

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
            if !info.notes.is_empty() {
                lines.push(info.notes.clone());
            }
            let value = record
                .and_then(|(item, a)| item.value(a.assets()))
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(info.value);
            lines.push(format!("Value   {value} gold"));
        }
        Self {
            title,
            portrait: false,
            health: None,
            lines,
        }
    }

    pub(super) fn paint(&self, assets: &GameAssets, fonts: &GameFonts) -> Option<RgbaImage> {
        const WIDTH: u32 = 292;
        const PAD: u32 = 12;
        const INNER: u32 = WIDTH - 2 * PAD;
        let heading = fonts.get("create")?;
        let body = fonts.get("smallnum")?;
        let mut rows = Vec::new();
        let mut y = if self.portrait { PAD + 76 } else { PAD };
        let mut bar = None;
        let mut add = |font: &openmm_data::assets::Font, text: &str, centered: bool, y: &mut u32| {
            let mut lines = Vec::new();
            crate::mm6::game::ui::journal::wrap(text, |s| font.measure(s) <= INNER as i32, &mut lines);
            for line in lines {
                let ink = if centered {
                    fonts::YELLOW
                } else if text == "Broken" {
                    [255, 134, 110, 255]
                } else {
                    fonts::WHITE
                };
                let (w, h, bytes) = font.render_text(&line, ink);
                if let Some(bitmap) = RgbaImage::from_raw(w, h, bytes) {
                    rows.push((bitmap, if centered { WIDTH.saturating_sub(w) / 2 } else { PAD }, *y));
                }
                *y += u32::from(font.height);
            }
            *y += 3;
        };
        add(heading, &self.title, true, &mut y);
        if let Some((hp, max, exact)) = self.health {
            if exact {
                add(body, &format!("Hit Points   {hp} / {max}"), true, &mut y);
            }
            bar = Some((y, INNER * hp.max(0).min(max.max(0)) as u32 / max.max(1) as u32));
            y += 14;
        }
        for line in &self.lines {
            add(body, line, false, &mut y);
        }
        let height = y + PAD - 3;
        let mut canvas = RgbaImage::from_pixel(WIDTH, height, Rgba([175, 143, 87, 255]));
        let paper = assets
            .lod()
            .icon("parchment")
            .map(|img| resize(&img.into_rgba8(), WIDTH - 4, height - 4, FilterType::Nearest))
            .unwrap_or_else(|| RgbaImage::from_pixel(WIDTH - 4, height - 4, Rgba([44, 38, 32, 255])));
        overlay(&mut canvas, &paper, 2, 2);
        if let Some((top, filled)) = bar {
            for y in 0..7 {
                for x in 0..INNER {
                    let color = match (x < filled, y) {
                        (true, 1) => [231, 90, 52, 255],
                        (true, 2..=5) => [159, 34, 18, 255],
                        _ => [60, 32, 14, 255],
                    };
                    canvas.put_pixel(PAD + x, top + y, Rgba(color));
                }
            }
        }
        for (text, x, y) in rows {
            overlay(&mut canvas, &text, x.into(), y.into());
        }
        Some(canvas)
    }
}

impl Subject {
    pub(super) fn card(&self, assets: &GameAssets) -> Option<Card> {
        Some(match self {
            Self::Item(item) => {
                let info = assets.data().items_table.as_ref()?.get(item.id)?;
                Card::item(info, item.identified(), item.broken(), Some((*item, assets)))
            }
            Self::Help(title, lines) => Card {
                title: title.clone(),
                lines: lines.clone(),
                portrait: false,
                health: None,
            },
            Self::Shop(item, quote) => {
                let mut card = Subject::Item(*item).card(assets)?;
                card.lines.push(quote.clone());
                card
            }
            Self::Enemy {
                name,
                hp,
                max,
                kind,
                exact,
                status,
                frames,
            } => {
                let stats = kind.and_then(|id| assets.data().monsters.entries.values().find(|m| m.id == id));
                let mut card = Card::monster(name, *hp, *max, stats);
                card.portrait = !frames.is_empty();
                card.health = Some((*hp, *max, *exact));
                if !status.is_empty() {
                    card.lines.insert(0, status.join(", "));
                }
                card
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
    #[ignore = "installed item and monster tables and bitmap fonts"]
    fn inspection_uses_live_health_and_hides_unknown_item_details() {
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let fonts = GameFonts::load(&assets);
        let goblin = assets.data().monsters.get("Goblin", 1).unwrap();
        let card = Card::monster("Goblin", 3, 10, Some(goblin));
        assert_eq!(card.health, Some((3, 10, false)));
        assert!(card.lines.iter().any(|s| s.contains(&goblin.atk1_damage)));
        let db = assets.data().items_table.as_ref().unwrap();
        let sword = db.get(1).unwrap();
        let superior = db.get(2).unwrap();
        let unknown = Card::item(superior, false, false, None);
        assert_ne!(unknown.title, superior.name);
        assert_eq!(unknown.title, superior.not_identified_name);
        assert_eq!(unknown.lines, ["Unidentified"]);
        let known = Card::item(sword, true, true, None);
        assert!(known.lines.iter().any(|s| s.contains("Damage")));
        assert!(known.lines.iter().any(|s| s.contains("Broken")));
        assert!(known.lines.iter().any(|s| s.contains(&sword.notes)));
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
