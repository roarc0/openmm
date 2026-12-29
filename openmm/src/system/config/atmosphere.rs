use super::GameConfig;
use clap::ValueEnum;
use openmm_data::utils::time::MINS_PER_HOUR;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Classic,
    #[default]
    Modern,
    Custom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum WeatherStyle {
    // Migrate old configuration files without pinning a condition.
    #[default]
    #[serde(alias = "clear")]
    Classic,
    #[serde(alias = "auto", alias = "fog", alias = "overcast")]
    Enhanced,
}

/// Transient console override. Never serialized as a player preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum WeatherCondition {
    Clear,
    Overcast,
    Fog,
}

impl GameConfig {
    pub(crate) const MODERN_MOVEMENT_SPEED: f32 = 1.25;
    pub(crate) const LIGHTING_MODES: &'static [&'static str] = &["basic", "classic", "modern"];

    pub(crate) fn lighting_name(name: &str) -> &str {
        match name {
            "classic+" => "classic",
            "enhanced" => "modern",
            _ => name,
        }
    }

    pub(crate) fn dynamic_lighting(&self) -> bool {
        matches!(self.lighting.as_str(), "classic" | "modern")
    }

    /// Strength of the extra distance filter for terrain and masked sprites.
    pub(crate) fn distance_filter(&self) -> f32 {
        match self.lighting.as_str() {
            "classic" => 0.4,
            "modern" => 1.,
            _ => 0.,
        }
    }

    pub(crate) fn smooth_textures(&self) -> bool {
        self.lighting == "modern"
    }

    /// Classic uses WtrTyl even when a reflection preference is stored.
    pub fn uses_reflective_water(&self) -> bool {
        self.reflective_water && self.profile != Profile::Classic
    }

    pub fn apply_profile(&mut self, profile: Profile) {
        if profile != Profile::Custom {
            self.input.select(profile);
        }
        self.apply_world_profile(profile);
    }

    pub(super) fn apply_world_profile(&mut self, profile: Profile) {
        if profile == Profile::Modern && self.profile != Profile::Modern {
            self.modern_hud = false;
            self.movement_speed = Self::MODERN_MOVEMENT_SPEED;
        } else if profile == Profile::Classic {
            self.movement_speed = 1.;
        }
        self.profile = profile;
        if profile == Profile::Custom {
            return;
        }
        let modern = profile == Profile::Modern;
        self.lighting = if modern { "modern" } else { "classic" }.into();
        if modern {
            self.reflective_water = true;
        }
        self.antialiasing = if modern { "smaa" } else { "msaa2" }.into();
        // SSAO requires single-sample rendering, which would disable Classic's MSAA.
        self.ssao = modern;
        self.visible_sun = modern;
        self.shadows = modern;
        self.flicker = modern;
        self.fixed_sun = false;
        self.bloom = modern;
        if modern {
            self.bloom_intensity = 0.05;
            // Keep the original texture detail in focus even after leaving Custom.
            self.depth_of_field = false;
            self.motion_blur = false;
        }
        // Classic uses linear output. Modern keeps hue and
        // saturation in bright light, where Reinhard dulls and shifts them.
        self.tonemapping = if modern { "tony_mc_mapface" } else { "none" }.into();
        // The prepass hardens sprite edges and the traced rays speckle walls.
        self.contact_shadows = false;
        self.light_shafts = modern;
        self.torch_shadows = modern;
        self.dungeon_shafts = modern;
        self.scorch_marks = modern;
        self.sharpening = 0.;
        self.vignette = 0.;
        self.chromatic_aberration = 0.;
        self.auto_exposure = false;
        self.weather = if modern {
            WeatherStyle::Enhanced
        } else {
            WeatherStyle::Classic
        };
    }
}

impl WeatherCondition {
    // A repeatable six-hour forecast. No mutable RNG state to save or replay.
    pub(crate) fn forecast(minutes: u64) -> Self {
        let block = minutes / (6 * MINS_PER_HOUR);
        let sample = block.wrapping_mul(0x9e3779b97f4a7c15);
        Self::from_roll(sample ^ (sample >> 32))
    }

    fn from_roll(roll: u64) -> Self {
        match roll % 8 {
            0..=1 => Self::Fog,
            2..=3 => Self::Overcast,
            _ => Self::Clear,
        }
    }

    fn cover(self) -> (f32, f32) {
        match self {
            Self::Fog => (0.8, 1.0),
            Self::Overcast => (1.0, 0.25),
            Self::Clear => (0., 0.),
        }
    }
}

impl GameConfig {
    /// Classic leaves map-specific fog to the game. Enhanced eases between
    /// forecasts over half an hour. Console overrides take effect immediately.
    pub fn weather_cover(&self, minutes: u64) -> (f32, f32) {
        if let Some(condition) = self.weather_override {
            return condition.cover();
        }
        if self.weather == WeatherStyle::Classic {
            return (0., 0.);
        }
        let duration = MINS_PER_HOUR / 2;
        let (a, b) = WeatherCondition::forecast(minutes.saturating_sub(duration)).cover();
        let (c, d) = WeatherCondition::forecast(minutes).cover();
        let t = (minutes % (6 * MINS_PER_HOUR)).min(duration) as f32 / duration as f32;
        (a + (c - a) * t, b + (d - b) * t)
    }
}

#[test]
fn forecast_blends_and_replays() {
    let mut cfg = GameConfig::default();
    cfg.weather = WeatherStyle::Classic;
    let edge = 6 * MINS_PER_HOUR;
    assert_eq!(cfg.weather_cover(0), (0., 0.));
    cfg.weather = WeatherStyle::Enhanced;
    assert_eq!(cfg.weather_cover(edge), cfg.weather_cover(edge - 1));
    for hour in 0..48 {
        let now = hour * MINS_PER_HOUR + 30;
        assert_eq!(cfg.weather_cover(now), WeatherCondition::forecast(now).cover());
    }
    assert_ne!(WeatherCondition::forecast(0), WeatherCondition::forecast(edge));
}

#[test]
fn enhanced_forecast_weights_clear_overcast_and_fog() {
    use WeatherCondition::{Clear, Fog, Overcast};
    let outcomes = (0..8).map(WeatherCondition::from_roll);
    for (condition, expected) in [(Clear, 4), (Overcast, 2), (Fog, 2)] {
        assert_eq!(outcomes.clone().filter(|&w| w == condition).count(), expected);
    }
}
