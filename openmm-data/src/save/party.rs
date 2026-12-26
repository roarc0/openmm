// MM6 SaveParty parser for party.bin (64720 bytes).
//
// Contains party position, calendar, gold/food, quest bits, autonotes,
// and 4 character records. Keeps raw bytes for round-trip fidelity.

use super::character::{CHARACTER_SIZE, SaveCharacter};

/// Total size of party.bin in bytes.
pub const PARTY_BIN_SIZE: usize = 64720;

// ── Binary layout offsets ──────────────────────────────────────────
/// Offset where the 4 character records begin.
const PLAYERS_OFFSET: usize = 0x02C4;

// Position / orientation
const POSITION_X_OFFSET: usize = 0x0028;
const POSITION_Y_OFFSET: usize = 0x002C;
const POSITION_Z_OFFSET: usize = 0x0030;
const DIRECTION_OFFSET: usize = 0x0034;
const LOOK_ANGLE_OFFSET: usize = 0x0038;

// Calendar fields (each i32)
const YEAR_OFFSET: usize = 0x00A0;
const MONTH_OFFSET: usize = 0x00A4;
const WEEK_OFFSET: usize = 0x00A8;
const DAY_OFFSET: usize = 0x00AC;
const HOUR_OFFSET: usize = 0x00B0;
const MINUTE_OFFSET: usize = 0x00B4;
const SECOND_OFFSET: usize = 0x00B8;

// Resources
const FOOD_OFFSET: usize = 0x00BC;
const REPUTATION_OFFSET: usize = 0x00D8;
const GOLD_OFFSET: usize = 0x00E0;
const BANK_GOLD_OFFSET: usize = 0x00E4;
const DEATHS_OFFSET: usize = 0x00E8;

// Bit fields
const QUEST_BITS_OFFSET: usize = 0x00FD;
const QUEST_BITS_LEN: usize = 64; // 512 bits
const AUTONOTE_BITS_OFFSET: usize = 0x013D;
const AUTONOTE_BITS_LEN: usize = 16; // 128 bits

/// Parsed party.bin from an MM6 save file.
#[derive(Debug, Clone)]
pub struct SaveParty {
    /// MM6 coordinates (x, y, z).
    pub position: [i32; 3],
    /// Facing direction, 0-2047.
    pub direction: i32,
    /// Vertical look angle, -512 to 512.
    pub look_angle: i32,
    /// Calendar year.
    pub year: i32,
    /// Calendar month (0-11).
    pub month: i32,
    /// Week of month (0-3).
    pub week: i32,
    /// Day of month (0-27).
    pub day: i32,
    /// Hour (0-23).
    pub hour: i32,
    /// Minute (0-59).
    pub minute: i32,
    /// Second (0-59).
    pub second: i32,
    /// Gold carried.
    pub gold: i32,
    /// Gold in bank.
    pub bank_gold: i32,
    /// Food rations.
    pub food: i32,
    /// Party reputation.
    pub reputation: i32,
    /// Total party deaths.
    pub deaths: i32,
    /// Indices of set quest bits (from 512-bit field, MSB-first, zero-based).
    pub quest_bits: Vec<i32>,
    /// Indices of set autonote bits (from 128-bit field, MSB-first, one-based).
    pub autonote_bits: Vec<i32>,
    /// The four party members.
    pub characters: [SaveCharacter; 4],
    /// Raw bytes for round-trip serialization.
    pub(super) raw: Vec<u8>,
}

/// Read an i32 (little-endian) from a byte slice at the given offset.
fn read_i32(data: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

/// Write an i32 (little-endian) into a byte slice at the given offset.
fn write_i32(buf: &mut [u8], offset: usize, val: i32) {
    buf[offset..offset + 4].copy_from_slice(&val.to_le_bytes());
}

/// Extract indices of set bits from a byte array (MSB-first ordering).
fn extract_set_bits(bytes: &[u8], first: i32) -> Vec<i32> {
    let mut result = Vec::new();
    for (byte_idx, &byte) in bytes.iter().enumerate() {
        for bit in 0..8 {
            if byte & (0x80 >> bit) != 0 {
                result.push(first + (byte_idx * 8 + bit) as i32);
            }
        }
    }
    result
}

/// Pack set-bit indices back into a zeroed byte array of the given length.
fn pack_bits(indices: &[i32], len: usize, first: i32) -> Vec<u8> {
    let mut bytes = vec![0u8; len];
    for &idx in indices {
        let Some(idx) = idx.checked_sub(first).and_then(|v| usize::try_from(v).ok()) else {
            continue;
        };
        let byte_idx = idx / 8;
        let bit = idx % 8;
        if byte_idx < len {
            bytes[byte_idx] |= 0x80 >> bit;
        }
    }
    bytes
}

impl SaveParty {
    /// Parse party.bin from raw bytes. Panics if data is too short.
    pub fn parse(data: &[u8]) -> Self {
        assert!(
            data.len() >= PARTY_BIN_SIZE,
            "party.bin too short: {} bytes, need {}",
            data.len(),
            PARTY_BIN_SIZE,
        );

        let raw = data[..PARTY_BIN_SIZE].to_vec();

        let position = [
            read_i32(data, POSITION_X_OFFSET),
            read_i32(data, POSITION_Y_OFFSET),
            read_i32(data, POSITION_Z_OFFSET),
        ];
        let direction = read_i32(data, DIRECTION_OFFSET);
        let look_angle = read_i32(data, LOOK_ANGLE_OFFSET);

        let year = read_i32(data, YEAR_OFFSET);
        let month = read_i32(data, MONTH_OFFSET);
        let week = read_i32(data, WEEK_OFFSET);
        let day = read_i32(data, DAY_OFFSET);
        let hour = read_i32(data, HOUR_OFFSET);
        let minute = read_i32(data, MINUTE_OFFSET);
        let second = read_i32(data, SECOND_OFFSET);

        let food = read_i32(data, FOOD_OFFSET);
        let reputation = read_i32(data, REPUTATION_OFFSET);
        let gold = read_i32(data, GOLD_OFFSET);
        let bank_gold = read_i32(data, BANK_GOLD_OFFSET);
        let deaths = read_i32(data, DEATHS_OFFSET);

        let quest_bits = extract_set_bits(&data[QUEST_BITS_OFFSET..QUEST_BITS_OFFSET + QUEST_BITS_LEN], 0);
        let autonote_bits = extract_set_bits(&data[AUTONOTE_BITS_OFFSET..AUTONOTE_BITS_OFFSET + AUTONOTE_BITS_LEN], 1);

        let characters = std::array::from_fn(|i| {
            let start = PLAYERS_OFFSET + i * CHARACTER_SIZE;
            SaveCharacter::parse(&data[start..start + CHARACTER_SIZE])
        });

        Self {
            position,
            direction,
            look_angle,
            year,
            month,
            week,
            day,
            hour,
            minute,
            second,
            gold,
            bank_gold,
            food,
            reputation,
            deaths,
            quest_bits,
            autonote_bits,
            characters,
            raw,
        }
    }

    /// Serialize back to bytes, patching parsed fields into the raw copy.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = self.raw.clone();

        write_i32(&mut buf, POSITION_X_OFFSET, self.position[0]);
        write_i32(&mut buf, POSITION_Y_OFFSET, self.position[1]);
        write_i32(&mut buf, POSITION_Z_OFFSET, self.position[2]);
        write_i32(&mut buf, DIRECTION_OFFSET, self.direction);
        write_i32(&mut buf, LOOK_ANGLE_OFFSET, self.look_angle);

        write_i32(&mut buf, YEAR_OFFSET, self.year);
        write_i32(&mut buf, MONTH_OFFSET, self.month);
        write_i32(&mut buf, WEEK_OFFSET, self.week);
        write_i32(&mut buf, DAY_OFFSET, self.day);
        write_i32(&mut buf, HOUR_OFFSET, self.hour);
        write_i32(&mut buf, MINUTE_OFFSET, self.minute);
        write_i32(&mut buf, SECOND_OFFSET, self.second);

        write_i32(&mut buf, FOOD_OFFSET, self.food);
        write_i32(&mut buf, REPUTATION_OFFSET, self.reputation);
        write_i32(&mut buf, GOLD_OFFSET, self.gold);
        write_i32(&mut buf, BANK_GOLD_OFFSET, self.bank_gold);
        write_i32(&mut buf, DEATHS_OFFSET, self.deaths);

        let qbits = pack_bits(&self.quest_bits, QUEST_BITS_LEN, 0);
        buf[QUEST_BITS_OFFSET..QUEST_BITS_OFFSET + QUEST_BITS_LEN].copy_from_slice(&qbits);

        let anotes = pack_bits(&self.autonote_bits, AUTONOTE_BITS_LEN, 1);
        buf[AUTONOTE_BITS_OFFSET..AUTONOTE_BITS_OFFSET + AUTONOTE_BITS_LEN].copy_from_slice(&anotes);

        // Patch character data back.
        for i in 0..4 {
            let start = PLAYERS_OFFSET + i * CHARACTER_SIZE;
            let char_bytes = self.characters[i].to_bytes();
            buf[start..start + CHARACTER_SIZE].copy_from_slice(&char_bytes);
        }

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Load party.bin from new.lod test data.
    fn load_party_bin() -> Vec<u8> {
        let save = crate::save::file::SaveFile::open("../data/mm6/data/new.lod").expect("open new.lod");
        save.get_file("party.bin").expect("party.bin missing")
    }

    #[test]
    fn parse_starting_party() {
        let save = crate::save::SaveFile::open("../data/mm6/data/new.lod").unwrap();
        let party = save.party();
        let names = party.characters.each_ref().map(|member| member.name.as_str());
        if crate::save::is_newsorpi(&save) {
            assert_eq!(party.position, [-20066, -10396, 257]);
            assert_eq!((party.direction, party.look_angle), (1995, 20));
            assert_eq!((party.year, party.month), (1173, 11));
            assert_eq!((party.gold, party.food, party.bank_gold), (126211, 9, 300000));
            assert_eq!(names, ["Alec", "Joann", "Drako", "Jay"]);
        } else {
            assert_eq!(party.position, [-9507, -8711, 161]);
            assert_eq!((party.direction, party.look_angle), (1536, 0));
            assert_eq!((party.year, party.month), (1165, 0));
            assert_eq!((party.gold, party.food, party.bank_gold), (1067, 16, 0));
            assert_eq!(names, ["Roderick", "Alexis", "Serena", "Zoltan"]);
        }
        assert!((0..=27).contains(&party.day));
        assert!((0..=23).contains(&party.hour));
        assert!((0..=59).contains(&party.minute));
    }

    #[test]
    fn roundtrip() {
        let data = load_party_bin();
        let party = SaveParty::parse(&data);
        let bytes = party.to_bytes();
        let reparsed = SaveParty::parse(&bytes);

        assert_eq!(reparsed.position, party.position);
        assert_eq!(reparsed.direction, party.direction);
        assert_eq!(reparsed.year, party.year);
        assert_eq!(reparsed.month, party.month);
        assert_eq!(reparsed.day, party.day);
        assert_eq!(reparsed.hour, party.hour);
        assert_eq!(reparsed.gold, party.gold);
        assert_eq!(reparsed.food, party.food);
        assert_eq!(reparsed.quest_bits, party.quest_bits);
        assert_eq!(reparsed.autonote_bits, party.autonote_bits);
        for i in 0..4 {
            assert_eq!(reparsed.characters[i].name, party.characters[i].name);
        }
        // Full byte-level round-trip.
        assert_eq!(bytes, data[..PARTY_BIN_SIZE]);
    }
}

#[test]
fn native_bit_numbering_and_boundaries() {
    let mut raw = vec![0; PARTY_BIN_SIZE];
    raw[0xfd] = 0x81;
    raw[0x107] = 0x40;
    raw[0x13c] = 1;
    raw[0x13d] = 0x80;
    raw[0x14c] = 1;
    let mut party = SaveParty::parse(&raw);
    assert_eq!(party.quest_bits, [0, 7, 81, 511]);
    assert_eq!(party.autonote_bits, [1, 128]);
    party.quest_bits = vec![-1, 82, 512];
    party.autonote_bits = vec![0, 8, 129];
    let bytes = party.to_bytes();
    assert_eq!(bytes[0x107], 0x20);
    assert_eq!(bytes[0x13d], 1);
}

const TIME_OFFSET: usize = 0x98;
impl SaveParty {
    pub fn playing_time(&self) -> i64 {
        i64::from_le_bytes(self.raw[TIME_OFFSET..TIME_OFFSET + 8].try_into().unwrap())
    }
    pub(super) fn set_playing_time(&mut self, ticks: i64) {
        use crate::utils::time;
        self.raw[TIME_OFFSET..TIME_OFFSET + 8].copy_from_slice(&ticks.to_le_bytes());
        let m = time::save_minutes(ticks);
        let (year, month, day) = time::date(m);
        self.year = year as i32;
        self.month = month as i32 - 1;
        self.day = day as i32 - 1;
        self.week = self.day / 7;
        self.hour = time::hour(m) as i32;
        self.minute = time::minute(m) as i32;
        self.second = (time::minute_fraction(ticks) * 60.) as i32;
    }
}
