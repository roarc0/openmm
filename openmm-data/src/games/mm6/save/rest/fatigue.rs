//! MM6 0x4881C4–0x4883C5. The daily check precedes the 05:00 dawn button.
use super::{SaveCharacter, SaveParty};
use crate::utils::time::{MINS_PER_DAY, MINS_PER_HOUR};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::party::PARTY_BIN_SIZE;

    #[test]
    fn fatigue_survives_reload_and_rolls_death_before_insanity() {
        let mut p = SaveParty::parse(&[0; PARTY_BIN_SIZE]);
        p.food = 1;
        for c in &mut p.characters {
            c.hp = 60;
            c.sp = 25;
            c.stat_bonuses.fill(5);
        }
        let no_roll = || panic!("too early for severe exhaustion");
        p.missed_rest(180, no_roll);
        assert_eq!(p.food, 1);
        assert_eq!(p.characters[0].condition_mask(), 0);
        p.missed_rest(1620, no_roll);
        assert_eq!(p.food, 0);
        assert_eq!(p.characters[0].condition_mask(), WEAK);
        assert_eq!(p.characters[0].hp, 60);
        let bytes = p.to_bytes();
        assert_eq!(bytes[0xfc], 2);
        let mut p = SaveParty::parse(&bytes);
        p.missed_rest(3060, no_roll);
        assert_eq!(p.characters[0].hp, 16);
        assert_eq!(p.characters[0].healing_factor(WEAK), 2);
        p.characters[3].sync_conditions(1 << 15, 3200);
        let mut rolls = [19, 20, 39, 20, 40].into_iter();
        p.missed_rest(4500, || rolls.next().unwrap());
        assert_eq!(rolls.next(), None);
        let [dead, insane, lucky, stone] = &p.characters;
        assert_eq!((dead.condition_mask(), dead.hp, dead.sp), (WEAK | DEAD, 0, 0));
        assert_eq!(insane.condition_mask(), WEAK | INSANE);
        assert_eq!((lucky.condition_mask(), lucky.hp), (WEAK, 4));
        assert_eq!(stone.condition_mask(), WEAK | (1 << 15));
        assert!(p.characters.iter().all(|c| c.stat_bonuses == [0; 7]));
        p.end_rest_buffs();
        assert_eq!(p.days_awake(), 0);
        assert_eq!(p.characters[1].rest(WEAK | INSANE, 60, 25, 5000), Some((60, 0, INSANE)));
    }

    #[test]
    fn fatigue_boundary_is_three_am_even_across_months() {
        assert_eq!(next_check(179), 180);
        assert_eq!(next_check(180), 1620);
        assert_eq!(next_check(28 * MINS_PER_DAY - 1), 28 * MINS_PER_DAY + 180);
    }
}

const DAYS_AWAKE: usize = 0xfc;
const WEAK: u32 = 1 << 1;
const INSANE: u32 = 1 << 5;
const DEAD: u32 = 1 << 14;

/// MM6 0x430F24, 0x4315BA and 0x4318D4 halve outgoing damage before resistance.
pub fn outgoing_damage(mask: u32, damage: i16) -> i16 {
    if mask & WEAK != 0 { damage / 2 } else { damage }
}

pub fn next_check(minutes: u64) -> u64 {
    let at = minutes / MINS_PER_DAY * MINS_PER_DAY + 3 * MINS_PER_HOUR;
    if at > minutes {
        at
    } else {
        at.saturating_add(MINS_PER_DAY)
    }
}

impl SaveParty {
    pub fn days_awake(&self) -> u8 {
        self.raw[DAYS_AWAKE]
    }

    pub fn reset_fatigue(&mut self) {
        self.raw[DAYS_AWAKE] = 0;
    }

    /// One 03:00 crossing. Rolls are independent percentages in 0..100.
    pub fn missed_rest(&mut self, now: u64, mut roll: impl FnMut() -> u8) {
        self.reset_hire_actions();
        let days = self.days_awake().saturating_add(1);
        self.raw[DAYS_AWAKE] = days;
        if days <= 1 {
            return;
        }
        let hungry = self.food <= 0;
        if !hungry {
            self.food -= 1;
        }
        for c in &mut self.characters {
            let mut mask = c.condition_mask() | WEAK;
            if hungry {
                c.hp = c.hp / (i32::from(days) + 1) + 1;
            }
            if days > 3 {
                c.clear_temporary_bonuses();
                if SaveCharacter::can_receive_healing(mask) {
                    if roll() < days.saturating_mul(5) {
                        mask |= DEAD;
                        c.hp = 0;
                        c.sp = 0;
                    } else if roll() < days.saturating_mul(10) {
                        mask |= INSANE;
                    }
                }
            }
            c.sync_conditions(mask, now);
        }
    }
}

impl SaveCharacter {
    /// 0x484520 clears temporary bonuses separately from timed spells.
    pub(super) fn clear_temporary_bonuses(&mut self) {
        self.stat_bonuses.fill(0);
        self.resistance_bonuses.fill(0);
        for span in [0x30..0x32, 0x34..0x36, 0x38..0x5c, 0x1368..0x137c, 0x1570..0x157c] {
            self.raw[span].fill(0);
        }
    }
}
