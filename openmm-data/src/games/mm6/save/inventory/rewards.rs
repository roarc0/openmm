//! EVT quest items and random treasure. The map scripts select either a fixed ID
//! or one category and one RNDITEMS treasure level.
use super::{FLAGS, ITEM_SIZE, SaveCharacter, Stock};
use crate::{Assets, assets::items::ItemInfo};
#[test]
#[ignore = "uses the installed item pictures and treasure tables"]
fn reward_roundtrip_and_random_category() {
    let Some(a) = crate::test_lod() else { return };
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    assert!(c.receive_item(&a, 475));
    let mut saved = SaveCharacter::parse(&c.to_bytes());
    assert!(saved.pack_item(0).unwrap().identified());
    assert!(saved.surrender(475));
    assert!(!saved.surrender(475));
    assert_eq!(saved.item_ids().count(), 0);
    let weights = a.lod().item_weights(2).unwrap();
    let first = weights.iter().find(|(id, _)| *id == 120).unwrap().1 as usize;
    assert_eq!(treasure(&a, 2, 40, |_| first), Some(120));
    assert_eq!(treasure(&a, 2, 40, |_| first + 1), Some(121));
    let id = treasure(&a, 5, 23, |_| 0).unwrap();
    assert_eq!(
        a.data().items_table.as_ref().unwrap().get(id).unwrap().skill_group,
        "Sword"
    );
}
impl SaveCharacter {
    pub fn receive_item(&mut self, a: &Assets, id: u16) -> bool {
        self.receive(a, id, true)
    }

    /// Random monster drops need appraisal unless their difficulty is zero.
    pub fn receive_loot(&mut self, a: &Assets, id: u16) -> bool {
        self.receive(a, id, false)
    }

    fn receive(&mut self, a: &Assets, id: u16, known: bool) -> bool {
        if id == 0 {
            return false;
        }
        let Some(info) = a.data().items_table.as_ref().and_then(|db| db.get(id)) else {
            return false;
        };
        let Some(icon) = a.lod().item_icon(&info.pic_file) else {
            return false;
        };
        let mut record = [0; ITEM_SIZE];
        record[..2].copy_from_slice(&id.to_le_bytes());
        record[FLAGS] = u8::from(known || info.id_rep_st == 0);
        self.insert_item(&record, Stock::footprint(icon.width(), icon.height()))
            .is_some()
    }
}
/// Jump table 0x44882b switches between equipment class and skill group.
fn accepts(info: &ItemInfo, kind: u8) -> bool {
    let matches = |s| info.equip_stat.eq_ignore_ascii_case(s);
    match kind {
        0 => true,
        20 => matches("Weapon") || matches("Weapon1or2"),
        21 => matches("Armor"),
        22..=33 => info.skill_group.eq_ignore_ascii_case(
            [
                "Misc", "Sword", "Dagger", "Axe", "Spear", "Bow", "Mace", "Club", "Staff", "Leather", "Chain", "Plate",
            ][usize::from(kind - 22)],
        ),
        34..=43 => matches(
            [
                "Shield",
                "Helm",
                "Belt",
                "Cloak",
                "Gauntlets",
                "Boots",
                "Ring",
                "Amulet",
                "WeaponW",
                "Sscroll",
            ][usize::from(kind - 34)],
        ),
        _ => false,
    }
}
pub fn treasure(a: &Assets, level: u8, kind: u8, mut roll: impl FnMut(usize) -> usize) -> Option<u16> {
    let db = a.data().items_table.as_ref()?;
    let items = a.lod().item_weights(level)?;
    let candidates = items
        .into_iter()
        .filter(|(id, _)| db.get(*id).is_some_and(|info| accepts(info, kind)));
    let total = candidates.clone().map(|(_, w)| usize::from(w)).sum::<usize>();
    if total == 0 {
        return None;
    }
    // Category selection at 0x448A58 accepts the first cumulative weight
    // greater than or equal to rand() % total (including the zero draw).
    let mut selected = roll(total);
    for (id, w) in candidates {
        if selected < usize::from(w) || (kind != 0 && selected == usize::from(w)) {
            return Some(id);
        }
        selected -= usize::from(w);
    }
    None
}

impl super::SaveParty {
    /// 0x43fe7a scores stones, gems and clovers held by all four members.
    pub fn circus_prize(&self) -> i32 {
        self.characters
            .iter()
            .flat_map(|c| c.item_ids())
            .map(|id| match id {
                470 => 1,
                471 => 3,
                477 => 5,
                _ => 0,
            })
            .sum()
    }
}
