//! MM6 party.bin uses the same 28-byte item record for shops and backpacks.
//! Preserve the entire record so modifiers and charges survive a purchase.
pub mod chest;
pub mod equipment;
pub mod ground;
pub mod hand;
mod magic;
mod refill;
pub mod rewards;
pub mod starting;
pub mod use_item;
use super::{character::SaveCharacter, party::SaveParty};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_preserves_the_record_until_the_matching_item_is_taken() {
        let mut bytes = vec![0; super::super::party::PARTY_BIN_SIZE];
        let mut record = [0; ITEM_SIZE];
        record[0] = 23;
        record[8] = 7;
        record[FLAGS] = 1;
        record[27] = 42;
        bytes[CURSOR..CURSOR + ITEM_SIZE].copy_from_slice(&record);
        let mut party = SaveParty::parse(&bytes);
        assert_eq!(party.item_ids().collect::<Vec<_>>(), [23]);
        assert!(!party.surrender_cursor_item(24));
        assert_eq!(party.cursor_loot(), Some(rewards::LootItem::Generated(record)));
        assert!(party.surrender_cursor_item(23));
        assert_eq!(party.cursor_loot(), None);
        assert_eq!(party.item_ids().next(), None);
        assert_eq!(party.to_bytes()[CURSOR + 27], 42);
    }

    #[test]
    fn purchase_moves_one_complete_record_and_reserves_the_footprint() {
        let mut bytes = vec![0; super::super::party::PARTY_BIN_SIZE];
        let offset = STANDARD + ROW_SIZE;
        bytes[offset] = 23;
        bytes[offset + 8] = 7;
        let mut party = SaveParty::parse(&bytes);
        assert!(party.take_stock(1, Stock::Standard, 0, 0, (15, 1)).is_none());
        assert_eq!(party.shop_item(1, Stock::Standard, 0), Some(23));
        assert_eq!(party.take_stock(1, Stock::Standard, 0, 0, (2, 2)), Some(23));
        assert_eq!(party.take_stock(1, Stock::Standard, 0, 0, (2, 2)), None);
        let saved = party.to_bytes();
        let reloaded = SaveParty::parse(&saved);
        assert_eq!(reloaded.characters[0].item_ids().collect::<Vec<_>>(), [23]);
        assert_eq!(reloaded.characters[0].raw[ITEMS + 8], 7);
        assert_eq!(reloaded.characters[0].cell(0), 1);
        assert_eq!(reloaded.characters[0].cell(15), -1);
        assert_eq!(reloaded.characters[0].pack_item_at(15).unwrap().cell, 0);
        assert!(reloaded.characters[0].pack_item(15).is_none());
        assert!(reloaded.characters[0].pack_item_at(2).is_none());
        assert!(reloaded.characters[0].pack_item_at(126).is_none());
        assert_eq!(reloaded.characters[0].cell(2), 0);
        assert!(reloaded.shop_item(1, Stock::Standard, SLOTS).is_none());
    }
    #[test]
    fn native_item_footprint_changes_at_fourteen_pixels_of_overhang() {
        assert_eq!(Stock::footprint(1, 45), (1, 1));
        assert_eq!(Stock::footprint(46, 77), (2, 2));
        assert_eq!(Stock::footprint(78, 109), (3, 3));
    }

    #[test]
    fn starting_stock() {
        let Some(save) = crate::save::test_save() else { return };
        if crate::save::is_newsorpi(&save) {
            let party = save.party();
            assert_eq!(party.shop_item(1, Stock::Standard, 0), Some(23));
            assert_eq!(party.characters[0].item_ids().next(), Some(103));
        }
    }
}

const ITEM_SIZE: usize = 28;
const ITEMS: usize = 0x144;
const ITEM_COUNT: usize = 138;
const GRID: usize = 0x105c;
const COLS: usize = 14;
const ROWS: usize = 9;
const CELL_PIXELS: u32 = 32;
const SLOTS: usize = 12;
const ROW_SIZE: usize = ITEM_SIZE * SLOTS;
// Offsets relative to Party at 0x908C70. Special index zero overlaps standard.
const STANDARD: usize = 0x90eadc - 0x908c70;
const SPECIAL: usize = 0x91288c - 0x908c70;
const GUILD: usize = 0x91663c - 0x908c70;
const FIRST_GUILD: u32 = 119;
const LAST_GUILD: u32 = 140;
const LAST_SHOP: u32 = 47;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stock {
    Standard,
    Special,
    Guild,
}

impl Stock {
    pub const SLOTS: usize = SLOTS;
    /// 0x486D28 and 0x486E6C use 0x4165C0 for both backpack axes.
    /// The chest layout at 0x41E2AD allows the same 13 pixels of overhang.
    pub fn footprint(w: u32, h: u32) -> (usize, usize) {
        let cells = |pixels: u32| 1 + (pixels.saturating_sub(14) / CELL_PIXELS) as usize;
        (cells(w), cells(h))
    }
    fn offset(self, house: u32, slot: usize) -> Option<usize> {
        if slot >= SLOTS {
            return None;
        }
        let (base, row) = match (self, house) {
            (Self::Standard, 1..=LAST_SHOP) => (STANDARD, house),
            (Self::Special, 1..=46) => (SPECIAL, house),
            (Self::Guild, FIRST_GUILD..=LAST_GUILD) => (GUILD, house - FIRST_GUILD),
            _ => return None,
        };
        Some(base + row as usize * ROW_SIZE + slot * ITEM_SIZE)
    }
}

fn number(bytes: &[u8]) -> Option<u16> {
    u16::try_from(u32::from_le_bytes(bytes[..4].try_into().ok()?))
        .ok()
        .filter(|id| *id != 0)
}

// Mouse.Item (0x90E81C) relative to party.bin (0x908C70).
const CURSOR: usize = 0x5bac;
impl SaveParty {
    /// MM6 0x4401A9 checks each character's records and the held item.
    pub fn item_ids(&self) -> impl Iterator<Item = u16> + '_ {
        self.characters
            .iter()
            .flat_map(SaveCharacter::item_ids)
            .chain(self.cursor_item())
    }

    /// Native saves can carry one item outside all four characters' packs.
    pub fn cursor_item(&self) -> Option<u16> {
        number(&self.raw[CURSOR..])
    }

    pub fn inspect_cursor(&self) -> Option<equipment::InspectedItem> {
        Some(equipment::InspectedItem {
            id: self.cursor_item()?,
            bytes: self.raw[CURSOR..CURSOR + ITEM_SIZE].try_into().ok()?,
        })
    }

    pub fn cursor_loot(&self) -> Option<rewards::LootItem> {
        Some(rewards::LootItem::Generated(self.inspect_cursor()?.bytes))
    }

    /// MM6 0x4200E0 transfers all seven dwords to just the clicked portrait.
    pub fn store_cursor_item(&mut self, a: &crate::Assets, member: usize) -> bool {
        let Some(item) = self.cursor_loot() else {
            return false;
        };
        if !self.characters.get_mut(member).is_some_and(|c| c.receive_loot(a, item)) {
            return false;
        }
        self.surrender_cursor_item(item.id())
    }

    pub fn surrender_cursor_item(&mut self, id: u16) -> bool {
        if self.cursor_item() != Some(id) {
            return false;
        }
        // 0x45A910 clears six dwords and the body slot, preserving padding.
        self.raw[CURSOR..CURSOR + 25].fill(0);
        true
    }

    pub fn shop_item(&self, house: u32, stock: Stock, slot: usize) -> Option<u16> {
        let offset = stock.offset(house, slot)?;
        number(self.raw.get(offset..offset + ITEM_SIZE)?)
    }

    /// Move only after both the item table and a rectangular backpack region fit.
    pub fn take_stock(
        &mut self,
        house: u32,
        stock: Stock,
        slot: usize,
        member: usize,
        size: (usize, usize),
    ) -> Option<u16> {
        let id = self.shop_item(house, stock, slot)?;
        let offset = stock.offset(house, slot)?;
        let record = &mut self.raw[offset..offset + ITEM_SIZE];
        self.characters.get_mut(member)?.insert_item(record, size)?;
        record.fill(0);
        Some(id)
    }
}

impl SaveCharacter {
    pub fn item_ids(&self) -> impl Iterator<Item = u16> + '_ {
        self.raw[ITEMS..GRID]
            .as_chunks::<ITEM_SIZE>()
            .0
            .iter()
            .filter_map(|record| number(record))
    }
    fn cell(&self, index: usize) -> i32 {
        let at = GRID + index * 4;
        i32::from_le_bytes(self.raw[at..at + 4].try_into().unwrap())
    }
    /// Store in the first rectangle that fits, scanning rows from the top.
    fn insert_item(&mut self, record: &[u8], size: (usize, usize)) -> Option<()> {
        (0..ROWS * COLS).find_map(|start| self.insert_at(start, record, size))
    }
    fn free_record(&self) -> Option<usize> {
        (0..ITEM_COUNT).find(|i| self.raw[ITEMS + i * ITEM_SIZE..][..4] == [0; 4])
    }
    fn insert_at(&mut self, start: usize, record: &[u8], (w, h): (usize, usize)) -> Option<()> {
        if w == 0 || h == 0 || start % COLS + w > COLS || start / COLS + h > ROWS {
            return None;
        }
        let cells = || (0..h).flat_map(|y| (0..w).map(move |x| start + y * COLS + x));
        if cells().any(|c| self.cell(c) != 0) {
            return None;
        }
        let idx = self.free_record()?;
        let at = ITEMS + idx * ITEM_SIZE;
        self.raw[at..at + ITEM_SIZE].copy_from_slice(record);
        for c in cells() {
            let link = if c == start {
                idx as i32 + 1
            } else {
                -(start as i32 + 1)
            };
            let at = GRID + c * 4;
            self.raw[at..at + 4].copy_from_slice(&link.to_le_bytes());
        }
        Some(())
    }
}

#[test]
fn services_operate_on_one_backpack_record_only() {
    let mut c = SaveCharacter::parse(&[0; super::character::CHARACTER_SIZE]);
    let mut item = [0; ITEM_SIZE];
    item[0] = 23;
    item[20] = 0x82;
    c.insert_item(&item, (2, 2)).unwrap();
    c.insert_item(&item, (1, 1)).unwrap();
    assert!(c.pack_item(1).is_none());
    let first = c.pack_item(0).unwrap();
    assert!(c.service_item(first, ItemService::Repair));
    assert!(!c.service_item(first, ItemService::Sell));
    let first = c.pack_item(0).unwrap();
    assert_eq!(first.flags, 0x80);
    assert!(c.service_item(first, ItemService::Identify));
    let first = c.pack_item(0).unwrap();
    assert!(c.service_item(first, ItemService::Sell));
    assert_eq!((c.cell(0), c.cell(1), c.cell(14), c.cell(15)), (0, 0, 0, 0));
    assert_eq!(c.pack_item(2).unwrap().flags, 0x82);
    assert_eq!(c.item_ids().count(), 1);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemService {
    Sell,
    Identify,
    Repair,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackItem {
    pub id: u16,
    pub cell: usize,
    record: usize,
    flags: u32,
}
impl PackItem {
    pub fn identified(self) -> bool {
        self.flags & 1 != 0
    }
    pub fn broken(self) -> bool {
        self.flags & 2 != 0
    }
    pub fn accepts(self, action: ItemService) -> bool {
        match action {
            ItemService::Sell => true,
            ItemService::Identify => !self.identified(),
            ItemService::Repair => self.broken(),
        }
    }
}
const FLAGS: usize = 20;
impl SaveCharacter {
    pub const PACK_CELLS: usize = ROWS * COLS;
    pub const COLUMNS: usize = COLS;
    pub const CELL_SIZE: u32 = CELL_PIXELS;
    /// 410AE8 resolves a covered cell through its negative one-based anchor.
    /// Keep iteration on pack_item so large items still draw exactly once.
    pub fn pack_item_at(&self, cell: usize) -> Option<PackItem> {
        if cell >= Self::PACK_CELLS {
            return None;
        }
        let link = self.cell(cell);
        self.pack_item(if link < 0 {
            link.unsigned_abs() as usize - 1
        } else {
            cell
        })
    }

    /// Only positive anchors are actionable. Equipment has no backpack anchor.
    pub fn pack_item(&self, cell: usize) -> Option<PackItem> {
        if cell >= Self::PACK_CELLS {
            return None;
        }
        let record = usize::try_from(self.cell(cell)).ok()?.checked_sub(1)?;
        if record >= ITEM_COUNT {
            return None;
        }
        let at = ITEMS + record * ITEM_SIZE;
        let bytes = &self.raw[at..at + ITEM_SIZE];
        Some(PackItem {
            id: number(bytes)?,
            cell,
            record,
            flags: u32::from_le_bytes(bytes[FLAGS..FLAGS + 4].try_into().ok()?),
        })
    }
    pub fn service_item(&mut self, item: PackItem, action: ItemService) -> bool {
        if self.pack_item(item.cell) != Some(item) || !item.accepts(action) {
            return false;
        }
        let at = ITEMS + item.record * ITEM_SIZE;
        match action {
            ItemService::Identify => self.raw[at + FLAGS] |= 1,
            ItemService::Repair => self.raw[at + FLAGS] &= !2,
            ItemService::Sell => self.consume(item),
        }
        true
    }
}

pub(super) fn copy_initial_stock(source: &[u8], out: &mut [u8]) {
    let end = GUILD + (LAST_GUILD - FIRST_GUILD + 1) as usize * ROW_SIZE;
    out[STANDARD + ROW_SIZE..end].copy_from_slice(&source[STANDARD + ROW_SIZE..end]);
}
