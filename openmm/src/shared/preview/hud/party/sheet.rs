//! Compose the original Stats tab only when opening it or switching characters.
use super::{
    Layout, PartyTab, Result,
    inventory::{Bonus, Inventory},
    keyed,
};
use image::{RgbaImage, imageops::overlay};
use openmm_data::{
    Font, LodArchive,
    games::{
        Installation, decode_member,
        mm8::roster::Companion,
        presentation::{icon_image, menu_image},
    },
};

pub(super) struct Sheets {
    template: RgbaImage,
    skills_frame: RgbaImage,
    font: Font,
    portraits: Vec<RgbaImage>,
    pub roster: Vec<Companion>,
}

pub(super) fn write(canvas: &mut RgbaImage, font: &Font, x: i64, y: i64, text: &str, color: [u8; 4], center: bool) {
    let (w, h, bytes) = font.render_text(text, color);
    if let Some(img) = RgbaImage::from_raw(w, h, bytes) {
        overlay(
            canvas,
            &img,
            if center { x - i64::from(w) / 2 } else { x },
            y - i64::from(h) / 2,
        );
    }
}

const WHITE: [u8; 4] = [248, 246, 234, 255];
const GOLD: [u8; 4] = [255, 226, 137, 255];

impl Sheets {
    pub(super) fn read(src: &Installation, icons: &LodArchive, layout: &Layout, frame: &mut RgbaImage) -> Result<Self> {
        let font = |key: &str| Font::parse(&decode_member(icons.member(key).ok_or("missing HUD font")?)?);
        let small = font("lucida.fnt")?;
        for ((x, y), value) in [(layout.food, layout.start_food), (layout.gold, layout.start_gold)] {
            write(frame, &small, x.into(), y.into(), &value.to_string(), WHITE, true);
        }
        let mut template = RgbaImage::new(640, 480);
        let (key, x, y) = &layout.sheet;
        overlay(&mut template, &icon_image(icons, key)?, (*x).into(), (*y).into());
        if !layout.buttons.is_empty() {
            let english = src.open("englishd")?;
            for (key, x, y) in &layout.buttons {
                overlay(
                    &mut template,
                    &menu_image(&english, src.game, key)?,
                    (*x).into(),
                    (*y).into(),
                );
            }
        }
        if layout.shields.is_some() {
            let mut side = icon_image(icons, "backdoll")?;
            for p in side.pixels_mut() {
                for v in &mut p.0[..3] {
                    *v /= 3;
                }
            }
            overlay(&mut template, &side, 468, i64::from(*y));
        }
        let roster = if layout.shields.is_some() {
            src.mm8_companions()?
        } else {
            vec![]
        };
        let portraits = roster
            .iter()
            .map(|m| icon_image(icons, &format!("pc{:02}-01", m.portrait)).map(keyed))
            .collect::<Result<_>>()?;
        Ok(Self {
            template,
            skills_frame: icon_image(icons, &layout.skills_frame)?,
            font: font("arrus.fnt")?,
            portraits,
            roster,
        })
    }

    pub(super) fn render(
        &self,
        layout: &Layout,
        selected: usize,
        companion: Option<usize>,
        tab: PartyTab,
        gear: &Inventory,
    ) -> RgbaImage {
        let skills = tab == PartyTab::Skills;
        let mut img = self.template.clone();
        let hero = &layout.members[selected];
        let guest = companion.map(|id| &self.roster[id]);
        if let Some(id) = companion {
            overlay(&mut img, &self.portraits[id], 524, 52);
        }
        if guest.is_none() || tab == PartyTab::Inventory {
            let owner = companion.map_or(selected, |id| layout.members.len() + id);
            gear.render(&mut img, layout, owner, tab == PartyTab::Inventory);
            if let Some(c) = guest {
                for (y, label) in [
                    (165, c.name.as_str()),
                    (191, "Backpack"),
                    (249, "Give to party"),
                    (269, "via portrait"),
                    (327, "< Prev    Next >"),
                ] {
                    write(&mut img, &self.font, 554, y, label, GOLD, true);
                }
            }
            if tab == PartyTab::Inventory {
                return img;
            }
        }
        let (_, ox, oy) = layout.sheet;
        if skills {
            // VIII keeps its localized tab buttons in a separate archive.
            let height = if layout.buttons.is_empty() {
                self.skills_frame.height()
            } else {
                layout.skills_tab.1 - oy
            };
            let panel = image::imageops::crop_imm(&self.skills_frame, 0, 0, self.skills_frame.width(), height);
            overlay(&mut img, &*panel, i64::from(ox), i64::from(oy));
        }
        let mut text = |x: i64, y: i64, value: &str, center: bool, color| {
            write(
                &mut img,
                &self.font,
                x + i64::from(ox),
                y + i64::from(oy),
                value,
                color,
                center,
            );
        };
        let (name, class, attrs, resist, level, xp, points) = if let Some(c) = guest {
            (
                &c.name,
                &c.class,
                c.attributes,
                c.resistances,
                c.level,
                c.experience,
                c.skill_points,
            )
        } else {
            (
                &hero.name,
                &hero.class,
                hero.attributes,
                hero.resistances,
                1,
                hero.experience,
                0,
            )
        };
        let title = if guest.is_none() {
            format!("{name} the {class}")
        } else {
            name.clone()
        };
        text(18, 19, &title, false, GOLD);
        text(368, 19, &format!("Skill Points: {points}"), true, WHITE);
        let cx = 554 - i64::from(ox);
        if let Some(c) = guest {
            text(cx, 140, class, true, GOLD);
            text(cx, 184, &format!("{} of {}", c.id, self.roster.len()), true, WHITE);
            text(510, 304, "< Prev", true, GOLD);
            text(593, 304, "Next >", true, GOLD);
        }
        if skills {
            if guest.is_some() {
                for (i, key) in ["B   Basic", "E   Expert", "M   Master", "G   Grandmaster"]
                    .iter()
                    .enumerate()
                {
                    text(cx, 212 + 20 * i as i64, key, true, WHITE);
                }
            }
            let entries: Vec<_> = if let Some(c) = guest {
                c.skills
                    .iter()
                    .map(|s| (s.name.as_str(), format!("{} {}", s.mastery, s.rank)))
                    .collect()
            } else {
                hero.skills
                    .iter()
                    .map(|name| (name.as_str(), "B 1".to_string()))
                    .collect()
            };
            let rows = entries.len().div_ceil(2);
            for (i, (name, rank)) in entries.iter().enumerate() {
                let x = 20 + 222 * (i / rows) as i64;
                let y = 59 + 24 * (i % rows) as i64;
                text(x, y, name, false, WHITE);
                text(x + 175, y, rank, true, GOLD);
            }
            if guest.is_none() {
                for (i, name) in gear.learned(selected).enumerate() {
                    text(20, 215 + i as i64 * 20, &format!("Learned  ·  {name}"), false, GOLD);
                }
            }
            return img;
        }
        let mut row = |x, y, label: &str, value: String| {
            text(x, y, label, false, WHITE);
            text(x + if x < 200 { 174 } else { 128 }, y, &value, true, WHITE);
        };
        let pair = |v: u16| {
            if guest.is_some() {
                v.to_string()
            } else {
                format!("{v} / {v}")
            }
        };
        for (i, key) in [
            "Might",
            "Intellect",
            "Personality",
            "Endurance",
            "Accuracy",
            "Speed",
            "Luck",
        ]
        .iter()
        .enumerate()
        {
            let value = match gear.bonus(selected) {
                Bonus::Endurance(n) if guest.is_none() && *key == "Endurance" => {
                    format!("{} / {}", attrs[i] + n, attrs[i])
                }
                _ => pair(attrs[i]),
            };
            row(18, 53 + i as i64 * 17, key, value);
        }
        row(264, 68, "Level", pair(level));
        row(264, 85, if xp >= 10000 { "XP" } else { "Experience" }, xp.to_string());
        for (i, key) in ["Fire", "Air", "Water", "Earth", "Mind", "Body"].iter().enumerate() {
            let value = match gear.bonus(selected) {
                Bonus::BodyResistance(n) if guest.is_none() && *key == "Body" => {
                    format!("{} / {}", resist[i] + n, resist[i])
                }
                _ => pair(resist[i]),
            };
            row(264, 208 + 17 * i as i64, key, value);
        }
        if let Some(c) = guest {
            row(264, 51, "Roster", format!("#{}", c.id));
            text(28, 205, "Base attributes", false, GOLD);
            text(28, 226, "Before equipment", false, WHITE);
            text(28, 275, "Outside the party", false, WHITE);
            text(270, 132, "Known skills", false, GOLD);
            text(270, 155, &format!("{} trained", c.skills.len()), false, WHITE);
        } else {
            row(264, 51, "Age", pair(hero.age));
            let (hp, sp) = gear.vitals(selected);
            row(18, 198, "Hit Points", format!("{hp} / {}", hero.hp));
            row(18, 215, "Spell Points", format!("{sp} / {}", hero.sp));
            row(18, 232, "Armor Class", pair(hero.armor + gear.armor(selected)));
            let melee = gear.damage(selected, false);
            let ranged = gear.damage(selected, true);
            row(
                264,
                123,
                "Attack",
                format!("{:+}", hero.attack + i16::from(melee.is_some())),
            );
            row(264, 140, "Damage", melee.unwrap_or_else(|| hero.damage.clone()));
            row(
                264,
                157,
                "Shoot",
                format!("{:+}", hero.attack + i16::from(ranged.is_some())),
            );
            row(264, 174, "Damage", ranged.unwrap_or_else(|| "N/A".into()));
            text(18, 269, "Condition: Good", false, WHITE);
            text(18, 287, "Quick Spell: None", false, WHITE);
        }
        img
    }
}
