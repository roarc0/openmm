//! MM6 outdoor visibility. The installed executable owns the map probabilities.
use crate::utils::{
    OdmName,
    time::{MINS_PER_DAY, MINS_PER_HOUR, TICKS_PER_MINUTE},
};

#[derive(Default)]
pub struct FogChances([[u8; 3]; 15]);

// The outdoor daily update at 0x4881C4 checks for 03:00 before 0x4883D3.
fn period(minutes: u64) -> u64 {
    (minutes + MINS_PER_DAY - 3 * MINS_PER_HOUR) / MINS_PER_DAY
}

impl FogChances {
    pub(super) fn read(exe: &[u8]) -> Option<Self> {
        // Check the indexed load before trusting this edition's table address.
        if exe.get(0x7c313..0x7c31a)? != [0x8a, 0x8c, 0x40, 0x18, 0x1f, 0x4c, 0] {
            return None;
        }
        let rows: [[u8; 3]; 15] = exe.get(0xc1f18..0xc1f18 + 45)?.as_chunks::<3>().0.try_into().ok()?;
        rows.iter()
            .all(|row| row.iter().map(|&v| u16::from(v)).sum::<u16>() <= 100)
            .then_some(Self(rows))
    }

    pub fn range(&self, map: &OdmName, minutes: u64, seed: u32, saved: Option<&SavedFog>) -> Option<[u32; 2]> {
        let day = period(minutes);
        if let Some(record) = saved.filter(|s| s.day == day && s.map == *map) {
            return record.range;
        }
        if !('a'..='e').contains(&map.x) || !('1'..='3').contains(&map.y) {
            return None;
        }
        let index = (map.y as usize - '1' as usize) * 5 + (map.x as usize - 'a' as usize);
        // Replay a stable daily roll without consuming the combat RNG.
        let key = (day * 15 + index as u64) ^ (u64::from(seed) << 32);
        let sample = key.wrapping_mul(0x9e3779b97f4a7c15);
        range_for_roll(self.0[index], ((sample ^ (sample >> 32)) % 100) as u8)
    }
}

// 0x47C30A..0x47C38F accumulates three percentages, with clear as the remainder.
fn range_for_roll(chances: [u8; 3], mut roll: u8) -> Option<[u32; 2]> {
    for (chance, range) in chances.into_iter().zip([[4096, 8192], [0, 4096], [0, 2048]]) {
        if roll < chance {
            return Some(range);
        }
        roll -= chance;
    }
    None
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SavedFog {
    map: OdmName,
    day: u64,
    range: Option<[u32; 2]>,
}

impl SavedFog {
    /// 0x47BC49 restores DayBits and both distances from the outdoor visit record.
    pub fn from_delta(map: &OdmName, delta: &[u8]) -> Option<Self> {
        let visit = delta.last_chunk::<56>()?;
        let ticks = u64::from_le_bytes(visit[..8].try_into().ok()?);
        if ticks == 0 {
            return None;
        }
        let range = if visit[20] & 1 == 0 {
            None
        } else {
            let start = u32::from_le_bytes(visit[24..28].try_into().ok()?);
            let end = u32::from_le_bytes(visit[28..32].try_into().ok()?);
            if start >= end || end > i32::MAX as u32 {
                return None;
            }
            Some([start, end])
        };
        Some(Self {
            map: map.clone(),
            day: period(ticks / TICKS_PER_MINUTE),
            range,
        })
    }
}

#[test]
fn weather_rolls_and_saved_ranges_respect_map_and_dawn() {
    let rolls = |n| range_for_roll([2, 4, 1], n);
    assert_eq!(rolls(1), Some([4096, 8192]));
    assert_eq!(rolls(2), Some([0, 4096]));
    assert_eq!(rolls(5), Some([0, 4096]));
    assert_eq!(rolls(6), Some([0, 2048]));
    assert_eq!(rolls(7), None);
    let mut visit = [0; 56];
    visit[..8].copy_from_slice(&TICKS_PER_MINUTE.to_le_bytes());
    visit[20] = 1;
    visit[28..32].copy_from_slice(&4096u32.to_le_bytes());
    let map = OdmName::default();
    let saved = SavedFog::from_delta(&map, &visit).unwrap();
    let table = FogChances::default();
    assert_eq!(table.range(&map, 179, 0, Some(&saved)), Some([0, 4096]));
    assert_eq!(table.range(&map, 180, 0, Some(&saved)), None);
    assert_eq!(table.range(&map.go_west().unwrap(), 179, 0, Some(&saved)), None);
    visit[20] = 0;
    let clear = SavedFog::from_delta(&map, &visit).unwrap();
    let foggy = FogChances([[100, 0, 0]; 15]);
    assert_eq!(foggy.range(&map, 179, 0, Some(&clear)), None);
    assert_eq!(foggy.range(&map, 180, 0, Some(&clear)), Some([4096, 8192]));
    assert!(SavedFog::from_delta(&map, &visit[..55]).is_none());
    assert!(FogChances::read(&[]).is_none());
}

#[test]
#[ignore = "requires installed MM6.exe"]
fn installed_weather_table_varies_across_outdoor_maps() {
    let assets = crate::test_lod().expect("installed MM6");
    let path = crate::utils::find_path_case_insensitive(assets.game_dir().parent().unwrap(), "MM6.exe").unwrap();
    let exe = std::fs::read(path).unwrap();
    let table = FogChances::read(&exe).expect("MM6 fog chances");
    assert!(table.0.windows(2).any(|p| p[0] != p[1]));
    for map in OdmName::all() {
        let _ = table.range(&map, 720, 1, None);
    }
}
