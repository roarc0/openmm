//! Travel magic. Town IDs index MapStats, beacon IDs index Games.lod instead.
use super::{SaveParty, character::SaveCharacter};
use crate::{Assets, assets::provider::Archive, utils::time::TICKS_PER_MINUTE};

#[test]
fn beacon_preserves_imported_signed_pitch_when_replaced() {
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let c = &mut party.characters[0];
    for pitch in [112i16, -83, 0] {
        let row = &mut c.raw[START..START + STRIDE];
        row[22..24].copy_from_slice(&pitch.to_le_bytes());
        let d = decode_beacon(&row[8..]);
        let before = c.to_bytes();
        assert!(c.place_beacon(1, 17, &d, 120));
        let saved = c.to_bytes();
        let start = START + STRIDE;
        assert_eq!(&saved[start + 22..start + 24], &pitch.to_le_bytes());
        assert_eq!(saved[..start], before[..start]);
        assert_eq!(saved[start + STRIDE..], before[start + STRIDE..]);
    }
}

#[test]
fn beacon_roundtrip_preserves_adjacent_records_and_expires() {
    let mut p = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let dest = Destination {
        map: "d01.blv".into(),
        position: [-55, 95, -3],
        direction: 512,
        pitch: -85,
    };
    let c = &mut p.characters[2];
    let deadline = 120 * TICKS_PER_MINUTE + 37;
    assert!(c.place_beacon(4, 17, &dest, deadline));
    assert!(!c.place_beacon(5, 17, &dest, deadline));
    let bytes = c.to_bytes();
    assert_eq!(&bytes[0x1616..0x1618], &17u16.to_le_bytes());
    let mut copy = SaveCharacter::parse(&bytes);
    let (map, d, expiry) = copy.beacon(4, deadline - 1).unwrap();
    assert_eq!(
        (map, d.position, d.direction, d.pitch, expiry),
        (17, [-55, 95, -3], 512, -85, deadline)
    );
    assert_eq!(
        &bytes[START + 4 * STRIDE..START + 4 * STRIDE + 8],
        &deadline.to_le_bytes()
    );
    assert!(copy.beacon(4, deadline).is_none());
    assert!(copy.beacon(4, deadline + 1).is_none());
    assert!(copy.beacon(3, 0).is_none());
    copy.reset_progression();
    assert!(copy.beacon(4, 0).is_none());
    assert_eq!(beacon_slots(2), 5);
    assert_eq!(beacon_minutes(2, 2), 20160);
}
#[test]
#[ignore = "installed MM6 tables"]
fn portals_are_in_button_order_and_beacon_map_is_zero_based() {
    let Some(a) = crate::test_lod() else { return };
    let p = &a.data().portals;
    assert_eq!(
        p.0.iter().map(|(_, d)| d.map.as_str()).collect::<Vec<_>>(),
        [
            "oute3.odm",
            "oute2.odm",
            "outd1.odm",
            "outc2.odm",
            "outb2.odm",
            "outc1.odm"
        ]
    );
    assert_eq!(p.0[0].1.position, [-9705, -6858, 161]);
    assert_eq!(p.0[0].1.direction, 1536);
    assert!(p.0.iter().all(|(_, d)| d.pitch == 0));
    assert_eq!(map_slot(&a, "oute3.odm"), Some(39));
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    p.visit(&mut party, "outb2.odm");
    p.visit(&mut party, "d01.blv");
    assert_eq!(party.to_bytes()[LAST_TOWN], 5);
    assert_eq!(p.last(&party).unwrap().map, "outb2.odm");
}

const LAST_TOWN: usize = 0x8b;
const START: usize = 0x158c;
const STRIDE: usize = 28;
const COUNT: usize = 5;
pub fn beacon_slots(rank: usize) -> usize {
    [1, 3, 5][rank.min(2)]
}
pub fn beacon_minutes(rank: usize, level: u64) -> u64 {
    [60, 1440, 10080][rank.min(2)] * level
}
pub fn flight_minutes(rank: usize, level: u64) -> u64 {
    [5, 10, 60][rank.min(2)] * level
}
pub const FLIGHT_UPKEEP: u64 = 5;
pub fn portal_success(rank: usize, level: i16, indoors: bool, roll: usize) -> bool {
    (!indoors || rank > 0) && roll < 10 * usize::from(level.max(0) as u16)
}
#[derive(Clone, Debug)]
pub struct Destination {
    pub map: String,
    pub position: [i32; 3],
    pub direction: i32,
    pub pitch: i16,
}
#[derive(Default)]
pub struct Portals(pub Vec<(u8, Destination)>);
impl Portals {
    pub fn read(exe: &[u8], assets: &Assets) -> Self {
        let Some(games) = assets.get_lod("games") else {
            return Self::default();
        };
        let mut out = Vec::new();
        // 0x42e5ec jumps to six immediate pairs. Reject mismatched executables.
        for button in 0..6 {
            let off = 0x2f958 + 4 * button;
            let Some(ptr) = exe.get(off..off + 4) else {
                return Self::default();
            };
            let code = (u32::from_le_bytes(ptr.try_into().unwrap()) as usize).wrapping_sub(0x400000);
            let Some(op) = exe.get(code..).and_then(|b| b.get(..10)) else {
                return Self::default();
            };
            if op[..4] != [0xc6, 0x44, 0x24, 0x1c] || op[5..9] != [0xc6, 0x44, 0x24, 0x20] || op[9] >= 6 || op[4] == 0 {
                return Self::default();
            }
            let Some(entry) = games.list_files().get(usize::from(op[4] - 1)) else {
                return Self::default();
            };
            let offset = 0xc1f98 + usize::from(op[9]) * 20;
            let Some(row) = exe.get(offset..offset + 20) else {
                return Self::default();
            };
            let map = entry.name.to_lowercase();
            if !map.ends_with(".odm") || row[16] == 0 {
                return Self::default();
            }
            out.push((row[16], decode(row, map)));
        }
        Self(out)
    }
    pub fn visit(&self, p: &mut SaveParty, map: &str) {
        if let Some((id, _)) = self.0.iter().find(|(_, d)| d.map.eq_ignore_ascii_case(map)) {
            p.raw[LAST_TOWN] = *id;
        }
    }
    pub fn last(&self, p: &SaveParty) -> Option<&Destination> {
        self.0
            .iter()
            .find(|(id, _)| *id == p.raw[LAST_TOWN])
            .or_else(|| self.0.first())
            .map(|(_, d)| d)
    }
}
fn decode(row: &[u8], map: String) -> Destination {
    Destination {
        map,
        position: std::array::from_fn(|i| i32::from_le_bytes(row[i * 4..i * 4 + 4].try_into().unwrap())),
        direction: i16::from_le_bytes([row[12], row[13]]) as i32,
        pitch: 0,
    }
}
fn decode_beacon(row: &[u8]) -> Destination {
    // MM6.exe 0x42E28F and 0x42E342 sign-extend the word after yaw.
    Destination {
        pitch: i16::from_le_bytes([row[14], row[15]]),
        ..decode(row, String::new())
    }
}
pub(crate) fn map_slot(a: &Assets, map: &str) -> Option<u16> {
    a.get_lod("games")?
        .list_files()
        .iter()
        .position(|f| f.name.eq_ignore_ascii_case(map))?
        .try_into()
        .ok()
}
impl SaveCharacter {
    pub(super) fn clear_beacons(&mut self) {
        self.raw[START..START + COUNT * STRIDE].fill(0);
    }
    fn place_beacon(&mut self, slot: usize, map: u16, d: &Destination, expires_ticks: u64) -> bool {
        if slot >= COUNT {
            return false;
        }
        let row = &mut self.raw[START + slot * STRIDE..][..STRIDE];
        row.fill(0);
        row[..8].copy_from_slice(&expires_ticks.to_le_bytes());
        for (chunk, value) in row[8..20].as_chunks_mut::<4>().0.iter_mut().zip(d.position) {
            chunk.copy_from_slice(&value.to_le_bytes());
        }
        row[20..22].copy_from_slice(&(d.direction as i16).to_le_bytes());
        row[22..24].copy_from_slice(&d.pitch.to_le_bytes());
        row[26..].copy_from_slice(&map.to_le_bytes());
        true
    }
    pub fn mark_until_tick(&mut self, assets: &Assets, slot: usize, d: &Destination, expires_ticks: u64) -> bool {
        map_slot(assets, &d.map).is_some_and(|map| self.place_beacon(slot, map, d, expires_ticks))
    }
    fn beacon(&self, slot: usize, now_ticks: u64) -> Option<(u16, Destination, u64)> {
        if slot >= COUNT {
            return None;
        }
        let row = &self.raw[START + slot * STRIDE..][..STRIDE];
        let end = u64::from_le_bytes(row[..8].try_into().ok()?);
        if end <= now_ticks {
            return None;
        }
        let d = decode_beacon(&row[8..]);
        Some((u16::from_le_bytes([row[26], row[27]]), d, end))
    }
    /// Eligibility uses the exact saved tick. Only the time remaining for the picker
    /// rounds up to whole minutes.
    pub fn recall_at_tick(&self, assets: &Assets, slot: usize, now_ticks: u64) -> Option<(Destination, u64)> {
        let (idx, destination, end) = self.beacon(slot, now_ticks)?;
        let map = assets
            .get_lod("games")?
            .list_files()
            .get(usize::from(idx))?
            .name
            .to_lowercase();
        if !map.ends_with(".odm") && !map.ends_with(".blv") {
            return None;
        }
        Some((
            Destination { map, ..destination },
            (end - now_ticks).div_ceil(TICKS_PER_MINUTE),
        ))
    }
}
