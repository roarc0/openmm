//! The shipped new.lod may itself contain a late-game save.
#[cfg(test)]
use super::{AUTONOTE_BITS_OFFSET, QUEST_BITS_OFFSET};
use super::{PARTY_BIN_SIZE, SaveParty};

#[test]
fn reset_campaign_discards_developer_progress() {
    let source = crate::save::SaveFile::open("../data/mm6/data/new.lod").unwrap();
    let mut party = source.party();
    let stock = party.shop_item(1, crate::save::inventory::Stock::Standard, 0);
    party.start_campaign();
    let bytes = party.to_bytes();
    assert_eq!(bytes[QUEST_BITS_OFFSET + 10], 0x40);
    assert_eq!(bytes[QUEST_BITS_OFFSET + 22], 0x04);
    let fresh = SaveParty::parse(&bytes);
    assert_eq!(fresh.ticks(), 0x21c00);
    assert_eq!((fresh.year, fresh.month, fresh.day, fresh.hour), (1165, 0, 0, 9));
    assert_eq!(fresh.quest_bits, [81, 181]);
    assert!(fresh.autonote_bits.is_empty());
    assert_eq!((fresh.gold, fresh.food, fresh.bank_gold, fresh.deaths), (200, 7, 0, 0));
    assert!(
        fresh
            .characters
            .iter()
            .all(|c| c.item_ids().next().is_none() && c.experience == 0)
    );
    assert_eq!(fresh.shop_item(1, crate::save::inventory::Stock::Standard, 0), stock);
}

#[test]
fn journal_ids_are_msb_first_and_only_notes_start_at_one() {
    let mut bytes = vec![0; PARTY_BIN_SIZE];
    bytes[QUEST_BITS_OFFSET] = 0x81;
    bytes[AUTONOTE_BITS_OFFSET] = 0x81;
    bytes[AUTONOTE_BITS_OFFSET + 15] = 1;
    let party = SaveParty::parse(&bytes);
    assert_eq!(party.quest_bits, [0, 7]);
    assert_eq!(party.autonote_bits, [1, 8, 128]);
    assert_eq!(party.to_bytes(), bytes);
}

impl SaveParty {
    /// 0x485f40 initializes the party, 0x4862b6 sets the two letter bits
    /// and 0x4588b8 places it in New Sorpigal. Keep the template rows as a fallback.
    /// Cleared deadlines trigger generation on the first browse.
    pub fn start_campaign(&mut self) {
        let mut bytes = vec![0; PARTY_BIN_SIZE];
        bytes[..0x28].copy_from_slice(&self.raw[..0x28]);
        super::super::inventory::copy_initial_stock(&self.raw, &mut bytes);
        *self = Self::parse(&bytes);
        self.position = [-9728, -11319, 160];
        self.direction = 512;
        self.gold = 200;
        self.food = 7;
        self.quest_bits = vec![81, 181];
        self.set_ticks(0x21c00);
        self.raw[0x5bcc..0x5bd4].copy_from_slice(&0x21c00u64.to_le_bytes());
    }
}
