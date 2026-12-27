//! Spell powers use the 16-byte party and character buff records directly.
use crate::save::{
    SaveParty,
    buffs::{PartyBuff, Personal},
};
#[test]
fn basic_target_expert_party_and_combined_effects() {
    let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let cast = |id, rank| Boon::new(id, 4, rank).unwrap();
    cast(46, 0).apply(&mut p, Some(1), [0; 4], 5);
    assert_eq!(p.characters[0].personal(Personal::Bless, 6), None);
    assert_eq!(p.characters[1].personal(Personal::Bless, 88), Some(9));
    assert_eq!(p.characters[1].personal(Personal::Bless, 89), None);
    cast(5, 1).apply(&mut p, None, [2, 0, 0, 0], 5);
    assert_eq!(p.characters[0].personal(Personal::Haste, 6), None);
    assert!(p.characters[1].personal(Personal::Haste, 6).is_some());
    cast(83, 2).apply(&mut p, None, [0; 4], 5);
    assert_eq!(p.characters[0].empowered(7).stat_bonuses, [26; 7]);
    cast(94, 2).apply(&mut p, None, [0; 4], 5);
    assert_eq!(p.buff(PartyBuff::Magic, 484).unwrap().power, 16);
    assert!(p.buff(PartyBuff::Magic, 485).is_none());
    assert_eq!(p.buff(PartyBuff::Eye, 6).unwrap().mastery, 3);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boon {
    id: usize,
    level: u16,
    rank: usize,
}

impl Boon {
    pub(super) fn new(id: usize, level: i16, rank: usize) -> Option<Self> {
        matches!(
            id,
            3 | 5 | 14 | 17 | 25 | 36 | 38 | 46 | 48 | 51 | 56 | 59 | 69 | 73 | 75 | 83 | 85 | 94
        )
        .then_some(Self {
            id,
            level: level as u16,
            rank,
        })
    }
    pub fn targeted(self) -> bool {
        match self.id {
            5 | 17 | 38 | 46 | 51 => self.rank == 0,
            48 | 56 | 59 | 73 | 75 => self.rank < 2,
            _ => false,
        }
    }
    pub fn apply(self, party: &mut SaveParty, target: Option<usize>, conditions: [u32; 4], now: u64) {
        use Personal::*;
        let level = self.level;
        let mastery = self.rank as u16 + 1;
        let scaled = level * (mastery + 1);
        let expires = |minutes: u16| now.saturating_add(u64::from(minutes));
        if self.id == 94 {
            // 42962e includes a four-hour base term.
            let end = expires(60 * (4 + level));
            for kind in PartyBuff::PROTECTIONS {
                party.grant_protection(kind, scaled, mastery, end);
            }
            for kind in [PartyBuff::Eye, PartyBuff::FeatherFall] {
                party.grant_buff(kind, mastery, end, 0);
            }
            return;
        }
        if let Some(i) = [3, 14, 25, 69, 36].iter().position(|&id| id == self.id) {
            party.grant_protection(PartyBuff::PROTECTIONS[i], level * mastery, mastery, expires(60 * level));
            return;
        }
        for (i, c) in party.characters.iter_mut().enumerate() {
            if target.is_some_and(|t| t != i) {
                continue;
            }
            let mut add = |kind, power, minutes| {
                if kind != Haste || conditions[i] & 2 == 0 {
                    c.grant_personal(kind, power, mastery, expires(minutes));
                }
            };
            // 428a43 writes the seven attribute slots. No Guardian Angel here.
            if self.id == 83 {
                for kind in Personal::STATS {
                    add(kind, 10 + scaled, 60 * scaled);
                }
            } else if matches!(self.id, 48 | 56 | 59 | 73 | 75) {
                let kinds: &[Personal] = match self.id {
                    48 => &[Luck],
                    56 => &[Intellect, Personality],
                    59 => &[Accuracy],
                    73 => &[Speed],
                    _ => &[Might, Endurance],
                };
                for &kind in kinds {
                    add(kind, 10 + level * if mastery == 1 { 2 } else { 3 }, 60 * level);
                }
            } else {
                // Hour of Power, 428daf: Master duration multiplier 12. The
                // individual buffs and group spell share a 3840 second base.
                let duration = level
                    * if self.id == 85 {
                        [2, 3, 12][self.rank]
                    } else if mastery == 3 {
                        3
                    } else {
                        1
                    };
                for (id, kind) in [(5, Haste), (17, Shield), (38, StoneSkin), (46, Bless), (51, Heroism)] {
                    if self.id == id || self.id == 85 {
                        let power = if matches!(kind, Haste | Shield) { 0 } else { 5 + level };
                        add(kind, power, 64 + duration * if kind == Haste { 1 } else { 5 });
                    }
                }
            }
        }
    }
}

#[test]
fn protection_spells_write_only_their_resistance_until_expiry() {
    use PartyBuff::*;
    for (id, kind) in [(3, Fire), (14, Electricity), (25, Cold), (36, Magic), (69, Poison)] {
        for rank in 0..3 {
            let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            Boon::new(id, 4, rank).unwrap().apply(&mut party, None, [0; 4], 5);
            for slot in PartyBuff::PROTECTIONS {
                let active = party.buff(slot, 244);
                assert_eq!(active.is_some(), slot == kind, "spell {id}, slot {slot:?}");
                if let Some(buff) = active {
                    let mastery = rank as u16 + 1;
                    assert_eq!((buff.power, buff.mastery), (4 * mastery, mastery));
                }
                assert!(party.buff(slot, 245).is_none());
            }
        }
    }
}

#[test]
fn attribute_spells_select_the_right_stats_and_recipients() {
    use Personal::*;
    for (id, stats) in [
        (48, &[Luck][..]),
        (56, &[Intellect, Personality]),
        (59, &[Accuracy]),
        (73, &[Speed]),
        (75, &[Might, Endurance]),
    ] {
        for rank in 0..3 {
            let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            let boon = Boon::new(id, 4, rank).unwrap();
            boon.apply(&mut party, boon.targeted().then_some(1), [0; 4], 5);
            for (i, c) in party.characters.iter().enumerate() {
                for stat in Personal::STATS {
                    let applies = (rank == 2 || i == 1) && stats.contains(&stat);
                    assert_eq!(
                        c.personal(stat, 244),
                        applies.then_some([18, 22, 22][rank]),
                        "spell {id}, {stat:?}"
                    );
                    assert_eq!(c.personal(stat, 245), None);
                }
            }
        }
    }
}

#[test]
fn defensive_and_attack_boons_expand_at_expert() {
    use Personal::*;
    for (id, kind, power) in [(17, Shield, 0), (38, StoneSkin, 9), (51, Heroism, 9)] {
        for (rank, end) in [89, 89, 129].into_iter().enumerate() {
            let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            let boon = Boon::new(id, 4, rank).unwrap();
            boon.apply(&mut party, boon.targeted().then_some(1), [0; 4], 5);
            for (i, c) in party.characters.iter().enumerate() {
                assert_eq!(c.personal(kind, end - 1), (rank > 0 || i == 1).then_some(power));
                assert_eq!(c.personal(kind, end), None);
            }
        }
    }
}

#[test]
fn master_hour_of_power_skips_weak_members_for_haste_only() {
    use Personal::*;
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    Boon::new(85, 4, 2).unwrap().apply(&mut party, None, [2, 0, 0, 0], 5);
    for (i, c) in party.characters.iter().enumerate() {
        assert_eq!(c.personal(Haste, 116), (i != 0).then_some(0));
        assert_eq!(c.personal(Haste, 117), None);
        for (kind, power) in [(Shield, 0), (StoneSkin, 9), (Bless, 9), (Heroism, 9)] {
            assert_eq!(c.personal(kind, 308), Some(power));
            assert_eq!(c.personal(kind, 309), None);
        }
    }
}
