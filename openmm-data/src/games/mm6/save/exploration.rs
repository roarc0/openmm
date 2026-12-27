//! MM6 outdoor discovery. DDM stores two MSB-first planes between the
//! 8-byte map header and the actor count at byte 1944.
use serde::{Deserialize, Serialize};

const SIDE: i32 = 88;
const BYTES: usize = (SIDE * SIDE / 8) as usize;

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Exploration(Vec<u8>);

#[derive(Debug, PartialEq, Eq)]
pub enum Visibility {
    Hidden,
    Partial,
    Clear,
}

impl Exploration {
    pub fn from_delta(data: &[u8]) -> Option<Self> {
        Some(Self(data.get(8..8 + 2 * BYTES)?.to_vec()))
    }

    fn bit(x: i32, y: i32) -> Option<(usize, u8)> {
        if !(20..108).contains(&x) || !(20..108).contains(&y) {
            return None;
        }
        let index = ((y - 20) * SIDE + x - 20) as usize;
        Some((index / 8, 128 >> (index % 8)))
    }

    // 0x46e500 uses a half-open search box and two concentric radii.
    pub fn visit(&mut self, x: i32, y: i32) {
        self.0.resize(BYTES * 2, 0);
        for dy in -10..10 {
            for dx in -10..10 {
                let r = dx * dx + dy * dy;
                if r <= 100
                    && let Some((i, mask)) = Self::bit(x + dx, y + dy)
                {
                    self.0[BYTES + i] |= mask;
                    if r <= 49 {
                        self.0[i] |= mask;
                    }
                }
            }
        }
    }

    pub fn visibility(&self, x: i32, y: i32) -> Visibility {
        let Some((i, mask)) = Self::bit(x, y) else {
            return Visibility::Hidden;
        };
        if self.0.get(i).is_some_and(|byte| byte & mask != 0) {
            Visibility::Clear
        } else if self.0.get(BYTES + i).is_some_and(|byte| byte & mask != 0) {
            Visibility::Partial
        } else {
            Visibility::Hidden
        }
    }
}

#[test]
fn discovery_merges_saved_planes_and_clips_at_map_edges() {
    let mut raw = vec![0; 1944];
    raw[8] = 128;
    raw[8 + BYTES] = 64;
    let mut map = Exploration::from_delta(&raw).unwrap();
    map.visit(64, 64);
    assert_eq!(map.visibility(20, 20), Visibility::Clear);
    assert_eq!(map.visibility(21, 20), Visibility::Partial);
    assert_eq!(map.visibility(57, 64), Visibility::Clear);
    assert_eq!(map.visibility(54, 64), Visibility::Partial);
    assert_eq!(map.visibility(74, 64), Visibility::Hidden);
    map.visit(107, 107);
    assert_eq!(map.visibility(108, 107), Visibility::Hidden);
    assert_eq!(map.visibility(107, 107), Visibility::Clear);
}

/// Native MM6 indoor automap. The 875-byte DLV plane follows the two
/// header words (0x44FA21). Both map renderers index original BLV outline
/// numbers MSB first, including entries skipped because a face is invisible.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndoorExploration(Vec<u8>);

impl IndoorExploration {
    const BYTES: usize = crate::assets::dlv::Dlv::ACTOR_COUNT_OFFSET - 8;

    pub fn from_delta(data: &[u8]) -> Option<Self> {
        let bytes = data.get(8..8 + Self::BYTES)?;
        bytes.iter().any(|b| *b != 0).then(|| Self(bytes.to_vec()))
    }

    pub fn seen(&self, index: usize) -> bool {
        self.0.get(index / 8).is_some_and(|b| b & (0x80 >> (index % 8)) != 0)
    }

    pub fn reveal(&mut self, index: usize) {
        if index / 8 < Self::BYTES {
            self.0.resize(Self::BYTES, 0);
            self.0[index / 8] |= 0x80 >> (index % 8);
        }
    }

    pub(super) fn write_plane(&self, data: &mut [u8]) -> Option<()> {
        let plane = data.get_mut(8..8 + Self::BYTES)?;
        for (byte, seen) in plane.iter_mut().zip(&self.0) {
            *byte |= seen;
        }
        Some(())
    }
}

#[test]
fn indoor_map_uses_original_outline_slots_and_keeps_other_delta_bytes() {
    let mut raw = vec![0; 890];
    raw[7] = 9;
    raw[8] = 0x40;
    raw[883] = 1;
    let mut mask = IndoorExploration::from_delta(&raw).unwrap();
    assert!(mask.seen(1));
    for id in [0, 7, 8, 6999, 7000] {
        mask.reveal(id);
    }
    mask.write_plane(&mut raw).unwrap();
    assert_eq!(&raw[7..10], &[9, 0xc1, 0x80]);
    assert_eq!(&raw[882..884], &[1, 1]);
    assert_eq!(IndoorExploration::from_delta(&raw), Some(mask));
    assert!(IndoorExploration::from_delta(&raw[..882]).is_none());
}
