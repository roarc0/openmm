//! Numeric modifiers from equipped MM6 items. The base item AC and weapon
//! dice are handled by wounds and strike, respectively.
use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::character::CHARACTER_SIZE;

    fn wear(c: &mut SaveCharacter, slot: Slot, id: u32, standard: u32, strength: i32, special: u32) {
        let index = slot as usize;
        c.raw[slot.offset()] = index as u8 + 1;
        let at = ITEMS + index * ITEM_SIZE;
        for (i, value) in [id, standard, strength as u32, special].into_iter().enumerate() {
            c.raw[at + i * 4..at + i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
    }

    #[test]
    fn periodic_gear_stacks_once_and_ignores_broken_items() {
        let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        wear(&mut c, Slot::Ring1, 120, 0, 0, 37);
        wear(&mut c, Slot::Ring2, 120, 0, 0, 37);
        wear(&mut c, Slot::Armor, 66, 0, 0, 38);
        wear(&mut c, Slot::MainHand, 415, 0, 0, 0);
        c.base_stats[3] = 10;
        c.hp = 4;
        let mut mask = 0;
        c.worn_steps(2, 10, 1, &mut mask, 10);
        assert_eq!((c.hp, c.sp), (4, 1));
        c.raw[ITEMS + Slot::MainHand as usize * ITEM_SIZE + FLAGS] = 2;
        c.worn_steps(10, 9, 1, &mut mask, 60);
        assert_eq!((c.hp, c.sp), (9, 1));
        wear(&mut c, Slot::Ring1, 120, 0, 0, 17);
        assert!(c.gear_bonuses().recovery);
        c.raw[ITEMS + Slot::Ring1 as usize * ITEM_SIZE + FLAGS] = 2;
        assert!(!c.gear_bonuses().recovery);
    }
    #[test]
    fn missile_protections_stack_once_per_source_and_ignore_broken_gear() {
        use crate::save::buffs::Personal;
        let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        wear(&mut c, Slot::Ring1, 120, 0, 0, 36);
        wear(&mut c, Slot::Ring2, 120, 0, 0, 36);
        assert_eq!(c.reduce_missile_damage(63, 1), 31);
        wear(&mut c, Slot::Armor, 408, 0, 0, 0);
        wear(&mut c, Slot::OffHand, 423, 0, 0, 0);
        wear(&mut c, Slot::MainHand, 423, 0, 0, 0);
        c.grant_personal(Personal::Shield, 1, 1, 100);
        assert_eq!(c.reduce_missile_damage(63, 1), 3);
        assert_eq!(c.reduce_missile_damage(63, 101), 7);
        for slot in [Slot::Ring1, Slot::Armor, Slot::MainHand] {
            c.raw[ITEMS + slot as usize * ITEM_SIZE + FLAGS] |= 2;
        }
        let mut c = SaveCharacter::parse(&c.to_bytes());
        assert_eq!(c.reduce_missile_damage(63, 101), 15);
        for slot in [Slot::OffHand, Slot::Ring2] {
            c.raw[ITEMS + slot as usize * ITEM_SIZE + FLAGS] |= 2;
        }
        assert_eq!(c.reduce_missile_damage(63, 101), 63);
    }

    #[test]
    fn worn_bonuses_stack_without_becoming_permanent() {
        let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        wear(&mut c, Slot::Ring1, 120, 5, 6, 0);
        wear(&mut c, Slot::Ring2, 120, 6, 8, 0);
        wear(&mut c, Slot::Ring3, 120, 0, 0, 42);
        wear(&mut c, Slot::Ring4, 120, 12, 14, 0);
        wear(&mut c, Slot::Ring5, 120, 0, 0, 1);
        let b = c.gear_bonuses();
        assert_eq!(b.attributes, [1, 1, 1, 1, 9, 7, 1]);
        assert_eq!(b.resistances, [11, 25, 11, 11, 0]);
        assert_eq!((b.hp, b.sp, b.armor, b.level), (1, 1, 1, 0));
        assert!(c.place(Location::Worn(Slot::Ring2), 0, (1, 1)));
        c.raw[ITEMS + Slot::Ring3 as usize * ITEM_SIZE + FLAGS] |= 2;
        let saved = SaveCharacter::parse(&c.to_bytes());
        assert_eq!(saved.gear_bonuses().attributes, [0, 0, 0, 0, 0, 6, 0]);
        assert_eq!(saved.stat_bonuses, [0; 7]);
        assert_eq!(saved.resistance_bonuses, [0; 5]);
    }

    #[test]
    fn relics_override_random_modifiers_and_can_lower_stats() {
        let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        wear(&mut c, Slot::MainHand, 417, 1, 99, 42);
        wear(&mut c, Slot::OffHand, 423, 0, 0, 0);
        wear(&mut c, Slot::Helm, 424, 0, 0, 0);
        let b = c.gear_bonuses();
        assert_eq!(b.attributes, [20, 0, 0, 20, -70, 20, 20]);
        assert_eq!(b.armor, -10);
        assert_eq!(b.resistances, [50, 50, 50, 50, 0]);
    }

    #[test]
    #[ignore = "installed MM6 class, item and attribute effect tables"]
    fn enchanted_gear_changes_vitals_armor_and_spell_resistance() {
        let Some(a) = crate::assets::test_lod() else { return };
        let growth = a.data().growth.as_ref().unwrap();
        let items = a.data().items_table.as_ref().unwrap();
        let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        let c = &mut party.characters[0];
        c.level = 1;
        c.base_stats.fill(13);
        wear(c, Slot::Ring1, 120, 0, 0, 25);
        wear(c, Slot::Ring2, 120, 8, 7, 0);
        wear(c, Slot::Ring3, 120, 9, 8, 0);
        wear(c, Slot::Ring4, 120, 10, 9, 0);
        wear(c, Slot::Ring5, 120, 11, 10, 0);
        assert_eq!(growth.maxima(c), Some((61, 0)));
        assert_eq!(c.armor_class(items, growth, Default::default()), 9);
        c.class = 3;
        assert_eq!(growth.maxima(c), Some((39, 36)));
        assert_eq!(party.resist_spell(&[], 0, 0, Some(growth), "Fire", 32, || 30), 2);
        assert_eq!(party.resist_spell(&[], 0, 0, Some(growth), "Cold", 32, || 30), 32);
    }
}

/// Runtime order matches SaveCharacter, including Speed before Accuracy.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GearBonuses {
    pub attributes: [i16; 7],
    pub hp: i16,
    pub sp: i16,
    pub armor: i16,
    pub resistances: [i16; 5],
    pub level: i16,
    regenerate: bool,
    mana: bool,
    drain: bool,
    pub recovery: bool,
}

impl SaveCharacter {
    /// 0x482eaa walks sixteen one-based links. Never bake derived bonuses
    /// into party.bin or require identification to benefit from an item.
    pub fn gear_bonuses(&self) -> GearBonuses {
        let mut total = GearBonuses::default();
        for slot in Slot::ALL {
            let Some(i) = self.link(slot) else { continue };
            let at = ITEMS + i * ITEM_SIZE;
            let record = &self.raw[at..at + ITEM_SIZE];
            if record[FLAGS] & 2 != 0 {
                continue;
            }
            let Some(id) = number(record) else { continue };
            let field = |offset: usize| i32::from_le_bytes(record[offset..offset + 4].try_into().unwrap());
            if id >= 400 {
                total.regenerate |= id == 407;
                total.drain |= id == 415;
                total.artifact(id);
                continue;
            }
            let standard = field(4);
            let strength = field(8).clamp(i16::MIN.into(), i16::MAX.into()) as i16;
            if (1..=14).contains(&standard) {
                total.add((standard - 1) as usize, strength);
            }
            let special = field(12);
            if id < 135 {
                total.regenerate |= matches!(special, 37 | 44 | 50 | 54);
                total.mana |= matches!(special, 38 | 47 | 55);
                total.recovery |= special == 17;
            }
            total.special(special, standard);
        }
        total
    }

    pub(crate) fn resistance_with_gear(&self, index: usize) -> i32 {
        i32::from(self.resistances[index])
            + i32::from(self.resistance_bonuses[index])
            + i32::from(self.gear_bonuses().resistances[index])
    }
}

// 0x482e80 selectors follow STDitems.txt. 0x47d8b5 and 0x47d8d5
// map selector 4 to character +0x28 and selector 5 to +0x24.
const MIGHT: usize = 0;
const INTELLECT: usize = 1;
const PERSONALITY: usize = 2;
const ENDURANCE: usize = 3;
const ACCURACY: usize = 4;
const SPEED: usize = 5;
const LUCK: usize = 6;
const HP: usize = 7;
const SP: usize = 8;
const ARMOR: usize = 9;
const FIRE: usize = 10;
const POISON: usize = 13;

impl GearBonuses {
    fn add(&mut self, stat: usize, amount: i16) {
        let target = match stat {
            ACCURACY => &mut self.attributes[5],
            SPEED => &mut self.attributes[4],
            MIGHT..=LUCK => &mut self.attributes[stat],
            HP => &mut self.hp,
            SP => &mut self.sp,
            ARMOR => &mut self.armor,
            FIRE..=POISON => &mut self.resistances[stat - FIRE],
            _ => return,
        };
        *target = target.saturating_add(amount);
    }

    // 0x4831bd checks a matching standard bonus before the special
    // dispatch. Magic resistance uses selector 23, outside this switch.
    fn special(&mut self, id: i32, standard: i32) {
        let mut add = |stat: usize, n| {
            if standard != stat as i32 + 1 {
                self.add(stat, n)
            }
        };
        match id {
            1 => {
                for i in FIRE..=POISON {
                    add(i, 10)
                }
            }
            2 => {
                for i in MIGHT..=LUCK {
                    add(i, 10)
                }
            }
            25 => self.level += 5,
            42 => {
                for i in MIGHT..=POISON {
                    add(i, 1)
                }
            }
            43 => {
                add(ENDURANCE, 10);
                add(HP, 10);
                add(ARMOR, 10);
            }
            44 => add(HP, 10),
            45 => {
                add(ACCURACY, 5);
                add(SPEED, 5);
            }
            46 => add(MIGHT, 25),
            47 => add(SP, 10),
            48 => {
                add(ENDURANCE, 15);
                add(ARMOR, 5);
            }
            49 => {
                add(INTELLECT, 10);
                add(LUCK, 10);
            }
            50 => add(FIRE, 30),
            51 => {
                add(INTELLECT, 10);
                add(SPEED, 10);
                add(SP, 10);
            }
            52 => {
                add(ENDURANCE, 10);
                add(ACCURACY, 10);
            }
            53 => {
                add(MIGHT, 10);
                add(PERSONALITY, 10);
            }
            54 => add(ENDURANCE, 15),
            55 => add(LUCK, 15),
            56 => {
                add(MIGHT, 5);
                add(ENDURANCE, 5);
            }
            57 => {
                add(INTELLECT, 5);
                add(PERSONALITY, 5);
            }
            _ => {}
        }
    }

    // 0x482f44 dispatches IDs 401..429. Poseidon and Apollo use the
    // additional selector tables at 0x483748 and 0x483760.
    fn artifact(&mut self, id: u16) {
        match id {
            401 | 402 => self.add(MIGHT, 20),
            403 => self.add(MIGHT, 30),
            404 => self.add(SP, 40),
            406 => {
                self.add(HP, 25);
                for i in FIRE..=POISON {
                    self.add(i, 10)
                }
            }
            407 => self.add(ENDURANCE, 30),
            408 => self.add(ACCURACY, 30),
            409 => {
                for i in MIGHT..=LUCK {
                    self.add(i, 10)
                }
                self.add(SP, 25);
            }
            410 => self.add(LUCK, 30),
            411 => self.add(SPEED, 30),
            412 => self.add(SP, 30),
            413 => self.add(SP, 25),
            414 => self.add(SP, 20),
            415 => self.add(LUCK, 20),
            416 => self.add(FIRE, 25),
            417 => {
                for i in [MIGHT, ENDURANCE, ACCURACY] {
                    self.add(i, 20)
                }
                self.add(SPEED, -10);
                self.add(ARMOR, -10);
            }
            418 => {
                self.add(HP, 100);
                self.add(LUCK, -50);
            }
            419 => {
                self.add(MIGHT, 50);
                self.add(ENDURANCE, 20);
                self.add(INTELLECT, -30);
            }
            420 => {
                for i in FIRE..=POISON {
                    self.add(i, -10)
                }
            }
            421 => {
                self.add(ENDURANCE, -30);
                self.add(LUCK, 20);
                for i in FIRE..=POISON {
                    self.add(i, 20)
                }
            }
            422 | 429 => {
                for i in [HP, SP, LUCK] {
                    self.add(i, 50)
                }
                self.add(if id == 422 { INTELLECT } else { PERSONALITY }, -50);
            }
            423 => {
                self.add(LUCK, 20);
                self.add(SPEED, -20);
            }
            424 => {
                self.add(SPEED, -40);
                for i in FIRE..=POISON {
                    self.add(i, 50)
                }
            }
            425 => {
                self.add(MIGHT, 100);
                self.add(SPEED, -40);
            }
            426 => {
                self.add(SPEED, 100);
                self.add(ACCURACY, -40);
            }
            427 => {
                self.add(PERSONALITY, 100);
                self.add(LUCK, -40);
            }
            428 => {
                self.add(INTELLECT, 100);
                self.add(MIGHT, -40);
            }
            _ => {}
        }
    }
}

impl SaveCharacter {
    /// Five-minute equipment pass (MM6.exe 0x4879f0). Apply healing before drain.
    pub fn worn_steps(&mut self, steps: u64, max_hp: i16, max_sp: i16, mask: &mut u32, now: u64) {
        let gear = self.gear_bonuses();
        if gear.mana && self.sp < i32::from(max_sp) {
            self.sp = self
                .sp
                .saturating_add(steps.min(i32::MAX as u64) as i32)
                .min(max_sp.into());
        }
        if !gear.regenerate && !gear.drain {
            return;
        }
        for remaining in (0..steps).rev() {
            if !Self::can_receive_healing(*mask) {
                break;
            }
            if gear.regenerate && self.hp < i32::from(max_hp) {
                self.hp += 1;
                if self.hp > 0 {
                    self.wake_from_unconsciousness(mask);
                }
            }
            if gear.drain {
                self.hp = self.hp.saturating_sub(1);
                if self.hp < 0 {
                    *mask |= 1 << 13;
                }
                if self.hp.saturating_add(i32::from(self.base_stats[3])) < 1 {
                    *mask |= 1 << 14;
                }
            }
            self.sync_conditions(*mask, (now / 5).saturating_sub(remaining) * 5);
            if !gear.drain && self.hp >= i32::from(max_hp) {
                break;
            }
        }
    }
}
