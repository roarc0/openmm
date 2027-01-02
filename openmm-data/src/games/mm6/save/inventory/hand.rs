//! The held item is one 28-byte record outside every pack and doll. Picking up
//! clears its source, so a record never exists in two places.
use super::{
    equipment::{Failure, InspectedItem, Location, Slot},
    *,
};
use crate::assets::items::ItemsTable;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{character::CHARACTER_SIZE, party::PARTY_BIN_SIZE};

    // Number, icon, name, value, equip stat and skill group.
    const ITEMS_TXT: &str = "\n\n\
        2\ticon\tSword\t1\tWeapon\tSword\t0\t0\t0\t6\n\
        3\ticon\tGreatsword\t1\tWeapon2\tSword\t0\t0\t0\t6\n\
        4\ticon\tShield\t1\tShield\tShield\t0\t0\t0\t6\n\
        5\ticon\tRing\t1\tRing\tMisc\t0\t0\t0\t6";

    fn party(items: &[u16]) -> SaveParty {
        let mut p = SaveParty::parse(&[0; PARTY_BIN_SIZE]);
        p.characters[0] = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        p.characters[0].skills[1] = 1;
        p.characters[0].skills[8] = 1;
        for &id in items {
            let mut r = [0; ITEM_SIZE];
            r[..2].copy_from_slice(&id.to_le_bytes());
            r[8] = id as u8 + 40;
            p.characters[0].insert_item(&r, (1, 1)).unwrap();
        }
        p
    }
    fn db() -> ItemsTable {
        ItemsTable::parse(ITEMS_TXT).unwrap()
    }

    #[test]
    fn picked_up_record_leaves_its_pack_and_survives_a_save() {
        let mut p = party(&[2, 3]);
        assert_eq!(p.pick_up(0, Location::Pack(0)).map(|i| i.id), Some(2));
        assert!(p.characters[0].pack_item(0).is_none());
        assert_eq!(p.item_ids().filter(|&id| id == 2).count(), 1);
        // A full hand cannot take another.
        assert_eq!(p.pick_up(0, Location::Pack(1)), None);
        let mut p = SaveParty::parse(&p.to_bytes());
        assert_eq!(p.inspect_cursor().unwrap().bytes[8], 42);
        assert!(p.put_down(1, 20, (1, 1)));
        assert_eq!(p.cursor_item(), None);
        assert_eq!(p.characters[1].pack_item(20).unwrap().id, 2);
    }

    #[test]
    fn putting_down_on_an_item_swaps_and_a_full_pack_changes_nothing() {
        let mut p = party(&[2, 3]);
        p.pick_up(0, Location::Pack(0)).unwrap();
        assert!(p.put_down(0, 1, (1, 1)));
        assert_eq!(p.cursor_item(), Some(3));
        assert_eq!(p.characters[0].pack_item(1).unwrap().id, 2);
        // No room at the clicked cell: 0x420633 falls back to the first free one.
        assert!(p.put_down(0, 13, (2, 1)));
        assert_eq!(p.characters[0].pack_item(2).unwrap().id, 3);
        p.pick_up(0, Location::Pack(1)).unwrap();
        let before = p.to_bytes();
        assert!(!p.put_down(0, 2, (15, 1)));
        assert!(!p.put_down(0, SaveCharacter::PACK_CELLS, (1, 1)));
        assert_eq!(p.to_bytes(), before);
    }

    #[test]
    fn worn_gear_changes_places_with_the_hand() {
        let (mut p, db) = (party(&[2, 2, 3, 4]), db());
        p.pick_up(0, Location::Pack(0)).unwrap();
        assert_eq!(p.wear_held(0, &db, None), Ok(Slot::MainHand));
        assert_eq!(p.cursor_item(), None);
        p.pick_up(0, Location::Pack(3)).unwrap();
        assert_eq!(p.wear_held(0, &db, None), Ok(Slot::OffHand));
        // 0x45A6DB refuses a two-handed weapon while both hands are full.
        p.pick_up(0, Location::Pack(2)).unwrap();
        let before = p.to_bytes();
        assert_eq!(p.wear_held(0, &db, None), Err(Failure::Occupied));
        assert_eq!(p.to_bytes(), before);
        assert!(p.put_down(0, 2, (1, 1)));
        let sword = p.pick_up(0, Location::Worn(Slot::MainHand)).unwrap();
        assert_eq!((sword.id, sword.bytes[24]), (2, 0));
        assert!(p.put_down(0, 0, (1, 1)));
        // With only a shield it takes both hands and the shield comes off.
        p.pick_up(0, Location::Pack(2)).unwrap();
        assert_eq!(p.wear_held(0, &db, None), Ok(Slot::MainHand));
        assert_eq!(p.cursor_item(), Some(4));
        // The shield in turn displaces the two-handed weapon.
        assert_eq!(p.wear_held(0, &db, None), Ok(Slot::OffHand));
        assert_eq!(p.cursor_item(), Some(3));
        assert_eq!(p.characters[0].equipped(Slot::MainHand), None);
        p.characters[0].skills[1] = 0;
        assert_eq!(p.wear_held(0, &db, None), Err(Failure::Skill));
        assert_eq!(p.cursor_item(), Some(3));
    }

    #[test]
    fn seventh_ring_replaces_the_last() {
        let (mut p, db) = (party(&[5; 7]), db());
        for cell in 0..7 {
            p.pick_up(0, Location::Pack(cell)).unwrap();
            let slot = Slot::RINGS[cell.min(5)];
            assert_eq!(p.wear_held(0, &db, None), Ok(slot));
            assert_eq!(p.cursor_item().is_some(), cell == 6);
        }
    }
}

impl SaveParty {
    fn hold(&mut self, record: &[u8; ITEM_SIZE]) {
        self.raw[CURSOR..CURSOR + ITEM_SIZE].copy_from_slice(record);
    }

    /// MM6 0x42067C takes a pack item and 0x45A84D a worn one.
    pub fn pick_up(&mut self, member: usize, from: Location) -> Option<InspectedItem> {
        if self.cursor_item().is_some() {
            return None;
        }
        let item = self.characters.get_mut(member)?.detach(from)?;
        self.hold(&item.bytes);
        Some(item)
    }

    /// MM6 0x4204D8. An item under the pointer comes to the hand. When the held
    /// one does not fit there it goes to the first free place instead.
    pub fn put_down(&mut self, member: usize, cell: usize, size: (usize, usize)) -> bool {
        let (Some(held), Some(c)) = (self.inspect_cursor(), self.characters.get(member)) else {
            return false;
        };
        if cell >= SaveCharacter::PACK_CELLS {
            return false;
        }
        let mut next = c.clone();
        let under = next.pack_item_at(cell);
        let lifted = under.and_then(|item| next.detach(Location::Pack(item.cell)));
        if next
            .insert_at(under.map_or(cell, |item| item.cell), &held.bytes, size)
            .or_else(|| next.insert_item(&held.bytes, size))
            .is_none()
        {
            return false;
        }
        self.characters[member] = next;
        self.replace_held(held, lifted);
        true
    }

    /// MM6 0x459FF0. Whatever the item displaces comes to the hand.
    pub fn wear_held(&mut self, member: usize, db: &ItemsTable, preferred: Option<Slot>) -> Result<Slot, Failure> {
        let held = self.inspect_cursor().ok_or(Failure::Invalid)?;
        let c = self.characters.get(member).ok_or(Failure::Invalid)?;
        let (slot, displaced) = c.fitting(held, db, preferred)?;
        let mut next = c.clone();
        let old = displaced.and_then(|s| next.detach(Location::Worn(s)));
        next.attach(held, slot).ok_or(Failure::Occupied)?;
        self.characters[member] = next;
        self.replace_held(held, old);
        Ok(slot)
    }

    fn replace_held(&mut self, held: InspectedItem, next: Option<InspectedItem>) {
        match next {
            Some(item) => self.hold(&item.bytes),
            None => {
                self.surrender_cursor_item(held.id);
            }
        }
    }

    /// Spend the held item only while it is still the one that was used.
    pub fn consume_held(&mut self, item: InspectedItem) -> bool {
        self.inspect_cursor() == Some(item) && self.surrender_cursor_item(item.id)
    }
}
