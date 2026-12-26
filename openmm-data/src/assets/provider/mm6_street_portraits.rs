//! MM6 stores street portrait IDs in its executable's data section, outside the LODs.
use crate::{Assets, utils::find_path_case_insensitive};
use std::io::{Read, Seek, SeekFrom};

const OFFSET: u64 = 0xc13f0;
const MALE_COUNT: usize = 120;
const FEMALE_COUNT: usize = 66;

#[derive(Debug, Default)]
pub struct StreetPortraits {
    pub male: Vec<u32>,
    pub female: Vec<u32>,
}

impl StreetPortraits {
    pub fn load(assets: &Assets) -> Option<Self> {
        let path = find_path_case_insensitive(assets.game_dir().parent()?, "MM6.exe")?;
        let mut file = std::fs::File::open(path).ok()?;
        let mut magic = [0; 2];
        file.read_exact(&mut magic).ok()?;
        if &magic != b"MZ" {
            return None;
        }
        file.seek(SeekFrom::Start(OFFSET)).ok()?;
        let mut bytes = [0; (MALE_COUNT + FEMALE_COUNT) * 4];
        file.read_exact(&mut bytes).ok()?;
        Self::parse(&bytes)
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        // Reject unrelated data at the same offset in other releases.
        if bytes.len() != (MALE_COUNT + FEMALE_COUNT) * 4 {
            return None;
        }
        let mut male: Vec<_> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .collect();
        let female = male.split_off(MALE_COUNT);
        for pool in [&male, &female] {
            if !pool.iter().all(|id| (1..=999).contains(id)) || !pool.windows(2).all(|pair| pair[0] < pair[1]) {
                return None;
            }
        }
        if female.iter().any(|id| male.binary_search(id).is_ok()) {
            return None;
        }
        Some(Self { male, female })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_truncated_unsorted_or_overlapping_tables() {
        let mut bytes: Vec<_> = (1..=(MALE_COUNT + FEMALE_COUNT) as u32)
            .flat_map(u32::to_le_bytes)
            .collect();
        assert!(StreetPortraits::parse(&bytes).is_some());
        assert!(StreetPortraits::parse(&bytes[4..]).is_none());
        bytes[MALE_COUNT * 4..][..4].copy_from_slice(&1u32.to_le_bytes());
        assert!(StreetPortraits::parse(&bytes).is_none());
        bytes[MALE_COUNT * 4..][..4].copy_from_slice(&150u32.to_le_bytes());
        assert!(StreetPortraits::parse(&bytes).is_none());
    }
}
