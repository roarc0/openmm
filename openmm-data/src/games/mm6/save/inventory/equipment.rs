//! EquippedItems is a second set of one-based links into the same item table as the grid.
mod bonuses;
pub use bonuses::GearBonuses;
pub mod disarm;
pub mod gear_attack;
mod school;
mod strike;
pub use strike::WeaponDamage;
mod wounds;

/// Effective ranks from followers. These never affect training or recovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombatSkills {
    pub(crate) weapon: i32,
    pub(crate) armor: i32,
}

impl crate::save::party::SaveParty {
    /// VI 0x483930 applies each profession once before mastery.
    pub fn combat_skills(&self, npcs: &[crate::save::npc::SavedNpc]) -> CombatSkills {
        let has = |job| i32::from(self.has_profession(npcs, job));
        let armor = 2 * has(46);
        CombatSkills {
            weapon: 2 * has(15) + 3 * has(16) + armor,
            armor,
        }
    }
}
use super::*;
use crate::assets::items::{ItemInfo, ItemsTable};

#[cfg(test)]
mod tests {
    use super::*;
    fn character(id: u16) -> SaveCharacter {
        let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
        let mut bytes = [0; ITEM_SIZE];
        bytes[..2].copy_from_slice(&id.to_le_bytes());
        bytes[8] = 42;
        c.insert_item(&bytes, (2, 2)).unwrap();
        c
    }
    #[test]
    fn inspection_follows_the_record_from_pack_to_equipment_without_mutating_it() {
        let mut c = character(2);
        let loc = Location::Pack(0);
        c.raw[ITEMS + FLAGS] = 3;
        let before = c.to_bytes();
        let item = c.inspect_item(loc).unwrap();
        assert_eq!(item.id, 2);
        assert!(item.identified() && item.broken());
        assert_eq!(c.to_bytes(), before);
        c.clear_anchor(0);
        c.raw[Slot::MainHand.offset()] = 1;
        assert_eq!(c.inspect_item(Location::Worn(Slot::MainHand)), Some(item));
        assert_eq!(c.inspect_item(loc), None);
    }
    #[test]
    fn move_is_atomic_and_roundtrips_links() {
        let mut c = character(66);
        let before = c.to_bytes();
        assert!(!c.place(Location::Pack(0), 13, (2, 2)));
        assert_eq!(before, c.to_bytes());
        assert!(c.place(Location::Pack(0), 1, (2, 2)));
        assert_eq!((c.cell(0), c.cell(1), c.cell(16)), (0, 1, -2));
        assert!(c.place(Location::Pack(1), 1, (2, 2)));
        assert!(!c.place(Location::Pack(1), usize::MAX, (1, 1)));
    }
    #[test]
    #[ignore = "requires installed MM6 items"]
    fn native_gear_and_books() {
        let Some(assets) = crate::assets::test_lod() else {
            return;
        };
        let db = assets.data().items_table.as_ref().unwrap();
        assert_eq!(db.get(1).unwrap().equip_x, 499);
        assert_eq!(db.get(115).unwrap().equip_y, 289);
        let mut c = character(66);
        let item = c.pack_item(0).unwrap();
        assert_eq!(c.equip(item, db, None), Err(Failure::Skill));
        c.skills[9] = 1;
        assert_eq!(c.equip(item, db, None), Ok(Slot::Armor));
        assert!(c.pack_item(0).is_none());
        let mut c = SaveCharacter::parse(&c.to_bytes());
        assert_eq!(c.equipped(Slot::Armor), Some(66));
        assert_eq!(c.raw[0x1434], 1);
        assert_eq!(c.raw[ITEMS + 24], 4);
        assert!(!c.place(Location::Worn(Slot::Armor), 125, (2, 2)));
        assert!(c.place(Location::Worn(Slot::Armor), 28, (2, 2)));
        assert_eq!(c.raw[ITEMS + 24], 0);
        assert_eq!(c.raw[ITEMS + 8], 42);
        assert!(c.equipped(Slot::Armor).is_none());
        let mut c = character(11);
        let item = c.pack_item(0).unwrap();
        c.skills[1] = 0x44;
        assert_eq!(c.equip(item, db, Some(Slot::OffHand)), Err(Failure::Skill));
        c.skills[1] = 0x88;
        c.equip(item, db, Some(Slot::OffHand)).unwrap();
        assert_eq!(c.equipped(Slot::OffHand), Some(11));
        let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        party.characters[0] = character(115);
        let c = &mut party.characters[0];
        c.equip(c.pack_item(0).unwrap(), db, None).unwrap();
        let mut replacement = [0; ITEM_SIZE];
        replacement[0] = 119;
        c.insert_item(&replacement, (2, 2)).unwrap();
        assert_eq!(c.equip(c.pack_item(0).unwrap(), db, None), Err(Failure::Occupied));
        party.pick_up(0, Location::Pack(0)).unwrap();
        assert_eq!(party.wear_held(0, db, None), Ok(Slot::Boots));
        assert_eq!(party.characters[0].equipped(Slot::Boots), Some(119));
        assert_eq!(party.cursor_item(), Some(115));
        let mut c = character(305);
        let book = c.pack_item(0).unwrap();
        assert_eq!(c.read_book(book, db), Err(Failure::Skill));
        c.skills[12] = 1;
        assert_eq!(c.read_book(book, db), Ok(6));
        assert!(c.knows_spell(6));
        assert_eq!(c.cell(15), 0);
        assert_eq!(c.read_book(book, db), Err(Failure::Invalid));
        let mut c = character(398);
        c.skills[20] = 1;
        assert_eq!(c.read_book(c.pack_item(0).unwrap(), db), Ok(99));
        let mut c = character(300);
        c.skills[12] = 1;
        c.initialize_spells();
        assert_eq!(c.read_book(c.pack_item(0).unwrap(), db), Err(Failure::Known));
        assert!(c.pack_item(0).is_some());
        let mut c = character(121);
        assert_eq!(c.equip(c.pack_item(0).unwrap(), db, Some(Slot::Ring6)), Ok(Slot::Ring6));
        assert_eq!(c.equipped(Slot::Ring6), Some(121));
    }
}

const EQUIPPED: usize = 0x1428;
const BODY_LOCATION: usize = 24;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Slot {
    OffHand,
    MainHand,
    Bow,
    Armor,
    Helm,
    Belt,
    Cloak,
    Gloves,
    Boots,
    Amulet,
    Ring1,
    Ring2,
    Ring3,
    Ring4,
    Ring5,
    Ring6,
}
impl Slot {
    pub const RINGS: [Slot; 6] = [
        Self::Ring1,
        Self::Ring2,
        Self::Ring3,
        Self::Ring4,
        Self::Ring5,
        Self::Ring6,
    ];
    pub const ALL: [Slot; 16] = [
        Self::OffHand,
        Self::MainHand,
        Self::Bow,
        Self::Armor,
        Self::Helm,
        Self::Belt,
        Self::Cloak,
        Self::Gloves,
        Self::Boots,
        Self::Amulet,
        Self::Ring1,
        Self::Ring2,
        Self::Ring3,
        Self::Ring4,
        Self::Ring5,
        Self::Ring6,
    ];
    fn offset(self) -> usize {
        EQUIPPED + self as usize * 4
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Pack(usize),
    Worn(Slot),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    Skill,
    Occupied,
    Known,
    Broken,
}

/// Snapshot of a single item instance. Equipment and backpack links share these records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InspectedItem {
    pub id: u16,
    pub(super) bytes: [u8; ITEM_SIZE],
}

impl InspectedItem {
    pub fn identified(self) -> bool {
        self.bytes[FLAGS] & 1 != 0
    }
    pub fn broken(self) -> bool {
        self.bytes[FLAGS] & 2 != 0
    }
    pub fn charges(self) -> u32 {
        u32::from_le_bytes(self.bytes[16..20].try_into().unwrap())
    }
}

impl ItemInfo {
    pub fn display_name(&self, identified: bool) -> &str {
        if identified || self.not_identified_name.is_empty() {
            &self.name
        } else {
            &self.not_identified_name
        }
    }

    fn gear_skill(&self) -> Option<usize> {
        const SKILLS: [&str; 12] = [
            "Staff", "Sword", "Dagger", "Axe", "Spear", "Bow", "Mace", "Blaster", "Shield", "Leather", "Chain", "Plate",
        ];
        SKILLS.iter().position(|s| self.skill_group.eq_ignore_ascii_case(s))
    }
    pub fn book_spell(&self) -> Option<usize> {
        const FIRST: u16 = 300;
        let id = usize::from(self.id.checked_sub(FIRST)?) + 1;
        (self.equip_stat.eq_ignore_ascii_case("book")
            && id <= crate::save::character::PER_SCHOOL * crate::save::character::SCHOOLS)
            .then_some(id)
    }
    pub fn can_dual_wield(&self, c: &SaveCharacter) -> bool {
        self.equip_stat.eq_ignore_ascii_case("weapon")
            && ((self.skill_group.eq_ignore_ascii_case("sword") && c.skills[1] & 0x80 != 0)
                || (self.skill_group.eq_ignore_ascii_case("dagger") && c.skills[2] & 0xc0 != 0))
    }
    pub fn wearable(&self) -> bool {
        self.gear_slot().is_some()
    }
    fn gear_slot(&self) -> Option<Slot> {
        Some(match self.equip_stat.to_ascii_lowercase().as_str() {
            "weapon" | "weapon1or2" | "weapon2" | "weaponw" => Slot::MainHand,
            "shield" => Slot::OffHand,
            "missile" => Slot::Bow,
            "armor" => Slot::Armor,
            "helm" => Slot::Helm,
            "belt" => Slot::Belt,
            "cloak" => Slot::Cloak,
            "gauntlets" => Slot::Gloves,
            "boots" => Slot::Boots,
            "amulet" => Slot::Amulet,
            "ring" => Slot::Ring1,
            _ => return None,
        })
    }
}
impl SaveCharacter {
    pub fn inspect_item(&self, location: Location) -> Option<InspectedItem> {
        let record = match location {
            Location::Pack(i) => self.pack_item(i)?.record,
            Location::Worn(slot) => self.link(slot)?,
        };
        let start = ITEMS + record * ITEM_SIZE;
        let bytes = self.raw.get(start..start + ITEM_SIZE)?;
        Some(InspectedItem {
            id: number(bytes)?,
            bytes: bytes.try_into().ok()?,
        })
    }

    pub(super) fn link(&self, slot: Slot) -> Option<usize> {
        let at = slot.offset();
        let index = (u32::from_le_bytes(self.raw[at..at + 4].try_into().ok()?) as usize).checked_sub(1)?;
        (index < ITEM_COUNT).then_some(index)
    }
    fn intact<'a>(&self, slot: Slot, items: &'a ItemsTable) -> Option<&'a ItemInfo> {
        let at = ITEMS + self.link(slot)? * ITEM_SIZE;
        if self.raw[at + FLAGS] & 2 != 0 {
            return None;
        }
        items.get(self.equipped(slot)?)
    }
    /// MM6.exe 0x47d5a0 scans the 16 equipped links and stops at the
    /// first unbroken item with the requested special enchantment.
    fn has_worn_special(&self, special: u32) -> bool {
        Slot::ALL.into_iter().any(|slot| {
            self.inspect_item(Location::Worn(slot))
                .is_some_and(|item| !item.broken() && item.bytes[12..16] == special.to_le_bytes())
        })
    }

    pub fn equipped(&self, slot: Slot) -> Option<u16> {
        number(&self.raw[ITEMS + self.link(slot)? * ITEM_SIZE..])
    }
    fn clear_anchor(&mut self, cell: usize) {
        for i in 0..Self::PACK_CELLS {
            if i == cell || self.cell(i) == -(cell as i32 + 1) {
                let at = GRID + i * 4;
                self.raw[at..at + 4].fill(0);
            }
        }
    }
    pub fn place(&mut self, from: Location, to: usize, (w, h): (usize, usize)) -> bool {
        if to >= Self::PACK_CELLS || w == 0 || h == 0 || w > COLS - to % COLS || h > ROWS - to / COLS {
            return false;
        }
        let record = match from {
            Location::Pack(i) => self.pack_item(i).map(|p| p.record),
            Location::Worn(slot) => self.link(slot),
        };
        let Some(record) = record else { return false };
        let cells = || (0..h).flat_map(|y| (0..w).map(move |x| to + y * COLS + x));
        if cells()
            .any(|i| self.cell(i) != 0 && !matches!(from,Location::Pack(old) if i==old||self.cell(i)==-(old as i32+1)))
        {
            return false;
        }
        match from {
            Location::Pack(i) => self.clear_anchor(i),
            Location::Worn(slot) => {
                self.raw[slot.offset()..slot.offset() + 4].fill(0);
                self.raw[ITEMS + record * ITEM_SIZE + BODY_LOCATION] = 0;
            }
        }
        for i in cells() {
            let v = if i == to { record as i32 + 1 } else { -(to as i32 + 1) };
            self.raw[GRID + i * 4..GRID + i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        true
    }
    /// Resolve where an item goes and which worn item must come off for it.
    pub(super) fn fitting(
        &self,
        item: InspectedItem,
        db: &ItemsTable,
        preferred: Option<Slot>,
    ) -> Result<(Slot, Option<Slot>), Failure> {
        let info = db.get(item.id).ok_or(Failure::Invalid)?;
        let mut slot = info.gear_slot().ok_or(Failure::Invalid)?;
        if item.broken() {
            return Err(Failure::Broken);
        }
        if let Some(i) = info.gear_skill()
            && self.skills[i] == 0
        {
            return Err(Failure::Skill);
        }
        let worn = |s| self.link(s).is_some();
        let both = |i: &ItemInfo| i.equip_stat.eq_ignore_ascii_case("weapon2");
        let two_handed = self
            .equipped(Slot::MainHand)
            .and_then(|id| db.get(id))
            .is_some_and(both);
        if slot == Slot::MainHand && preferred == Some(Slot::OffHand) {
            if !info.can_dual_wield(self) {
                return Err(Failure::Skill);
            }
            // 0x45A4C5 replaces a two-handed weapon instead.
            if !two_handed {
                slot = Slot::OffHand;
            }
        }
        if slot == Slot::Ring1 {
            slot = preferred
                .filter(|s| Slot::RINGS.contains(s))
                .or_else(|| Slot::RINGS.into_iter().find(|&s| !worn(s)))
                // 0x45A1A7 swaps the sixth ring once every finger is taken.
                .unwrap_or(Slot::Ring6);
        }
        let displaced = if both(info) && worn(Slot::OffHand) {
            if worn(Slot::MainHand) {
                return Err(Failure::Occupied);
            }
            Slot::OffHand
        } else if slot == Slot::OffHand && two_handed {
            Slot::MainHand
        } else {
            slot
        };
        Ok((slot, Some(displaced).filter(|&s| worn(s))))
    }

    /// Remove an item with its grid or equipment links.
    pub(super) fn detach(&mut self, from: Location) -> Option<InspectedItem> {
        let mut item = self.inspect_item(from)?;
        item.bytes[BODY_LOCATION] = 0;
        match from {
            Location::Pack(cell) => self.consume(self.pack_item(cell)?),
            Location::Worn(slot) => {
                let at = ITEMS + self.link(slot)? * ITEM_SIZE;
                self.raw[at..at + ITEM_SIZE].fill(0);
                self.raw[slot.offset()..slot.offset() + 4].fill(0);
            }
        }
        Some(item)
    }

    pub(super) fn attach(&mut self, item: InspectedItem, slot: Slot) -> Option<()> {
        let record = self.free_record()?;
        let at = ITEMS + record * ITEM_SIZE;
        self.raw[at..at + ITEM_SIZE].copy_from_slice(&item.bytes);
        self.link_slot(slot, record);
        Some(())
    }

    fn link_slot(&mut self, slot: Slot, record: usize) {
        self.raw[slot.offset()..slot.offset() + 4].copy_from_slice(&(record as u32 + 1).to_le_bytes());
        self.raw[ITEMS + record * ITEM_SIZE + BODY_LOCATION] = slot as u8 + 1;
    }

    /// Wear a pack item in a free slot. Replacing worn gear goes through the
    /// hand, see `SaveParty::wear_held`.
    pub fn equip(&mut self, item: PackItem, db: &ItemsTable, preferred: Option<Slot>) -> Result<Slot, Failure> {
        if self.pack_item(item.cell) != Some(item) {
            return Err(Failure::Invalid);
        }
        let inspected = self.inspect_item(Location::Pack(item.cell)).ok_or(Failure::Invalid)?;
        let (slot, displaced) = self.fitting(inspected, db, preferred)?;
        if displaced.is_some() || preferred.is_some_and(|p| p != slot) {
            return Err(Failure::Occupied);
        }
        self.clear_anchor(item.cell);
        self.link_slot(slot, item.record);
        Ok(slot)
    }
    pub fn read_book(&mut self, item: PackItem, db: &ItemsTable) -> Result<usize, Failure> {
        if self.pack_item(item.cell) != Some(item) {
            return Err(Failure::Invalid);
        }
        let book = self.inspect_item(Location::Pack(item.cell)).ok_or(Failure::Invalid)?;
        let id = self.learn_from_book(book, db)?;
        self.consume(item);
        Ok(id)
    }
    pub fn learn_from_book(&mut self, item: InspectedItem, db: &ItemsTable) -> Result<usize, Failure> {
        let id = db.get(item.id).and_then(ItemInfo::book_spell).ok_or(Failure::Invalid)?;
        if item.broken() {
            return Err(Failure::Broken);
        }
        if self.knows_spell(id) {
            return Err(Failure::Known);
        }
        if self.school_skill((id - 1) / crate::save::character::PER_SCHOOL) == 0 {
            return Err(Failure::Skill);
        }
        self.learn_spell(id);
        Ok(id)
    }
}

impl SaveCharacter {
    pub(super) fn consume(&mut self, item: PackItem) {
        let at = ITEMS + item.record * ITEM_SIZE;
        self.raw[at..at + ITEM_SIZE].fill(0);
        self.clear_anchor(item.cell);
    }
}

impl SaveCharacter {
    /// Drop a single quest object from its owner, cleaning grid or equipment links.
    pub fn surrender(&mut self, id: u16) -> bool {
        if let Some(item) = (0..Self::PACK_CELLS)
            .filter_map(|cell| self.pack_item(cell))
            .find(|p| p.id == id)
        {
            self.consume(item);
            return true;
        }
        for s in Slot::ALL {
            if self.equipped(s) == Some(id)
                && let Some(record) = self.link(s)
            {
                self.raw[s.offset()..s.offset() + 4].fill(0);
                self.raw[ITEMS + record * ITEM_SIZE..][..ITEM_SIZE].fill(0);
                return true;
            }
        }
        false
    }
}
