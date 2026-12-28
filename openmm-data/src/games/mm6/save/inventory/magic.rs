//! Spell 29 at 0x4254c3 and 79 at 0x4286bc. Both operate on the selected item record.
use super::{FLAGS, ITEM_SIZE, ITEMS, ItemService, PackItem, SaveCharacter};
use crate::Assets;

#[test]
#[ignore = "uses installed item tables"]
fn touch_enchants_then_prices_the_same_record_and_failures_break_it() {
    let Some(a) = crate::test_lod() else { return };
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
fn quoted_value(record: &[u8], assets: &Assets) -> Option<i32> {
    let id = super::number(record)?;
    let base = assets.data().items_table.as_ref()?.get(id)?.value;
    i32::try_from(value(record, base as usize, assets)?).ok()
}

#[test]
#[ignore = "installed item and bonus tables"]
fn inspection_reads_enchantment_and_value_from_the_same_item() {
    let Some(a) = crate::test_lod() else { return };
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    let mut record = [0; ITEM_SIZE];
    record[0] = 1;
    record[4] = 1;
    record[8] = 3;
    record[FLAGS] = 1;
    c.insert_item(&record, (1, 1)).unwrap();
    let item = c.inspect_item(super::equipment::Location::Pack(0)).unwrap();
    assert_eq!(item.enchantment(&a).as_deref(), Some("+3 Might"));
    assert_eq!(item.value(&a), Some(350));
    c.raw[ITEMS + 4] = 0;
    c.raw[ITEMS + 12] = 1;
    let item = c.inspect_item(super::equipment::Location::Pack(0)).unwrap();
    assert!(item.enchantment(&a).unwrap().contains("Resistances"));
    assert_eq!(item.value(&a), Some(1050));
}

impl super::equipment::InspectedItem {
    pub fn value(&self, assets: &Assets) -> Option<i32> {
        quoted_value(&self.bytes, assets)
    }

    pub fn enchantment(&self, assets: &Assets) -> Option<String> {
        let standard = field(&self.bytes, 4);
        let (file, id) = if standard > 0 {
            ("stditems", standard)
        } else {
            ("spcitems", field(&self.bytes, 12))
        };
        let index = id.checked_sub(1)?;
        let raw = assets.get_decompressed(format!("icons/{file}.txt")).ok()?;
        let row = rows(&raw).nth(index)?;
        let effect = String::from_utf8_lossy(row.first()?)
            .trim()
            .trim_matches('"')
            .to_owned();
        if effect.is_empty() {
            return None;
        }
        Some(if standard > 0 {
            format!("+{} {effect}", field(&self.bytes, 8))
        } else {
            effect
        })
    }
}

impl super::SaveParty {
    pub fn shop_value(&self, house: u32, stock: super::Stock, slot: usize, a: &Assets) -> Option<i32> {
        let at = stock.offset(house, slot)?;
        quoted_value(self.raw.get(at..at + ITEM_SIZE)?, a)
    }
}
impl SaveCharacter {
    pub fn pack_value(&self, item: PackItem, a: &Assets) -> Option<i32> {
        if self.pack_item(item.cell)? != item {
            return None;
        }
        let at = ITEMS + item.record * ITEM_SIZE;
        quoted_value(&self.raw[at..at + ITEM_SIZE], a)
    }
}

fn bonus_column(info: &crate::assets::items::ItemInfo) -> Option<usize> {
    Some(match info.equip_stat.to_ascii_lowercase().as_str() {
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
    })
}

pub(super) fn roll_treasure_bonus(
    record: &mut [u8],
    a: &Assets,
    info: &crate::assets::items::ItemInfo,
    level: u8,
    roll: &mut impl FnMut(usize) -> usize,
) -> Option<()> {
    let col = bonus_column(info)?;
    let raw = a.get_decompressed("icons/rnditems.txt").ok()?;
    let chance = |label: &[u8]| {
        let row = rows(&raw).find(|r| r.get(1).is_some_and(|s| s.trim_ascii() == label))?;
        number(row.get(usize::from(level) + 1)?)
    };
    let (standard, special) = if col < 3 {
        (0, chance(b"Special %")?)
    } else {
        (chance(b"Standard")?, chance(b"Special")?)
    };
    if standard + special == 0 {
        return Some(());
    }
    let draw = roll(100);
    if draw >= standard + special {
        return Some(());
    }
    // 0x448d26 limits special enchantment groups by treasure level.
    let groups: &[u8] = match level {
        3 => b"AB",
        4 => b"ABC",
        5 => b"BCD",
        6 => b"D",
        _ => b"",
    };
    let kind = if draw >= standard {
        BonusKind::Special
    } else {
        BonusKind::StandardLoot
    };
    apply_bonus(record, a, col, kind, usize::from(level), groups, roll)
}

enum BonusKind {
    StandardLoot,
    StandardSpell,
    Special,
}

fn apply_bonus(
    record: &mut [u8],
    a: &Assets,
    col: usize,
    kind: BonusKind,
    level: usize,
    groups: &[u8],
    roll: &mut impl FnMut(usize) -> usize,
) -> Option<()> {
    // Standard loot at 0x448C56 compares the zero-based roll directly.
    // Specials increment it first at 0x448E4D. Spell 29 has its own roll.
    let inclusive = matches!(kind, BonusKind::StandardLoot);
    let special = matches!(kind, BonusKind::Special);
    let name = if special { "spcitems" } else { "stditems" };
    let raw = a.get_decompressed(format!("icons/{name}.txt")).ok()?;
    let column = if special { col + 2 } else { col - 1 };
    let mut weights = Vec::new();
    for (i, r) in rows(&raw).enumerate() {
        if r.first()?.trim_ascii().is_empty() {
            break;
        }
        if special && !groups.contains(r.get(15)?.trim_ascii().first()?) {
            continue;
        }
        let w = number(r.get(column)?)?;
        if w != 0 || inclusive {
            weights.push((i + 1, w))
        }
    }
    let total = weights.iter().map(|(_, w)| w).sum();
    if total == 0 {
        return None;
    }
    let mut choice = roll(total);
    let (id, _) = weights.into_iter().find(|(_, w)| {
        if choice < *w || (inclusive && choice == *w) {
            true
        } else {
            choice -= w;
            false
        }
    })?;
    if special {
        record[12..16].copy_from_slice(&(id as u32).to_le_bytes());
        return Some(());
    }
    let bounds = rows(&raw)
        .find(|r| r.first().is_some_and(|f| f.is_empty()) && r.get(1).and_then(|v| number(v)) == Some(level))?;
    let min = number(bounds.get(2)?)?;
    let max = number(bounds.get(3)?)?;
    let strength = min + roll(max.checked_sub(min)? + 1);
    record[4..8].copy_from_slice(&(id as u32).to_le_bytes());
    record[8..12].copy_from_slice(&(strength as u32).to_le_bytes());
    Some(())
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
                let col = bonus_column(info)?;
                if col < 3 && rank < 2 {
                    return None;
                }
                if success && info.value >= if col < 3 { 250 } else { 450 } {
                    let special = col < 3 || (rank > 0 && roll(100) >= 80);
                    let kind = if special {
                        BonusKind::Special
                    } else {
                        BonusKind::StandardSpell
                    };
                    apply_bonus(r, a, col, kind, if rank == 0 { 3 } else { 4 }, b"AB", &mut roll)?;
                    return Some(0);
                }
            }
            _ => return None,
        }
        r[FLAGS] |= 2;
        Some(0)
    }
}

#[test]
#[ignore = "installed item and bonus tables"]
fn quoted_value_survives_purchase_and_reload() {
    let Some(a) = crate::test_lod() else { return };
    let mut bytes = vec![0; crate::save::party::PARTY_BIN_SIZE];
    let start = super::STANDARD + super::ROW_SIZE;
    bytes[start] = 1;
    bytes[start + 4] = 1;
    bytes[start + 8] = 5;
    let mut p = super::SaveParty::parse(&bytes);
    assert_eq!(p.shop_value(1, super::Stock::Standard, 0, &a), Some(550));
    p.take_stock(1, super::Stock::Standard, 0, 0, (1, 1)).unwrap();
    let p = super::SaveParty::parse(&p.to_bytes());
    let c = &p.characters[0];
    assert_eq!(c.pack_value(c.pack_item(0).unwrap(), &a), Some(550));
    bytes[start + 4] = 0;
    bytes[start + 12] = 1;
    assert_eq!(
        super::SaveParty::parse(&bytes).shop_value(1, super::Stock::Standard, 0, &a),
        Some(1050)
    );
}

#[test]
#[ignore = "installed VI standard and special item weights"]
fn ring_bonus_boundaries_use_distinct_draw_origins() {
    let a = crate::test_lod().expect("installed MM6 archives");
    for special in [false, true] {
        let file = if special {
            "icons/spcitems.txt"
        } else {
            "icons/stditems.txt"
        };
        let raw = a.get_decompressed(file).unwrap();
        let groups = b"ABC";
        let choices: Vec<_> = rows(&raw)
            .take_while(|r| !r[0].trim_ascii().is_empty())
            .enumerate()
            .filter_map(|(i, r)| {
                if special && !groups.contains(r.get(15)?.trim_ascii().first()?) {
                    return None;
                }
                let w = number(r.get(if special { 12 } else { 9 })?)?;
                (w > 0).then_some((i + 1, w))
            })
            .collect();
        let boundary = choices[0].1;
        for draw in [boundary - 1, boundary, boundary + 1] {
            let mut item = [0; ITEM_SIZE];
            let mut first = Some(draw);
            let kind = if special {
                BonusKind::Special
            } else {
                BonusKind::StandardLoot
            };
            apply_bonus(&mut item, &a, 10, kind, 4, groups, &mut |n| {
                let v = first.take().unwrap_or(0);
                assert!(v < n);
                v
            })
            .unwrap();
            let next = usize::from(draw > boundary || (special && draw == boundary));
            assert_eq!(field(&item, if special { 12 } else { 4 }), choices[next].0);
        }
    }
}
