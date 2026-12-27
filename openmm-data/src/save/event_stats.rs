//! EVT changes to stats that are also read by combat and spell progression.
use super::character::SaveCharacter;
use crate::{enums::EvtVariable as V, evt::GameEvent};

fn offset(var: V) -> Option<usize> {
    match var {
        V::AC_BONUS => Some(0x30),
        V::LEVEL_BONUS => Some(0x34),
        V::AGE_BONUS => Some(0x36),
        _ => None,
    }
}

impl SaveCharacter {
    /// MM6.exe 0x482920 compares calendar age including magical aging.
    pub fn evt_bonus(&self, var: V, year: i32) -> Option<i32> {
        let at = offset(var)?;
        let value = i16::from_le_bytes(self.raw[at..at + 2].try_into().unwrap());
        Some(if var == V::AGE_BONUS {
            year.saturating_sub(self.birth_year).saturating_add(i32::from(value))
        } else {
            i32::from(value)
        })
    }

    /// Set and Subtract take byte operands except for age. Add caps AC and
    /// level bonuses at 255 (0x4415c9 and 0x441616).
    pub fn apply_evt_bonus(&mut self, event: &GameEvent) {
        let (GameEvent::Set { var, value } | GameEvent::Add { var, value } | GameEvent::Subtract { var, value }) =
            *event
        else {
            return;
        };
        let Some(at) = offset(var) else { return };
        let old = i16::from_le_bytes(self.raw[at..at + 2].try_into().unwrap());
        let delta = if var == V::AGE_BONUS {
            value as i16
        } else {
            i16::from(value as u8)
        };
        let next = match event {
            GameEvent::Set { .. } => delta,
            GameEvent::Subtract { .. } => old.wrapping_sub(delta),
            _ if var == V::AGE_BONUS => old.wrapping_add(delta),
            _ => old.wrapping_add(value as i16).min(255),
        };
        self.raw[at..at + 2].copy_from_slice(&next.to_le_bytes());
    }

    /// Full-HP/SP Add also clears the corresponding temporary bonus pair.
    /// The Set handlers at 0x440aff and 0x440b25 leave the bonus alone.
    pub fn apply_evt_vitals(&mut self, event: &GameEvent, conditions: &mut u32, now: u64, max_hp: i16, max_sp: i16) {
        match *event {
            GameEvent::Add {
                var: V::HAS_FULL_HP, ..
            }
            | GameEvent::Set {
                var: V::HAS_FULL_HP, ..
            } => {
                self.hp = i32::from(max_hp);
                if matches!(event, GameEvent::Add { .. }) {
                    self.raw[0x1578..0x157a].fill(0);
                }
            }
            GameEvent::Add {
                var: V::HAS_FULL_SP, ..
            }
            | GameEvent::Set {
                var: V::HAS_FULL_SP, ..
            } => {
                self.sp = i32::from(max_sp);
                if matches!(event, GameEvent::Add { .. }) {
                    self.raw[0x157a..0x157c].fill(0);
                }
            }
            GameEvent::Set { var: V::HP, value } => self.hp = value,
            GameEvent::Set { var: V::SP, value } => self.sp = value,
            GameEvent::Add { var: V::HP, value } => self.hp = self.hp.saturating_add(value).min(i32::from(max_hp)),
            GameEvent::Add { var: V::SP, value } => self.sp = self.sp.saturating_add(value).min(i32::from(max_sp)),
            GameEvent::Subtract { var: V::SP, value } => self.sp = self.sp.saturating_sub(value).max(0),
            GameEvent::Subtract { var: V::HP, value } => {
                self.wound(value.clamp(0, i32::from(i16::MAX)) as i16, conditions, now)
            }
            _ => return,
        }
        self.hp = self.hp.clamp(i16::MIN.into(), i16::MAX.into());
        self.sp = self.sp.clamp(i16::MIN.into(), i16::MAX.into());
    }
}

// 0x47d960..0x47e262. The executable's multiplier rows put Accuracy
// before Speed, whereas the character record and EVT selectors put Speed first.
// These are the percentages at 0x4c2844 and 0x4c27b4 in character order.
const AGE_PERCENT: [[u8; 4]; 7] = [
    [100, 75, 40, 10],
    [100, 150, 100, 10],
    [100, 150, 100, 10],
    [100, 75, 40, 10],
    [100, 100, 40, 10],
    [100, 100, 40, 10],
    [100, 100, 100, 100],
];
const CONDITION_PERCENT: [[u8; 18]; 7] = [
    [
        100, 100, 100, 120, 50, 200, 75, 60, 50, 30, 25, 10, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 50, 25, 10, 100, 100, 75, 60, 50, 30, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 50, 25, 10, 100, 100, 75, 60, 50, 30, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 100, 50, 150, 75, 60, 50, 30, 25, 10, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 120, 20, 120, 75, 60, 50, 30, 25, 10, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 50, 10, 100, 75, 60, 50, 30, 25, 10, 100, 100, 100, 100, 100, 100,
    ],
    [
        100, 100, 100, 100, 200, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
    ],
];

impl super::party::SaveParty {
    /// 0x47e0e7 applies each profession once, regardless of how it was hired.
    pub fn hireling_luck(&self, npcs: &[super::npc::SavedNpc]) -> i32 {
        [(27, 5), (28, 20), (47, 10)]
            .into_iter()
            .filter(|(id, _)| self.has_profession(npcs, *id))
            .map(|(_, value)| value)
            .sum()
    }
}

impl SaveCharacter {
    pub(crate) fn conditioned_base(base: i32, index: usize, conditions: u32) -> i32 {
        let primary = super::character::primary_condition(conditions);
        base * i32::from(CONDITION_PERCENT[index][primary]) / 100
    }

    /// Apply both percentages to the base only, truncating between steps.
    /// Temporary and worn bonuses do not modify the stored base.
    pub fn current_attributes(
        &self,
        base: [i16; 7],
        bonus: [i16; 7],
        conditions: u32,
        now: u64,
        luck: i32,
    ) -> [i32; 7] {
        let year = crate::utils::time::date(now).0 as i32;
        let age = self.evt_bonus(V::AGE_BONUS, year).unwrap_or_default();
        let band = [50, 100, 150, 65535].partition_point(|&limit| age >= limit);
        let gear = self.gear_bonuses();
        std::array::from_fn(|i| {
            let age_factor = AGE_PERCENT[i].get(band).copied().unwrap_or(100);
            let aged = i32::from(base[i]) * i32::from(age_factor) / 100;
            let adjusted = Self::conditioned_base(aged, i, conditions);
            let spell = self.personal(super::buffs::Personal::STATS[i], now).unwrap_or_default();
            adjusted
                + i32::from(bonus[i])
                + i32::from(gear.attributes[i])
                + i32::from(spell)
                + if i == 6 { luck } else { 0 }
        })
    }
}

#[test]
fn current_attributes_scale_before_applying_flat_bonuses() {
    let mut c = SaveCharacter::parse(&[0; super::character::CHARACTER_SIZE]);
    c.birth_year = 1165 - 50;
    c.grant_personal(super::buffs::Personal::Might, 5, 1, 10);
    // Drunk: +20% Might and Speed, Accuracy at 50%, unaffected Luck.
    let values = c.current_attributes([19; 7], [1; 7], 1 << 3, 9, 5);
    assert_eq!(values, [22, 15, 15, 15, 23, 10, 25]);
    assert_eq!(c.current_attributes([19; 7], [1; 7], 1 << 3, 10, 5)[0], 17);
}
