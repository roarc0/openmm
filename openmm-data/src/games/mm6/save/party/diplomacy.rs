//! VI street conversations. The bribe count sits between reputation and gold in party.bin.
use super::{SaveParty, read_i32, write_i32};
use crate::save::npc::SavedNpc;

const BRIBES: usize = 0xdc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Mood {
    #[default]
    New,
    Met,
    Begged,
    Bribed,
    Threatened,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Approach {
    Beg,
    Bribe,
    Threat,
}

impl Mood {
    /// NPCBTB row and whether the resident will discuss ordinary topics.
    pub fn greeting(self, fame: i32, party: i32, resident: i32) -> (usize, bool) {
        if fame <= 0 {
            return (6, false);
        }
        let met = self == Self::Met;
        match self {
            Self::Begged => return (3, false),
            Self::Bribed => return (4, false),
            Self::Threatened => return (5, true),
            _ => {}
        }
        if resident == 0 || (party.signum() == resident.signum() && party.unsigned_abs() > resident.unsigned_abs()) {
            let row = if party <= -1000 && resident < 0 {
                8
            } else if party >= 1000 && resident > 0 {
                9
            } else {
                1 + usize::from(met)
            };
            return (row, true);
        }
        let row = if party <= -1000 {
            7
        } else if party >= 1000 {
            10
        } else if party <= 0 && resident > 0 {
            11
        } else if party >= 0 && resident < 0 {
            12
        } else if party > 0 {
            13
        } else {
            14
        };
        (row + if met && row >= 11 { 4 } else { 0 }, false)
    }
}

impl SaveParty {
    /// 0x4852d0 adds each profession once before multiplying by mastery.
    pub fn diplomacy(&self, skill: u8, npcs: &[SavedNpc]) -> i32 {
        let mut points = i32::from(skill & 63);
        for (job, bonus) in [(23, 4), (24, 8), (49, 4)] {
            if self.has_profession(npcs, job) {
                points += bonus
            }
        }
        points * (2 + i32::from((skill >> 6).min(2)))
    }

    pub fn bribe_price(&self, score: i32) -> i32 {
        let count = read_i32(&self.raw, BRIBES).max(0);
        ((100 - i64::from(score)) * (1 + i64::from(count)) / 2).clamp(10, i64::from(i32::MAX)) as i32
    }

    /// 0x4a3f4b, 0x4a409f and 0x4a4116. The caller checks the resident's allowed actions.
    pub fn persuade(&mut self, way: Approach, score: i32, gold: i32, reputation: i32) -> Option<Mood> {
        let (loss, mood) = match way {
            Approach::Beg => (10, Mood::Begged),
            Approach::Threat => (50, Mood::Threatened),
            Approach::Bribe => (20, Mood::Bribed),
        };
        let mut balance = gold;
        if way == Approach::Bribe {
            let price = self.bribe_price(score);
            if gold < price {
                return None;
            }
            balance -= price;
            let count = read_i32(&self.raw, BRIBES).saturating_add(1);
            write_i32(&mut self.raw, BRIBES, count);
        }
        self.gold = balance;
        self.reputation = reputation.saturating_sub((loss - score).max(0));
        Some(mood)
    }
}

#[test]
fn diplomacy_preserves_failed_payment_and_counts_bribes_on_reload() {
    let mut p = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    for (skill, value) in [(4, 8), (68, 12), (132, 16)] {
        assert_eq!(p.diplomacy(skill, &[]), value)
    }
    assert_eq!(p.persuade(Approach::Beg, 8, 43, 100), Some(Mood::Begged));
    assert_eq!((p.gold, p.reputation), (43, 98));
    let original = p.to_bytes();
    assert_eq!(p.persuade(Approach::Bribe, 12, 43, 100), None);
    assert_eq!(p.to_bytes(), original);
    assert_eq!(p.persuade(Approach::Bribe, 12, 50, 100), Some(Mood::Bribed));
    let p = SaveParty::parse(&p.to_bytes());
    assert_eq!((p.gold, p.reputation, p.bribe_price(12)), (6, 92, 88));
    assert_eq!(p.bribe_price(120), 10);
    assert_eq!(Mood::New.greeting(1, 0, 200), (11, false));
    assert_eq!(Mood::Met.greeting(1, 0, 200), (15, false));
    assert_eq!(Mood::New.greeting(1, -301, -300), (1, true));
    assert_eq!(Mood::New.greeting(0, 0, 0), (6, false));
    assert_eq!(Mood::Threatened.greeting(1, 0, -300), (5, true));
}
