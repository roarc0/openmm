//! NPC expert and master instructors. MM6 0x496c90 selects the fee and
//! checks the pupil, then 0x4969c4 replaces only the two mastery bits.
use crate::assets::global_text::{GlobalText, Label};
use crate::save::character::can_act;

#[cfg(test)]
mod tests {
    use super::*;
    fn pupil(skill: u8) -> Pupil {
        Pupil {
            skill,
            attributes: [20; 7],
            ..Default::default()
        }
    }

    #[test]
    fn native_instructors_skip_the_unused_skill_and_preserve_rank() {
        assert!(Lesson::for_topic(199).is_none());
        assert!(Lesson::for_topic(260).is_none());
        for topic in 200..=259 {
            let lesson = Lesson::for_topic(topic).unwrap();
            assert_ne!(lesson.skill, 28);
            assert_eq!(lesson.skill, usize::from((topic - 200) / 2) + usize::from(topic >= 256));
            assert_eq!(lesson.promote(pupil(0)), Err(262));
            assert_eq!(lesson.promote(pupil(0x88)), Err(if topic % 2 == 0 { 265 } else { 266 }));
        }
        let staff = Lesson::for_topic(200).unwrap();
        assert_eq!(staff.promote(pupil(3)), Err(261));
        assert_eq!(staff.promote(pupil(4)), Ok(0x44));
        assert_eq!(
            staff.promote(Pupil {
                conditions: 1 << 2,
                ..pupil(4)
            }),
            Err(264)
        );
        let master = Lesson::for_topic(201).unwrap();
        assert_eq!(master.promote(pupil(8)), Err(263));
        assert_eq!(master.promote(pupil(0x47)), Err(261));
        assert_eq!(master.promote(pupil(0x48)), Ok(0x88));
    }

    #[test]
    fn special_prerequisites_and_fees_follow_the_executable() {
        let lesson = |id| Lesson::for_topic(id).unwrap();
        for (id, fee) in [
            (200, 2000),
            (203, 0),
            (217, 5000),
            (219, 3000),
            (224, 1000),
            (225, 4000),
            (239, 0),
            (242, 500),
            (245, 4000),
            (257, 2500),
            (259, 5000),
        ] {
            assert_eq!(lesson(id).fee, fee);
        }
        assert_eq!(lesson(203).promote(pupil(0x48)), Err(261));
        assert_eq!(
            lesson(203).promote(Pupil {
                class: 1,
                ..pupil(0x48)
            }),
            Ok(0x88)
        );
        assert_eq!(lesson(205).promote(pupil(0x48)), Err(261));
        assert_eq!(
            lesson(205).promote(Pupil {
                attributes: [40; 7],
                ..pupil(0x48)
            }),
            Ok(0x88)
        );
        assert_eq!(lesson(225).promote(pupil(0x4b)), Err(261));
        assert_eq!(lesson(225).promote(pupil(0x4c)), Ok(0x8c));
        assert_eq!(
            lesson(239).promote(Pupil {
                reputation: 1000,
                ..pupil(0x44)
            }),
            Ok(0x84)
        );
        assert_eq!(
            lesson(241).promote(Pupil {
                reputation: -999,
                ..pupil(0x44)
            }),
            Err(261)
        );
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lesson {
    pub skill: usize,
    pub fee: i32,
    master: bool,
}

#[derive(Default)]
pub struct Pupil {
    pub class: u8,
    pub conditions: u32,
    pub attributes: [i16; 7],
    pub reputation: i32,
    pub party_experience: i64,
    pub skill: u8,
    pub honors: u32,
    pub blaster: bool,
}

impl Pupil {
    pub fn with_record(mut self, record: &crate::save::character::SaveCharacter) -> Self {
        self.honors = (0..32)
            .filter(|&id| record.has_award(id))
            .fold(0, |mask, id| mask | (1 << id));
        self.blaster = record.item_ids().any(|id| matches!(id, 64 | 65));
        self
    }
}

impl Lesson {
    pub fn for_topic(topic: u16) -> Option<Self> {
        let n = usize::from(topic.checked_sub(200)?);
        if n >= 60 {
            return None;
        }
        let skill = n / 2 + usize::from(n / 2 > 27);
        let master = n % 2 != 0;
        // The second switch uses a byte map at 0x497220. The master
        // switch at 0x497198 has distinct entries for every skill.
        let fee = if master {
            match skill {
                1 | 3 | 5 | 10 | 11 | 16 | 19 | 20 => 0,
                9 => 3000,
                12..=15 | 17 | 18 | 22 => 4000,
                21 | 23..=29 => 2500,
                _ => 5000,
            }
        } else {
            match skill {
                9..=18 => 1000,
                21 | 23..=27 | 29 => 500,
                _ => 2000,
            }
        };
        Some(Self { skill, fee, master })
    }

    pub fn invitation(self, text: &GlobalText) -> Option<String> {
        Some(
            text.get(Label::Become)?
                .replacen(
                    "%s",
                    text.get(if self.master { Label::Master } else { Label::Expert })?,
                    1,
                )
                .replacen("%s", text.skill_name(self.skill)?, 1)
                .replace("%lu", &self.fee.to_string()),
        )
    }

    /// Returns either the new packed skill or a localized NPCTEXT refusal ID.
    pub fn promote(self, pupil: Pupil) -> Result<u8, u16> {
        if !can_act(pupil.conditions) {
            return Err(264);
        }
        let rank = pupil.skill & 0x3f;
        if rank == 0 {
            return Err(262);
        }
        if !self.master {
            if pupil.skill & 0xc0 != 0 {
                return Err(265);
            }
            return (rank >= 4).then_some(rank | 0x40).ok_or(261);
        }
        if pupil.skill & 0x80 != 0 {
            return Err(266);
        }
        if pupil.skill & 0x40 == 0 {
            return Err(263);
        }
        let [might, intellect, personality, endurance, speed, accuracy, luck] = pupil.attributes;
        let promoted = |class: u8, award: u8| pupil.class == class || pupil.honors & (1_u32 << award) != 0;
        let eligible = match self.skill {
            0 => rank >= 8,
            1 | 4 => rank >= 8 && (promoted(1, 17) || promoted(2, 19)),
            2 => rank >= 8 && speed >= 40,
            3 => true,
            5 => rank >= 8 && (promoted(13, 29) || promoted(14, 31)),
            6 => rank >= 8 && might >= 40,
            7 => pupil.blaster,
            8 | 9 => rank >= 10,
            10 => rank >= 10 && (promoted(10, 9) || promoted(11, 11)),
            11 => promoted(11, 11),
            12 | 14 | 15 | 17 | 18 => rank >= 12,
            13 => promoted(8, 15),
            16 => promoted(5, 23),
            19 => pupil.reputation >= 1000,
            20 => pupil.reputation <= -1000,
            21 | 30 => rank >= 7 && intellect >= 30,
            22 | 25 => rank >= 7 && personality >= 30,
            23 | 29 => rank >= 7 && accuracy >= 30,
            24 => rank >= 7 && endurance >= 30,
            26 => rank >= 7 && luck >= 30,
            // Native 0x49708e checks fame directly, despite the trainer's rank text.
            27 => pupil.party_experience / 1000 >= 200,
            _ => false,
        };
        eligible.then_some(rank | 0x80).ok_or(261)
    }
}
