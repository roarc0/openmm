//! Incoming physical damage and condition changes (0x47fee0).
use super::*;
use crate::assets::progression::Growth;

#[test]
fn wounds_wake_sleepers_and_preserve_unrelated_conditions() {
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats[3] = 13;
    let mut mask = (1 << 2) | 1;
    c.hp = 10;
    c.wound(10, &mut mask, 5);
    assert_eq!((c.hp, mask), (0, 1 | (1 << 13)));
    assert_eq!(SaveCharacter::parse(&c.to_bytes()).condition_mask(), mask);
    c.hp = 1;
    mask = 0;
    c.wound(14, &mut mask, 6);
    assert_eq!((c.hp, mask), (-13, 1 << 14));
}

#[test]
#[ignore = "uses installed equipment and attribute effects"]
fn armor_only_works_while_intact() {
    let a = crate::assets::test_lod().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    let growth = a.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.skills[9] = 1;
    c.base_stats.fill(13);
    let mut bytes = [0; ITEM_SIZE];
    bytes[0] = 66;
    c.insert_item(&bytes, (1, 1)).unwrap();
    c.equip(c.pack_item(0).unwrap(), items, None).unwrap();
    assert_eq!(c.armor_class(items, growth), 5);
    c.hp = 1;
    c.wound(11, &mut 0, 10);
    assert_eq!(c.armor_class(items, growth), 0);
    assert!(c.place(Location::Worn(Slot::Armor), 0, (1, 1)));
    assert!(c.pack_item(0).unwrap().broken());
}

impl SaveCharacter {
    /// 0x482700 combines the Speed effect, saved AC bonus and worn gear.
    /// This covers base items and skill ranks, before spells and enchantments.
    pub fn armor_class(&self, items: &ItemsTable, growth: &Growth) -> u16 {
        let mut ac = growth.effect(self, 4) + i32::from(i16::from_le_bytes([self.raw[0x30], self.raw[0x31]]));
        for slot in Slot::ALL {
            if let Some(item) = self.intact(slot, items)
                && let Ok(base) = item.mod1.parse::<u8>()
            {
                ac = ac.saturating_add(i32::from(base)).saturating_add(item.mod2);
                if matches!(slot, Slot::Armor | Slot::OffHand)
                    && let Some(i) = item.gear_skill()
                {
                    ac += i32::from(self.skills[i] & 63);
                }
            }
        }
        ac.clamp(0, u16::MAX.into()) as u16
    }
    pub fn wound(&mut self, damage: i16, conditions: &mut u32, now_minutes: u64) {
        if damage <= 0 {
            return;
        }
        *conditions &= !(1 << 2);
        self.hp = self.hp.saturating_sub(i32::from(damage));
        if self.hp <= 0 {
            let endurance = i32::from(self.base_stats[3]);
            *conditions |= if self.hp + endurance > 0 { 1 << 13 } else { 1 << 14 };
            if self.hp <= -10
                && let Some(armor) = self.link(Slot::Armor)
            {
                self.raw[ITEMS + armor * ITEM_SIZE + FLAGS] |= 2;
            }
        }
        self.sync_conditions(*conditions, now_minutes);
    }
}
