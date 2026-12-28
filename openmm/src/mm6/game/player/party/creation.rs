use std::time::{SystemTime, UNIX_EPOCH};

use super::member::{ATTR_COUNT, Class, Skill};

pub fn class_base_attrs(class: Class) -> [i16; ATTR_COUNT] {
    openmm_data::save::inventory::starting::creation_attributes(class.id()).expect("valid MM6 class")
}

/// Fixed starting skills a class always begins with (2 per class in MM6).
pub fn class_starting_skills(class: Class) -> &'static [Skill] {
    use Skill::*;
    match class {
        Class::Knight(_) => &[Sword, Leather],
        Class::Paladin(_) => &[Sword, SpiritMagic],
        Class::Archer(_) => &[Bow, AirMagic],
        Class::Cleric(_) => &[Mace, BodyMagic],
        Class::Sorcerer(_) => &[Dagger, FireMagic],
        Class::Druid(_) => &[Staff, EarthMagic],
    }
}

/// Selectable skill pool during party creation (pick 2 additional from these).
pub fn class_available_skills(class: Class) -> &'static [Skill] {
    use Skill::*;
    match class {
        Class::Knight(_) => &[
            Dagger,
            Bow,
            Bodybuilding,
            Axe,
            Shield,
            Perception,
            Spear,
            Chain,
            DisarmTrap,
        ],
        Class::Paladin(_) => &[
            Dagger, Shield, Perception, Spear, Leather, Diplomacy, Mace, Chain, DisarmTrap,
        ],
        Class::Archer(_) => &[
            Sword,
            Leather,
            Perception,
            Dagger,
            FireMagic,
            Diplomacy,
            Axe,
            IdentifyItem,
            DisarmTrap,
        ],
        Class::Cleric(_) => &[
            Staff,
            SpiritMagic,
            RepairItem,
            Shield,
            MindMagic,
            Meditation,
            Leather,
            IdentifyItem,
            Diplomacy,
        ],
        Class::Sorcerer(_) => &[
            Staff,
            WaterMagic,
            RepairItem,
            Leather,
            EarthMagic,
            Meditation,
            AirMagic,
            IdentifyItem,
            Diplomacy,
        ],
        Class::Druid(_) => &[
            Mace,
            SpiritMagic,
            RepairItem,
            Leather,
            BodyMagic,
            Meditation,
            WaterMagic,
            IdentifyItem,
            Learning,
        ],
    }
}

// ── RNG ─────────────────────────────────────────────────────────────────────

pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    #[cfg(test)]
    pub(crate) fn from_seed(state: u64) -> Self {
        Self { state }
    }

    pub fn seeded() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self {
            state: nanos ^ 0xA076_1D64_78BD_642F,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Pick a random index in `0..len`.
    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            return 0;
        }
        self.next_u64() as usize % len
    }
}
