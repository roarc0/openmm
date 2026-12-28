//! MM6.exe 0x44FA7E writes a count and 100 bytes per live sprite object.
//! Preserve existing slot numbers and replace only our appended suffix.
use super::super::rewards::LootItem;
use super::{SaveFile, objects};
use std::ops::Range;

const STRIDE: usize = 100;
const LIMIT: usize = 1000; // 0x42A75F

pub struct DropRecord {
    pub sprite: i16,
    pub descriptor: u16,
    pub item: LootItem,
    pub position: [i32; 3],
    pub velocity: [i16; 3],
}

impl DropRecord {
    fn encode(&self) -> [u8; STRIDE] {
        let mut row = [0; STRIDE];
        row[..2].copy_from_slice(&self.sprite.to_le_bytes());
        row[2..4].copy_from_slice(&self.descriptor.to_le_bytes());
        for (dst, n) in row[4..16].as_chunks_mut::<4>().0.iter_mut().zip(self.position) {
            dst.copy_from_slice(&n.to_le_bytes());
        }
        for (dst, n) in row[16..22].as_chunks_mut::<2>().0.iter_mut().zip(self.velocity) {
            dst.copy_from_slice(&n.to_le_bytes());
        }
        row[34..36].copy_from_slice(&1u16.to_le_bytes());
        match self.item {
            LootItem::Fixed(id) => row[36..40].copy_from_slice(&u32::from(id).to_le_bytes()),
            LootItem::Generated(record) => row[36..36 + record.len()].copy_from_slice(&record),
        }
        row
    }
}

pub struct GroundUpdate {
    pub refill_day: Option<u32>,
    pub visit_ticks: Option<u64>,
    previous: Range<usize>,
    rows: Vec<DropRecord>,
    removed: Vec<usize>,
}
impl GroundUpdate {
    pub fn prepare(
        source: &SaveFile,
        map: &str,
        previous: Option<Range<usize>>,
        rows: Vec<DropRecord>,
        removed: Vec<usize>,
    ) -> Option<Self> {
        let stem = map.strip_suffix(".blv")?;
        let data = source.chunk(&format!("{stem}.dlv"))?;
        let count = objects(&data, false)?.len() / STRIDE;
        let previous = previous.unwrap_or(count..count);
        if previous.end != count || previous.start > count || count > LIMIT {
            return None;
        }
        Some(Self {
            previous,
            rows,
            removed,
            refill_day: None,
            visit_ticks: None,
        })
    }

    pub fn slots(&self) -> Range<usize> {
        self.previous.start..(self.previous.start + self.rows.len()).min(LIMIT)
    }

    pub(crate) fn apply(&self, data: &mut Vec<u8>) -> Option<()> {
        let range = objects(data, false)?;
        if range.len() / STRIDE != self.previous.end {
            return None;
        }
        // 0x48BEBE compares unsigned day differences. An old campaign's
        // future refill day in new.lod causes the engine to regenerate the map.
        if let Some(day) = self.refill_day {
            data[4..8].copy_from_slice(&day.to_le_bytes());
        }
        if let Some(ticks) = self.visit_ticks {
            let trailer = data.len().checked_sub(56)?;
            if trailer < range.end + 4 {
                return None;
            }
            data[trailer..trailer + 8].copy_from_slice(&ticks.to_le_bytes());
        }
        let slots = self.slots();
        for &slot in &self.removed {
            if slot < slots.start {
                let at = range.start + slot * STRIDE;
                // Keep the slot stable until MM6 compacts it at 0x42AD20.
                data[at + 2..at + 4].fill(0);
            }
        }
        data[range.start - 4..range.start].copy_from_slice(&(slots.end as u32).to_le_bytes());
        data.splice(
            range.start + slots.start * STRIDE..range.end,
            self.rows.iter().take(slots.len()).flat_map(DropRecord::encode),
        );
        Some(())
    }
}

#[test]
fn replacing_drop_suffix_preserves_native_slots_and_chest_tail() {
    let mut data = vec![0; 883];
    data.extend(1u32.to_le_bytes());
    data.extend([19; 548]);
    let offset = data.len() + 4;
    data.extend(1u32.to_le_bytes());
    data.extend([7; STRIDE]);
    data.extend([11; 32]);
    let mut update = GroundUpdate {
        refill_day: None,
        visit_ticks: None,
        previous: 1..1,
        rows: vec![DropRecord {
            sprite: 12,
            descriptor: 5,
            item: LootItem::Fixed(1),
            position: [-23, 42, 123],
            velocity: [0, -4, 10],
        }],
        removed: vec![],
    };
    update.apply(&mut data).unwrap();
    assert_eq!(objects(&data, false), Some(offset..offset + 200));
    assert_eq!(&data[offset + 100 + 18..offset + 100 + 20], &(-4i16).to_le_bytes());
    assert_eq!(&data[offset + 100 + 36..offset + 100 + 40], &1u32.to_le_bytes());
    assert_eq!(&data[offset + 200..], &[11; 32]);
    update.previous = 1..2;
    update.rows.clear();
    update.removed.push(0);
    update.apply(&mut data).unwrap();
    assert_eq!(objects(&data, false), Some(offset..offset + 100));
    assert_eq!(&data[offset + 2..offset + 4], &[0, 0]);
    assert_eq!(&data[offset + 100..], &[11; 32]);
    assert_eq!(&data[887..offset - 4], &[19; 548]);
    assert!(update.apply(&mut data).is_none());
}
