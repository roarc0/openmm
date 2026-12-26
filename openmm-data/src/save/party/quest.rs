//! MM6.exe 0x44108e/0x441ec0 store Game.Time at 0x90e19c + variable * 8.
//! Subtract (0x4429c9) zeros the same slot. Compare (0x44036c) subtracts
//! calendar day numbers, so crossing midnight counts even after a short wait.
use super::SaveParty;
use crate::{
    enums::EvtVariable,
    utils::time::{MINS_PER_DAY, TICKS_PER_MINUTE},
};

fn offset(var: EvtVariable) -> Option<usize> {
    (EvtVariable::DAYS_COUNTER1.0..=EvtVariable::DAYS_COUNTER6.0)
        .contains(&var.0)
        .then(|| 0x90e19c - 0x908c70 + usize::from(var.0) * 8)
}
impl SaveParty {
    pub fn quest_days(&self, var: EvtVariable, now: u64) -> Option<i32> {
        const DAY: u64 = MINS_PER_DAY * TICKS_PER_MINUTE;
        let at = offset(var)?;
        let start = u64::from_le_bytes(self.raw[at..at + 8].try_into().unwrap());
        Some((now / DAY) as i32 - (start / DAY) as i32)
    }
    pub fn set_quest_clock(&mut self, var: EvtVariable, ticks: u64) -> bool {
        let Some(at) = offset(var) else { return false };
        self.raw[at..at + 8].copy_from_slice(&ticks.to_le_bytes());
        true
    }
}

#[test]
fn six_quest_clocks_count_midnights_and_survive_party_bin() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    let midnight = MINS_PER_DAY * TICKS_PER_MINUTE;
    for i in 0..6 {
        assert!(party.set_quest_clock(EvtVariable(0xd8 + i), midnight * (u64::from(i) + 1) - 1));
    }
    assert!(!party.set_quest_clock(EvtVariable::FLYING, 123));
    let bytes = party.to_bytes();
    assert_eq!(&bytes[0x5bec..0x5bf4], &(midnight - 1).to_le_bytes());
    let mut loaded = SaveParty::parse(&bytes);
    for i in 0..6 {
        assert_eq!(
            loaded.quest_days(EvtVariable(0xd8 + i), midnight * 6),
            Some(6 - i32::from(i))
        );
    }
    loaded.set_quest_clock(EvtVariable::DAYS_COUNTER6, 0);
    assert_eq!(loaded.quest_days(EvtVariable::DAYS_COUNTER6, midnight * 6), Some(6));
}
