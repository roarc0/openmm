//! Incoming physical damage and condition changes (0x47fee0).
use super::*;
use crate::assets::progression::Growth;
use crate::monsters::bonus::BonusOutcome;

#[test]
fn landed_hits_wake_even_at_zero_and_worn_endurance_delays_death() {
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats[3] = 4;
    c.hp = 1;
    c.raw[Slot::Armor.offset()] = 1;
    c.raw[ITEMS] = 66;
    c.raw[ITEMS + 4] = 4;
    c.raw[ITEMS + 8] = 2;
    let mut mask = 1 << 2;
    c.sync_conditions(mask, 1);
    c.wound(0, &mut mask, 2);
    assert_eq!((c.hp, mask, c.condition_mask()), (1, 0, 0));
    c.wound(6, &mut mask, 3);
    assert_eq!((c.hp, mask, c.raw[ITEMS + FLAGS]), (-5, 1 << 13, 0));
    c.wound(1, &mut mask, 4);
    assert_eq!((c.hp, mask, c.raw[ITEMS + FLAGS]), (-6, (1 << 13) | (1 << 14), 2));
}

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
    let Some(a) = crate::assets::test_lod() else { return };
    let items = a.data().items_table.as_ref().unwrap();
    let growth = a.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.skills[9] = 1;
    c.base_stats.fill(13);
    let mut bytes = [0; ITEM_SIZE];
    bytes[0] = 66;
    c.insert_item(&bytes, (1, 1)).unwrap();
    c.equip(c.pack_item(0).unwrap(), items, None).unwrap();
    assert_eq!(c.armor_class(items, growth, Default::default()), 5);
    c.hp = 1;
    c.wound(11, &mut 0, 10);
    assert_eq!(c.armor_class(items, growth, Default::default()), 0);
    assert!(c.place(Location::Worn(Slot::Armor), 0, (1, 1)));
    assert!(c.pack_item(0).unwrap().broken());
}

impl SaveCharacter {
    /// 0x431C72 chooses the impact before HP loss can break armor.
    pub fn melee_impact_sound(&self, items: &ItemsTable, roll: u64) -> u32 {
        let metal = matches!(
            self.intact(Slot::Armor, items).and_then(|item| item.gear_skill()),
            Some(10 | 11)
        );
        let sounds = if metal {
            [105, 106, 107, 45]
        } else {
            [108, 109, 110, 44]
        };
        sounds[(roll % 4) as usize]
    }

    /// 0x431DEC and 0x432084 apply an Endurance-based minimum in real time.
    /// 0x482C80 never shortens a longer recovery already in progress.
    pub fn recover_from_hit(&mut self, growth: &Growth, now: u64) {
        let cost = 20 - growth.effect(&self.empowered(now), 3);
        self.recovery_delay = self
            .recovery_delay
            .max(crate::save::character::realtime_recovery(cost as i16));
    }

    /// 0x482700 combines the Speed effect, saved AC bonus and worn gear.
    pub fn armor_class(&self, items: &ItemsTable, growth: &Growth, skills: CombatSkills) -> u16 {
        let mut ac = growth.effect(self, 4)
            + i32::from(self.gear_bonuses().armor)
            + i32::from(i16::from_le_bytes([self.raw[0x30], self.raw[0x31]]));
        for slot in Slot::ALL {
            let Some(item) = self.intact(slot, items) else { continue };
            if let Ok(base) = item.mod1.parse::<u8>() {
                ac = ac.saturating_add(i32::from(base)).saturating_add(item.mod2);
            }
            // 0x483c66 scans intact equipment, including weapons with dice.
            let Some(index) = item.gear_skill() else { continue };
            let skill = self.skills[index];
            let rank = i32::from(skill & 63) + skills.armor;
            ac += match index {
                0 | 4 if skill & 0xc0 != 0 => rank,      // Expert Staff or Spear
                8 => rank * (1 + i32::from(skill >> 6)), // Shield
                9..=11 => rank,
                _ => 0,
            };
        }
        ac.clamp(0, u16::MAX.into()) as u16
    }
    /// 0x431f3e–0x431fe2: Shield, the enchantment, armor and a hand
    /// artifact each halve damage independently, before Shrinking Ray.
    pub(crate) fn reduce_missile_damage(&self, amount: i16, now: u64) -> i16 {
        let worn = |slot, id| {
            self.inspect_item(Location::Worn(slot))
                .is_some_and(|item| !item.broken() && item.id == id)
        };
        let layers = [
            self.personal(crate::save::buffs::Personal::Shield, now).is_some(),
            self.has_worn_special(36),
            worn(Slot::Armor, 408),
            worn(Slot::MainHand, 423) || worn(Slot::OffHand, 423),
        ];
        amount >> layers.into_iter().filter(|&active| active).count()
    }

    pub fn wound(&mut self, damage: i16, conditions: &mut u32, now_minutes: u64) {
        self.wound_at_tick(
            damage,
            conditions,
            now_minutes.saturating_mul(crate::utils::time::TICKS_PER_MINUTE),
        );
    }

    pub fn wound_at_tick(&mut self, damage: i16, conditions: &mut u32, ticks: u64) {
        if damage < 0 {
            return;
        }
        *conditions &= !(1 << 2);
        self.hp = self.hp.saturating_sub(i32::from(damage));
        if self.hp <= 0 {
            // 0x47FF33 adds worn Endurance to the base stat before breaking armor.
            let endurance = i32::from(self.base_stats[3]) + i32::from(self.gear_bonuses().attributes[3]);
            let newly_dead = self.hp + endurance <= 0 && *conditions & (1 << 14) == 0;
            *conditions |= if self.hp + endurance > 0 { 1 << 13 } else { 1 << 14 };
            if (newly_dead || self.hp <= -10)
                && let Some(armor) = self.link(Slot::Armor)
            {
                self.raw[ITEMS + armor * ITEM_SIZE + FLAGS] |= 2;
            }
        }
        self.sync_conditions_at_tick(*conditions, ticks);
    }
}

impl SaveCharacter {
    /// Apply a failed monster bonus save, retaining the original onset on repeat hits.
    pub fn apply_monster_bonus_at_tick(
        &mut self,
        effect: crate::monsters::bonus::Effect,
        conditions: &mut u32,
        ticks: u64,
    ) -> BonusOutcome {
        use crate::monsters::bonus::Effect::*;
        let protection = match effect {
            Disease1 | Disease2 | Disease3 => Some(18u32),
            Insane => Some(19),
            Paralyze => Some(20),
            Poison1 | Poison2 | Poison3 => Some(21),
            Sleep => Some(22),
            Stone => Some(23),
            _ => None,
        };
        if let Some(id) = protection {
            for slot in Slot::ALL {
                let Some(index) = self.link(slot) else { continue };
                let start = ITEMS + index * ITEM_SIZE;
                if self.raw[start + FLAGS] & 2 != 0 {
                    continue;
                }
                if self.raw[start + 12..start + 16] == id.to_le_bytes()
                    || (id == 21 && slot == Slot::Cloak && self.equipped(slot) == Some(410))
                    || (id == 23 && matches!(slot, Slot::MainHand | Slot::OffHand) && self.equipped(slot) == Some(423))
                {
                    return BonusOutcome::Blocked;
                }
            }
        }
        let mut outcome = BonusOutcome::Applied;
        match effect {
            Age => {
                let age = i16::from_le_bytes([self.raw[0x36], self.raw[0x37]]);
                self.raw[0x36..0x38].copy_from_slice(&age.wrapping_add(1).to_le_bytes());
            }
            DrainSp => self.sp = 0,
            _ => {
                let bit = 1u32 << (effect as u8);
                if *conditions & bit != 0 {
                    outcome = BonusOutcome::Repeat;
                }
                *conditions |= bit;
                if matches!(effect, Unconscious | Dead | Eradicated) {
                    self.hp = self.hp.min(0);
                }
                if matches!(effect, Dead | Eradicated) {
                    self.sp = self.sp.min(0);
                }
                self.sync_conditions_at_tick(*conditions, ticks);
            }
        }
        outcome
    }
}

#[test]
fn melee_status_respects_worn_protection_and_survives_reload() {
    use crate::monsters::bonus::Effect::*;
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    let mut mask = 0;
    c.raw[Slot::Armor.offset()] = 1;
    c.raw[ITEMS + 12] = 21;
    assert_eq!(
        c.apply_monster_bonus_at_tick(Poison2, &mut mask, 10),
        BonusOutcome::Blocked
    );
    c.raw[ITEMS + FLAGS] = 2;
    assert_eq!(
        c.apply_monster_bonus_at_tick(Poison2, &mut mask, 10),
        BonusOutcome::Applied
    );
    assert_eq!(
        c.apply_monster_bonus_at_tick(Poison2, &mut mask, 20),
        BonusOutcome::Repeat
    );
    c.hp = 50;
    c.sp = 30;
    assert_eq!(
        c.apply_monster_bonus_at_tick(Dead, &mut mask, 25),
        BonusOutcome::Applied
    );
    let loaded = SaveCharacter::parse(&c.to_bytes());
    assert_eq!(
        (loaded.hp, loaded.sp, loaded.condition_mask()),
        (0, 0, (1 << 8) | (1 << 14))
    );
}

#[test]
#[ignore = "installed MM6 armor, sound and growth tables"]
fn melee_impacts_follow_intact_armor_and_preserve_longer_recovery() {
    let a = crate::assets::test_lod().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    let growth = a.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.skills.fill(1);
    c.base_stats.fill(13);
    c.recover_from_hit(growth, 0);
    assert_eq!(c.recovery_delay, 42);
    c.recovery_delay = 100;
    c.recover_from_hit(growth, 0);
    assert_eq!(c.recovery_delay, 100);
    let mut bytes = [0; ITEM_SIZE];
    let armor = items.items.iter().find(|item| item.gear_skill() == Some(10)).unwrap();
    bytes[..2].copy_from_slice(&armor.id.to_le_bytes());
    c.insert_item(&bytes, (1, 1)).unwrap();
    c.equip(c.pack_item(0).unwrap(), items, None).unwrap();
    let sounds = |c: &SaveCharacter| [0, 1, 2, 3].map(|roll| c.melee_impact_sound(items, roll));
    let metal = sounds(&c);
    assert_eq!(metal, [105, 106, 107, 45]);
    c.hp = 1;
    c.wound(11, &mut 0, 10);
    let broken = sounds(&c);
    assert_eq!(broken, [108, 109, 110, 44]);
    for id in metal.into_iter().chain(broken).chain([47]) {
        assert!(a.dsounds().unwrap().get_by_id(id).is_some());
    }
}
