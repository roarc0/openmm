//! Spell 29 at 0x4254c3 and 79 at 0x4286bc. Both operate on the selected item record.
use super::{FLAGS, ITEM_SIZE, ITEMS, ItemService, PackItem, SaveCharacter};
use crate::Assets;

#[test]
#[ignore = "uses installed item tables"]
fn touch_enchants_then_prices_the_same_record_and_failures_break_it() {
    let a = crate::test_lod().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    let mut r = [0; ITEM_SIZE];
    r[0] = 4;
    c.insert_item(&r, (2, 2)).unwrap();
    let item = c.pack_item(0).unwrap();
    assert_eq!(c.cast_on_item(item, 29, 10, 1, &a, |_| 0), None);
    assert_eq!(c.cast_on_item(item, 29, 10, 2, &a, |_| 0), Some(0));
    assert!(c.raw[ITEMS + 12] > 0);
    assert_eq!(c.cast_on_item(item, 29, 10, 2, &a, |_| 0), None);
    assert!(c.cast_on_item(item, 79, 10, 2, &a, |_| 0).unwrap() >= 400);
    assert!(c.pack_item(0).is_none());
    c.insert_item(&r, (1, 1)).unwrap();
    assert_eq!(c.cast_on_item(item, 79, 1, 1, &a, |_| 99), Some(0));
    assert!(c.pack_item(0).unwrap().broken());
    assert_eq!(c.cast_on_item(item, 79, 10, 1, &a, |_| 0), None);
}
fn rows(raw: &[u8]) -> impl Iterator<Item = Vec<&[u8]>> {
    raw.split(|b| *b == b'\n')
        .skip(4)
        .map(|row| row.split(|b| *b == b'\t').collect())
}
fn number(raw: &[u8]) -> Option<usize> {
    std::str::from_utf8(raw)
        .ok()?
        .trim()
        .trim_start_matches('X')
        .trim()
        .parse()
        .ok()
}
fn field(r: &[u8], offset: usize) -> usize {
    u32::from_le_bytes(r[offset..offset + 4].try_into().unwrap()) as usize
}
fn value(r: &[u8], base: usize, a: &Assets) -> Option<usize> {
    if field(r, 4) > 0 {
        return base.checked_add(field(r, 8).checked_mul(100)?);
    }
    let special = field(r, 12);
    if special == 0 {
        return Some(base);
    }
    let raw = a.get_decompressed("icons/spcitems.txt").ok()?;
    let modifier = number(rows(&raw).nth(special - 1)?.get(14)?)?;
    if modifier <= 10 {
        base.checked_mul(modifier)
    } else {
        base.checked_add(modifier)
    }
}
fn bonus(a: &Assets, col: usize, rank: usize, roll: &mut impl FnMut(usize) -> usize) -> Option<(usize, usize, usize)> {
    let special = col < 3 || (rank > 0 && roll(100) >= 80);
    let name = if special { "spcitems" } else { "stditems" };
    let raw = a.get_decompressed(format!("icons/{name}.txt")).ok()?;
    let column = if special { col + 2 } else { col - 1 };
    let mut weights = Vec::new();
    for (i, r) in rows(&raw).enumerate() {
        if r.first()?.trim_ascii().is_empty() {
            break;
        }
        if special && !matches!(r.get(15)?.trim_ascii(), b"A" | b"B") {
            continue;
        }
        let w = number(r.get(column)?)?;
        if w != 0 {
            weights.push((i + 1, w))
        }
    }
    let total = weights.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut choice = roll(total);
    let (id, _) = weights.into_iter().find(|(_, w)| {
        if choice < *w {
            true
        } else {
            choice -= w;
            false
        }
    })?;
    if special {
        return Some((0, 0, id));
    }
    let bounds = rows(&raw).find(|r| {
        r.first().is_some_and(|f| f.is_empty())
            && r.get(1).and_then(|v| number(v)) == Some(if rank == 0 { 3 } else { 4 })
    })?;
    let min = number(bounds.get(2)?)?;
    let max = number(bounds.get(3)?)?;
    Some((id, min + roll(max.checked_sub(min)? + 1), 0))
}
impl SaveCharacter {
    pub fn cast_on_item(
        &mut self,
        item: PackItem,
        spell: usize,
        level: i16,
        rank: usize,
        a: &Assets,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<i32> {
        if item.broken() || self.pack_item(item.cell) != Some(item) {
            return None;
        }
        let info = a.data().items_table.as_ref()?.get(item.id)?;
        let r = &mut self.raw[ITEMS + item.record * ITEM_SIZE..][..ITEM_SIZE];
        let success = roll(100) < 10 * usize::from(level.max(0) as u16);
        match spell {
            79 if item.id < 400 => {
                if success {
                    let price = value(r, info.value as usize, a)?.checked_mul(*[40, 60, 80].get(rank)?)? / 100;
                    let pay = i32::try_from(price).ok()?;
                    return self.service_item(item, ItemService::Sell).then_some(pay);
                }
            }
            29 if item.id <= 134 && r[4..16].iter().all(|v| *v == 0) => {
                let col = match info.equip_stat.to_ascii_lowercase().as_str() {
                    "weapon" | "weapon1or2" => 0,
                    "weapon2" => 1,
                    "missile" => 2,
                    "armor" => 3,
                    "shield" => 4,
                    "helm" => 5,
                    "belt" => 6,
                    "cloak" => 7,
                    "gauntlets" => 8,
                    "boots" => 9,
                    "ring" => 10,
                    "amulet" => 11,
                    _ => return None,
                };
                if col < 3 && rank < 2 {
                    return None;
                }
                if success && info.value >= if col < 3 { 250 } else { 450 } {
                    let (id, strength, special) = bonus(a, col, rank, &mut roll)?;
                    for (chunk, n) in r[4..16].as_chunks_mut::<4>().0.iter_mut().zip([id, strength, special]) {
                        chunk.copy_from_slice(&(n as u32).to_le_bytes());
                    }
                    return Some(0);
                }
            }
            _ => return None,
        }
        r[FLAGS] |= 2;
        Some(0)
    }
}
