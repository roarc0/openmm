//! Named companions from EnglishT. Slot zero is populated by character creation.
use super::super::{Game, Installation, decode_member};
use std::error::Error;

#[derive(Debug)]
pub struct RosterSkill {
    pub name: String,
    pub mastery: char,
    pub rank: u8,
}

#[derive(Debug)]
pub struct Companion {
    pub id: u8,
    pub name: String,
    pub class: String,
    /// One-based pcNN image number.
    pub portrait: u8,
    pub experience: u32,
    pub level: u16,
    /// Might, Intellect, Personality, Endurance, Accuracy, Speed, Luck.
    pub attributes: [u16; 7],
    pub resistances: [u16; 6],
    pub skill_points: u16,
    pub skills: Vec<RosterSkill>,
}

impl Installation {
    pub fn mm8_companions(&self) -> Result<Vec<Companion>, Box<dyn Error>> {
        if self.game != Game::Mm8 {
            return Err("roster.txt requires VIII".into());
        }
        let archive = self.open(self.game.edition().tables)?;
        let text = |key: &str| -> Result<String, Box<dyn Error>> {
            let bytes = decode_member(archive.member(key).ok_or_else(|| format!("missing {key}"))?)?;
            Ok(encoding_rs::WINDOWS_1252.decode(&bytes).0.into_owned())
        };
        parse(&text("roster.txt")?, &text("class.txt")?)
    }
}

fn parse(table: &str, classes: &str) -> Result<Vec<Companion>, Box<dyn Error>> {
    let names: Vec<_> = classes
        .lines()
        .skip(1)
        .map(|row| row.split('\t').next().unwrap_or("").trim())
        .collect();
    let columns: Vec<_> = table
        .lines()
        .nth(1)
        .ok_or("missing roster header")?
        .split('\t')
        .collect();
    let mut roster = Vec::new();
    for row in table.lines().skip(2).filter(|r| !r.trim().is_empty()) {
        let fields: Vec<_> = row.split('\t').take(100).map(str::trim).collect();
        let id = fields[0].parse::<u8>()?;
        // Rows 36–50 contain generic class templates.
        if !(1..=35).contains(&id) {
            continue;
        }
        if fields.len() != 100 || columns.len() < 100 {
            return Err(format!("short roster row {id}").into());
        }
        let class = fields[2].to_ascii_lowercase();
        let base = class.trim_end_matches('2');
        let index = [
            "necromancer",
            "cleric",
            "knight",
            "troll",
            "minotaur",
            "darkelf",
            "vampire",
            "dragon",
        ]
        .iter()
        .position(|&n| n == base)
        .ok_or_else(|| format!("unknown class {class}"))?
            * 2
            + usize::from(class.ends_with('2'));
        let number = |i: usize| fields[i].parse::<u16>();
        let mut skills = Vec::new();
        for i in (22..100).step_by(2) {
            if let Some(mastery) = fields[i].chars().next() {
                skills.push(RosterSkill {
                    name: columns[i].trim().into(),
                    mastery,
                    rank: fields[i + 1].parse()?,
                });
            }
        }
        roster.push(Companion {
            skills,
            id,
            name: fields[1].into(),
            class: names.get(index).ok_or("short class.txt")?.to_string(),
            portrait: fields[4].parse::<u8>()?.checked_add(1).ok_or("portrait overflow")?,
            experience: fields[6].parse()?,
            level: number(7)?,
            // Roster order differs from the stats screen.
            attributes: [
                number(8)?,
                number(9)?,
                number(10)?,
                number(11)?,
                number(13)?,
                number(12)?,
                number(14)?,
            ],
            resistances: [
                number(15)?,
                number(16)?,
                number(17)?,
                number(18)?,
                number(19)?,
                number(20)?,
            ],
            skill_points: number(21)?,
        });
    }
    Ok(roster)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_companion_is_rejected() {
        assert!(parse("header\ncolumns\n1\tName", "").is_err());
    }
    #[test]
    fn installed_named_companions() {
        let root = Game::Mm8.root();
        if !root.is_dir() {
            return;
        }
        let roster = Installation::locate(Game::Mm8, &root)
            .unwrap()
            .mm8_companions()
            .unwrap();
        assert_eq!(roster.len(), 35);
        assert_eq!(roster[0].attributes, [9, 20, 11, 11, 15, 16, 15]);
        assert_eq!(roster[0].portrait, 9);
        let staff = &roster[0].skills[0];
        assert_eq!((staff.name.as_str(), staff.mastery, staff.rank), ("Staff", 'B', 2));
        assert_eq!(roster[29].class, "Patriarch");
    }
}
