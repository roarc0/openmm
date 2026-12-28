//! Native MM6 SpellInfo and SpellSounds tables, indexed by one-based spell ID.
#[cfg(test)]
mod audit;

use crate::save::character::{PER_SCHOOL, SCHOOLS, SaveCharacter};
use crate::save::{buffs::PartyBuff, npc::SavedNpc, party::SaveParty};

#[test]
#[ignore = "requires installed MM6"]
fn native_spell_costs_override_text_and_track_mastery() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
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
            minutes: 720,
            all: false
        })
    );
}

#[test]
fn timed_cure_windows_follow_each_spell_branch() {
    for id in [23, 40, 49, 53, 55, 57, 60, 64, 67, 72, 74] {
        let limits = if matches!(id, 23 | 55 | 57 | 60 | 64 | 67 | 72 | 74) {
            [3, 180, 4320]
        } else {
            [3, 60, 1440]
        };
        for (rank, limit) in limits.into_iter().enumerate() {
            let Some(Effect::Cure { minutes, .. }) = effect(id, 4, rank) else {
                panic!()
            };
            assert_eq!(minutes, 4 * limit, "spell {id} rank {rank}");
        }
    }
}

#[test]
fn illness_cures_scale_per_skill_and_check_each_severity_separately() {
    use crate::monsters::bonus::BonusOutcome;
    use crate::monsters::bonus::Effect::{Disease1, Disease2, Disease3, Poison1, Poison2, Poison3};
    use crate::utils::time::TICKS_PER_MINUTE;
    for (id, tiers, other) in [
        (72, [Poison1, Poison2, Poison3], Disease3),
        (74, [Disease1, Disease2, Disease3], Poison3),
    ] {
        for (rank, per_point) in [3, 180, 4320].into_iter().enumerate() {
            let Some(Effect::Cure {
                mask,
                minutes,
                all: false,
            }) = effect(id, 4, rank)
            else {
                panic!()
            };
            assert_eq!(minutes, 4 * per_point);
            let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
            let mut conditions = 0;
            let onset = 100 * TICKS_PER_MINUTE + 123;
            for (i, tier) in tiers.into_iter().enumerate() {
                assert_eq!(
                    c.apply_monster_bonus_at_tick(tier, &mut conditions, onset + i as u64),
                    BonusOutcome::Applied
                );
            }
            assert_eq!(
                c.apply_monster_bonus_at_tick(other, &mut conditions, onset + 2),
                BonusOutcome::Applied
            );
            assert_eq!(
                c.apply_monster_bonus_at_tick(tiers[0], &mut conditions, onset + 100),
                BonusOutcome::Repeat
            );
            let mut loaded = SaveCharacter::parse(&c.to_bytes());
            loaded.cure_at_tick(&mut conditions, mask, onset + 1 + minutes * TICKS_PER_MINUTE, minutes);
            let expected = (1 << tiers[0] as u8) | (1 << tiers[1] as u8) | (1 << other as u8);
            assert_eq!(conditions, expected);
            assert_eq!(loaded.condition_mask(), expected);
        }
    }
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
impl Cast {
    /// 0x422c56 charges the prepared cost on a curse failure and replaces
    /// the normal delay. Check once after target selection.
    pub fn fails_curse(&mut self, conditions: u32, roll: impl FnOnce() -> u64) -> bool {
        if SaveCharacter::curse_fails(conditions, roll) {
            self.recovery = 100;
            true
        } else {
            false
        }
    }
}

#[test]
fn curse_failure_keeps_cost_and_replaces_delay() {
    for (conditions, roll, failed, delay) in [(0, 49, false, 60), (1, 49, true, 100), (1, 50, false, 60)] {
        let mut cast = Cast {
            cost: 5,
            recovery: 60,
            sound: 0,
            effect: Some(Effect::Food(1)),
        };
        assert_eq!(cast.fails_curse(conditions, || roll), failed);
        assert_eq!((cast.cost, cast.recovery), (5, delay));
    }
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

    pub fn prepare_wand(&self, id: usize) -> Option<Cast> {
        self.prepare_item(id, 8, 0)
    }

    pub fn prepare_scroll(&self, id: usize) -> Option<Cast> {
        self.prepare_item(id, 5, 2)
    }

    fn prepare_item(&self, id: usize, level: i16, rank: usize) -> Option<Cast> {
        if id == 0 {
            return None;
        }
        let row = self.0.get(id)?;
        Some(Cast {
            cost: 0,
            recovery: recovery(id, row.recovery[rank], level),
            sound: row.sound,
            effect: effect(id, level, rank),
        })
    }
    pub fn prepare(&self, caster: &SaveCharacter, id: usize) -> Option<Cast> {
        self.prepare_learned(caster, id, 0)
    }

    /// The spellbook and quick-key precheck read the table price (0x42b1d1).
    /// Only actual casts waive Light at noon and Dark at midnight (0x422bfe).
    pub fn prepare_party(
        &self,
        party: &SaveParty,
        npcs: &[SavedNpc],
        caster: usize,
        id: usize,
        now: u64,
    ) -> Option<Cast> {
        // 0x422b54 adds each profession once, after equipment, without granting mastery.
        let bonus = [(17, 2), (18, 3), (19, 4)]
            .into_iter()
            .filter_map(|(job, points)| party.has_profession(npcs, job).then_some(points))
            .sum();
        let mut cast = self.prepare_learned(party.characters.get(caster)?, id, bonus)?;
        if matches!(
            ((id - 1) / PER_SCHOOL, now % crate::utils::time::MINS_PER_DAY),
            (7, 720) | (8, 0)
        ) {
            cast.cost = 0;
        }
        Some(cast)
    }

    fn prepare_learned(&self, caster: &SaveCharacter, id: usize, bonus: i16) -> Option<Cast> {
        if !caster.knows_spell(id) {
            return None;
        }
        let skill = caster.school_skill((id - 1) / PER_SCHOOL);
        let level = caster.school_power((id - 1) / PER_SCHOOL);
        if level == 0 {
            return None;
        }
        let level = level + bonus;
        let mastery = if skill & 128 != 0 {
            2
        } else if skill & 64 != 0 {
            1
        } else {
            0
        };
        let row = self.0.get(id)?;
        let cost = row.cost[mastery];
        let base = row.recovery[mastery];
        if cost < 0 || base <= 0 {
            return None;
        }
        Some(Cast {
            cost,
            recovery: recovery(id, base, level),
            sound: row.sound,
            effect: effect(id, level, mastery),
        })
    }
}

// Healing Touch (0x426943), Create Food (0x428641), Dispel Magic (0x428801)
// and Divine Intervention (0x4290cc) reduce recovery before 0x425cf3 clamps it.
fn recovery(id: usize, base: i16, power: i16) -> i16 {
    let reduction = match id {
        47 | 78 | 80 => power,
        88 => 5 * power,
        _ => 0,
    };
    (base - reduction).max(0)
}

/// 0x426903–0x42693b calls the two-die roller at 0x4454b0.
/// The minimum already includes the two guaranteed points.
pub fn healing_touch(minimum: i16, mut next: impl FnMut() -> u64) -> i16 {
    minimum + (next() % 3) as i16 + (next() % 3) as i16
}

#[test]
fn healing_touch_rolls_two_dice_and_power_reduces_recovery() {
    let mut frequency = [0; 5];
    for a in 0..3 {
        for b in 0..3 {
            let mut dice = [a, b].into_iter();
            let hp = healing_touch(3, || dice.next().unwrap());
            frequency[(hp - 3) as usize] += 1;
        }
    }
    assert_eq!(frequency, [1, 2, 3, 2, 1]);
    for id in [47, 78, 80] {
        assert_eq!(recovery(id, 100, 12), 88);
    }
    assert_eq!(recovery(88, 300, 12), 240);
    assert_eq!(recovery(88, 300, 63), 0);
    assert_eq!(recovery(87, 150, 12), 150);
}

#[test]
#[ignore = "uses the installed spell tables"]
fn casting_bonuses_and_free_minutes_keep_mastery_and_base_costs() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let table = &assets.data().casting;
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let c = &mut party.characters[0];
    c.skills[12] = 3;
    c.skills[19] = 3;
    c.skills[20] = 3;
    c.initialize_spells();
    let Some(save) = crate::save::test_save() else { return };
    let mut npcs = save.npcs().unwrap();
    for (npc, job) in npcs.iter_mut().zip([17, 18, 19, 17]) {
        npc.profession = job;
        npc.hired = true;
    }
    let cast = |id, now| table.prepare_party(&party, &npcs, 0, id, now).unwrap();
    assert_eq!(
        cast(1, 720).effect,
        Some(Effect::Buff {
            kind: PartyBuff::Torch,
            minutes: 720,
            mastery: 1
        })
    );
    assert_eq!(cast(78, 720).cost, 0);
    assert_eq!(cast(78, 720).recovery, 88);
    assert_eq!(cast(78, 721).cost, 20);
    assert_eq!(cast(78, 0).cost, 20);
    assert_eq!(cast(89, 1440).cost, 0);
    assert!(cast(89, 1441).cost > 0);
    assert!(cast(89, 720).cost > 0);
    assert_eq!(table.prepare_scroll(78).unwrap().recovery, 95);
    assert_eq!(table.prepare(&party.characters[0], 78).unwrap().cost, 20);
    assert!(table.prepare_party(&party, &npcs, 0, 12, 720).is_none());
}

// Spells.txt mastery descriptions. Unknown effects remain inspectable and cost nothing to attempt.
fn effect(id: usize, level: i16, rank: usize) -> Option<Effect> {
    use Effect::*;
    // 0x42800D and 0x428288 use 180, 10800 or 259200 seconds per skill point.
    let cure_minutes = match id {
        // VI 0x424EDE and 0x427297 onward use three hours/days per point.
        23 | 55 | 57 | 60 | 64 | 67 | 72 | 74 => [3, 180, 4320],
        _ => [3, 60, 1440],
    };
    let cure = |mask| Cure {
        mask,
        minutes: cure_minutes[rank] * level as u64,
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
