//! Native camp, wait and inn rules.
pub mod fatigue;
use super::{SaveParty, character::SaveCharacter};
use crate::{assets::portraits::Threat, dtile::Tileset};

#[test]
fn dawn_food_and_camp_distance_match_native_tables() {
    assert_eq!(until_dawn(4, 59), 1);
    assert_eq!(until_dawn(5, 0), 1440);
    assert_eq!(until_dawn(22, 17), 403);
    use Tileset::*;
    assert_eq!(
        [Grass, Snow, Desert, Volcanic, Dirt, Water, CrackedSwamp, Swamp, Road].map(|t| food(Some(t))),
        [1, 3, 5, 4, 2, 2, 4, 3, 2]
    );
    assert_eq!(food(None), 2);
    assert!(near_enemy([2559, 0, 0], true));
    assert!(!near_enemy([2560, 0, 0], true));
    assert!(near_enemy([2560, 0, 0], false));
    assert!(!near_enemy([5120, 0, 0], false));
}
#[test]
fn rest_removes_only_temporary_conditions_and_penalizes_illness() {
    let mut save = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    save.grant_buff(super::buffs::PartyBuff::Torch, 1, 1000, 0);
    save.end_rest_buffs();
    assert!(save.buff(super::buffs::PartyBuff::Torch, 0).is_none());
    let c = &mut save.characters[0];
    let temporary = 0b11110 | (1 << 13);
    for (flags, hp, sp) in [
        (0, 120, 60),
        (1 << 6, 60, 30),
        (1 << 9, 40, 20),
        (1 << 10, 30, 15),
        ((1 << 5) | (1 << 10), 30, 0),
    ] {
        assert_eq!(c.rest(temporary | flags, 120, 60, 100), Some((hp, sp, flags)));
        assert_eq!(c.condition_mask(), flags);
    }
    for i in 14..=16 {
        assert!(c.rest(1 << i, 120, 60, 100).is_none());
    }
}

pub const HEAL_MINUTES: u32 = 480;
pub const STEP: u32 = 6;
pub fn sky_frame(hour: u32, minute: u32) -> u32 {
    hour * 10 + minute / STEP
}

/// 0x488bd0. At five sharp the next dawn is a day away.
pub fn until_dawn(hour: u32, minute: u32) -> u32 {
    ((if hour < 5 { 5 } else { 29 }) - hour) * 60 - minute
}

/// 0x47c24c is indexed by DTILE terrain type. Indoor maps and structures cost two.
pub fn food(tile: Option<Tileset>) -> i32 {
    use Tileset::*;
    match tile {
        Some(Grass) => 1,
        Some(Snow | Swamp) => 3,
        Some(Volcanic | CrackedSwamp) => 4,
        Some(Desert) => 5,
        _ => 2,
    }
}

/// 0x42a680 uses center distance with half the outdoor threshold inside.
pub fn near_enemy(delta: [u32; 3], indoors: bool) -> bool {
    Threat::distance(delta) < if indoors { 2560 } else { 5120 }
}

impl SaveParty {
    /// 0x484d40 clears both sets of 16 spell effects and the days-awake byte.
    pub fn end_rest_buffs(&mut self) {
        self.raw[0x1c4..0x2c4].fill(0);
        self.reset_fatigue();
        for c in &mut self.characters {
            // 0x484d83 calls 0x484520 before recalculating HP and SP.
            c.clear_temporary_bonuses();
            c.raw[0x1268..0x1368].fill(0);
        }
    }
}
impl SaveCharacter {
    pub fn rested_conditions(mask: u32) -> u32 {
        if Self::can_receive_healing(mask) {
            mask & !(0b11110 | (1 << 13))
        } else {
            mask
        }
    }

    /// 0x484d88–0x4850ff. Weak, asleep, afraid, drunk and unconscious clear.
    pub fn rest(&mut self, mask: u32, max_hp: i16, max_sp: i16, now: u64) -> Option<(i16, i16, u32)> {
        if mask & (0b111 << 14) != 0 {
            return None;
        }
        let mask = Self::rested_conditions(mask);
        let divisor = if mask & (3 << 10) != 0 {
            4
        } else if mask & (3 << 8) != 0 {
            3
        } else if mask & (3 << 6) != 0 {
            2
        } else {
            1
        };
        let hp = max_hp.max(1) / divisor;
        let sp = if mask & (1 << 5) != 0 { 0 } else { max_sp / divisor };
        self.hp = hp.into();
        self.sp = sp.into();
        self.recovery_delay = 0;
        self.sync_conditions(mask, now);
        Some((hp, sp, mask))
    }
}

/// 0x42C71F uses independent 1..=100 rolls and assigns the remainder to pool 3.
pub fn encounter_pool(map: &crate::assets::mapstats::MapInfo, mut roll: impl FnMut() -> u8) -> Option<u8> {
    if roll() >= map.encounter_chance {
        return None;
    }
    let [a, b, _] = map.encounter_chances;
    let r = roll();
    let pool = if r < a {
        1
    } else if r < a.saturating_add(b) {
        2
    } else {
        3
    };
    map.monster_for_index(pool).map(|_| pool as u8)
}
