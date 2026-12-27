//! MM6 actor SpellBuffs slots. Expiration uses the absolute party clock.
use super::SpellBuff;
use std::collections::BTreeMap;

const CHARM: u8 = 1;
const STONED: u8 = 5;
const PARALYZE: u8 = 6;

#[test]
fn expiration_is_exclusive_and_shorter_recasts_never_reduce_duration() {
    let mut slots = [SpellBuff::default(); 14];
    slots[5].expire_time = 100;
    slots[12].expire_time = 101;
    let mut effects = ActorEffects::from_slots(&slots);
    assert!(effects.incapacitated(99));
    assert!(!effects.incapacitated(100));
    effects.paralyze_until(120);
    effects.paralyze_until(110);
    effects.charm_until(125);
    assert!(effects.incapacitated(119));
    assert!(!effects.incapacitated(120));
    assert!(effects.charmed(120));
    assert!(!effects.charmed(125));
    assert_eq!(effects.0[&12].expire_time, 101);
}

/// Keep unknown occupied slots and their metadata for checkpoint round trips.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ActorEffects(BTreeMap<u8, SpellBuff>);
impl ActorEffects {
    pub fn from_slots(slots: &[SpellBuff; 14]) -> Self {
        Self(
            slots
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, slot)| slot.expire_time != 0)
                .map(|(index, slot)| (index as u8, slot))
                .collect(),
        )
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn active(&self, slot: u8, ticks: u64) -> bool {
        self.0
            .get(&slot)
            .is_some_and(|buff| buff.expire_time > 0 && buff.expire_time as u64 > ticks)
    }

    fn extend(&mut self, slot: u8, until: u64) {
        let buff = self.0.entry(slot).or_default();
        buff.expire_time = buff.expire_time.max(i64::try_from(until).unwrap_or(i64::MAX));
    }

    pub fn incapacitated(&self, ticks: u64) -> bool {
        self.active(STONED, ticks) || self.active(PARALYZE, ticks)
    }
    pub fn stoned(&self, ticks: u64) -> bool {
        self.active(STONED, ticks)
    }
    pub fn break_charm(&mut self) {
        self.0.remove(&CHARM);
        self.0.remove(&FEAR);
    }
    pub fn charmed(&self, ticks: u64) -> bool {
        self.active(CHARM, ticks)
    }
    pub fn paralyze_until(&mut self, ticks: u64) {
        self.extend(PARALYZE, ticks)
    }
    pub fn stone_until(&mut self, ticks: u64) {
        self.extend(STONED, ticks)
    }
    pub fn charm_until(&mut self, ticks: u64) {
        self.extend(CHARM, ticks)
    }
}

#[test]
fn hostile_spells_obey_native_slots_and_save_rolls() {
    let mut effects = ActorEffects::default();
    let enemy = crate::assets::monsters::combat::Combat::default();
    effects.control(93, 1, 1, 100, enemy, || 0);
    assert_eq!(effects.shrink(100), 3);
    assert_eq!(effects.shrink(100 + 5 * 256), 1);
    effects.control(99, 1, 0, 100, enemy, || 0);
    assert!(effects.stoned(227));
    assert!(!effects.stoned(228));
    assert!(effects.afraid(100));
    effects.break_charm();
    assert!(!effects.afraid(100));
    effects.control(80, 1, 0, 100, enemy, || 0);
    assert!(effects.is_empty());
}

const CURSE: u8 = 2;
const SHRINK: u8 = 3;
const FEAR: u8 = 4;
const SLOW: u8 = 7;
const FEEBLEMIND: u8 = 8;
impl ActorEffects {
    pub fn slowed(&self, ticks: u64) -> bool {
        self.active(SLOW, ticks)
    }
    pub fn afraid(&self, ticks: u64) -> bool {
        self.active(FEAR, ticks)
    }
    pub fn cursed(&self, ticks: u64) -> bool {
        self.active(CURSE, ticks)
    }
    pub fn feebleminded(&self, ticks: u64) -> bool {
        self.active(FEEBLEMIND, ticks)
    }
    pub fn shrink(&self, ticks: u64) -> i16 {
        if self.active(SHRINK, ticks) {
            self.0[&SHRINK].power.clamp(1, 4)
        } else {
            1
        }
    }
    fn inflict(&mut self, slot: u8, end: u64, power: i16, skill: i16) {
        let buff = self.0.entry(slot).or_default();
        let expire_time = i64::try_from(end).unwrap_or(i64::MAX);
        if expire_time >= buff.expire_time {
            *buff = SpellBuff {
                expire_time,
                power,
                skill,
                ..Default::default()
            };
        }
    }
    /// MM6 423588 chooses the slot and 45d80d applies a magic save.
    pub fn control(
        &mut self,
        id: usize,
        level: i16,
        rank: usize,
        ticks: u64,
        enemy: crate::assets::monsters::combat::Combat,
        mut roll: impl FnMut() -> u64,
    ) {
        if id == 80 {
            self.0.clear();
            return;
        }
        if id == 99 {
            // 45d119..45d3d4 makes eight independent duration, power, and save rolls.
            for slot in [SHRINK, STONED, PARALYZE, CURSE, SLOW, CHARM, FEAR, FEEBLEMIND] {
                let end = ticks.saturating_add((1 + roll() % 30) * 128);
                let power = 2 + (roll() % 3) as i16;
                if enemy.accepts_magic(roll()) {
                    self.inflict(slot, end, power, 0);
                }
            }
            return;
        }
        let level = level as u64;
        let (slot, minutes) = match id {
            42 => (STONED, (5 << rank) * level),
            52 => (FEAR, 3 + 3 * level),
            61 => (CHARM, (3 << rank) * level),
            62 => (FEAR, 3 * level),
            63 => (FEEBLEMIND, 5 * level),
            81 => (SLOW, 3 * level),
            86 => (PARALYZE, 3 * level),
            91 => (CURSE, (2 + rank as u64) * level),
            93 => (SHRINK, 5 * level),
            _ => return,
        };
        if id == 52 || enemy.accepts_magic(roll()) {
            let end = ticks.saturating_add(minutes * crate::utils::time::TICKS_PER_MINUTE);
            self.inflict(slot, end, if id == 93 { rank as i16 + 2 } else { 0 }, rank as i16 + 1);
        }
    }
}

#[test]
fn control_spells_keep_distinct_statuses_until_their_expiry_tick() {
    let enemy = crate::assets::monsters::combat::Combat::default();
    for (id, slot, durations) in [
        (42, STONED, [20, 40, 80]),
        (52, FEAR, [15; 3]),
        (61, CHARM, [12, 24, 48]),
        (62, FEAR, [12; 3]),
        (63, FEEBLEMIND, [20; 3]),
        (81, SLOW, [12; 3]),
        (86, PARALYZE, [12; 3]),
        (91, CURSE, [8, 12, 16]),
    ] {
        for (rank, minutes) in durations.into_iter().enumerate() {
            let mut effects = ActorEffects::default();
            effects.control(id, 4, rank, 123, enemy, || 0);
            let end = 123 + minutes * 256u64;
            assert_eq!(effects.0.len(), 1);
            assert!(effects.active(slot, end - 1), "spell {id}, rank {rank}");
            assert!(!effects.active(slot, end), "spell {id}, rank {rank}");
        }
    }
}
