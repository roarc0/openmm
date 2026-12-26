//! Class growth and attribute effects from MM6.exe, used by 0x481ea0 and 0x482090.
use crate::save::character::SaveCharacter;

#[test]
#[ignore = "requires installed MM6.exe"]
fn class_and_endurance_change_maxima() {
    let assets = crate::assets::test_lod().unwrap();
    let growth = assets.data().growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.level = 1;
    c.base_stats.fill(13);
    assert_eq!(growth.maxima(&c), Some((34, 0)));
    c.base_stats[3] = 15;
    assert_eq!(growth.maxima(&c), Some((38, 0)));
    c.class = 3;
    assert_eq!(growth.maxima(&c), Some((24, 13)));
    c.class = 255;
    assert_eq!(growth.maxima(&c), None);
}

pub struct Growth {
    skills: [[u8; 31]; 6],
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
            skills: std::array::from_fn(|i| data[0xc2694 + i * 31..0xc2694 + (i + 1) * 31].try_into().unwrap()),
            hp: data.get(0xc2630..0xc2636)?.try_into().ok()?,
            sp: data.get(0xc2638..0xc263e)?.try_into().ok()?,
            hp_factor: data.get(0xc2640..0xc2652)?.try_into().ok()?,
            sp_factor: data.get(0xc2654..0xc2666)?.try_into().ok()?,
            effects,
        })
    }

    /// Base maxima, before equipment, age and temporary effects.
    pub fn maxima(&self, c: &SaveCharacter) -> Option<(i16, i16)> {
        const BODYBUILDING: usize = 24;
        const MEDITATION: usize = 25;
        let id = usize::from(c.class);
        let family = id / 3;
        let level = i32::from(c.level) + i32::from(c.level_bonus());
        let effect = |idx: usize| {
            let stat = c.base_stats[idx].saturating_add(c.stat_bonuses[idx]).max(0);
            self.effects
                .iter()
                .find(|&&(threshold, _)| stat >= threshold)
                .map_or(0, |&(_, value)| i32::from(value))
        };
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
            + i32::from(self.hp_factor[id]) * (level + effect(3) + skill(BODYBUILDING))
            + i32::from(health_bonus);
        let sp = if family == 0 {
            0
        } else {
            i32::from(self.sp[family])
                + i32::from(self.sp_factor[id]) * (level + mana + skill(MEDITATION))
                + i32::from(mana_bonus)
        };
        Some((hp.clamp(1, i16::MAX.into()) as i16, sp.clamp(0, i16::MAX.into()) as i16))
    }
}
