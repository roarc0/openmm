//! Tavern state in party.bin, relative to the MM6 party base at 0x908c70.
use super::SaveParty;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drink {
    Merry,
    Hiccup,
    Drunk,
    Bonus(usize, i16),
}

impl Drink {
    /// 0x49f4eb–0x49f666. Consume only the draws taken by the selected branch.
    pub fn roll(mut draw: impl FnMut(usize) -> usize) -> Self {
        if draw(2) == 1 {
            if draw(3) == 1 { Self::Drunk } else { Self::Hiccup }
        } else if draw(4) == 1 {
            Self::Bonus(draw(7), 5 + draw(6) as i16)
        } else {
            Self::Merry
        }
    }
}

fn index(house: u32) -> Option<usize> {
    (92..=112).contains(&house).then(|| (house - 92) as usize)
}

impl SaveParty {
    /// 0x49f4eb sets an MSB-first bit in the array at 0x908df0.
    pub fn buy_drink(&mut self, house: u32) -> bool {
        let Some(i) = index(house) else { return false };
        self.raw[0x180 + i / 8] |= 0x80 >> (i % 8);
        true
    }
    pub fn had_drink(&self, house: u32) -> bool {
        index(house).is_some_and(|i| self.raw[0x180 + i / 8] & (0x80 >> (i % 8)) != 0)
    }
    /// 0x49f756 reads 0x908d97 + house ID, immediately after the drink bits.
    pub fn tavern_tip(&self, house: u32) -> Option<u8> {
        let value = self.raw[0x183 + index(house)?];
        (value != 0).then_some(value)
    }
    pub fn remember_tip(&mut self, house: u32, tip: u8) {
        if let Some(i) = index(house) {
            self.raw[0x183 + i] = tip;
        }
    }
}

#[test]
fn tavern_flags_and_news_are_distinct_and_roundtrip() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    assert!(!party.buy_drink(91));
    assert!(!party.buy_drink(113));
    for id in [92, 99, 112] {
        assert!(party.buy_drink(id));
        party.remember_tip(id, id as u8);
    }
    let bytes = party.to_bytes();
    assert_eq!(&bytes[0x180..0x184], &[0x81, 0, 8, 92]);
    let party = SaveParty::parse(&bytes);
    assert_eq!(party.tavern_tip(112), Some(112));
    assert!(!party.had_drink(93));
    assert!(party.had_drink(99));
    assert_eq!(Drink::roll(|_| 1), Drink::Drunk);
    let mut rolls = [0, 1, 6, 5].into_iter();
    assert_eq!(Drink::roll(|_| rolls.next().unwrap()), Drink::Bonus(6, 10));
}
