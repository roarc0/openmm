use super::GameConfig;
use clap::ValueEnum;
use openmm_data::utils::time::MINS_PER_HOUR;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Classic,
    Modern,
    #[default]
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Weather {
    #[default]
    Clear,
    Overcast,
    Fog,
    Auto,
}

impl GameConfig {
    /// Keep the saved opt-in for Modern/Custom while Classic uses WtrTyl.
    pub fn uses_reflective_water(&self) -> bool {
        self.reflective_water && self.profile != Profile::Classic
    }

    pub fn apply_profile(&mut self, profile: Profile) {
        self.profile = profile;
        if profile == Profile::Custom {
            return;
        }
        let modern = profile == Profile::Modern;
        self.lighting = if modern { "enhanced" } else { "classic" }.into();
        self.visible_sun = modern;
        self.shadows = modern;
        self.flicker = modern;
        self.fixed_sun = false;
        self.bloom = false;
        self.weather = if modern { Weather::Auto } else { Weather::Clear };
    }
}

impl Weather {
    // A repeatable six-hour forecast. No mutable RNG state to save or replay.
    pub fn at(self, minutes: u64) -> Self {
        if self != Self::Auto {
            return self;
        }
        let block = minutes / (6 * MINS_PER_HOUR);
        let sample = block.wrapping_mul(0x9e3779b97f4a7c15);
        match (sample ^ (sample >> 32)) % 8 {
            0 => Self::Fog,
            1..=3 => Self::Overcast,
            _ => Self::Clear,
        }
    }

    /// Cloud cover and haze, easing into a new forecast over half a game hour.
    pub fn cover(self, minutes: u64) -> (f32, f32) {
        let target = |t| match self.at(t) {
            Self::Fog => (0.8, 1.0),
            Self::Overcast => (1.0, 0.25),
            _ => (0.0, 0.0),
        };
        let duration = MINS_PER_HOUR / 2;
        let (a, b) = target(minutes.saturating_sub(duration));
        let (c, d) = target(minutes);
        let t = (minutes % (6 * MINS_PER_HOUR)).min(duration) as f32 / duration as f32;
        (a + (c - a) * t, b + (d - b) * t)
    }
}

#[test]
fn forecast_blends_and_replays() {
    let edge = 6 * MINS_PER_HOUR;
    assert_eq!(Weather::Auto.cover(edge), Weather::Auto.cover(edge - 1));
    for hour in 0..48 {
        let now = hour * MINS_PER_HOUR + 30;
        assert_eq!(Weather::Auto.cover(now), Weather::Auto.at(now).cover(now));
    }
    assert_ne!(Weather::Auto.at(0), Weather::Auto.at(edge));
}
