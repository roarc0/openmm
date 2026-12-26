//! Native MM6 SpellInfo and SpellSounds tables, indexed by one-based spell ID.
use crate::save::buffs::PartyBuff;
use crate::save::character::{PER_SCHOOL, SCHOOLS, SaveCharacter};

#[test]
#[ignore = "requires installed MM6"]
fn native_spell_costs_override_text_and_track_mastery() {
    let assets = crate::assets::test_lod().unwrap();
    let data = assets.data();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.skills[12] = 3;
    c.skills[13] = 65;
    c.initialize_spells();
    let sounds = assets.dsounds().unwrap();
    for spell in [4, 6, 8, 11, 13, 15, 18, 20, 44, 58, 65, 70, 76, 87, 90] {
        let id = data.casting.impact_sound(spell, true).unwrap();
        assert!(sounds.get_by_id(id).and_then(|d| d.name()).is_some());
    }
    assert_eq!(data.casting.impact_sound(90, false), None);
    assert_eq!(data.casting.impact_sound(6, false), Some(10051));
    let torch = data.casting.prepare(&c, 1).unwrap();
    assert_eq!((torch.cost, torch.recovery, torch.sound), (1, 60, 10000));
    assert_eq!(
        torch.effect,
        Some(Effect::Buff {
            kind: PartyBuff::Torch,
            minutes: 180,
            mastery: 1
        })
    );
    assert!(data.casting.prepare(&c, 0).is_none());
    assert!(data.casting.prepare(&c, 13).is_none());
    assert_eq!(data.spells_table.as_ref().unwrap().get(13).unwrap().sp_cost_expert, 1);
    let charge = data.casting.0[13];
    assert_eq!(
        (charge.cost, charge.recovery, charge.sound),
        ([2, 2, 0], [100, 90, 90], 11010)
    );
    assert_eq!(data.casting.0.len(), 100);
    assert_eq!(data.interface.reaction(CAST_REACTION, 0), (None, Some(40)));
    assert_eq!(data.interface.reaction(READY_REACTION, 0), (Some(18), Some(37)));
    assert_eq!(data.interface.reaction(FAILURE_REACTION, 0), (None, Some(39)));
    let spells = data.spells_table.as_ref().unwrap();
    assert_eq!(
        spells
            .spells
            .iter()
            .filter(|s| effect(usize::from(s.index), 1, 0).is_some())
            .count(),
        99
    );
}

#[test]
fn healing_and_cure_scale_with_rank() {
    assert_eq!(effect(68, 4, 2), Some(Effect::Heal { amount: 10, all: false }));
    assert_eq!(effect(77, 4, 1), Some(Effect::Heal { amount: 18, all: true }));
    assert_eq!(
        effect(72, 4, 1),
        Some(Effect::Cure {
            mask: 0x540,
            minutes: 240,
            all: false
        })
    );
}

#[derive(Default)]
pub struct CastingTable(Vec<Row>);
#[derive(Clone, Copy)]
struct Row {
    cost: [i16; 3],
    recovery: [i16; 3],
    sound: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    ShareLife(i16),
    Telekinesis,
    Boon(super::boon::Boon),
    Food(i32),
    Intervention {
        limit: u8,
    },
    Reanimate {
        level: i16,
        rank: usize,
    },
    Armageddon {
        damage: i16,
        limit: u8,
    },
    Item {
        id: usize,
        level: i16,
        rank: usize,
    },
    Travel {
        id: usize,
        level: i16,
        rank: usize,
    },
    Control {
        id: usize,
        level: i16,
        rank: usize,
    },
    Buff {
        kind: PartyBuff,
        minutes: u64,
        mastery: u16,
    },
    Heal {
        amount: i16,
        all: bool,
    },
    HealingTouch {
        minimum: i16,
    },
    Cure {
        mask: u32,
        minutes: u64,
        all: bool,
    },
    Attack(super::attack::Attack),
}
impl Effect {
    pub fn needs_portrait(self) -> bool {
        matches!(self, Self::Boon(boon) if boon.targeted())
            || matches!(
                self,
                Self::Heal { all: false, .. } | Self::HealingTouch { .. } | Self::Cure { all: false, .. }
            )
    }
}
pub struct Cast {
    pub cost: i16,
    pub recovery: i16,
    pub sound: u32,
    pub effect: Option<Effect>,
}
impl CastingTable {
    /// 45D995 reads the casting sound and advances one entry for the hit.
    /// 45CFFE skips Spark and Toxic Cloud impacts against scenery.
    pub fn impact_sound(&self, id: u16, hit_actor: bool) -> Option<u32> {
        match id {
            4 | 6 | 8 | 11 | 13 | 18 | 20 | 44 | 58 | 65 | 70 | 76 | 87 => {}
            15 | 90 if hit_actor => {}
            _ => return None,
        }
        self.sound(id.into()).filter(|id| *id != 0).map(|id| id + 1)
    }

    /// Ice Blast uses the next sound in its group when it splits (45CB42).
    pub fn ice_blast_sound(&self) -> Option<u32> {
        self.sound(32).filter(|id| *id != 0).map(|id| id + 1)
    }
    pub(super) fn sound(&self, id: usize) -> Option<u32> {
        self.0.get(id).map(|row| row.sound)
    }
    pub(crate) fn read(exe: &[u8]) -> Self {
        const ROWS: usize = SCHOOLS * PER_SCHOOL + 1;
        let Some(info) = exe.get(0xbdd70..0xbdd70 + 14 * ROWS) else {
            return Self::default();
        };
        let Some(audio) = exe.get(0xc28e0..0xc28e0 + 2 * ROWS) else {
            return Self::default();
        };
        let mut rows = Vec::new();
        for (row, sound) in info.as_chunks::<14>().0.iter().zip(audio.as_chunks::<2>().0) {
            let triple = |start: usize| {
                std::array::from_fn(|i| {
                    let j = start + i * 2;
                    i16::from_le_bytes([row[j], row[j + 1]])
                })
            };
            rows.push(Row {
                cost: triple(0),
                recovery: triple(6),
                sound: u32::from(u16::from_le_bytes([sound[0], sound[1]])),
            });
        }
        if rows[1].cost != [1; 3] || rows[1].recovery != [60; 3] {
            return Self::default();
        }
        Self(rows)
    }
    pub fn costs(&self, id: usize) -> Option<[i16; 3]> {
        Some(self.0.get(id)?.cost)
    }
    /// MM6 0x49ddf7 compares the active member's pre-increment counter with
    /// the zero-based day modulo seven, then queues cumulative Master casts.
    pub fn temple_blessings(
        &self,
        donations: u8,
        weekday: u32,
        reputation: i32,
    ) -> impl Iterator<Item = (u32, Effect)> + '_ {
        [(200, 50), (400, 12), (600, 83), (800, 85), (1000, 94)]
            .into_iter()
            .filter_map(move |(threshold, id)| {
                if u32::from(donations) != weekday || weekday >= 7 || reputation <= threshold {
                    return None;
                }
                Some((self.sound(id)?, effect(id, weekday as i16 + 1, 2)?))
            })
    }

    pub fn prepare_scroll(&self, id: usize) -> Option<Cast> {
        let row = self.0.get(id)?;
        Some(Cast {
            cost: 0,
            recovery: row.recovery[2],
            sound: row.sound,
            effect: effect(id, 5, 2),
        })
    }
    pub fn prepare(&self, caster: &SaveCharacter, id: usize) -> Option<Cast> {
        if !caster.knows_spell(id) {
            return None;
        }
        let skill = caster.school_skill((id - 1) / PER_SCHOOL);
        let level = i16::from(skill & 63);
        if level == 0 {
            return None;
        }
        let mastery = if skill & 128 != 0 {
            2
        } else if skill & 64 != 0 {
            1
        } else {
            0
        };
        let row = self.0.get(id)?;
        let cost = row.cost[mastery];
        let recovery = row.recovery[mastery];
        if cost < 0 || recovery <= 0 {
            return None;
        }
        Some(Cast {
            cost,
            recovery,
            sound: row.sound,
            effect: effect(id, level, mastery),
        })
    }
}

// Spells.txt mastery descriptions. Unknown effects remain inspectable and cost nothing to attempt.
fn effect(id: usize, level: i16, rank: usize) -> Option<Effect> {
    use Effect::*;
    let cure = |mask| Cure {
        mask,
        minutes: [3, 60, 1440][rank] * level as u64,
        all: id == 23,
    };
    let buff = |kind, minutes| Buff {
        kind,
        minutes: minutes * level as u64,
        mastery: rank as u16 + 1,
    };
    if let Some(boon) = super::boon::Boon::new(id, level, rank) {
        return Some(Boon(boon));
    }
    Some(match id {
        1 => buff(PartyBuff::Torch, 60),
        16 => buff(PartyBuff::FeatherFall, [5, 10, 60][rank]),
        19 | 21 | 31 | 33 => Travel { id, level, rank },
        29 | 79 => Item { id, level, rank },
        50 => buff(PartyBuff::GuardianAngel, 60),
        89 => Reanimate { level, rank },
        98 => Armageddon {
            damage: 50 + level,
            limit: rank as u8 + 1,
        },
        34 | 42 | 52 | 61 | 62 | 63 | 80 | 81 | 86 | 91 | 93 | 99 => Control { id, level, rank },
        53 => cure(1 << 14),
        55 => cure(1 << 16),
        // 428627 multiplies the weighted rank by -0.1 before rounding.
        78 => Food(1 + (f64::from(level) * (rank + 1) as f64 / 10.).round_ties_even() as i32),
        88 => Intervention { limit: rank as u8 + 1 },

        12 => buff(PartyBuff::Eye, 60),
        27 => buff(PartyBuff::WaterWalk, [5, 10, 60][rank]),
        23 => cure(1 << 2),
        40 => cure(1 << 15),
        47 => HealingTouch {
            minimum: [3, 5, 7][rank],
        },
        49 => cure(1),
        54 => ShareLife(level * (rank as i16 + 1)),
        57 => cure(1 << 3),
        60 => cure(1 << 12),
        64 => cure(1 << 5),
        66 => Telekinesis,
        67 => cure(1 << 1),
        68 => Heal {
            amount: [5, 7, 10][rank],
            all: false,
        },
        71 => Heal {
            amount: 5 + 2 * level,
            all: false,
        },
        72 => cure((1 << 6) | (1 << 8) | (1 << 10)),
        74 => cure((1 << 7) | (1 << 9) | (1 << 11)),
        77 => Heal {
            amount: 10 + 2 * level,
            all: true,
        },
        _ => Attack(super::attack::Attack::new(id, level, rank)?),
    })
}

/// 0x429b5a triggers CharacterAnimation before the one-shot spell sound.
pub const CAST_REACTION: u8 = 49;
pub const READY_REACTION: u8 = 12;
pub const FAILURE_REACTION: u8 = 43;

#[test]
fn shared_life_excludes_incapacitated_members() {
    let result = shared_life([(20, 20, 0), (2, 6, 0), (0, 15, 1 << 13), (0, 10, 1 << 14)], 4);
    assert_eq!(result, [13, 6, 0, 0]);
}
/// 0x427142 checks the same six conditions as can_act. A capped member's
/// excess is not redistributed, and 0x4271e4 rounds the quotient once.
pub fn shared_life(members: [(i16, i16, u32); 4], bonus: i16) -> [i16; 4] {
    let eligible = members
        .iter()
        .filter(|(_, _, conditions)| crate::save::character::can_act(*conditions));
    let count = eligible.clone().count().max(1);
    let total = eligible.fold(i32::from(bonus), |sum, (hp, _, _)| sum + i32::from(*hp));
    let share = (f64::from(total) / count as f64).round_ties_even() as i16;
    members.map(|(hp, cap, conditions)| {
        if crate::save::character::can_act(conditions) {
            share.min(cap)
        } else {
            hp
        }
    })
}
