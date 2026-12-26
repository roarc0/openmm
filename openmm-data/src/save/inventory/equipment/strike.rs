//! Base physical damage (0x47e410, 0x47ead0) and equipment delay (0x481a80).
use super::*;
use crate::assets::progression::Growth;

#[test]
#[ignore = "uses installed MM6 items and executable"]
fn physical_attack_depends_on_actual_equipment() {
    let a = crate::assets::test_lod().unwrap();
    let growth = a.data().growth.as_ref().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.skills.fill(1);
    c.base_stats.fill(13);
    assert!(c.strike(items, growth, true, || 0).is_none());
    assert_eq!(c.strike(items, growth, false, || 0), Some((1, 100)));
    for (id, ranged, expected) in [(2, false, (6, 90)), (42, true, (5, 100))] {
        let mut bytes = [0; ITEM_SIZE];
        bytes[0] = id;
        c.insert_item(&bytes, (1, 1)).unwrap();
        c.equip(c.pack_item(0).unwrap(), items, None).unwrap();
        assert_eq!(c.strike(items, growth, ranged, || 0), Some(expected));
    }
    assert_eq!(c.weapon_sound(items, false), 84);
    assert_eq!(c.weapon_sound(items, true), 71);
    for id in SWINGS {
        assert!(a.dsounds().unwrap().get_by_id(id).is_some());
    }
    assert_eq!(c.damage_range(items, growth, false), Some((6, 12)));
    assert_eq!(c.attack_bonus(items, growth, false), 4);
    assert_eq!(c.attack_bonus(items, growth, true), 1);
    assert_eq!(c.strike(items, growth, false, || 2), Some((12, 90)));
    c.skills[1] = 0x40 | 7;
    assert_eq!(c.melee_initiative(items, growth, 0), 83);
    c.raw[ITEMS + 12] = 41;
    assert_eq!(c.melee_initiative(items, growth, 0), 63);
    c.grant_personal(crate::save::buffs::Personal::Haste, 0, 1, 100);
    assert_eq!(c.melee_initiative(items, growth, 99), 38);
    assert_eq!(c.melee_initiative(items, growth, 100), 63);
    c.raw[ITEMS + FLAGS] |= 2;
    assert_eq!(c.weapon_sound(items, false), 83);
    assert_eq!(c.strike(items, growth, false, || 0), Some((1, 100)));
}

#[test]
fn dice_have_bounded_rolls() {
    assert_eq!(roll("1d9", true, &mut || 8), Some(18));
    assert_eq!(roll("3d3", false, &mut || 0), Some(3));
    assert_eq!(roll("1d0", false, &mut || 0), None);
    assert_eq!(roll("AC", false, &mut || 0), None);
}

fn roll(dice: &str, extra: bool, next: &mut impl FnMut() -> u64) -> Option<i32> {
    Some(crate::assets::monsters::combat::Dice::parse(dice)?.roll(extra, next))
}

/// MM6.exe jump table 0x42a408, indexed by one-based item skill. Zero is unarmed.
const SWINGS: [u32; 9] = [83, 81, 84, 85, 78, 80, 71, 83, 67];

impl SaveCharacter {
    pub fn weapon_sound(&self, items: &ItemsTable, ranged: bool) -> u32 {
        let slot = if ranged { Slot::Bow } else { Slot::MainHand };
        self.intact(slot, items)
            .and_then(|item| SWINGS.get(item.gear_skill()? + 1))
            .copied()
            .unwrap_or(SWINGS[0])
    }
    /// The opener and later attacks use the same timed recovery modifiers.
    pub fn attack_recovery(&self, base: i16, minutes: u64) -> i16 {
        if self.personal(crate::save::buffs::Personal::Haste, minutes).is_some() {
            (base - 25).max(1)
        } else {
            base
        }
    }
    pub fn melee_initiative(&self, items: &ItemsTable, growth: &Growth, minutes: u64) -> i16 {
        let fighter = self.empowered(minutes);
        let (_, delay) = fighter
            .strike(items, growth, false, || 0)
            .expect("unarmed melee is always available");
        self.attack_recovery(delay, minutes)
    }
    /// Returns damage and recovery ticks. A distant target requires a functional bow.
    pub fn strike(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        ranged: bool,
        mut next: impl FnMut() -> u64,
    ) -> Option<(i16, i16)> {
        self.strike_with(items, growth, ranged, |spec, extra| roll(spec, extra, &mut next))
    }
    pub fn damage_range(&self, items: &ItemsTable, growth: &Growth, ranged: bool) -> Option<(i16, i16)> {
        let low = self.strike(items, growth, ranged, || 0)?.0;
        let high = self
            .strike_with(items, growth, ranged, |spec, extra| {
                let (_, sides) = spec.split_once(['d', 'D'])?;
                let sides = sides.split('+').next()?.parse::<u64>().ok()?.checked_sub(1)?;
                roll(spec, extra, &mut || sides)
            })?
            .0;
        Some((low, high))
    }
    fn strike_with(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        ranged: bool,
        mut evaluate: impl FnMut(&str, bool) -> Option<i32>,
    ) -> Option<(i16, i16)> {
        let worn = |slot| {
            let item = self.intact(slot, items)?;
            Some((item, item.gear_skill()?))
        };
        let mut damage = 0i32;
        let mut weapon = None;
        let slots: &[Slot] = if ranged {
            &[Slot::Bow]
        } else {
            &[Slot::MainHand, Slot::OffHand]
        };
        for &slot in slots {
            let Some((item, index)) = worn(slot) else { continue };
            let spear = item.skill_group.eq_ignore_ascii_case("Spear") && self.link(Slot::OffHand).is_none();
            let Some(base) = evaluate(&item.mod1, spear) else {
                continue;
            };
            damage = damage.saturating_add(base).saturating_add(item.mod2);
            let ticks = growth.recovery[index + 1];
            if weapon.is_none_or(|(delay, _, _)| ticks > delay) {
                weapon = Some((ticks, index, slot));
            }
        }
        if ranged && weapon.is_none() {
            return None;
        }
        if !ranged {
            damage = damage
                .saturating_add(growth.effect(self, 0))
                .saturating_add(i32::from(self.raw[0x1572] as i8));
        }
        let mut delay = -growth.effect(self, 4);
        if let Some((ticks, index, slot)) = weapon {
            delay += i32::from(ticks);
            // 0x481df9: Expert Sword, Axe and Bow reduce recovery by skill rank.
            let skill = self.skills[index];
            if matches!(index, 1 | 3 | 5) && skill & 0xc0 != 0 {
                delay -= i32::from(skill & 63);
            }
            // 0x481e48 reads the special bonus on the slower weapon.
            let at = ITEMS + self.link(slot)? * ITEM_SIZE;
            let special = u32::from_le_bytes(self.raw[at + 12..at + 16].try_into().ok()?);
            if matches!(special, 41 | 59) || matches!(self.equipped(slot), Some(404 | 405)) {
                delay -= 20;
            }
        } else {
            delay += i32::from(growth.recovery[0]);
        }
        for slot in [Slot::Armor, Slot::OffHand] {
            if let Some((item, index)) = worn(slot)
                && matches!(item.gear_slot(), Some(Slot::Armor | Slot::OffHand))
            {
                let penalty = i32::from(growth.recovery[index + 1]);
                delay += match self.skills[index] >> 6 {
                    0 => penalty,
                    1 => penalty / 2,
                    _ => 0,
                };
            }
        }
        Some((
            damage.clamp(1, i16::MAX.into()) as i16,
            delay.clamp(1, i16::MAX.into()) as i16,
        ))
    }
}

impl SaveCharacter {
    /// 0x47e270 and 0x47e810 use Accuracy, weapon skill and attack bonuses.
    pub fn attack_bonus(&self, items: &ItemsTable, growth: &Growth, ranged: bool) -> i32 {
        let slot = if ranged { Slot::Bow } else { Slot::MainHand };
        let index = if ranged { 0x1574 } else { 0x1570 };
        let bonus = self
            .intact(slot, items)
            .and_then(|item| Some(i32::from(self.skills[item.gear_skill()?] & 63).saturating_add(item.mod2)))
            .unwrap_or_default();
        growth
            .effect(self, 5)
            .saturating_add(i32::from(self.raw[index] as i8))
            .saturating_add(bonus)
    }
}
