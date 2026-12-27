//! Class growth and attribute effects from MM6.exe, used by 0x481ea0 and 0x482090.
use crate::{save::character::SaveCharacter, skills::Skill};

#[test]
#[ignore = "requires installed MM6.exe"]
fn class_and_endurance_change_maxima() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let growth = assets.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.level = 1;
    c.base_stats.fill(13);
    assert_eq!(growth.maxima(&c), Some((34, 0)));
    c.base_stats[3] = 15;
    assert_eq!(growth.maxima(&c), Some((38, 0)));
    c.class = 3;
    assert_eq!(growth.maxima(&c), Some((24, 13)));
    for mastery in 0..3 {
        let rank = 4 | (mastery << 6);
        c.skills[Skill::Bodybuilding as usize] = rank;
        c.skills[Skill::Meditation as usize] = rank;
        let points = 4 * (1 + i16::from(mastery));
        assert_eq!(
            growth.maxima(&c),
            Some((
                24 + points * i16::from(growth.hp_factor[3]),
                13 + points * i16::from(growth.sp_factor[3])
            ))
        );
    }
    c.class = 255;
    assert_eq!(growth.maxima(&c), None);
}

pub struct Growth {
    skills: [[u8; 31]; 6],
    pub(crate) recovery: [i16; 13],
    hp: [u8; 6],
    sp: [u8; 6],
    hp_factor: [u8; 18],
    sp_factor: [u8; 18],
    effects: [(i16, i8); 29],
}
impl Growth {
    pub fn can_learn(&self, class: u8, skill: usize) -> bool {
        self.skills
            .get(usize::from(class / 3))
            .and_then(|row| row.get(skill))
            .is_some_and(|v| *v != 0)
    }
    pub(super) fn read(data: &[u8]) -> Option<Self> {
        let thresholds = data.get(0xc2860..0xc2860 + 58)?;
        let bonuses = data.get(0xc289c..0xc289c + 29)?;
        let effects: [(i16, i8); 29] = std::array::from_fn(|i| {
            (
                i16::from_le_bytes([thresholds[i * 2], thresholds[i * 2 + 1]]),
                bonuses[i] as i8,
            )
        });
        if effects[22] != (13, 0) || !effects.windows(2).all(|pair| pair[0].0 > pair[1].0) {
            return None;
        }
        Some(Self {
            // 0x481a80 indexes SkillRecoveryTimes with one-based item skill IDs.
            recovery: std::array::from_fn(|i| {
                let at = 0xc2750 + i * 2;
                i16::from_le_bytes([data[at], data[at + 1]])
            }),
            skills: std::array::from_fn(|i| data[0xc2694 + i * 31..0xc2694 + (i + 1) * 31].try_into().unwrap()),
            hp: data.get(0xc2630..0xc2636)?.try_into().ok()?,
            sp: data.get(0xc2638..0xc263e)?.try_into().ok()?,
            hp_factor: data.get(0xc2640..0xc2652)?.try_into().ok()?,
            sp_factor: data.get(0xc2654..0xc2666)?.try_into().ok()?,
            effects,
        })
    }

    pub(crate) fn effect(&self, c: &SaveCharacter, idx: usize) -> i32 {
        self.attribute_effect(c, idx, c.gear_bonuses().attributes[idx])
    }

    fn attribute_effect(&self, c: &SaveCharacter, idx: usize, gear: i16) -> i32 {
        let base = SaveCharacter::conditioned_base(i32::from(c.base_stats[idx]), idx, c.condition_mask());
        self.stat_effect(base + i32::from(c.stat_bonuses[idx]) + i32::from(gear))
    }

    fn stat_effect(&self, stat: i32) -> i32 {
        self.effects
            .iter()
            .find(|&&(threshold, _)| stat.max(0) >= i32::from(threshold))
            .map_or(0, |&(_, value)| i32::from(value))
    }

    /// Class growth with intact equipment. Pass an empowered snapshot for timed effects.
    pub fn maxima(&self, c: &SaveCharacter) -> Option<(i16, i16)> {
        let gear = c.gear_bonuses();
        self.maxima_with(c, gear, |i| self.attribute_effect(c, i, gear.attributes[i]))
    }

    /// 0x484f16 scales base Endurance by age and condition before adding
    /// flat bonuses. Use the actual record, never an empowered snapshot.
    pub fn live_maxima(&self, c: &SaveCharacter, conditions: u32, now: u64) -> Option<(i16, i16)> {
        let attrs = c.current_attributes(c.base_stats, c.stat_bonuses, conditions, now, 0);
        self.maxima_with(c, c.gear_bonuses(), |i| self.stat_effect(attrs[i]))
    }

    fn maxima_with(
        &self,
        c: &SaveCharacter,
        gear: crate::save::inventory::equipment::GearBonuses,
        effect: impl Fn(usize) -> i32,
    ) -> Option<(i16, i16)> {
        let id = usize::from(c.class);
        let family = id / 3;
        let level = i32::from(c.level) + i32::from(c.level_bonus()) + i32::from(gear.level);
        let skill = |index: usize| {
            let value = c.skills[index];
            i32::from(value & 63)
                * if value & 128 != 0 {
                    3
                } else if value & 64 != 0 {
                    2
                } else {
                    1
                }
        };
        let mana = match family {
            0 => 0,
            1 | 3 => effect(2),
            2 | 4 => effect(1),
            5 => effect(1) + effect(2),
            _ => return None,
        };
        let (health_bonus, mana_bonus) = c.vitals_bonus();
        let hp = i32::from(self.hp[family])
            + i32::from(self.hp_factor[id]) * (level + effect(3) + skill(Skill::Bodybuilding as usize))
            + i32::from(health_bonus)
            + i32::from(gear.hp);
        let sp = if family == 0 {
            0
        } else {
            i32::from(self.sp[family])
                + i32::from(self.sp_factor[id]) * (level + mana + skill(Skill::Meditation as usize))
                + i32::from(mana_bonus)
                + i32::from(gear.sp)
        };
        Some((hp.clamp(1, i16::MAX.into()) as i16, sp.clamp(0, i16::MAX.into()) as i16))
    }
}

#[test]
fn spending_skill_points_preserves_mastery_and_stops_at_sixty() {
    assert_eq!(advance_skill(0, 100), Err(SkillLimit::Unknown));
    assert_eq!(advance_skill(0x43, 3), Err(SkillLimit::Short(1)));
    assert_eq!(advance_skill(0x43, 8), Ok((0x44, 4)));
    assert_eq!(advance_skill(0x80 + 59, 60), Ok((0x80 + 60, 0)));
    assert_eq!(advance_skill(0x80 + 60, 99), Err(SkillLimit::Maximum));
}

/// 0x42d0c7 uses the low six bits plus one for both the new rank and price.
/// Skill acquisition is a separate guild service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillLimit {
    Unknown,
    Maximum,
    Short(i32),
}
pub const SKILL_SOUND: u32 = 20001;

pub fn advance_skill(skill: u8, points: i32) -> Result<(u8, i32), SkillLimit> {
    let rank = skill & 0x3f;
    if rank == 0 {
        return Err(SkillLimit::Unknown);
    }
    let cost = i32::from(rank) + 1;
    if points < cost {
        return Err(SkillLimit::Short(cost.saturating_sub(points)));
    }
    if rank >= 60 {
        return Err(SkillLimit::Maximum);
    }
    Ok((skill + 1, points - cost))
}

#[test]
#[ignore = "installed MM6 condition and stat tables"]
fn rest_insanity_changes_base_attributes_before_bonuses_and_clears_at_cure() {
    let Some(a) = crate::assets::test_lod() else { return };
    let g = a.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats = [20; 7];
    c.class = 3;
    c.level = 5;
    let healthy = g.maxima(&c).unwrap();
    c.sync_conditions(1 << 5, 10);
    let values = |mask| std::array::from_fn(|i| SaveCharacter::conditioned_base(20, i, mask));
    assert_eq!(values((1 << 5) | (1 << 1)), [40, 2, 2, 30, 24, 20, 20]);
    assert_eq!(values(1 << 4), [10, 5, 5, 10, 4, 2, 40]);
    assert_eq!(values(1 << 11), [2, 6, 6, 2, 2, 2, 20]);
    let insane = g.maxima(&c).unwrap();
    assert!(insane.0 > healthy.0 && insane.1 < healthy.1);
    c.clear_conditions();
    assert_eq!(g.maxima(&c), Some(healthy));
}
