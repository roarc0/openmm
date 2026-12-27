//! Character portrait and voice system.
//!
//! Each party member has a portrait identity (e.g. `MaleA`, `GirlC`) that determines:
//! - Their character creation thumbnail: `CC{TYPE}` (e.g. `CCMALEA`)
//! - Their facial expression textures: `{type}{01-53}` (e.g. `MaleA01` through `MaleA53`)
//! - Their voice lines: `{type}{01-44}{variant}` (e.g. `MaleA31a`, `MaleA31b`)
//!
//! DPFT frame numbers and DSOUNDS voice lines are independent one-based indexes.

use crate::mm6::game::sound::SoundManager;

/// A character portrait identity — encodes sex and variant letter (A–H male, A–D female).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortraitId {
    MaleA,
    MaleB,
    MaleC,
    MaleD,
    MaleE,
    MaleF,
    MaleG,
    MaleH,
    GirlA,
    GirlB,
    GirlC,
    GirlD,
}

impl PortraitId {
    /// All known portrait identities.
    pub const ALL_ARR: [PortraitId; 12] = {
        let mut all = [PortraitId::MaleA; 12];
        let mut i = 0;
        while i < Self::MALE.len() {
            all[i] = Self::MALE[i];
            i += 1;
        }
        let mut j = 0;
        while j < Self::FEMALE.len() {
            all[i] = Self::FEMALE[j];
            i += 1;
            j += 1;
        }
        all
    };

    pub const ALL: &'static [PortraitId] = &Self::ALL_ARR;

    pub const MALE: &[PortraitId] = &[
        Self::MaleA,
        Self::MaleB,
        Self::MaleC,
        Self::MaleD,
        Self::MaleE,
        Self::MaleF,
        Self::MaleG,
        Self::MaleH,
    ];

    pub const FEMALE: &[PortraitId] = &[Self::GirlA, Self::GirlB, Self::GirlC, Self::GirlD];

    pub fn is_male(self) -> bool {
        matches!(
            self,
            Self::MaleA
                | Self::MaleB
                | Self::MaleC
                | Self::MaleD
                | Self::MaleE
                | Self::MaleF
                | Self::MaleG
                | Self::MaleH
        )
    }

    /// The string prefix used in texture and sound names (e.g. `"MaleA"`, `"GirlC"`).
    pub fn prefix(self) -> &'static str {
        match self {
            Self::MaleA => "MaleA",
            Self::MaleB => "MaleB",
            Self::MaleC => "MaleC",
            Self::MaleD => "MaleD",
            Self::MaleE => "MaleE",
            Self::MaleF => "MaleF",
            Self::MaleG => "MaleG",
            Self::MaleH => "MaleH",
            Self::GirlA => "GirlA",
            Self::GirlB => "GirlB",
            Self::GirlC => "GirlC",
            Self::GirlD => "GirlD",
        }
    }

    /// Character creation thumbnail texture key (e.g. `"icons/CCMALEA"`).
    pub fn creation_texture(self) -> &'static str {
        match self {
            Self::MaleA => "icons/CCMALEA",
            Self::MaleB => "icons/CCMALEB",
            Self::MaleC => "icons/CCMALEC",
            Self::MaleD => "icons/CCMALED",
            Self::MaleE => "icons/CCMALEE",
            Self::MaleF => "icons/CCMALEF",
            Self::MaleG => "icons/CCMALEG",
            Self::MaleH => "icons/CCMALEH",
            Self::GirlA => "icons/CCGIRLA",
            Self::GirlB => "icons/CCGIRLB",
            Self::GirlC => "icons/CCGIRLC",
            Self::GirlD => "icons/CCGIRLD",
        }
    }

    pub fn status_texture(self, frame: PortraitFrame, conditions: u32) -> String {
        match openmm_data::assets::portraits::condition_image(conditions) {
            Some(name) => format!("icons/{name}"),
            None => format!("icons/{}{:02}", self.prefix(), frame.index()),
        }
    }

    /// Character creation and the reaction fallback both use DSOUNDS filename suffixes.
    pub fn voice_by_name(self, line: VoiceLine, manager: &SoundManager, seed: usize) -> Option<u32> {
        let base = format!("{}{:02}", self.prefix().to_ascii_lowercase(), line.index());
        let mut ids = [0; 3];
        let mut count = 0;
        for suffix in ['a', 'b', 'c'] {
            if let Some(entry) = manager.dsounds.get_by_name(&format!("{base}{suffix}")) {
                ids[count] = entry.sound_id;
                count += 1;
            }
        }
        (count != 0).then(|| ids[seed % count])
    }
}

/// A bitmap suffix from DPFT. Several animations can reuse the same frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortraitFrame(u8);

impl PortraitFrame {
    pub const NEUTRAL: Self = Self(1);
    pub fn from_index(index: u8) -> Option<Self> {
        (1..=53).contains(&index).then_some(Self(index))
    }
    pub fn index(self) -> u8 {
        self.0
    }
}

/// A voice line shared across the twelve portraits. Reaction IDs select these through MM6's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceLine(u8);

impl VoiceLine {
    pub const PICK_ME: Self = Self(42);
    pub fn from_index(index: u8) -> Option<Self> {
        (1..=44).contains(&index).then_some(Self(index))
    }
    pub fn index(self) -> u8 {
        self.0
    }
}

#[test]
fn portrait_frames_and_voice_lines_use_distinct_ranges() {
    assert_eq!(
        PortraitId::MaleA.status_texture(PortraitFrame::NEUTRAL, 0),
        "icons/MaleA01"
    );
    assert_eq!(VoiceLine::from_index(42), Some(VoiceLine::PICK_ME));
    for id in 0..=u8::MAX {
        assert_eq!(
            PortraitFrame::from_index(id).map(PortraitFrame::index),
            (1..=53).contains(&id).then_some(id)
        );
        assert_eq!(
            VoiceLine::from_index(id).map(VoiceLine::index),
            (1..=44).contains(&id).then_some(id)
        );
    }
}
