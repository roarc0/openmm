//! Chest lock and party disarm checks (MM6.exe 0x41e569 and 0x4853e0).
use super::*;
use crate::save::{SaveParty, npc::SavedNpc};

#[test]
fn trap_roll_must_exceed_map_lock() {
    assert!(!passes(0, 0, 9));
    assert!(!passes(6, 3, 9));
    assert!(passes(7, 3, 9));
    assert!(passes(16, 3, 0));
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    for (skill, value) in [(0, 0), (3, 6), (0x43, 9), (0x83, 12)] {
        party.characters[0].skills[29] = skill;
        assert_eq!(party.disarm_score(0, &[]), value);
    }
}

pub fn passes(score: u16, lock: u8, roll: u64) -> bool {
    score != 0 && score + ((roll % 10) as u16) > 5 * u16::from(lock)
}

/// MM6.exe 0x47fdc0 uses the packed Perception byte, including mastery.
/// Untrained characters consume no roll. This check is separate from disarm.
pub fn avoids_blast(perception: u8, mut next: impl FnMut() -> u64) -> bool {
    perception != 0 && next() % (20 + u64::from(perception)) > 20
}

#[test]
fn perception_roll_uses_packed_skill_and_strict_threshold() {
    assert!(!avoids_blast(0, || panic!("untrained")));
    assert!(!avoids_blast(1, || 21));
    assert!(!avoids_blast(2, || 20));
    assert!(avoids_blast(2, || 21));
    assert!(!avoids_blast(2, || 22));
    assert!(avoids_blast(0x44, || 48));
    assert!(avoids_blast(0x84, || 88));
}

impl SaveParty {
    pub fn disarm_score(&self, member: usize, npcs: &[SavedNpc]) -> u16 {
        let c = &self.characters[member];
        let skill = c.skills[29];
        let mut points = u16::from(skill & 63);
        let gear = |slot| {
            let at = ITEMS + c.link(slot)? * ITEM_SIZE;
            (c.raw[at + FLAGS] & 2 == 0).then_some(&c.raw[at..at + ITEM_SIZE])
        };
        let has = |slot, id| gear(slot).is_some_and(|r| number(r) == Some(id));
        if has(Slot::Cloak, 410) {
            points *= 2;
        }
        if has(Slot::MainHand, 415) || has(Slot::OffHand, 415) {
            points *= 2;
        }
        if Slot::ALL
            .into_iter()
            .any(|slot| gear(slot).is_some_and(|r| r[12..16] == 35i32.to_le_bytes()))
        {
            points *= 2;
        }
        for (profession, bonus) in [(25, 4), (26, 6), (51, 8)] {
            if self.has_profession(npcs, profession) {
                points += bonus;
            }
        }
        points
            * if skill & 128 != 0 {
                4
            } else if skill & 64 != 0 {
                3
            } else {
                2
            }
    }
}

/// 41E667 indexes these objects in this order. 430A4B rolls once before
/// the four independent resistance checks.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Trap {
    Fire,
    Electricity,
    Cold,
    Poison,
}

impl Trap {
    pub const ALL: [Self; 4] = [Self::Fire, Self::Electricity, Self::Cold, Self::Poison];

    pub fn descriptor(self) -> (i16, &'static str) {
        match self {
            Self::Fire => (811, "fire"),
            Self::Electricity => (813, "elec"),
            Self::Cold => (812, "cold"),
            Self::Poison => (814, "pois"),
        }
    }

    pub fn damage(dice: u8, mut index: impl FnMut(usize) -> usize) -> i16 {
        (0..dice).fold(5, |total, _| total + 1 + index(20) as i16)
    }
}
