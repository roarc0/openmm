//! VII and VIII item definitions. Unlike VI, VarB precedes the paper-doll offsets.
use super::{Game, Installation, decode_member};
use std::{collections::HashMap, error::Error};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Slot {
    Hand,
    Bow,
    Armor,
    Ring,
}

#[derive(Debug)]
pub struct Item {
    pub name: String,
    pub icon: String,
    pub value: u32,
    pub skill: String,
    pub slot: Option<Slot>,
    pub offset: (i32, i32),
    pub modifier: String,
    pub notes: String,
}

impl Item {
    /// Basic damage range for unenchanted starter weapons.
    pub fn damage(&self, bonus: i32) -> Option<(i32, i32)> {
        let (count, sides) = self.modifier.split_once('d')?;
        let n = count.parse::<i32>().ok()?;
        let max = n.checked_mul(sides.parse::<i32>().ok()?)?;
        Some((n.checked_add(bonus)?.max(1), max.checked_add(bonus)?.max(1)))
    }
}
impl Installation {
    pub fn equipment_items(&self) -> Result<HashMap<u16, Item>, Box<dyn Error>> {
        if self.game == Game::Mm6 {
            return Err("use the VI item table".into());
        }
        let archive = self.open(self.game.edition().tables)?;
        let bytes = decode_member(archive.member("items.txt").ok_or("missing items.txt")?)?;
        parse(&encoding_rs::WINDOWS_1252.decode(&bytes).0)
    }
}

fn parse(text: &str) -> Result<HashMap<u16, Item>, Box<dyn Error>> {
    let mut items = HashMap::new();
    let mut rows = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    for row in rows.records() {
        let row = row?;
        let get = |i| row.get(i).unwrap_or("").trim();
        let Ok(id) = get(0).parse::<u16>() else { continue };
        if id == 0 || get(1).is_empty() || get(1).eq_ignore_ascii_case("null") {
            continue;
        }
        let slot = match get(4) {
            "Weapon" | "Weapon2" | "Weapon1or2" => Some(Slot::Hand),
            "Missile" => Some(Slot::Bow),
            "Armor" => Some(Slot::Armor),
            "Ring" => Some(Slot::Ring),
            _ => None,
        };
        items.insert(
            id,
            Item {
                name: get(2).into(),
                icon: get(1).to_lowercase(),
                value: get(3).parse().unwrap_or_default(),
                skill: get(5).into(),
                slot,
                offset: (get(14).parse().unwrap_or_default(), get(15).parse().unwrap_or_default()),
                modifier: get(6).into(),
                notes: get(16).into(),
            },
        );
    }
    Ok(items)
}

#[test]
fn signed_offsets_follow_both_variants() {
    let items = parse(
        "Item #\tPic File\n15\titem015\tDagger\t8\tWeapon\tDagger\t2d2\t0\t6\t1\tDagger\t5\t0\t0\t-3\t75\tSmall blade",
    )
    .unwrap();
    assert_eq!(items[&15].offset, (-3, 75));
    assert_eq!(items[&15].slot, Some(Slot::Hand));
    assert_eq!(items[&15].notes, "Small blade");
}
