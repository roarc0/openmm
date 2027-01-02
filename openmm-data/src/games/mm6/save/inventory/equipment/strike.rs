//! Base physical damage (0x47e410, 0x47ead0) and equipment delay (0x481a80).
use super::*;
use crate::assets::{
    monsters::{combat::Combat, resist::Damage},
    progression::Growth,
};

#[test]
#[ignore = "uses installed MM6 items and executable"]
fn physical_attack_depends_on_actual_equipment() {
    let Some(a) = crate::assets::test_lod() else { return };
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
    assert_eq!(c.damage_range(items, growth, Default::default(), false), Some((6, 12)));
    assert_eq!(c.attack_bonus(items, growth, Default::default(), false), 4);
    assert_eq!(c.attack_bonus(items, growth, Default::default(), true), 1);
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

/// Keep weapon-specific bonuses until impact. A shot may hit a different
/// monster after the archer has changed equipment.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeaponDamage {
    base: i32,
    demon: i32,
    dragon: i32,
    elements: [(u8, u8, i16); 2],
    drains: i16,
    explosive: bool,
    force: bool,
}

impl WeaponDamage {
    // 0x47e4b0 and 0x47e5ce test each hand independently before adding
    // Might and Heroism. 0x47eb40 uses the same special bonuses for bows.
    fn add_weapon(&mut self, amount: i32, id: u16, special: u32) {
        self.base = self.base.saturating_add(amount);
        self.explosive |= special == 3 || id == 405;
        self.drains += i16::from(matches!(special, 16 | 41) || id == 400);
        // VI 0x430fba..0x431287. The elemental addend bypasses resistance,
        // even on physical immunity.
        let element = match (id, special) {
            (415, _) => (20, 20, 903),
            (420, _) => (20, 20, 902),
            (416, _) => (30, 30, 900),
            (_, 4..=6) => {
                let tier = special as u8 - 3;
                (3 * tier, 4 * tier, 901)
            }
            (_, 7..=9) => {
                let tier = special as u8 - 6;
                (2 * tier, 5 * tier, 902)
            }
            (_, 10..=12) => {
                let tier = special as u8 - 9;
                (tier, 6 * tier, 900)
            }
            (_, 13) => (5, 5, 903),
            (_, 14) => (8, 8, 903),
            (_, 15) => (12, 12, 903),
            (_, 46) => (10, 20, 900),
            _ => (0, 0, 0),
        };
        let index = usize::from(self.elements[0].0 != 0);
        self.elements[index] = element;
        if id == 402 || special == 39 {
            self.demon = self.demon.saturating_add(amount);
        }
        if id == 402 || special == 40 {
            self.dragon = self.dragon.saturating_add(amount);
        }
    }

    /// Separate the resisted hit from the unresisted addend. Only the former
    /// contributes to drain, flinch and the attacker's hit reaction.
    pub fn on_hit(
        self,
        enemy: Option<Combat>,
        kind: Damage,
        conditions: u32,
        stone: bool,
        mut roll: impl FnMut() -> u64,
    ) -> (i16, i16) {
        let physical = if stone {
            0
        } else {
            let raw = self.against(enemy.map_or(0, |e| e.monster_id));
            let amount = crate::save::rest::fatigue::outgoing_damage(conditions, raw);
            enemy.map_or(amount, |e| e.resist(kind, amount, &mut roll))
        };
        (physical, self.elemental(roll))
    }

    fn elemental(self, mut roll: impl FnMut() -> u64) -> i16 {
        self.elements
            .into_iter()
            .map(|(low, high, _)| {
                i16::from(low)
                    + if high == low {
                        0
                    } else {
                        (roll() % u64::from(high - low + 1)) as i16
                    }
            })
            .sum()
    }

    /// 0x43145E and 0x431AF6 request one additional overlay per elemental bonus.
    pub fn overlays(self) -> [Option<i16>; 2] {
        self.elements.map(|(_, _, id)| (id != 0).then_some(id))
    }

    pub fn explodes(self) -> bool {
        self.explosive
    }

    pub fn drain(self, physical: i16, remaining_hp: i16) -> i16 {
        if remaining_hp > 0 {
            self.drains * (physical / 5)
        } else {
            0
        }
    }

    /// VI 0x43137b..0x431419. A resisted Force hit still gives the ordinary push.
    pub fn impulse(self, damage: i16, max_hp: i16, enemy: Option<Combat>, roll: impl FnOnce() -> u64) -> (i16, i16) {
        let force = damage > 0 && self.force && enemy.is_none_or(|e| e.accepts_magic(roll()));
        (Self::push(damage, max_hp, force), if force { 20 } else { 0 })
    }

    fn push(damage: i16, max_hp: i16, force: bool) -> i16 {
        if damage <= 0 {
            return 0;
        }
        let parts = 20 * i32::from(damage) / i32::from(max_hp.max(1));
        if force { 500 } else { 50 * parts.min(10) as i16 }
    }

    pub fn against(self, monster_id: u16) -> i16 {
        let extra = match monster_id {
            25..=30 => self.demon,
            31..=42 => self.dragon,
            _ => 0,
        };
        self.base.saturating_add(extra).clamp(1, i16::MAX.into()) as i16
    }
}

impl From<i16> for WeaponDamage {
    fn from(value: i16) -> Self {
        Self {
            base: value.into(),
            ..Self::default()
        }
    }
}

/// MM6.exe jump table 0x42a408, indexed by one-based item skill. Zero is unarmed.
const SWINGS: [u32; 9] = [83, 81, 84, 85, 78, 80, 71, 83, 67];

impl SaveCharacter {
    /// 0x430ec2, 0x431531 and 0x422c56 test the Cursed condition.
    pub fn curse_fails(mask: u32, roll: impl FnOnce() -> u64) -> bool {
        mask & 1 != 0 && roll() % 100 < 50
    }

    /// MM6 0x429fab. Use the installed spell token except for two overrides.
    pub fn wand_spell(&self, db: &ItemsTable) -> Option<usize> {
        let item = self.inspect_item(Location::Worn(Slot::MainHand))?;
        let info = db.get(item.id)?;
        if item.broken() || item.charges() == 0 || !info.equip_stat.eq_ignore_ascii_case("weaponw") {
            return None;
        }
        let spell = match item.id {
            153 => 86,
            154 => 90,
            _ => info.mod1.strip_prefix(['S', 's'])?.parse().ok()?,
        };
        (1..=99).contains(&spell).then_some(spell)
    }

    /// Return the removed item ID only when the last charge was spent.
    pub fn spend_charge(&mut self, db: &ItemsTable) -> Option<u16> {
        self.wand_spell(db)?;
        let slot = Slot::MainHand;
        let item = self.inspect_item(Location::Worn(slot))?;
        let at = ITEMS + self.link(slot)? * ITEM_SIZE;
        let left = item.charges() - 1;
        if left > 0 {
            self.raw[at + 16..at + 20].copy_from_slice(&left.to_le_bytes());
            return None;
        }
        self.raw[at..at + ITEM_SIZE].fill(0);
        self.raw[slot.offset()..slot.offset() + 4].fill(0);
        Some(item.id)
    }

    /// An intact main-hand ancient weapon takes priority over an equipped bow.
    pub fn has_blaster(&self) -> bool {
        self.inspect_item(Location::Worn(Slot::MainHand))
            .is_some_and(|item| matches!(item.id, 64 | 65) && !item.broken())
    }

    pub fn weapon_sound(&self, items: &ItemsTable, ranged: bool) -> u32 {
        let slot = if ranged && !self.has_blaster() {
            Slot::Bow
        } else {
            Slot::MainHand
        };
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
    /// Returns damage and recovery ticks. A ranged strike requires an intact bow or blaster.
    pub fn strike(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        ranged: bool,
        next: impl FnMut() -> u64,
    ) -> Option<(i16, i16)> {
        self.roll_attack(items, growth, Default::default(), ranged, next)
            .map(|(damage, delay)| (damage.against(0), delay))
    }
    pub fn roll_attack(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        skills: CombatSkills,
        ranged: bool,
        mut next: impl FnMut() -> u64,
    ) -> Option<(WeaponDamage, i16)> {
        self.strike_with(items, growth, skills, ranged, |item, extra, master_dagger| {
            let amount = roll(&item.mod1, extra, &mut next)?.saturating_add(item.mod2);
            // 0x47e50b and 0x47e62f draw once per Master dagger, after its dice.
            Some(if master_dagger && next() % 100 < 10 {
                amount.saturating_mul(3)
            } else {
                amount
            })
        })
    }
    pub fn damage_range(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        skills: CombatSkills,
        ranged: bool,
    ) -> Option<(i16, i16)> {
        // A character sheet describes ordinary rolls with no target or critical hit.
        let bound = |high: bool| {
            let (damage, _) = self.strike_with(items, growth, skills, ranged, |item, extra, _| {
                let dice = crate::assets::monsters::combat::Dice::parse(&item.mod1)?;
                let (min, max) = dice.bounds(extra);
                Some((if high { max } else { min }).saturating_add(item.mod2))
            })?;
            Some(damage.against(0))
        };
        let (low, high) = (bound(false)?, bound(true)?);
        Some((low, high))
    }
    fn strike_with(
        &self,
        items: &ItemsTable,
        growth: &Growth,
        skills: CombatSkills,
        ranged: bool,
        mut evaluate: impl FnMut(&ItemInfo, bool, bool) -> Option<i32>,
    ) -> Option<(WeaponDamage, i16)> {
        let worn = |slot| {
            let item = self.intact(slot, items)?;
            Some((item, item.gear_skill()?))
        };
        let mut damage = WeaponDamage::default();
        let mut weapon = None;
        // Both character-sheet ranges use the main-hand weapon dice for
        // blasters (0x47ee15), without Might, Heroism or off-hand damage.
        let blaster = self.has_blaster();
        let slots: &[Slot] = if blaster {
            &[Slot::MainHand]
        } else if ranged {
            &[Slot::Bow]
        } else {
            &[Slot::MainHand, Slot::OffHand]
        };
        for &slot in slots {
            let Some((item, index)) = worn(slot) else { continue };
            let spear = item.skill_group.eq_ignore_ascii_case("Spear") && self.link(Slot::OffHand).is_none();
            let master_dagger = index == 2 && self.skills[index] & 0x80 != 0;
            let Some(base) = evaluate(item, spear, master_dagger) else {
                continue;
            };
            let at = ITEMS + self.link(slot)? * ITEM_SIZE;
            let special = u32::from_le_bytes(self.raw[at + 12..at + 16].try_into().ok()?);
            damage.add_weapon(base, item.id, special);
            // 0x483bbd..0x483be5 adds skill damage separately from slaying.
            let skill = self.skills[index];
            if (matches!(index, 3 | 4) && skill & 0x80 != 0) || (index == 6 && skill & 0xc0 != 0) {
                damage.base += i32::from(skill & 63) + skills.weapon;
            }
            let ticks = growth.recovery[index + 1];
            if weapon.is_none_or(|(delay, _, _, _)| ticks > delay) {
                weapon = Some((ticks, index, item.id, special));
            }
        }
        if ranged && weapon.is_none() {
            return None;
        }
        if !ranged && !blaster {
            // 0x43137b scans all worn slots for Force, only on melee.
            damage.force = self.has_worn_special(24);
            damage.base = damage
                .base
                .saturating_add(growth.effect(self, 0))
                .saturating_add(i32::from(self.raw[0x1572] as i8));
        }
        let mut delay = -growth.effect(self, 4);
        if let Some((ticks, index, id, special)) = weapon {
            delay += i32::from(ticks);
            // 0x481df9: Expert Sword, Axe and Bow reduce recovery by skill rank.
            let skill = self.skills[index];
            if matches!(index, 1 | 3 | 5) && skill & 0xc0 != 0 {
                delay -= i32::from(skill & 63);
            }
            // 0x481e48 reads the special bonus on the slower weapon.
            if matches!(special, 41 | 59) || matches!(id, 404 | 405) {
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
        Some((damage, delay.clamp(1, i16::MAX.into()) as i16))
    }
}

impl SaveCharacter {
    /// 0x47e270 and 0x47e810 use Accuracy, weapon skill and attack bonuses.
    pub fn attack_bonus(&self, items: &ItemsTable, growth: &Growth, skills: CombatSkills, ranged: bool) -> i32 {
        // 0x47e82c redirects blasters to the main-hand attack modifier.
        let bow = ranged && !self.has_blaster();
        let slot = if bow { Slot::Bow } else { Slot::MainHand };
        let index = if bow { 0x1574 } else { 0x1570 };
        let bonus = self
            .intact(slot, items)
            .and_then(|item| {
                let skill = self.skills[item.gear_skill()?];
                // 0x483ac3 forces bit 6 before extracting the multiplier.
                let factor = if matches!(item.id, 64 | 65) {
                    (skill | 0x40) >> 6
                } else {
                    1
                };
                Some(((i32::from(skill & 63) + skills.weapon) * i32::from(factor)).saturating_add(item.mod2))
            })
            .unwrap_or_default();
        growth
            .effect(self, 5)
            .saturating_add(i32::from(self.raw[index] as i8))
            .saturating_add(bonus)
    }
}

#[test]
fn slaying_doubles_only_the_matching_weapon() {
    let mut damage = WeaponDamage::from(5);
    damage.add_weapon(6, 2, 39);
    damage.add_weapon(7, 1, 40);
    for (id, expected) in [(24, 18), (25, 24), (30, 24), (31, 25), (42, 25), (43, 18)] {
        assert_eq!(damage.against(id), expected);
    }
    let mut relic = WeaponDamage::default();
    relic.add_weapon(10, 402, 39);
    assert_eq!(relic.against(25), 20);
    assert_eq!(relic.against(42), 20);
    assert_eq!(relic.against(43), 10);
}

#[test]
#[ignore = "uses installed MM6 items and growth tables"]
fn dagger_mastery_rolls_per_hand_and_arrows_keep_their_enchantment() {
    let Some(a) = crate::assets::test_lod() else { return };
    let growth = a.data().growth.as_ref().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.skills.fill(1);
    let dagger = items.items.iter().find(|item| item.gear_skill() == Some(2)).unwrap();
    let dice = dagger.mod1.split_once(['d', 'D']).unwrap().0.parse::<usize>().unwrap();
    let d = dice as i16 + dagger.mod2 as i16;
    for (slot, id, special) in [
        (Slot::MainHand, dagger.id, 39),
        (Slot::OffHand, dagger.id, 40),
        (Slot::Bow, 42, 40),
    ] {
        c.raw[slot.offset()] = slot as u8 + 1;
        let at = ITEMS + slot as usize * ITEM_SIZE;
        c.raw[at..at + 2].copy_from_slice(&id.to_le_bytes());
        c.raw[at + 12] = special;
    }
    c.skills[2] = 0x40 | 8;
    let ordinary = c.damage_range(items, growth, Default::default(), false).unwrap();
    assert_eq!(ordinary.0, 2 * d);
    assert_eq!(c.strike(items, growth, false, || 0).unwrap().0, ordinary.0);
    c.skills[2] = 0x80 | 8;
    assert_eq!(c.damage_range(items, growth, Default::default(), false), Some(ordinary));
    let mut draws = [9, 10]
        .into_iter()
        .flat_map(|proc| std::iter::repeat_n(0, dice).chain([proc]));
    let (hit, _) = c
        .roll_attack(items, growth, Default::default(), false, || draws.next().unwrap())
        .unwrap();
    assert_eq!(draws.next(), None);
    assert_eq!(hit.against(0), 4 * d);
    assert_eq!(hit.against(25), 7 * d);
    assert_eq!(hit.against(31), 5 * d);
    let (arrow, _) = c.roll_attack(items, growth, Default::default(), true, || 0).unwrap();
    c.raw[ITEMS + Slot::Bow as usize * ITEM_SIZE + FLAGS] |= 2;
    assert!(c.roll_attack(items, growth, Default::default(), true, || 0).is_none());
    assert_eq!(arrow.against(31), 10);
    assert_eq!(arrow.against(30), 5);
}

#[test]
#[ignore = "uses installed MM6 blasters and recovery table"]
fn blaster_replaces_bow_at_every_range_until_broken() {
    let Some(a) = crate::assets::test_lod() else { return };
    let growth = a.data().growth.as_ref().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    for (id, low, high, bonus) in [(64u8, 11, 23, 8), (65, 17, 37, 12)] {
        let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
        c.base_stats.fill(13);
        c.skills.fill(1);
        for weapon in [42, id] {
            let mut record = [0; ITEM_SIZE];
            record[0] = weapon;
            c.insert_item(&record, (1, 1)).unwrap();
            c.equip(c.pack_item(0).unwrap(), items, None).unwrap();
        }
        let mut c = SaveCharacter::parse(&c.to_bytes());
        assert!(c.has_blaster());
        c.raw[0x1570] = 2;
        c.raw[0x1572] = 10;
        for ranged in [false, true] {
            assert_eq!(
                c.damage_range(items, growth, Default::default(), ranged),
                Some((low, high))
            );
            assert_eq!(c.strike(items, growth, ranged, || 0), Some((low, 30)));
            assert_eq!(c.weapon_sound(items, ranged), 67);
            for (skill, accuracy) in [(8, 8), (0x48, 8), (0x88, 24)] {
                c.skills[7] = skill;
                assert_eq!(
                    c.attack_bonus(items, growth, Default::default(), ranged),
                    bonus + accuracy + 2
                );
            }
        }
        let hand = c.link(Slot::MainHand).unwrap();
        c.raw[ITEMS + hand * ITEM_SIZE + FLAGS] |= 2;
        assert!(!c.has_blaster());
        assert_eq!(c.strike(items, growth, true, || 0), Some((5, 100)));
        assert_eq!(c.weapon_sound(items, true), 71);
    }
}

#[test]
#[ignore = "installed MM6 weapons and growth table"]
fn weapon_and_shield_mastery_change_damage_and_defense() {
    let a = crate::assets::test_lod().expect("MM6 data");
    let db = a.data().items_table.as_ref().unwrap();
    let growth = a.data().growth.as_ref().unwrap();
    for (skill, ac, damage) in [
        (0, [0, 1, 1], [0, 0, 0]),
        (3, [0, 0, 0], [0, 0, 1]),
        (4, [0, 1, 1], [0, 0, 1]),
        (6, [0, 0, 0], [0, 1, 1]),
        (8, [1, 2, 3], [0, 0, 0]),
        (9, [1; 3], [0; 3]),
        (10, [1; 3], [0; 3]),
        (11, [1; 3], [0; 3]),
    ] {
        let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
        c.base_stats.fill(13);
        let id = db
            .items
            .iter()
            .find(|item| item.gear_skill() == Some(skill))
            .unwrap()
            .id;
        c.skills[skill] = 1;
        let mut bytes = [0; ITEM_SIZE];
        bytes[..2].copy_from_slice(&id.to_le_bytes());
        c.insert_item(&bytes, (1, 1)).unwrap();
        c.equip(c.pack_item(0).unwrap(), db, None).unwrap();
        let base_ac = c.armor_class(db, growth, Default::default()) - ac[0];
        let base = c.damage_range(db, growth, Default::default(), false).unwrap();
        for rank in 0..3 {
            c.skills[skill] = 8 | ((rank as u8) << 6);
            assert_eq!(
                c.armor_class(db, growth, Default::default()),
                base_ac + 8 * ac[rank],
                "skill {skill} mastery {rank}"
            );
            let hired = CombatSkills { weapon: 5, armor: 2 };
            assert_eq!(c.armor_class(db, growth, hired), base_ac + 10 * ac[rank]);
            let boosted = 13 * damage[rank];
            assert_eq!(
                c.damage_range(db, growth, hired, false),
                Some((base.0 + boosted, base.1 + boosted))
            );
            if skill >= 8 {
                let penalty = growth.recovery[skill + 1] as i16;
                assert_eq!(
                    c.strike(db, growth, false, || 0).unwrap().1,
                    100 + [penalty, penalty / 2, 0][rank]
                );
            } else {
                assert_eq!(
                    c.attack_bonus(db, growth, hired, false),
                    5 + c.attack_bonus(db, growth, Default::default(), false)
                );
            }
            let extra = 8 * damage[rank];
            assert_eq!(
                c.damage_range(db, growth, Default::default(), false),
                Some((base.0 + extra, base.1 + extra))
            );
            assert_eq!(c.strike(db, growth, false, || 0).unwrap().0, base.0 + extra);
        }
        c.raw[ITEMS + FLAGS] |= 2;
        assert_eq!(c.armor_class(db, growth, Default::default()), 0);
        assert_eq!(c.damage_range(db, growth, Default::default(), false), Some((1, 1)));
    }
}

#[test]
fn wands_use_installed_spell_numbers_and_clear_the_last_link() {
    let db = ItemsTable::parse(
        "a\nb\n135\tx\tTest\t0\tWeaponW\tx\ts4\n153\tx\tTest\t0\tWeaponW\tx\tS1\n154\tx\tTest\t0\tWeaponW\tx\tS2",
    )
    .unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.raw[Slot::MainHand.offset()] = 1;
    c.raw[ITEMS + 16] = 2;
    for (id, spell) in [(135, 4), (153, 86), (154, 90)] {
        c.raw[ITEMS] = id;
        assert_eq!(c.wand_spell(&db), Some(spell));
    }
    c.raw[ITEMS + FLAGS] = 2;
    assert_eq!(c.wand_spell(&db), None);
    assert_eq!(c.spend_charge(&db), None);
    c.raw[ITEMS + FLAGS] = 0;
    assert_eq!(c.spend_charge(&db), None);
    assert_eq!(c.wand_spell(&db), Some(90));
    assert_eq!(c.spend_charge(&db), Some(154));
    assert_eq!(c.equipped(Slot::MainHand), None);
    assert_eq!(c.wand_spell(&db), None);
}

#[test]
fn powers_roll_per_hand_and_only_drain_survivors() {
    let mut hit = WeaponDamage::default();
    hit.add_weapon(10, 1, 10);
    hit.add_weapon(5, 400, 0);
    assert_eq!(hit.overlays(), [Some(900), None]);
    assert_eq!(hit.elemental(|| 0), 1);
    assert_eq!(hit.elemental(|| 5), 6);
    assert_eq!(hit.drain(15, 1), 3);
    assert_eq!(hit.drain(15, 0), 0);
    assert_eq!(WeaponDamage::push(10, 100, false), 100);
    assert_eq!(WeaponDamage::push(10, 100, true), 500);
    assert_eq!(WeaponDamage::push(99, 100, false), 500);
    assert_eq!(WeaponDamage::push(0, 100, true), 0);
    for (id, special) in [(42, 3), (405, 0)] {
        let mut shot = WeaponDamage::default();
        shot.add_weapon(2, id, special);
        assert!(shot.explodes());
    }
    assert!(!hit.explodes());
}

#[test]
fn curse_half_open_boundary_preserves_healthy_random_stream() {
    assert!(!SaveCharacter::curse_fails(2, || panic!("healthy")));
    assert!(SaveCharacter::curse_fails(1, || 49));
    assert!(!SaveCharacter::curse_fails(1, || 50));
}

#[test]
#[ignore = "uses the installed MM6 monster resistances"]
fn elemental_weapon_damage_bypasses_immunity_and_stone() {
    let a = crate::assets::test_lod().expect("installed MM6 required");
    let immune = a.data().monsters.get("Beholder", 1).unwrap().combat();
    assert_eq!(immune.resist(Damage::Cold, 3, || 0), 0);
    let force = WeaponDamage {
        force: true,
        ..Default::default()
    };
    assert_eq!(force.impulse(10, 100, Some(immune), || 0), (100, 0));
    assert_eq!(force.impulse(10, 100, Some(Combat::default()), || 0), (500, 20));
    let mut weapon = WeaponDamage::default();
    weapon.add_weapon(10, 1, 4);
    for enemy in [None, Some(immune)] {
        assert_eq!(weapon.on_hit(enemy, Damage::Physical, 0, false, || 0).1, 3);
        assert_eq!(weapon.on_hit(enemy, Damage::Physical, 0, true, || 0), (0, 3));
        assert_eq!(
            WeaponDamage::from(10).on_hit(enemy, Damage::Physical, 0, true, || 0),
            (0, 0)
        );
    }
}

#[test]
#[ignore = "uses the installed MM6 wand definitions"]
fn all_installed_wands_prepare_without_mana_or_learned_spells() {
    let a = crate::assets::test_lod().expect("installed MM6 required");
    let db = a.data().items_table.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.raw[Slot::MainHand.offset()] = 1;
    c.raw[ITEMS + 16] = 1;
    for id in 135..=159 {
        c.raw[ITEMS] = id;
        let spell = c.wand_spell(db).unwrap_or_else(|| panic!("wand {id}"));
        let cast = a.data().casting.prepare_wand(spell).unwrap();
        assert_eq!(cast.cost, 0);
        assert!(
            cast.recovery > 0 && cast.effect.is_some_and(|e| !e.needs_portrait()),
            "wand {id}, spell {spell}"
        );
    }
}
