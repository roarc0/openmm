//! MapChest in the shared MM6 indoor and outdoor delta layout.
use super::{ITEM_SIZE, SaveCharacter, SaveParty, Stock, number};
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
    // Preserve the actual covered cells, including irregular imported layouts.
    // Older OpenMM checkpoints have only the anchor and keep their RON fallback.
    #[serde(default)]
    covered: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loot {
    Item(u16),
    Gold(i32),
}

#[cfg(test)]
use super::super::file::delta_name;
use super::ground::{delta, objects, read};
/// Both deltas have counted actors, objects and then MapChest records.
/// The prefixes differ. Checked against all 15 DDM and 52 DLV originals.
fn record_range(data: &[u8], outdoors: bool, id: u8) -> Option<std::ops::Range<usize>> {
    let rows = objects(data, outdoors)?;
    let at = rows.end;
    let count = read(data, at)?;
    if count > 20 || usize::from(id) >= count {
        return None;
    }
    data.get(at + 4..)?.get(..count * RECORD)?;
    let start = at + 4 + usize::from(id) * RECORD;
    Some(start..start + RECORD)
}

fn record(data: &[u8], outdoors: bool, id: u8) -> Option<&[u8]> {
    data.get(record_range(data, outdoors, id)?)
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
    let a = crate::test_lod().expect("installed MM6 archives");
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
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let mut c = Chest::load(&a, &mut party, None, &MapName::try_from("d01.blv").unwrap(), 1, |_| 0).unwrap();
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
    let mut coins = Chest::load(&a, &mut party, None, &MapName::try_from("oute3.odm").unwrap(), 1, |n| {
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

fn dimensions(a: &Assets, id: u16) -> Option<(u32, u32)> {
    let info = a.data().items_table.as_ref()?.get(id)?;
    let icon = a.lod().item_icon(&info.pic_file)?;
    Some((icon.width(), icon.height()))
}

/// MM6 0x41e2ad allows up to thirteen pixels of icon overhang.
fn size(a: &Assets, id: u16) -> Option<(usize, usize)> {
    let (w, h) = dimensions(a, id)?;
    Some(Stock::footprint(w, h))
}

impl Chest {
    pub fn load(
        a: &Assets,
        party: &mut SaveParty,
        save: Option<&SaveFile>,
        map: &MapName,
        id: u8,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<Self> {
        let data = delta(a, save, map)?;
        let row = record(&data, map.is_outdoor(), id)?;
        Self::from_row(a, party, map, row, &mut roll)
    }

    fn from_row(
        a: &Assets,
        party: &mut SaveParty,
        map: &MapName,
        row: &[u8],
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<Self> {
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
                        covered: Some(
                            row[GRID..]
                                .as_chunks::<2>()
                                .0
                                .iter()
                                .take(SIDE * SIDE)
                                .enumerate()
                                .filter_map(|(i, &v)| (i16::from_le_bytes(v) == -1 - cell as i16).then_some(i as u8))
                                .collect(),
                        ),
                    });
                }
            }
        }
        let level = a.data().mapstats.get(&map.filename()).map_or(0, |m| m.treasure_level);
        generate(a, party, &mut records, level, &mut roll);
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
                self.entries.push(Entry {
                    cell,
                    record: item,
                    covered: Some(region(cell, w, h).skip(1).map(|i| i as u8).collect()),
                });
            } else {
                self.pending.push(item);
            }
        }
    }

    /// MM6 writes a 0x106c-byte record (0x46cdb9, 0x48b3ab). At 0x41e162
    /// secondary cells point to -(anchor+1), the anchor to slot+1 at 0x41e1c3.
    /// Assemble in isolation so a malformed layout never partly changes a map.
    pub(crate) fn patch_native(&self, data: &mut [u8], outdoors: bool, id: u8) -> Option<()> {
        let span = record_range(data, outdoors, id)?;
        if self.picture > 7
            || (self.width, self.height) != (SIDE, SIDE)
            || self.entries.len() + self.pending.len() > SLOTS
        {
            return None;
        }
        let mut row = [0u8; RECORD];
        row[..2].copy_from_slice(&self.picture.to_le_bytes());
        row[2..4].copy_from_slice(&(self.flags | PLACED).to_le_bytes());
        let mut grid = [0i16; SIDE * SIDE];
        for (slot, e) in self.entries.iter().enumerate() {
            let anchor = grid.get_mut(e.cell)?;
            if *anchor != 0 {
                return None;
            }
            *anchor = (slot + 1) as i16;
            for &i in e.covered.as_ref()? {
                let link = grid.get_mut(usize::from(i))?;
                if *link != 0 {
                    return None;
                }
                *link = -1 - e.cell as i16;
            }
        }
        for (dst, item) in row[4..GRID]
            .as_chunks_mut::<ITEM_SIZE>()
            .0
            .iter_mut()
            .zip(self.entries.iter().map(|e| &e.record).chain(&self.pending))
        {
            *dst = *item;
        }
        for (dst, link) in row[GRID..].as_chunks_mut::<2>().0.iter_mut().zip(grid) {
            *dst = link.to_le_bytes();
        }
        data[span].copy_from_slice(&row);
        Some(())
    }

    pub fn items(&self) -> impl Iterator<Item = (usize, u16)> + '_ {
        self.entries.iter().filter_map(|e| Some((e.cell, number(&e.record)?)))
    }

    pub fn inspect(&self, cell: usize) -> Option<super::equipment::InspectedItem> {
        let bytes = self.entries.iter().find(|e| e.cell == cell)?.record;
        Some(super::equipment::InspectedItem {
            id: number(&bytes)?,
            bytes,
        })
    }

    /// Inspect in place. The item stays in its original chest slot until pickup.
    pub fn examine(
        &mut self,
        cell: usize,
        member: usize,
        party: &crate::save::SaveParty,
        items: &crate::assets::items::ItemsTable,
        npcs: &[crate::save::npc::SavedNpc],
    ) -> Option<super::equipment::InspectedItem> {
        let after = party.appraise(member, self.inspect(cell)?, items, npcs)?;
        self.entries.iter_mut().find(|e| e.cell == cell)?.record = after.bytes;
        Some(after)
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

/// Nonempty authored slots before any random rolls or grid placement.
pub fn authored_slots(data: &[u8], outdoors: bool, id: u8) -> Option<impl Iterator<Item = i32> + '_> {
    let row = record(data, outdoors, id)?;
    Some(
        row[4..GRID]
            .as_chunks::<ITEM_SIZE>()
            .0
            .iter()
            .map(|item| i32::from_le_bytes(item[..4].try_into().unwrap()))
            .filter(|&n| n != 0),
    )
}

// MM6 0x456353 expands negative item numbers, mapping the marker and
// MAPSTATS treasure level through the inclusive range table at 0x4c03a8.
pub fn treasure_tiers(marker: i32, map_level: u8) -> Option<std::ops::RangeInclusive<u8>> {
    if !(-6..=-1).contains(&marker) {
        return None;
    }
    let level = -marker as u8;
    let sum = level + map_level.min(6);
    Some((sum / 2).clamp(1, level)..=sum.div_ceil(2).min(level))
}

fn generate(
    a: &Assets,
    party: &mut SaveParty,
    records: &mut [Item],
    map_level: u8,
    roll: &mut impl FnMut(usize) -> usize,
) {
    let mut choice = roll(100);
    for slot in 0..records.len() {
        let marker = i32::from_le_bytes(records[slot][..4].try_into().unwrap());
        let Some(tiers) = treasure_tiers(marker, map_level) else {
            continue;
        };
        let count = 1 + roll(5);
        let tier = usize::from(*tiers.start()) + roll(tiers.count());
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
            } else if let Some(record) = party.roll_treasure(a, tier as u8, 0, roll) {
                *item = record;
            }
        }
    }
}

#[test]
fn native_chest_writes_only_selected_record_and_rejects_bad_links() {
    for (outdoors, offset) in [(true, 1944), (false, 883)] {
        let start = offset + 12 + RECORD;
        let mut data = vec![0; start + RECORD + 3];
        data[offset + 8] = 2;
        data[start - 1] = 42;
        data[start + RECORD] = 99;
        let mut item = [0u8; ITEM_SIZE];
        item[..2].copy_from_slice(&543u16.to_le_bytes());
        item[25] = 15;
        let mut chest = Chest {
            picture: 7,
            flags: 0,
            width: SIDE,
            height: SIDE,
            entries: vec![Entry {
                cell: 10,
                record: item,
                covered: Some(vec![11, 19, 20]),
            }],
            pending: vec![item],
        };
        chest.patch_native(&mut data, outdoors, 1).unwrap();
        let row = record(&data, outdoors, 1).unwrap();
        assert_eq!(&row[..4], &[7, 0, 2, 0]);
        assert_eq!(&row[4..4 + ITEM_SIZE], &item);
        assert_eq!(&row[4 + ITEM_SIZE..4 + 2 * ITEM_SIZE], &item);
        let link = |i: usize| i16::from_le_bytes(row[GRID + i * 2..GRID + i * 2 + 2].try_into().unwrap());
        assert_eq!(
            [link(10), link(11), link(19), link(20), link(21)],
            [1, -11, -11, -11, 0]
        );
        assert_eq!((data[start - 1], data[start + RECORD]), (42, 99));
        let before = data.clone();
        chest.entries[0].covered = Some(vec![10]);
        assert!(chest.patch_native(&mut data, outdoors, 1).is_none());
        assert_eq!(before, data);
    }
}

#[test]
#[ignore = "uses the installed treasure and item tables"]
fn generated_chest_equipment_keeps_bonus_across_failed_pickup_and_save() {
    let a = crate::test_lod().expect("installed MM6 archives");
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let db = a.data().items_table.as_ref().unwrap();
    let weights = a.lod().item_weights(6).unwrap();
    let ring = weights
        .iter()
        .position(|(id, _)| {
            db.get(*id)
                .is_some_and(|info| info.equip_stat.eq_ignore_ascii_case("Ring"))
        })
        .unwrap();
    let choice = weights[..ring].iter().map(|(_, w)| usize::from(*w)).sum::<usize>();
    let mut rolls = [60, 0, 0, 0, 5, choice + 1].into_iter();
    let mut records = [[0; ITEM_SIZE]; 2];
    records[0][..4].copy_from_slice(&(-6i32).to_le_bytes());
    records[1][0] = 2;
    records[1][12] = 45;
    let stored = records[1];
    generate(&a, &mut party, &mut records, 6, &mut |n| {
        let v = rolls.next().unwrap_or(0);
        assert!(v < n);
        v
    });
    let item = records[0];
    assert_eq!(number(&item), Some(weights[ring].0));
    assert_ne!(item[4], 0);
    assert_ne!(item[8], 0);
    assert_eq!(records[1], stored);
    let mut chest = Chest {
        picture: 0,
        flags: PLACED,
        width: SIDE,
        height: SIDE,
        entries: Vec::new(),
        pending: vec![item],
    };
    chest.place(&a, &[0]);
    let mut full = party.characters[0].clone();
    full.raw[super::GRID..super::GRID + super::COLS * super::ROWS * 4].fill(1);
    assert_eq!(chest.take(&a, 0, &mut full), None);
    let mut data = vec![0; 895 + RECORD];
    data[891] = 1;
    chest.patch_native(&mut data, false, 0).unwrap();
    assert_eq!(&record(&data, false, 0).unwrap()[4..4 + ITEM_SIZE], &item);
    let map = MapName::try_from("d01.blv").unwrap();
    let mut chest = Chest::from_row(&a, &mut party, &map, record(&data, false, 0).unwrap(), |n| n - 1).unwrap();
    assert_eq!(chest.inspect(0).unwrap().bytes, item);
    assert!(chest.take(&a, 0, &mut party.characters[0]).is_some());
    assert!(chest.take(&a, 0, &mut party.characters[0]).is_none());
    let saved = SaveParty::parse(&party.to_bytes());
    assert_eq!(
        saved.characters[0]
            .inspect_item(super::equipment::Location::Pack(0))
            .unwrap()
            .bytes,
        item
    );
}

#[test]
fn chest_appraisal_uses_selected_member_and_preserves_record() {
    use crate::skills::Skill;
    let db = crate::assets::items::ItemsTable::parse("\n\n2\ticon\tTest\t1\tWeapon\tSword\t0\t0\t0\t6").unwrap();
    let mut party = crate::save::SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    party.characters[1].skills[Skill::IdentifyItem as usize] = 67;
    party.characters[2].skills[Skill::RepairItem as usize] = 67;
    let mut record = [0; ITEM_SIZE];
    record[0] = 2;
    record[16] = 42;
    record[super::FLAGS] = 0x82;
    let mut chest = Chest {
        picture: 0,
        flags: 0,
        width: SIDE,
        height: SIDE,
        entries: vec![Entry {
            cell: 5,
            record,
            covered: None,
        }],
        pending: vec![],
    };
    for (member, expected) in [(0, 0x82), (1, 0x83), (2, 0x81)] {
        let item = chest.examine(5, member, &party, &db, &[]).unwrap();
        record[super::FLAGS] = expected;
        assert_eq!(item.bytes, record);
        assert_eq!(chest.inspect(5), Some(item));
    }
}

#[test]
fn authored_tiers_respect_marker_cap_and_map_level() {
    assert_eq!(treasure_tiers(12, 4), None);
    assert_eq!(treasure_tiers(-1, 6), Some(1..=1));
    assert_eq!(treasure_tiers(-5, 2), Some(3..=4));
    assert_eq!(treasure_tiers(-6, 6), Some(6..=6));
    assert_eq!(treasure_tiers(-7, 6), None);
}

#[test]
#[ignore = "installed VI map scripts and native chest tables"]
fn every_scripted_chest_preserves_generated_records_on_native_reload() {
    use crate::{EvtFile, evt::GameEvent};
    let a = crate::test_lod().expect("installed MM6 archives");
    let mut total = 0;
    let contents = |chest: &Chest| {
        let mut records: Vec<_> = chest
            .entries
            .iter()
            .map(|e| e.record)
            .chain(chest.pending.iter().copied())
            .collect();
        records.sort_unstable();
        records
    };
    for name in a.files_in("games").unwrap() {
        let file = name.to_lowercase();
        let Some((stem, "odm" | "blv")) = file.rsplit_once('.') else {
            continue;
        };
        let map = MapName::try_from(file.as_str()).unwrap();
        let outdoor = map.is_outdoor();
        let mut data = delta(&a, None, &map).unwrap();
        let evt = EvtFile::parse(&a, stem).unwrap();
        let ids: std::collections::BTreeSet<_> = evt
            .events
            .values()
            .flatten()
            .filter_map(|s| match s.event {
                GameEvent::OpenChest { id } => Some(id),
                _ => None,
            })
            .collect();
        for id in ids {
            let original = record(&data, outdoor, id).unwrap().to_vec();
            for draw in [19, 20, 60] {
                let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
                let chest =
                    Chest::from_row(&a, &mut party, &map, &original, |n| if n == 100 { draw } else { n / 2 }).unwrap();
                chest.patch_native(&mut data, outdoor, id).unwrap();
                let saved = record(&data, outdoor, id).unwrap();
                let loaded = Chest::from_row(&a, &mut party, &map, saved, |n| n - 1).unwrap();
                assert_eq!(contents(&chest), contents(&loaded), "{stem} chest {id} draw {draw}");
                for entry in &chest.entries {
                    assert_eq!(loaded.inspect(entry.cell).unwrap().bytes, entry.record);
                }
            }
            total += 1;
        }
    }
    assert_eq!(total, 355);
}
