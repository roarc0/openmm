//! Native camp, wait and inn rules.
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
        self.raw[0xfc] = 0;
        for c in &mut self.characters {
            // 0x484d83 calls 0x484520 before recalculating HP and SP.
            c.stat_bonuses.fill(0);
            c.resistance_bonuses.fill(0);
            c.raw[0x30..0x32].fill(0);
            c.raw[0x34..0x36].fill(0);
            // 0x484546..0x4845e4 also resets the secondary modifier
            // groups and the temporary attack, damage and vital pairs.
            c.raw[0x38..0x5c].fill(0);
            c.raw[0x1268..0x137c].fill(0);
            c.raw[0x1570..0x157c].fill(0);
        }
    }
}
/// 0x484dc4 clears these conditions before the attribute lookups. A
/// sleeper can wake with a different highest-priority illness.
pub fn after_sleep(mask: u32) -> u32 {
    if mask & (0b111 << 14) != 0 {
        mask
    } else {
        mask & !(0b11110 | (1 << 13))
    }
}

impl SaveCharacter {
    /// 0x484d88–0x4850ff. Weak, asleep, afraid, drunk and unconscious clear.
    pub fn rest(&mut self, mask: u32, max_hp: i16, max_sp: i16, now: u64) -> Option<(i16, i16, u32)> {
        if mask & (0b111 << 14) != 0 {
            return None;
        }
        let mask = after_sleep(mask);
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

#[test]
fn sleep_removes_temporary_combat_modifiers_without_erasing_age_or_adjacent_fields() {
    let mut p = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let c = &mut p.characters[0];
    c.raw[0x36..0x60].fill(3);
    c.raw[0x1368..0x137c].fill(4);
    c.raw[0x1570..0x157e].fill(5);
    c.skills[0] = 6;
    c.recovery_delay = 7;
    c.sync_conditions(1 << 14, 50);
    p.end_rest_buffs();
    let p = SaveParty::parse(&p.to_bytes());
    let c = &p.characters[0];
    assert_eq!(&c.raw[0x36..0x38], &[3; 2]);
    assert_eq!(&c.raw[0x38..0x5c], &[0; 36]);
    assert_eq!(&c.raw[0x5c..0x60], &[3; 4]);
    assert_eq!(&c.raw[0x1368..0x137c], &[0; 20]);
    assert_eq!(&c.raw[0x1570..0x157c], &[0; 12]);
    assert_eq!(&c.raw[0x157c..0x157e], &[5; 2]);
    assert_eq!((c.skills[0], c.recovery_delay, c.condition_mask()), (6, 7, 1 << 14));
}

#[test]
#[ignore = "installed MM6 class growth"]
fn sleep_uses_remaining_illness_for_maxima_before_dividing_vitals() {
    let a = crate::assets::test_lod().unwrap();
    let g = a.data().growth.as_ref().unwrap();
    let mut p = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let c = &mut p.characters[0];
    c.class = 3;
    c.level = 10;
    c.birth_year = 1140;
    c.base_stats.fill(20);
    c.raw[0x1578] = 20;
    c.raw[0x157a] = 15;
    let flags = (1 << 2) | (1 << 11);
    c.sync_conditions(flags, 50);
    p.end_rest_buffs();
    let c = &mut p.characters[0];
    // Severe disease after waking scales Endurance to 2, Personality to 6.
    // MM6 effects -6 and -4 give 20 + 2*4 HP and 10 + 3*6 SP.
    let limits = g.live_maxima(c, after_sleep(flags), 100).unwrap();
    assert_eq!(limits, (28, 28));
    assert_eq!(c.rest(flags, limits.0, limits.1, 100), Some((7, 7, 1 << 11)));
    let restored = SaveCharacter::parse(&c.to_bytes());
    assert_eq!(g.live_maxima(&restored, restored.condition_mask(), 100), Some(limits));
    assert_eq!((restored.hp, restored.sp), (7, 7));
}
