//! Native MM6 house topics and their party.bin counters.
use super::{SaveParty, read_i32, write_i32};
use crate::utils::time::{DAYS_PER_MONTH, MINS_PER_DAY, TICKS_PER_MINUTE};
const MONTH: u64 = DAYS_PER_MONTH * MINS_PER_DAY * TICKS_PER_MINUTE;

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> SaveParty {
        SaveParty::parse(&[0; super::super::PARTY_BIN_SIZE])
    }
    #[test]
    fn monthly_deadlines_and_halls_are_independent() {
        let mut party = empty();
        assert!(party.renew_pilgrimage(10));
        assert_eq!(party.bounty(89, 10, || 0), Some(Bounty::Hunt(1)));
        assert_eq!(party.bounty(90, 10, || 1), Some(Bounty::Hunt(2)));
        assert_eq!(party.bounty(92, 10, || 1), None);
        party.credit_bounty(1);
        let mut party = SaveParty::parse(&party.to_bytes());
        assert!(!party.renew_pilgrimage(MONTH));
        assert!(party.renew_pilgrimage(MONTH + 1));
        assert_eq!(party.bounty(89, 20, || 1), Some(Bounty::Paid(1)));
        assert_eq!(party.bounty(89, 21, || 2), Some(Bounty::Gone));
        assert_eq!(party.bounty(90, 21, || 0), Some(Bounty::Hunt(2)));
        assert!(party.characters.iter().all(|c| c.has_award(81)));
        assert_eq!(party.bounty(89, MONTH + 1, || 2), Some(Bounty::Hunt(3)));
    }
    #[test]
    fn seer_checks_the_whole_party_and_story_order() {
        let mut party = empty();
        let pairs = [(181, 505)];
        assert_eq!(party.lost_item(&pairs, |_| false), None);
        assert_eq!(party.lost_item(&pairs, |_| true), Some(505));
        assert_eq!(party.lost_item(&pairs, |bit| bit == 177), Some(544));
        party.characters[3].raw[0x144..0x146].copy_from_slice(&544u16.to_le_bytes());
        assert_eq!(party.lost_item(&pairs, |bit| bit == 177), None);
        assert_eq!(party.lost_item(&pairs, |bit| bit != 237), Some(505));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bounty {
    Hunt(u8),
    Paid(u8),
    Gone,
}

const TARGET: usize = 0x155;
const KILLED: usize = 0x158;
const COLLECTED: usize = 0xf4;

impl SaveParty {
    // MM6.exe 0x4965a4 checks the reactor item first, before walking the installed recovery list.
    pub fn lost_item(&self, pairs: &[(u16, u16)], has: impl Fn(i32) -> bool) -> Option<u16> {
        let missing =
            |id| self.cursor_item() != Some(id) && !self.characters.iter().any(|c| c.item_ids().any(|item| item == id));
        if !has(237) && has(177) && missing(544) {
            return Some(544);
        }
        pairs
            .iter()
            .find_map(|&(bit, id)| (has(i32::from(bit)) && missing(id)).then_some(id))
    }
    fn renew_month(&mut self, offset: usize, now: u64) -> bool {
        let bytes = &mut self.raw[offset..offset + 8];
        if u64::from_le_bytes(bytes.try_into().unwrap()) >= now {
            return false;
        }
        bytes.copy_from_slice(&(now / MONTH + 1).saturating_mul(MONTH).to_le_bytes());
        true
    }
    /// MM6.exe 0x4a2f20 only renews a pilgrimage upon speaking to the Seer.
    pub fn renew_pilgrimage(&mut self, now: u64) -> bool {
        self.renew_month(0x5c1c, now)
    }
    pub fn credit_bounty(&mut self, monster: u16) {
        for hall in 0..3 {
            if monster != 0 && u16::from(self.raw[TARGET + hall]) == monster {
                self.raw[KILLED + hall] = 1;
            }
        }
    }
    /// MM6.exe 0x4a30b0 maintains three independent monthly deadlines.
    pub fn bounty(&mut self, house: u32, now: u64, roll: impl FnOnce() -> u64) -> Option<Bounty> {
        if !(89..=91).contains(&house) {
            return None;
        }
        let hall = (house - 89) as usize;
        if self.renew_month(0x5bd4 + 8 * hall, now) {
            let mut eligible = (1..=171u8).filter(|id| !matches!(id,88..=90|103..=105|121..=126|133..=135|148..=150));
            let index = roll() % eligible.clone().count() as u64;
            self.raw[TARGET + hall] = eligible.nth(index as usize)?;
            self.raw[KILLED + hall] = 0;
        }
        let kind = self.raw[TARGET + hall];
        if kind == 0 {
            return Some(Bounty::Gone);
        }
        if self.raw[KILLED + hall] == 0 {
            return Some(Bounty::Hunt(kind));
        }
        self.raw[TARGET + hall] = 0;
        self.raw[KILLED + hall] = 0;
        let count = read_i32(&self.raw, COLLECTED).saturating_add(1);
        write_i32(&mut self.raw, COLLECTED, count);
        for c in &mut self.characters {
            c.update_award(81, true);
        }
        Some(Bounty::Paid(kind))
    }
    fn arena_win(&mut self, tier: u8) {
        if tier < 4 {
            let count = &mut self.raw[0x14e + usize::from(tier)];
            *count = count.saturating_add(1);
            for c in &mut self.characters {
                c.update_award(84 + u16::from(tier), true);
            }
        }
    }
}

#[test]
#[ignore = "uses the installed native topic data"]
fn installed_town_topics() {
    let assets = crate::test_lod().expect("installed MM6 required");
    let data = assets.data();
    let db = &data.houses.as_ref().unwrap().services;
    assert_eq!(db.arena_positions.len(), 20);
    assert_eq!(db.lost_items.len(), 25);
    for id in [41, 45, 399, 400] {
        assert!(data.npctopic_table.as_ref().unwrap().get(id).is_some());
        assert!(
            data.street_npcs
                .as_ref()
                .unwrap()
                .npcs
                .values()
                .any(|npc| npc.topic_ids().contains(&u32::from(id)))
        );
    }
    for id in 574..=582 {
        assert!(!data.text.street_word(id).is_empty());
    }
    for id in 0..171 {
        assert!(data.monsters.by_monlist_id(id).is_some());
    }
}

/// 0x4a37c0 picks a small pool of kinds and samples it with replacement for each opponent.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Arena {
    pub opponents: Vec<u8>,
    tier: u8,
    gold: i32,
    pub claimed: bool,
}

impl Arena {
    pub fn draw(
        tier: u8,
        level: i32,
        mut monster_level: impl FnMut(u8) -> u8,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Option<Self> {
        let (low, high, min, max, rate) = match tier {
            0 => (level / 2, level, 6, 8, 50),
            1 => (level / 2, level * 3 / 2, 6, 12, 100),
            2 => (level / 2, level * 2, 10, 20, 200),
            3 => (level, level * 2, 20, 20, 500),
            _ => return None,
        };
        let range = low.clamp(1, 100)..=high.min(100);
        let kinds: Vec<_> = (1..=171)
            .filter(|&id| range.contains(&i32::from(monster_level(id))))
            .collect();
        if kinds.is_empty() {
            return None;
        }
        let pool: Vec<_> = (0..kinds.len().min(6)).map(|_| kinds[roll(kinds.len())]).collect();
        let count = min + roll(max - min + 1);
        let opponents = (0..count).map(|_| pool[roll(pool.len())]).collect();
        Some(Self {
            opponents,
            tier,
            gold: level * rate,
            claimed: false,
        })
    }

    pub fn claim(&mut self, party: &mut SaveParty, defeated: bool) -> Option<i32> {
        if self.claimed || !defeated || self.opponents.is_empty() || self.tier > 3 {
            return None;
        }
        self.claimed = true;
        party.arena_win(self.tier);
        Some(self.gold)
    }
}
#[test]
fn arena_tiers_require_victory_and_pay_once() {
    for (tier, count, gold) in [(0, 8, 500), (1, 12, 1000), (2, 20, 2000), (3, 20, 5000)] {
        let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
        let mut fight = Arena::draw(tier, 10, |id| if id == 2 { 10 } else { 101 }, |n| n - 1).unwrap();
        assert_eq!(fight.opponents, vec![2; count]);
        assert_eq!(fight.claim(&mut party, false), None);
        assert_eq!(fight.claim(&mut party, true), Some(gold));
        assert_eq!(fight.claim(&mut party, true), None);
        let party = SaveParty::parse(&party.to_bytes());
        assert_eq!(party.raw[0x14e + usize::from(tier)], 1);
        assert!(party.characters.iter().all(|c| c.has_award(84 + u16::from(tier))));
    }
    assert!(Arena::draw(0, 1, |_| 2, |_| 0).is_none());
}
