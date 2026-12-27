//! MM6.exe 0x49fb40, 0x49fd40 and 0x4a4320. Generate every row before
//! committing it so a missing table cannot empty a shop or advance its clock.
use super::{FIRST_GUILD, FLAGS, ITEM_SIZE, LAST_GUILD, LAST_SHOP, SLOTS, SaveParty, Stock};
use crate::{
    Assets,
    utils::time::{MINS_PER_DAY, TICKS_PER_MINUTE},
};

#[test]
#[ignore = "installed MM6 shop tables"]
fn refill_is_atomic_persistent_and_independent() {
    let Some(a) = crate::test_lod() else { return };
    let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let mut extra = 0;
    let day = MINS_PER_DAY * TICKS_PER_MINUTE;
    assert_eq!(p.refill_shop(&a, 1, 1, &mut extra, |_| 0), Some(true));
    assert_eq!(p.shop_item(1, Stock::Standard, 0), Some(1));
    assert!(p.shop_item(1, Stock::Standard, 6).is_none());
    let id = p.shop_item(1, Stock::Special, 0).unwrap();
    assert_eq!(
        a.data().items_table.as_ref().unwrap().get(id).unwrap().skill_group,
        "Dagger"
    );
    p.take_stock(1, Stock::Standard, 0, 0, (1, 1)).unwrap();
    let mut p = SaveParty::parse(&p.to_bytes());
    assert_eq!(p.refill_shop(&a, 1, 1 + 2 * day, &mut extra, |_| panic!()), Some(false));
    assert_eq!(p.shop_item(1, Stock::Standard, 0), None);
    assert_eq!(p.refill_shop(&a, 1, 2 + 2 * day, &mut extra, |_| 0), Some(true));
    assert_eq!(p.refill_shop(&a, 119, 1, &mut extra, |n| n - 1), Some(true));
    assert_eq!(p.shop_item(119, Stock::Guild, 11), Some(306));
    assert_eq!(p.refill_shop(&a, 47, 1, &mut extra, |n| n - 1), Some(true));
    assert_eq!(p.shop_item(119, Stock::Guild, 11), Some(306));
    assert_eq!(
        p.refill_shop(&a, 119, 1 + 2 * day, &mut extra, |_| panic!()),
        Some(false)
    );
    for house in (1..=47).chain(119..=140) {
        for choice in 0..6 {
            let now = (10 + choice * 100) * day;
            assert_eq!(
                p.refill_shop(&a, house, now, &mut extra, |n| choice as usize % n),
                Some(true),
                "house {house}, choice {choice}"
            );
        }
    }
    assert_eq!(p.shop_item(137, Stock::Guild, 0), Some(312));
    assert_eq!(p.shop_item(139, Stock::Guild, 0), Some(367));
}

use crate::assets::house_services::stock::Generator;

impl SaveParty {
    /// House 47 would alias the first guild timestamp. Keep its separate
    /// deadline in the session instead of writing beyond ShopNextRefill.
    pub fn refill_shop(
        &mut self,
        a: &Assets,
        house: u32,
        now: u64,
        last_store: &mut u64,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<bool> {
        let (at, rows, slots): (_, &[Stock], _) = match house {
            1..=41 => (
                Some(0x90e894 - 0x908c70 + house as usize * 8),
                &[Stock::Standard, Stock::Special],
                if house < 15 {
                    6
                } else if house < 29 {
                    8
                } else {
                    12
                },
            ),
            42..=LAST_SHOP => (
                (house != LAST_SHOP).then_some(0x90e894 - 0x908c70 + house as usize * 8),
                &[Stock::Standard],
                6,
            ),
            FIRST_GUILD..=LAST_GUILD => (
                Some(0x90ea0c - 0x908c70 + (house - FIRST_GUILD) as usize * 8),
                &[Stock::Guild],
                12,
            ),
            _ => return None,
        };
        let deadline = match at {
            Some(i) => u64::from_le_bytes(self.raw.get(i..i + 8)?.try_into().ok()?),
            None => *last_store,
        };
        if deadline >= now {
            return Some(false);
        }
        let db = a.data().houses.as_ref()?;
        let days = u64::try_from(db.houses.get(&house)?.c).ok()?;
        if days == 0 {
            return None;
        }
        let next = now.checked_add(days * MINS_PER_DAY * TICKS_PER_MINUTE)?;
        let mut generated = Vec::new();
        for &stock in rows {
            let offset = stock.offset(house, 0)?;
            let mut row = [[0; ITEM_SIZE]; SLOTS];
            for (slot, record) in row.iter_mut().take(slots).enumerate() {
                let gen_rule = db.services.stock.get(house, stock == Stock::Special, slot)?;
                *record = generate(a, gen_rule, &mut roll)?;
            }
            generated.push((offset, row));
        }
        for (start, row) in generated {
            let bytes = row.as_flattened();
            self.raw[start..start + bytes.len()].copy_from_slice(bytes);
        }
        if let Some(i) = at {
            self.raw[i..i + 8].copy_from_slice(&next.to_le_bytes());
        } else {
            *last_store = next;
        }
        Some(true)
    }
}

fn generate(a: &Assets, rule: &Generator, roll: &mut impl FnMut(usize) -> usize) -> Option<[u8; ITEM_SIZE]> {
    let mut record = [0; ITEM_SIZE];
    let (id, level) = match *rule {
        Generator::Books { first, schools, count } => {
            let school = first + if schools > 1 { roll(schools) } else { 0 };
            (u16::try_from(300 + school * 11 + roll(count)).ok()?, 0)
        }
        Generator::Equipment { level, kinds } => {
            (super::rewards::treasure(a, level, kinds[roll(4)], &mut *roll)?, level)
        }
        Generator::Magic(level) => (super::rewards::treasure(a, level, 22, &mut *roll)?, level),
        Generator::General { level, items } => match items[roll(6)] {
            0 => (
                super::rewards::treasure(a, level, if roll(2) == 0 { 39 } else { 37 }, &mut *roll)?,
                level,
            ),
            id => (id, 0),
        },
    };
    let info = a.data().items_table.as_ref()?.get(id)?;
    record[..2].copy_from_slice(&id.to_le_bytes());
    record[FLAGS] = 1;
    if info.equip_stat.eq_ignore_ascii_case("WeaponW") {
        let charges = info.mod2.checked_add(roll(6) as i32)?;
        record[16..20].copy_from_slice(&charges.to_le_bytes());
    } else if level > 1 && id <= 134 {
        super::magic::roll_treasure_bonus(&mut record, a, info, level, roll)?;
    }
    Some(record)
}
