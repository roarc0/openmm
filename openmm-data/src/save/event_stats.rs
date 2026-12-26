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
