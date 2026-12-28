//! MM6 party status and portrait rules. The ready gems and the active oval
//! are independent draws (0x486840 and 0x4353f0).
use super::interface::Interface;

#[test]
#[ignore = "uses installed MM6.exe, icons, sprites and sound tables"]
fn native_portrait_art_and_voice() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let ui = &assets.data().interface;
    assert_eq!(ui.voice_id(0, 9, 0), Some(5018));
    assert_eq!(ui.voice_id(8, 9, 0), Some(5818));
    assert_eq!(
        assets
            .dsounds()
            .unwrap()
            .get_by_id(5818)
            .unwrap()
            .name()
            .unwrap()
            .to_lowercase(),
        "girla09b"
    );
    assert_eq!(ui.condition_group(1 << 2 | 1 << 1), Some(4));
    assert_eq!(ui.condition_group(1 << 13 | 1 << 15), Some(12));
    let frames = assets.data().dsft.group("aframe1");
    assert_eq!(frames.len(), 6);
    assert_eq!(frames[0].time_total, 6);
    for f in frames {
        assert_eq!(f.time, 1);
        let img = assets.lod().sprite(&f.sprite_name().unwrap()).unwrap();
        assert_eq!((img.width(), img.height()), (69, 91));
    }
    for name in ["buttgem", "buttyel", "buttred"] {
        let img = assets.lod().icon(name).unwrap();
        assert_eq!((img.width(), img.height()), (7, 10));
    }
}
#[test]
fn distance_includes_radius_and_native_rounding() {
    assert_eq!(Threat::at([317, 0, 0], 10), Threat::Red);
    assert_eq!(Threat::at([318, 0, 0], 10), Threat::Yellow);
    assert_eq!(Threat::at([5119, 0, 0], 0), Threat::Yellow);
    assert_eq!(Threat::at([5120, 0, 0], 0), Threat::Clear);
    assert_eq!(Threat::at([100, 200, 230], 0), Threat::Yellow);
    assert_eq!(idle_group(24), 13);
    assert_eq!(idle_group(25), 14);
    assert_eq!(idle_group(99), 30);
}
#[derive(Default, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Debug)]
pub enum Threat {
    #[default]
    Clear,
    Yellow,
    Red,
}
impl Threat {
    pub fn distance(distances: [u32; 3]) -> u64 {
        crate::utils::approximate_distance(distances)
    }
    /// 0x40113b and 0x4013bd compare the approximate 3D distance (0x445420)
    /// to the edge of a hostile actor, using strict bounds.
    pub fn at(distances: [u32; 3], radius: u32) -> Self {
        let distance = Self::distance(distances).saturating_sub(u64::from(radius));
        if (distance as f64) < 307.2 {
            Self::Red
        } else if distance < 5120 {
            Self::Yellow
        } else {
            Self::Clear
        }
    }
}
#[test]
fn active_frame_uses_the_timer_divided_by_eight_and_inclusive_first_frame() {
    assert_eq!(
        [0, 7, 8, 15, 16, 24, 32, 40, 48].map(|tick| active_frame(tick as f64 / 128., 6)),
        [0, 0, 0, 0, 1, 2, 3, 4, 0]
    );
}
/// 0x435447 passes the timer at 0x4d518c to 0x444130. MM6 advances
/// at 128 ticks/s and compares the shifted remainder with an inclusive end.
pub fn active_frame(seconds: f64, length: usize) -> usize {
    ((seconds * 16.) as usize % length.max(1)).saturating_sub(1)
}
// 484980 and 488F50 expand a DPFT duration by eight 128 Hz ticks.
pub const FRAME_RATE: f64 = 16.;
/// 0x484b5c rolls one idle variation in five, after 32–287 game ticks.
pub fn idle_delay(roll: usize) -> f64 {
    (32 + (roll & 255)) as f64 / 128.
}
pub fn idle_group(roll: usize) -> u8 {
    match roll % 100 {
        0..25 => 13,
        25..31 => 14,
        31..37 => 15,
        37..43 => 16,
        43..46 => 17,
        46..52 => 18,
        52..58 => 19,
        58..64 => 20,
        64..70 => 54,
        70..76 => 55,
        76..82 => 56,
        82..88 => 57,
        88..94 => 29,
        _ => 30,
    }
}
pub fn damage_group(group: u8) -> bool {
    matches!(group, 34..=36)
}
impl Interface {
    /// Original code uses numeric sound IDs. Some archives only contain the
    /// 'b' take for a speech even when the program selects variant zero.
    pub fn voice_id(&self, face: usize, speech: u8, roll: usize) -> Option<u32> {
        const FACES: usize = 12;
        if face >= FACES || speech == 0 {
            return None;
        }
        let count = *self.variants.get(speech as usize * FACES + face)? as usize;
        let variant = roll.checked_rem(count)?;
        Some(5000 + 100 * face as u32 + 2 * u32::from(speech) + variant as u32)
    }
    pub fn condition_group(&self, conditions: u32) -> Option<u8> {
        let id = self.priority.iter().copied().find(|&i| conditions & (1 << i) != 0)?;
        Some(match id {
            0..=5 => id + 2,
            6 | 8 | 10 => 8,
            7 | 9 | 11 => 9,
            12 => 10,
            13 => 11,
            14 => 98,
            15 => 12,
            16 => 99,
            _ => return None,
        })
    }
}

pub fn condition_image(mask: u32) -> Option<&'static str> {
    if mask & (1 << 16) != 0 {
        Some("ERADCATE")
    } else if mask & (1 << 14) != 0 && mask & (1 << 15) == 0 {
        Some("DEAD")
    } else {
        None
    }
}

#[test]
fn character_voice_blocks_are_distinct_from_interface_cues() {
    assert!(is_character_voice(5018));
    assert!(is_character_voice(6188));
    assert!(!is_character_voice(6200));
    assert!(!is_character_voice(20001));
}
/// Twelve character voice banks of 100 IDs, starting at the first face.
pub fn is_character_voice(sound: u32) -> bool {
    (5000..6200).contains(&sound)
}

/// 0x4416c0 and 0x4417d6. These are reaction table indices.
pub const AWARD_REACTION: u8 = 96;
pub const QUEST_REACTION: u8 = 93;
pub const REWARD_SOUND: u32 = 20001;

/// DOVERLAY entries selected by the character variable writers at 440A9A,
/// 440F3C and 440DF1. The stat branches also request a facial reaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sparkle {
    Vital,
    Temporary,
    Permanent,
    Affliction,
    Illness,
    Equipment,
    Incapacitation,
    Fatal,
    Drain,
}
impl Sparkle {
    /// Spell cases calling 0x4358F0, grouped by the DOVERLAY sprites over01/02/03.
    pub fn for_spell(id: usize) -> Option<Self> {
        match id {
            3 | 14 | 16 | 17 | 25 | 36 | 38 | 40 | 69 | 94 | 96 => Some(Self::Vital),
            23 | 47 | 49 | 53..=57 | 60 | 64 | 67 | 68 | 71 | 72 | 74 | 77 => Some(Self::Temporary),
            5 | 12 | 19 | 21 | 27 | 46 | 48 | 51 | 59 | 73 | 75 | 83 | 85 | 88 => Some(Self::Permanent),
            _ => None,
        }
    }

    pub fn for_variable(var: crate::enums::EvtVariable) -> Option<Self> {
        use crate::enums::EvtVariable as V;
        if matches!(var, V::HP | V::SP) {
            Some(Self::Vital)
        } else if (V::MIGHT_BONUS.0..=V::LUCK_BONUS.0).contains(&var.0)
            || (V::FIRE_RESISTANCE_BONUS.0..=V::MAGIC_RESISTANCE_BONUS.0).contains(&var.0)
        {
            Some(Self::Temporary)
        } else if (V::BASE_MIGHT.0..=V::BASE_LUCK.0).contains(&var.0)
            || (V::FIRE_RESISTANCE.0..=V::MAGIC_RESISTANCE.0).contains(&var.0)
        {
            Some(Self::Permanent)
        } else {
            None
        }
    }

    pub fn reaction(self) -> Option<u8> {
        match self {
            Self::Vital
            | Self::Affliction
            | Self::Illness
            | Self::Equipment
            | Self::Incapacitation
            | Self::Fatal
            | Self::Drain => None,
            Self::Temporary => Some(91),
            Self::Permanent => Some(92),
        }
    }
    pub fn frame(self, age: f64, length: usize) -> Option<usize> {
        // 4358F0 sets lifetime to eight ticks per DSFT unit. No looping.
        (age >= 0. && age * 16. < length as f64).then(|| active_frame(age, length))
    }
}
