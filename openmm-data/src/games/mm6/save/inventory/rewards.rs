//! EVT quest items and random treasure. The map scripts select either a fixed ID
//! or one category and one RNDITEMS treasure level.
use super::{FLAGS, ITEM_SIZE, SaveCharacter, Stock, equipment::Failure};
use crate::{Assets, assets::items::ItemInfo};
#[test]
#[ignore = "uses the installed item pictures and treasure tables"]
fn reward_roundtrip_and_random_category() {
    let a = crate::test_lod().expect("installed MM6 archives");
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
/// Older OpenMM checkpoints store only an ID on an uncollected corpse.
/// Retain that shape for fixed drops. Generated drops include all modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LootItem {
    Fixed(u16),
    Generated([u8; ITEM_SIZE]),
}

impl LootItem {
    pub fn id(self) -> u16 {
        match self {
            Self::Fixed(id) => id,
            Self::Generated(record) => super::number(&record).unwrap_or_default(),
        }
    }
}

fn plain(id: u16) -> [u8; ITEM_SIZE] {
    let mut record = [0; ITEM_SIZE];
    record[..2].copy_from_slice(&id.to_le_bytes());
    record
}

fn identified(id: u16) -> [u8; ITEM_SIZE] {
    let mut record = plain(id);
    record[FLAGS] = 1;
    record
}

impl SaveCharacter {
    pub fn receive_item(&mut self, a: &Assets, id: u16) -> bool {
        self.receive_loot(a, LootItem::Generated(identified(id)))
    }

    pub fn receive_loot(&mut self, a: &Assets, item: LootItem) -> bool {
        let id = item.id();
        if id == 0 {
            return false;
        }
        let Some(info) = a.data().items_table.as_ref().and_then(|db| db.get(id)) else {
            return false;
        };
        let Some(icon) = a.lod().item_icon(&info.pic_file) else {
            return false;
        };
        let record = match item {
            LootItem::Fixed(id) => {
                let mut record = plain(id);
                record[FLAGS] = u8::from(info.id_rep_st == 0);
                record
            }
            LootItem::Generated(record) => record,
        };
        self.insert_item(&record, Stock::footprint(icon.width(), icon.height()))
            .is_some()
    }
}

/// MM6.exe 0x448b40–0x448d26 builds the same record for merchants and
/// unrestricted treasure. Shops always identify their stock.
pub(super) fn generate(
    a: &Assets,
    id: u16,
    level: u8,
    roll: &mut impl FnMut(usize) -> usize,
) -> Option<[u8; ITEM_SIZE]> {
    let info = a.data().items_table.as_ref()?.get(id)?;
    let mut record = plain(id);
    record[FLAGS] = u8::from(info.id_rep_st == 0);
    if info.equip_stat.eq_ignore_ascii_case("WeaponW") {
        let charges = info.mod2.checked_add(roll(6) as i32)?;
        record[16..20].copy_from_slice(&charges.to_le_bytes());
    } else if level > 1 && id <= 134 {
        super::magic::roll_treasure_bonus(&mut record, a, info, level, roll)?;
    }
    Some(record)
}

// One byte per artifact in party.bin, beginning at Party + 0x15B.
const FOUND: std::ops::Range<usize> = 0x15b..0x15b + 30;

impl super::SaveParty {
    /// 0x448a97–0x448af7: roll a single candidate. Duplicates fall through
    /// to regular treasure even when other artifacts are still available.
    fn artifact(&mut self, level: u8, kind: u8, roll: &mut impl FnMut(usize) -> usize) -> Option<u16> {
        if level != 6 || kind != 0 {
            return None;
        }
        let history = &mut self.raw[FOUND];
        let slot = roll(history.len());
        if roll(100) >= 5 || history[slot] != 0 || history.iter().filter(|&&v| v != 0).count() >= 13 {
            return None;
        }
        history[slot] = 1;
        Some(400 + slot as u16)
    }

    /// The chest or corpse owns the roll immediately, even if all packs are full.
    pub(crate) fn roll_treasure(
        &mut self,
        a: &Assets,
        level: u8,
        kind: u8,
        roll: &mut impl FnMut(usize) -> usize,
    ) -> Option<[u8; ITEM_SIZE]> {
        if let Some(id) = self.artifact(level, kind, roll) {
            return Some(plain(id));
        }
        let id = treasure(a, level, kind, &mut *roll)?;
        generate(a, id, level, roll)
    }

    pub fn give_item(&mut self, a: &Assets, active: usize, id: u16) -> bool {
        self.hold_reward(a, active, identified(id), |_| false).is_ok()
    }

    pub fn give_treasure(
        &mut self,
        a: &Assets,
        active: usize,
        level: u8,
        kind: u8,
        roll: impl FnMut(usize) -> usize,
    ) -> Result<u16, Failure> {
        self.give_reward(a, active, 0, Some((level, kind)), roll, |_| false)
    }

    /// 0x487750 empties the hand before replacing it. 0x41FEB3 tries the
    /// active member first, then the roster in order before throwing the item.
    fn hold_reward(
        &mut self,
        a: &Assets,
        active: usize,
        record: [u8; ITEM_SIZE],
        drop: impl FnOnce(LootItem) -> bool,
    ) -> Result<u16, Failure> {
        let id = super::number(&record).ok_or(Failure::Invalid)?;
        a.data()
            .items_table
            .as_ref()
            .and_then(|db| db.get(id))
            .ok_or(Failure::Invalid)?;
        if let Some(old) = self.cursor_loot()
            && !self.store_cursor_item(a, active)
            && !(0..self.characters.len()).any(|i| i != active && self.store_cursor_item(a, i))
            && !drop(old)
        {
            return Err(Failure::Occupied);
        }
        self.raw[super::CURSOR..super::CURSOR + ITEM_SIZE].copy_from_slice(&record);
        if (400..430).contains(&id) {
            self.raw[FOUND.start + usize::from(id - 400)] = 1;
        }
        Ok(id)
    }

    /// Add/Set give identified items. GiveItem rolls first, then optionally
    /// replaces only the item number (0x43E055).
    pub fn give_reward(
        &mut self,
        a: &Assets,
        active: usize,
        id: u16,
        treasure: Option<(u8, u8)>,
        mut roll: impl FnMut(usize) -> usize,
        drop: impl FnOnce(LootItem) -> bool,
    ) -> Result<u16, Failure> {
        let Some((level, kind)) = treasure else {
            return self.hold_reward(a, active, identified(id), drop);
        };
        let history: [u8; 30] = self.raw[FOUND].try_into().unwrap();
        let mut record = self.roll_treasure(a, level, kind, &mut roll).ok_or(Failure::Invalid)?;
        if id != 0 {
            record[..2].copy_from_slice(&id.to_le_bytes());
        }
        let result = self.hold_reward(a, active, record, drop);
        if result.is_err() {
            self.raw[FOUND].copy_from_slice(&history);
        }
        result
    }
}
/// Jump table 0x44882b switches between equipment class and skill group.
pub fn accepts(info: &ItemInfo, kind: u8) -> bool {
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
    if total == 0 && kind == 0 {
        return None;
    }
    // 0x448A2B skips the RNG for an empty category. A zero draw takes
    // the first eligible item even when RNDITEMS gives it zero weight.
    let selected = if total == 0 { 0 } else { roll(total) };
    if selected == 0 {
        return if kind == 0 {
            Some(1)
        } else {
            db.items
                .iter()
                .filter(|i| i.id < 400 && accepts(i, kind))
                .map(|i| i.id)
                .min()
        };
    }
    select_weighted(candidates, selected)
}

/// Positive draws stop at the inclusive boundary for both category
/// (0x448A58) and unrestricted (0x448B2F) rolls.
pub fn select_weighted(candidates: impl IntoIterator<Item = (u16, u16)>, mut selected: usize) -> Option<u16> {
    for (id, w) in candidates {
        if selected <= usize::from(w) {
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

#[test]
fn random_artifacts_use_native_history_and_respect_the_cap() {
    let mut party = super::SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    assert_eq!(party.artifact(5, 0, &mut |_| panic!()), None);
    assert_eq!(party.artifact(6, 40, &mut |_| panic!()), None);
    assert_eq!(party.artifact(6, 0, &mut |_| 5), None);
    for slot in 0..13 {
        let mut roll = |n| if n == 30 { slot } else { 4 };
        assert_eq!(party.artifact(6, 0, &mut roll), Some(400 + slot as u16));
        party = super::SaveParty::parse(&party.to_bytes());
        assert_eq!(party.to_bytes()[0x15b + slot], 1);
        assert_eq!(party.artifact(6, 0, &mut roll), None);
    }
    assert_eq!(party.artifact(6, 0, &mut |n| if n == 30 { 29 } else { 0 }), None);
    party.start_campaign();
    assert_eq!(party.artifact(6, 0, &mut |n| if n == 30 { 29 } else { 0 }), Some(429));
}

#[test]
#[ignore = "uses the installed treasure and item tables"]
fn scripted_artifact_waits_for_inventory_space() {
    let a = crate::test_lod().expect("installed MM6 archives");
    let mut party = super::SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let empty = party.characters[2].clone();
    for c in &mut party.characters {
        c.raw[super::GRID..super::GRID + super::COLS * super::ROWS * 4].fill(1);
    }
    assert!(party.give_item(&a, 1, 489));
    assert!(!party.store_cursor_item(&a, 1));
    assert_eq!(party.give_treasure(&a, 1, 6, 0, |_| 0), Err(Failure::Occupied));
    assert_eq!(party.cursor_item(), Some(489));
    assert_eq!(party.raw[FOUND.start], 0);
    party.characters[2] = empty;
    assert_eq!(party.give_treasure(&a, 1, 6, 0, |_| 0), Ok(400));
    assert_eq!(party.raw[FOUND.start], 1);
    assert_eq!(party.characters[2].pack_item(0).unwrap().id, 489);
    assert_eq!(party.cursor_item(), Some(400));

    party.characters[2].raw[super::GRID..super::GRID + super::COLS * super::ROWS * 4].fill(1);
    let mut dropped = None;
    assert_eq!(
        party.give_reward(
            &a,
            1,
            220,
            None,
            |_| unreachable!(),
            |item| {
                dropped = Some(item);
                true
            }
        ),
        Ok(220)
    );
    assert_eq!(dropped, Some(LootItem::Generated(plain(400))));
    assert_eq!(party.cursor_item(), Some(220));
}

#[test]
#[ignore = "uses the installed treasure and item tables"]
fn every_weighted_equipment_type_survives_bonus_rolls() {
    let a = crate::test_lod().expect("installed MM6 archives");
    let db = a.data().items_table.as_ref().unwrap();
    for level in 1..=6 {
        let mut seen = std::collections::BTreeSet::new();
        for (id, _) in a.lod().item_weights(level).unwrap() {
            let item = db.get(id).unwrap();
            if !seen.insert(&item.equip_stat) {
                continue;
            }
            for draw in [0, 20, 50, 70, 90, 99] {
                let record = generate(&a, id, level, &mut |n| draw % n)
                    .unwrap_or_else(|| panic!("missing item {id}, tier {level}, roll {draw}"));
                assert_eq!(super::number(&record), Some(id));
            }
        }
    }
}

#[test]
#[ignore = "installed VI random reward tables"]
fn treasure_keeps_native_zero_draw_and_exact_boundary() {
    let a = crate::test_lod().expect("installed MM6 archives");
    assert_eq!(
        treasure(&a, 1, 41, |_| panic!("empty category should consume no draw")),
        Some(130)
    );
    assert_eq!(treasure(&a, 6, 0, |_| 0), Some(1));
    let (first, weight) = a.lod().item_weights(6).unwrap()[0];
    assert_eq!(treasure(&a, 6, 0, |_| usize::from(weight)), Some(first));
    assert_ne!(treasure(&a, 6, 0, |_| usize::from(weight) + 1), Some(first));
}

#[test]
#[ignore = "installed VI ring, standard and special enchantment tables"]
fn ring_outcomes_keep_their_roll_through_wear_and_reload() {
    use super::equipment::{Location, Slot};
    let a = crate::test_lod().expect("installed MM6 archives");
    let db = a.data().items_table.as_ref().unwrap();
    let mut cases = std::collections::BTreeMap::new();
    for level in 1..=6 {
        let id = treasure(&a, level, 40, |_| 0).unwrap();
        for draw in 0..100 {
            let mut first = Some(draw);
            let record = generate(&a, id, level, &mut |n| first.take().unwrap_or(0) % n).unwrap();
            let kind = (record[4] != 0, record[12] != 0);
            assert_ne!(kind, (true, true));
            cases.entry(kind).or_insert(record);
        }
    }
    assert_eq!(cases.len(), 3);
    for ((standard, special), record) in cases {
        let mut party = super::SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        let c = &mut party.characters[0];
        let before = c.gear_bonuses();
        assert!(c.receive_loot(&a, LootItem::Generated(record)));
        let item = c.inspect_item(Location::Pack(0)).unwrap();
        assert_eq!(item.enchantment(&a).is_some(), standard || special);
        let slot = c.equip(c.pack_item(0).unwrap(), db, Some(Slot::Ring2)).unwrap();
        let worn = c.inspect_item(Location::Worn(slot)).unwrap();
        let bonuses = c.gear_bonuses();
        if standard {
            assert_ne!(bonuses, before);
        }
        let mut saved = super::SaveParty::parse(&party.to_bytes());
        let c = &mut saved.characters[0];
        assert_eq!(c.inspect_item(Location::Worn(slot)), Some(worn));
        assert_eq!(c.gear_bonuses(), bonuses);
        assert!(c.place(Location::Worn(slot), 0, (1, 1)));
        assert_eq!(c.gear_bonuses(), before);
        assert_eq!(c.inspect_item(Location::Pack(0)), Some(item));
    }
}
