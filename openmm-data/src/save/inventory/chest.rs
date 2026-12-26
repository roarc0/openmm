//! MapChest in the shared MM6 indoor and outdoor delta layout.
use super::{ITEM_SIZE, SaveCharacter, Stock, number, rewards};
use crate::{Assets, save::SaveFile, utils::MapName};
use serde::{Deserialize, Serialize};

const SLOTS: usize = 140;
const RECORD: usize = 4 + SLOTS * (ITEM_SIZE + 2);
const GRID: usize = 4 + SLOTS * ITEM_SIZE;
const PLACED: u16 = 2;
// 0x4bd18c and 0x4bd1ac give 9x9 for all eight pictures. The 14x10
// descriptor capacity is larger than the visible area.
const SIDE: usize = 9;
type Item = [u8; ITEM_SIZE];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chest {
    pub picture: u16,
    pub flags: u16,
    pub width: usize,
    pub height: usize,
    entries: Vec<Entry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pending: Vec<Item>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry {
    cell: usize,
    record: Item,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loot {
    Item(u16),
    Gold(i32),
}

fn read(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
}

/// Both deltas have counted actors, objects and then MapChest records.
/// The prefixes differ. Checked against all 15 DDM and 52 DLV originals.
fn record(data: &[u8], outdoors: bool, id: u8) -> Option<&[u8]> {
    let mut at: usize = if outdoors { 1944 } else { 883 };
    for stride in [548, 100] {
        let bytes = read(data, at)?.checked_mul(stride)?;
        at = at.checked_add(4)?.checked_add(bytes)?;
    }
    let count = read(data, at)?;
    if count > 20 || usize::from(id) >= count {
        return None;
    }
    let table = data.get(at + 4..)?.get(..count * RECORD)?;
    let start = usize::from(id) * RECORD;
    table.get(start..start + RECORD)
}

#[test]
fn rejects_truncated_tables_and_out_of_bounds_ids() {
    let mut data = vec![0; 895 + RECORD];
    data[891] = 1;
    assert_eq!(record(&data, false, 0).unwrap().len(), 4204);
    assert!(record(&data, false, 1).is_none());
    data.pop();
    assert!(record(&data, false, 0).is_none());
    data[883..887].fill(255);
    assert!(record(&data, false, 0).is_none());
}

#[test]
#[ignore = "uses the installed MM6 maps and items"]
fn chest_map_tables_and_transfers() {
    let a = crate::test_lod().unwrap();
    let mut count = 0;
    for info in &a.data().mapstats.maps {
        let Ok(map) = MapName::try_from(info.filename.as_str()) else {
            continue;
        };
        let name = delta_name(&map);
        let Ok(data) = a.get_decompressed(format!("games/{name}")) else {
            continue;
        };
        assert!(record(&data, map.is_outdoor(), 19).is_some(), "{name}");
        count += 1;
    }
    assert!(count >= 60);
    let mut c = Chest::load(&a, None, &MapName::try_from("d01.blv").unwrap(), 1, |_| 0).unwrap();
    assert_eq!((c.picture, c.flags), (7, 3));
    let (anchor, id) = c.items().next().unwrap();
    let mut full = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    full.raw[super::GRID..super::GRID + super::COLS * super::ROWS * 4].fill(1);
    assert_eq!(c.take(&a, anchor, &mut full), None);
    assert_eq!(c.items().next(), Some((anchor, id)));
    assert_eq!(id, 543);
    let mut member = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    assert_eq!(c.take(&a, anchor, &mut member), Some(Loot::Item(id)));
    assert_eq!(member.item_ids().next(), Some(id));
    assert_eq!(c.take(&a, anchor, &mut member), None);
    let mut coins = Chest::load(&a, None, &MapName::try_from("oute3.odm").unwrap(), 1, |n| {
        if n == 100 { 25 } else { 0 }
    })
    .unwrap();
    let (at, id) = coins.items().next().unwrap();
    assert_eq!(id, 197);
    assert_eq!(coins.take(&a, at, &mut member), Some(Loot::Gold(50)));
    assert_eq!(coins.take(&a, at, &mut member), None);
    let mut pile = [0; ITEM_SIZE];
    pile[0] = 197;
    pile[12] = 33;
    coins.entries.clear();
    // coinsm is 52x31. Four piles fit each row.
    assert_eq!(size(&a, 197), Some((2, 1)));
    let capacity = 4 * SIDE;
    coins.pending = vec![pile; capacity + 1];
    let cells = (0..SIDE * SIDE).collect::<Vec<_>>();
    coins.place(&a, &cells);
    assert_eq!(coins.items().count(), capacity);
    assert_eq!(coins.pending.len(), 1);
    assert_eq!(coins.take(&a, 0, &mut member), Some(Loot::Gold(33)));
    assert_eq!(coins.items().count(), capacity);
    assert!(coins.pending.is_empty());
}

fn delta_name(map: &MapName) -> String {
    let file = map.filename();
    let stem = file.split('.').next().unwrap_or(&file);
    format!("{stem}.{}", if map.is_outdoor() { "ddm" } else { "dlv" })
}

fn dimensions(a: &Assets, id: u16) -> Option<(u32, u32)> {
    let info = a.data().items_table.as_ref()?.get(id)?;
    let icon = a.lod().item_icon(&info.pic_file)?;
    Some((icon.width(), icon.height()))
}

/// MM6 0x41e2ad allows up to thirteen pixels of icon overhang.
fn size(a: &Assets, id: u16) -> Option<(usize, usize)> {
    let (w, h) = dimensions(a, id)?;
    let cells = |n: u32| 1 + (n.saturating_sub(14) / 32) as usize;
    Some((cells(w), cells(h)))
}

impl Chest {
    pub fn load(
        a: &Assets,
        save: Option<&SaveFile>,
        map: &MapName,
        id: u8,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<Self> {
        let name = delta_name(map);
        let data = save
            .and_then(|s| s.get_file_ci(&name))
            .or_else(|| a.get_decompressed(format!("games/{name}")).ok())?;
        let row = record(&data, map.is_outdoor(), id)?;
        let picture = u16::from_le_bytes(row[..2].try_into().ok()?);
        if picture > 7 {
            return None;
        }
        let flags = u16::from_le_bytes(row[2..4].try_into().ok()?);
        let mut chest = Self {
            picture,
            flags,
            width: SIDE,
            height: SIDE,
            entries: Vec::new(),
            pending: Vec::new(),
        };
        let mut records = row[4..GRID].as_chunks::<ITEM_SIZE>().0.to_vec();
        if flags & PLACED != 0 {
            for (cell, &link) in row[GRID..].as_chunks::<2>().0.iter().take(SIDE * SIDE).enumerate() {
                let slot = i16::from_le_bytes(link);
                if slot <= 0 {
                    continue;
                }
                let item = records.get_mut(slot as usize - 1)?;
                if number(item).is_some() {
                    chest.entries.push(Entry {
                        cell,
                        record: std::mem::take(item),
                    });
                }
            }
        }
        let level = a.data().mapstats.get(&map.filename()).map_or(0, |m| m.treasure_level);
        generate(a, &mut records, level, &mut roll);
        let mut cells: Vec<_> = (0..SIDE * SIDE).collect();
        for end in (1..cells.len()).rev() {
            cells.swap(end, roll(end + 1));
        }
        chest.pending = records.into_iter().filter(|item| number(item).is_some()).collect();
        chest.place(a, &cells);
        chest.flags |= PLACED;
        Some(chest)
    }

    /// Keep overflow records if a large footprint cannot fit. A successful
    /// pickup frees space to retry without rerolling or moving other items.
    fn place(&mut self, a: &Assets, cells: &[usize]) {
        if self.pending.is_empty() {
            return;
        }
        let mut occupied = [false; SIDE * SIDE];
        for e in &self.entries {
            if e.cell >= SIDE * SIDE {
                continue;
            }
            let (w, h) = number(&e.record).and_then(|id| size(a, id)).unwrap_or((1, 1));
            for cell in region(e.cell, w, h) {
                occupied[cell] = true;
            }
        }
        for item in std::mem::take(&mut self.pending) {
            let Some(id) = number(&item) else {
                continue;
            };
            let (w, h) = size(a, id).unwrap_or((1, 1));
            let spot = cells.iter().copied().find(|&cell| {
                cell % SIDE + w <= SIDE && cell / SIDE + h <= SIDE && region(cell, w, h).all(|c| !occupied[c])
            });
            if let Some(cell) = spot {
                for c in region(cell, w, h) {
                    occupied[c] = true;
                }
                self.entries.push(Entry { cell, record: item });
            } else {
                self.pending.push(item);
            }
        }
    }

    pub fn items(&self) -> impl Iterator<Item = (usize, u16)> + '_ {
        self.entries.iter().filter_map(|e| Some((e.cell, number(&e.record)?)))
    }

    /// Remove only after a successful transfer. Preserve all 28 bytes.
    pub fn take(&mut self, a: &Assets, cell: usize, member: &mut SaveCharacter) -> Option<Loot> {
        let i = self.entries.iter().position(|e| e.cell == cell)?;
        let item = &self.entries[i].record;
        let id = number(item)?;
        let loot = if (197..=199).contains(&id) {
            Loot::Gold(i32::from_le_bytes(item[12..16].try_into().ok()?).max(0))
        } else {
            let (w, h) = dimensions(a, id)?;
            member.insert_item(item, Stock::footprint(w, h))?;
            Loot::Item(id)
        };
        self.entries.remove(i);
        if !self.pending.is_empty() {
            self.place(a, &std::array::from_fn::<_, { SIDE * SIDE }, _>(|i| i));
        }
        Some(loot)
    }
}

fn region(start: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let x = start % SIDE;
    let y = start / SIDE;
    (y..(y + h).min(SIDE)).flat_map(move |row| (x..(x + w).min(SIDE)).map(move |col| row * SIDE + col))
}

// MM6 0x456353 expands negative item numbers, mapping the marker and
// MAPSTATS treasure level through the inclusive range table at 0x4c03a8.
fn generate(a: &Assets, records: &mut [Item], map_level: u8, roll: &mut impl FnMut(usize) -> usize) {
    let mut choice = roll(100);
    for slot in 0..records.len() {
        let marker = i32::from_le_bytes(records[slot][..4].try_into().unwrap());
        if !(-6..=-1).contains(&marker) {
            continue;
        }
        let count = 1 + roll(5);
        let level = -marker;
        let low = (level + i32::from(map_level.min(6))) / 2;
        let low = low.clamp(1, level);
        let high = ((level + 1 + i32::from(map_level.min(6))) / 2).min(level);
        let tier = low as usize + roll((high - low + 1) as usize);
        records[slot] = [0; ITEM_SIZE];
        for attempt in 0..count {
            let index = if attempt == 0 {
                slot
            } else {
                let Some(index) = records.iter().position(|r| r[..4] == [0; 4]) else {
                    break;
                };
                choice = roll(100);
                index
            };
            let item = &mut records[index];
            if choice < 20 {
                continue;
            }
            if choice < 60 {
                let (min, range) = [(50, 51), (100, 101), (200, 301), (500, 501), (1000, 1001), (2000, 3001)][tier - 1];
                item[0] = 197 + ((tier - 1) / 2) as u8;
                item[12..16].copy_from_slice(&((min + roll(range)) as i32).to_le_bytes());
                if attempt == 0 {
                    item[super::FLAGS] = 1;
                }
            } else if let Some(id) = rewards::treasure(a, tier as u8, 0, &mut *roll) {
                item[..2].copy_from_slice(&id.to_le_bytes());
            }
        }
    }
}
