mod atmosphere;
pub mod input;
pub use atmosphere::{Profile, WeatherCondition, WeatherStyle};
use std::path::PathBuf;

use bevy::log::warn;
use bevy::prelude::Resource;
use clap::Parser;
use openmm_data::games::Game;
use serde::{Deserialize, Serialize};

const CONFIG_PATH: &str = "openmm.toml";

/// Command-line arguments — override config file values.
#[derive(Parser, Debug)]
#[command(name = "openmm", about = "OpenMM — VI gameplay and VII/VIII outdoor previews")]
struct Cli {
    /// 6 for the full engine, 7 or 8 for a read-only outdoor map viewer
    #[arg(long, default_value = "6", value_name = "6|7|8")]
    game: Game,
    /// Show or bypass the welcome screen on a normal menu launch
    #[arg(long)]
    welcome: Option<bool>,
    #[arg(long, value_enum)]
    profile: Option<Profile>,
    /// Enable the experimental compact MM6 HUD (Modern or Custom, off by default).
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    modern_hud: Option<bool>,
    /// Seamless outdoor travel without journey costs (Modern or Custom).
    #[arg(long, alias = "preload-outdoors", num_args = 0..=1, default_missing_value = "true")]
    open_world: Option<bool>,
    #[arg(long, value_enum)]
    weather: Option<WeatherStyle>,
    /// Load directly into a map (e.g. "oute3" or "outb2")
    #[arg(long)]
    map: Option<String>,

    /// Skip the MM6 intro movie before the main menu
    #[arg(long)]
    skip_intro: Option<bool>,

    /// Skip the 3DO and JVC logo videos on startup
    #[arg(long)]
    skip_logo: Option<bool>,

    /// Log level: error, warn, info, debug, trace
    #[arg(long)]
    log_level: Option<String>,

    /// Enable debug HUD and tools
    #[arg(long)]
    debug: Option<bool>,

    /// Draw the colored limits of the outdoor map
    #[arg(long)]
    debug_play_area: Option<bool>,

    /// Enable developer console (F1 key)
    #[arg(long)]
    console: Option<bool>,

    /// Show crosshair in the viewport
    #[arg(long)]
    crosshair: Option<bool>,

    /// Enable wireframe rendering
    #[arg(long)]
    wireframe: Option<bool>,

    /// Window width
    #[arg(long)]
    width: Option<u32>,

    /// Window height
    #[arg(long)]
    height: Option<u32>,

    /// Aspect ratio constraint, e.g. "4:3" — adds black bars on wider displays
    #[arg(long)]
    aspect_ratio: Option<String>,

    /// Window mode: windowed, borderless, fullscreen
    #[arg(long)]
    window_mode: Option<String>,

    /// VSync mode: auto, fast, off
    #[arg(long)]
    vsync: Option<String>,

    /// FPS cap: 0 = unlimited
    #[arg(long)]
    fps_cap: Option<u32>,

    /// 3D render scale (0.25–1.0). Renders the 3D scene at a fraction of
    /// the window resolution. HUD stays at native res. Lower = faster, pixelated.
    #[arg(long)]
    render_scale: Option<f32>,

    /// Entity draw/culling distance in world units
    #[arg(long)]
    draw_distance: Option<f32>,

    /// Fog start distance
    #[arg(long)]
    fog_start: Option<f32>,

    /// Fog end distance
    #[arg(long)]
    fog_end: Option<f32>,

    /// Music volume 0.0 - 1.0
    #[arg(long)]
    music_volume: Option<f32>,

    /// SFX volume 0.0 - 1.0
    #[arg(long)]
    sfx_volume: Option<f32>,

    /// Always run instead of walk
    #[arg(long)]
    always_run: Option<bool>,

    /// Enable mouse look
    #[arg(long)]
    mouse_look: Option<bool>,

    /// Mouse sensitivity X axis
    #[arg(long)]
    mouse_sensitivity_x: Option<f32>,

    /// Mouse sensitivity Y axis
    #[arg(long)]
    mouse_sensitivity_y: Option<f32>,

    /// Always strafe with left/right keys
    #[arg(long)]
    always_strafe: Option<bool>,

    /// Keyboard turn speed
    #[arg(long)]
    turn_speed: Option<f32>,

    /// Mouse look controls vertical flight
    #[arg(long)]
    mouse_look_fly: Option<bool>,

    /// Mouse wheel controls flight altitude
    #[arg(long)]
    mouse_wheel_fly: Option<bool>,

    /// CapsLock toggles mouse look
    #[arg(long)]
    capslock_toggle_mouse_look: Option<bool>,

    /// HUD texture filtering: "nearest" (crisp pixels) or "linear" (smooth)
    #[arg(long)]
    hud_filtering: Option<String>,

    /// Terrain/water texture filtering: "nearest" or "linear"
    #[arg(long)]
    terrain_filtering: Option<String>,

    /// Building/model texture filtering: "nearest" or "linear"
    #[arg(long)]
    models_filtering: Option<String>,

    /// Lighting mode: "basic" (MM6 flat) or "classic" (dynamic, balanced detail) or "modern" (dynamic, smoothed)
    #[arg(long)]
    lighting: Option<String>,

    /// Anti-aliasing mode: "msaa4" (default), "msaa2", "msaa8", "taa", "fxaa", "smaa", "off"
    #[arg(long)]
    antialiasing: Option<String>,

    /// Enable bloom glow effect
    #[arg(long)]
    bloom: Option<bool>,

    /// Bloom intensity (0.0 - 1.0)
    #[arg(long)]
    bloom_intensity: Option<f32>,

    /// Modulate torch and flame lighting
    #[arg(long)]
    flicker: Option<bool>,

    /// SSAO sample radius in world units (requires --ssao true)
    #[arg(long)]
    ssao_radius: Option<f32>,

    /// Enable screen-space ambient occlusion
    #[arg(long)]
    ssao: Option<bool>,

    /// Trace short sun shadows where objects meet the ground (experimental)
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    contact_shadows: Option<bool>,

    /// Scatter sunlight through the air (requires sun shadows)
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    light_shafts: Option<bool>,
    /// Cast shadows from the party torch and nearby dungeon lights
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    torch_shadows: Option<bool>,
    /// Scatter local dungeon light through dusty air (requires torch shadows)
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    dungeon_shafts: Option<bool>,

    /// Leave fading burns where fire hits walls and ground
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    scorch_marks: Option<bool>,

    /// Contrast adaptive sharpening strength (0.0 = off, 1.0 = strongest)
    #[arg(long)]
    sharpening: Option<f32>,

    /// Darken the corners of the 3D view (0.0 = off, 1.0 = strongest)
    #[arg(long)]
    vignette: Option<f32>,

    /// Split colors toward the edges like a cheap lens (0.0 = off, 1.0 = strongest)
    #[arg(long)]
    chromatic_aberration: Option<f32>,

    /// Adapt exposure to the brightness of the view (turns on HDR)
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    auto_exposure: Option<bool>,

    /// Skip hidden geometry on the GPU. Measure it, some scenes get slower.
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    occlusion_culling: Option<bool>,

    /// Tone mapper for the world camera. Overrides the selected preset.
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(GameConfig::TONE_MAPPERS.iter().copied()))]
    #[arg(long)]
    tonemapping: Option<String>,

    /// Experimental outdoor water with ripples and screen-space reflections
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    reflective_water: Option<bool>,

    /// Enable sun shadows
    #[arg(long)]
    shadows: Option<bool>,

    /// Draw a visible sun disc in the sky
    #[arg(long)]
    visible_sun: Option<bool>,

    /// Hold outdoor lighting at noon without pausing gameplay time
    #[arg(long, num_args = 0..=1, default_missing_value = "true")]
    fixed_sun: Option<bool>,

    /// Cast shadows from billboard decorations
    #[arg(long)]
    billboard_shadows: Option<bool>,

    /// Cast shadows from actor sprites (NPCs, monsters)
    #[arg(long)]
    actor_shadows: Option<bool>,

    /// Enable depth of field
    #[arg(long)]
    depth_of_field: Option<bool>,

    /// Distance beyond which background blur starts (map units)
    #[arg(long)]
    depth_of_field_distance: Option<f32>,

    /// Depth of field aperture in f-stops (smaller = stronger blur, e.g. 1.4 for strong, 8.0 for subtle)
    #[arg(long)]
    depth_of_field_aperture: Option<f32>,

    /// Enable motion blur
    #[arg(long)]
    motion_blur: Option<bool>,

    /// Exposure compensation (-2.0 to 2.0)
    #[arg(long)]
    exposure: Option<f32>,

    /// Enable bevy_inspector_egui world inspector (also loads EguiPlugin).
    /// Off by default — egui conflicts with Fxaa and is expensive on populated maps.
    #[arg(long)]
    world_inspector: Option<bool>,

    /// Load a save file by name (without .mm6 extension), e.g. "autosave1"
    #[arg(long)]
    save: Option<String>,

    /// Multiply the game clock speed. 24 runs a full day in 2 real minutes, 48 in 1.
    #[arg(long, value_name = "FACTOR")]
    time_scale: Option<f32>,

    /// Launch the screen editor instead of the game
    #[arg(long)]
    editor: bool,

    /// Path to TOML or YAML settings (default: ./openmm.toml)
    #[arg(long)]
    config: Option<PathBuf>,
}

// Only preferences belong to the preset. Keep paths, launch arguments,
// debug switches and the selected game independent of profile changes.
macro_rules! custom_preferences {
    ($($key:ident),+ $(,)?) => {
        impl ConfigFile {
            fn restore_custom(&mut self) {
                if let Some(values) = &self.custom_profile {
                    $(
                        if let Some(value) = values.get(stringify!($key))
                            && let Ok(value) = value.clone().try_into()
                        {
                            self.$key = Some(value);
                        }
                    )+
                }
            }
        }

        impl GameConfig {
            fn preferences(file: &ConfigFile) -> toml::Table {
                let defaults = Self::custom_defaults();
                let mut values = toml::Table::new();
                $(
                    let value = file.$key.clone().unwrap_or(defaults.$key);
                    values.insert(stringify!($key).into(), toml::Value::try_from(value).unwrap());
                )+
                values
            }

            pub(crate) fn select_custom(&mut self) {
                self.profile = Profile::Custom;
                if let Some(values) = &self.custom_profile {
                    $(
                        if let Some(value) = values.get(stringify!($key))
                            && let Ok(value) = value.clone().try_into()
                        {
                            self.$key = value;
                        }
                    )+
                }
            }
        }
    };
}

custom_preferences!(
    lighting,
    weather,
    visible_sun,
    fixed_sun,
    shadows,
    flicker,
    bloom,
    contact_shadows,
    light_shafts,
    torch_shadows,
    dungeon_shafts,
    scorch_marks,
    sharpening,
    vignette,
    chromatic_aberration,
    auto_exposure,
    occlusion_culling,
    open_world,
    modern_hud,
    reflective_water,
    crosshair,
    mouse_look,
    always_run,
    always_strafe,
    mouse_sensitivity_x,
    mouse_sensitivity_y,
    turn_speed,
    movement_speed,
    mouse_look_fly,
    mouse_wheel_fly,
    capslock_toggle_mouse_look,
    width,
    height,
    aspect_ratio,
    window_mode,
    vsync,
    fps_cap,
    render_scale,
    hud_filtering,
    terrain_filtering,
    models_filtering,
    game_tick_rate,
    close_actor_range,
    medium_actor_range,
    draw_distance,
    fog_start,
    fog_end,
    music_volume,
    sfx_volume,
    antialiasing,
    bloom_intensity,
    ssao,
    ssao_radius,
    tonemapping,
    billboard_shadows,
    actor_shadows,
    depth_of_field,
    depth_of_field_distance,
    depth_of_field_aperture,
    motion_blur,
    exposure,
);

/// Partial settings from TOML or YAML.
#[derive(Deserialize, Debug, Default)]
struct ConfigFile {
    input: Option<input::InputConfig>,
    custom_profile: Option<toml::Table>,
    ssao_radius: Option<f32>,
    flicker: Option<bool>,
    profile: Option<Profile>,
    modern_hud: Option<bool>,
    #[serde(alias = "preload_outdoors")]
    open_world: Option<bool>,
    weather: Option<WeatherStyle>,
    path_mm6: Option<String>,
    path_mm7: Option<String>,
    path_mm8: Option<String>,
    map: Option<String>,
    log_level: Option<String>,
    skip_intro: Option<bool>,
    skip_logo: Option<bool>,
    debug: Option<bool>,
    debug_play_area: Option<bool>,
    console: Option<bool>,
    crosshair: Option<bool>,
    wireframe: Option<bool>,
    width: Option<u32>,
    height: Option<u32>,
    aspect_ratio: Option<String>,
    window_mode: Option<String>,
    vsync: Option<String>,
    fps_cap: Option<u32>,
    game_tick_rate: Option<f64>,
    close_actor_range: Option<f32>,
    medium_actor_range: Option<f32>,
    render_scale: Option<f32>,
    draw_distance: Option<f32>,
    fog_start: Option<f32>,
    fog_end: Option<f32>,
    music_volume: Option<f32>,
    sfx_volume: Option<f32>,
    always_run: Option<bool>,
    mouse_look: Option<bool>,
    mouse_sensitivity_x: Option<f32>,
    mouse_sensitivity_y: Option<f32>,
    always_strafe: Option<bool>,
    turn_speed: Option<f32>,
    movement_speed: Option<f32>,
    mouse_look_fly: Option<bool>,
    mouse_wheel_fly: Option<bool>,
    capslock_toggle_mouse_look: Option<bool>,
    hud_filtering: Option<String>,
    terrain_filtering: Option<String>,
    models_filtering: Option<String>,
    lighting: Option<String>,
    antialiasing: Option<String>,
    bloom: Option<bool>,
    bloom_intensity: Option<f32>,
    ssao: Option<bool>,
    contact_shadows: Option<bool>,
    light_shafts: Option<bool>,
    torch_shadows: Option<bool>,
    dungeon_shafts: Option<bool>,
    scorch_marks: Option<bool>,
    sharpening: Option<f32>,
    vignette: Option<f32>,
    chromatic_aberration: Option<f32>,
    auto_exposure: Option<bool>,
    occlusion_culling: Option<bool>,
    tonemapping: Option<String>,
    reflective_water: Option<bool>,
    shadows: Option<bool>,
    visible_sun: Option<bool>,
    fixed_sun: Option<bool>,
    billboard_shadows: Option<bool>,
    actor_shadows: Option<bool>,
    depth_of_field: Option<bool>,
    depth_of_field_distance: Option<f32>,
    depth_of_field_aperture: Option<f32>,
    motion_blur: Option<bool>,
    exposure: Option<f32>,
    world_inspector: Option<bool>,
    editor: Option<bool>,
}

/// Resolved game configuration — available as a Bevy resource.
#[derive(Resource, Debug, Clone, Serialize)]
pub struct GameConfig {
    pub input: input::InputConfig,
    #[serde(skip)]
    pub welcome: Option<Profile>,
    pub profile: Profile,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) custom_profile: Option<toml::Table>,
    pub open_world: bool,
    pub modern_hud: bool,
    pub weather: WeatherStyle,
    #[serde(skip)]
    pub(crate) weather_override: Option<WeatherCondition>,
    /// Path to the config file (not serialized).
    #[serde(skip)]
    pub config_path: PathBuf,
    /// Separate from user preferences so recording a launch never saves CLI overrides.
    #[serde(skip)]
    pub startup_marker: Option<PathBuf>,
    /// Path to the MM6 install root. The engine reads data from `path_mm6/data`.
    pub path_mm6: String,
    pub path_mm7: String,
    pub path_mm8: String,
    #[serde(skip)]
    pub game: Game,
    pub map: Option<String>,
    /// Save file to load (name without .mm6), e.g. "autosave1"
    #[serde(skip)]
    pub save: Option<String>,
    /// Game clock speed multiplier from `--time-scale` (runtime-only, not saved).
    #[serde(skip)]
    pub time_scale: f32,
    /// Log level: "error", "warn", "info", "debug", "trace"
    pub log_level: String,
    pub skip_intro: bool,
    pub skip_logo: bool,
    pub debug: bool,
    pub debug_play_area: bool,
    /// Enable developer console (F1 key)
    pub console: bool,
    pub crosshair: bool,
    pub wireframe: bool,
    /// Window width (MM6: width)
    pub width: u32,
    /// Window height (MM6: height)
    pub height: u32,
    /// Aspect ratio constraint, e.g. "4:3" — adds letterbox bars on wider displays
    pub aspect_ratio: String,
    /// Window mode: "windowed", "borderless", "fullscreen"
    pub window_mode: String,
    /// VSync mode: "auto", "fast", "off"
    pub vsync: String,
    pub fps_cap: u32,
    /// Game logic tick rate in Hz (AI, combat, physics run at this rate).
    pub game_tick_rate: f64,
    /// Distance threshold for "close" actors that update every tick (Bevy units).
    pub close_actor_range: f32,
    /// Distance threshold for "medium" actors that update every 2nd tick (Bevy units).
    pub medium_actor_range: f32,
    /// 3D render scale (0.25–1.0). Viewport is scaled down; HUD stays native.
    pub render_scale: f32,
    pub draw_distance: f32,
    pub fog_start: f32,
    pub fog_end: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    /// Always run (MM6: AlwaysRun)
    pub always_run: bool,
    /// Mouse look enabled (MM6: MouseLook)
    pub mouse_look: bool,
    /// Mouse sensitivity X (MM6: MouseSensitivityX)
    pub mouse_sensitivity_x: f32,
    /// Mouse sensitivity Y (MM6: MouseSensitivityY)
    pub mouse_sensitivity_y: f32,
    /// Always strafe with left/right (MM6: AlwaysStrafe)
    pub always_strafe: bool,
    /// Keyboard turn speed (MM6: TurnSpeedNormal)
    pub turn_speed: f32,
    /// VI movement only. Does not scale simulation time.
    pub movement_speed: f32,
    /// Mouse look controls vertical flight (MM6: MouseLookFly)
    pub mouse_look_fly: bool,
    /// Mouse wheel controls flight altitude (MM6: MouseWheelFly)
    pub mouse_wheel_fly: bool,
    /// Allow F3 to toggle mouse look (legacy CapsLockToggleMouseLook option).
    pub capslock_toggle_mouse_look: bool,
    /// HUD texture filtering mode: "nearest" (crisp pixels) or "linear" (smooth)
    pub hud_filtering: String,
    /// Terrain/water texture filtering: "nearest" or "linear"
    pub terrain_filtering: String,
    /// Building/model texture filtering: "nearest" or "linear"
    pub models_filtering: String,
    /// Lighting mode: "basic" (flat, MM6-faithful) or "classic" (dynamic, balanced detail) or "modern" (dynamic, smoothed)
    pub lighting: String,
    /// Anti-aliasing: "msaa4", "msaa2", "msaa8", "taa" (default), "fxaa", "smaa", "off"
    pub antialiasing: String,
    /// Bloom glow on bright pixels
    pub bloom: bool,
    /// Bloom intensity (0.0 - 1.0)
    pub bloom_intensity: f32,
    /// Screen-space ambient occlusion
    pub ssao: bool,
    pub ssao_radius: f32,
    /// Short screen-space sun shadows where objects touch the ground
    pub contact_shadows: bool,
    /// Sunlight scattered through the air. Needs `shadows`.
    pub light_shafts: bool,
    pub torch_shadows: bool,
    pub dungeon_shafts: bool,
    /// Fading burns where fire hits walls and ground
    pub scorch_marks: bool,
    /// Contrast adaptive sharpening strength, 0 turns it off
    pub sharpening: f32,
    /// Corner darkening, 0 turns it off
    pub vignette: f32,
    /// Color fringes toward the edges, 0 turns them off
    pub chromatic_aberration: f32,
    /// Adapt exposure to the view. Uses HDR like bloom.
    pub auto_exposure: bool,
    /// GPU occlusion culling. A performance choice, no preset changes it.
    pub occlusion_culling: bool,
    pub flicker: bool,
    /// World camera tone mapper. See TONE_MAPPERS.
    pub tonemapping: String,
    /// Sun shadow mapping
    pub shadows: bool,
    /// Replace animated outdoor water with reflective water at startup.
    pub reflective_water: bool,
    /// Draw a visible sun disc in the sky
    pub visible_sun: bool,
    /// Keep outdoor lighting at noon while gameplay time advances.
    pub fixed_sun: bool,
    /// Billboard decorations cast shadows
    pub billboard_shadows: bool,
    /// Actor sprites (NPCs, monsters) cast shadows
    pub actor_shadows: bool,
    /// Depth of field blur
    pub depth_of_field: bool,
    /// Distance beyond which background blur starts (map units)
    pub depth_of_field_distance: f32,
    /// Depth of field aperture in f-stops — smaller = stronger blur
    pub depth_of_field_aperture: f32,
    /// Motion blur
    pub motion_blur: bool,
    /// Exposure compensation
    pub exposure: f32,
    /// Load `WorldInspectorPlugin` on startup. Off by default
    /// because egui's render node interacts badly with `Fxaa` (blanks the
    /// scene) and walking every entity each frame is expensive.
    pub world_inspector: bool,
    /// Launch screen editor mode instead of the game (runtime-only, not saved to config).
    #[serde(skip)]
    pub editor: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        let mut cfg = Self::custom_defaults();
        cfg.apply_profile(Profile::default());
        cfg
    }
}

impl GameConfig {
    // Older files without a preset keep their original per-setting defaults.
    fn custom_defaults() -> Self {
        Self {
            welcome: None,
            profile: Profile::Custom,
            input: input::InputConfig::default(),
            custom_profile: None,
            open_world: false,
            modern_hud: false,
            weather: WeatherStyle::Classic,
            weather_override: None,
            config_path: PathBuf::from(CONFIG_PATH),
            startup_marker: None,
            path_mm6: "./mm6".into(),
            path_mm7: "data/mm7".into(),
            path_mm8: "data/mm8".into(),
            game: Game::Mm6,
            map: None,
            save: None,
            time_scale: 1.,
            log_level: "info".into(),
            skip_intro: false,
            skip_logo: false,
            debug: false,
            debug_play_area: false,
            console: true,
            crosshair: true,
            wireframe: false,
            width: 2880,
            height: 2160,
            aspect_ratio: "".into(),
            window_mode: "borderless".into(),
            vsync: "auto".into(),
            fps_cap: 60,
            game_tick_rate: DEFAULT_GAME_TICK_RATE,
            close_actor_range: DEFAULT_CLOSE_RANGE,
            medium_actor_range: DEFAULT_MEDIUM_RANGE,
            render_scale: 1.0,
            draw_distance: 16000.0,
            fog_start: 12000.0,
            fog_end: 28000.0,
            music_volume: 0.1,
            sfx_volume: 1.0,
            always_run: true,
            mouse_look: true,
            mouse_sensitivity_x: 1.0,
            mouse_sensitivity_y: 1.0,
            always_strafe: false,
            turn_speed: 90.0,
            movement_speed: 1.,
            mouse_look_fly: true,
            mouse_wheel_fly: true,
            capslock_toggle_mouse_look: true,
            hud_filtering: "nearest".into(),
            terrain_filtering: "nearest".into(),
            models_filtering: "nearest".into(),
            lighting: "modern".into(),
            antialiasing: "msaa4".into(),
            bloom: false,
            bloom_intensity: 0.1,
            ssao: false,
            ssao_radius: 32.,
            contact_shadows: false,
            light_shafts: false,
            torch_shadows: false,
            dungeon_shafts: false,
            scorch_marks: false,
            sharpening: 0.,
            vignette: 0.,
            chromatic_aberration: 0.,
            auto_exposure: false,
            occlusion_culling: false,
            flicker: false,
            tonemapping: "tony_mc_mapface".into(),
            shadows: true,
            reflective_water: false,
            visible_sun: true,
            fixed_sun: false,
            billboard_shadows: false,
            actor_shadows: false,
            depth_of_field: false,
            depth_of_field_distance: 800.0,
            depth_of_field_aperture: 11.0,
            motion_blur: false,
            exposure: 0.0,
            world_inspector: false,
            editor: false,
        }
    }
}

macro_rules! resolve {
    ($cli:expr, $file:expr, $default:expr) => {
        $cli.or($file).unwrap_or($default)
    };
}

impl GameConfig {
    pub(crate) const TONE_MAPPERS: &'static [&'static str] = &[
        "none",
        "reinhard",
        "aces",
        "blender_filmic",
        "agx",
        "tony_mc_mapface",
        "linear",
        "reinhard_luminance",
        "somewhat_boring",
        "pbr_neutral",
    ];

    pub(crate) fn use_modern_hud(&self) -> bool {
        self.profile != Profile::Classic && self.modern_hud
    }

    pub(crate) fn streaming(&self) -> bool {
        self.profile != Profile::Classic && self.open_world
    }

    /// Load config from file, then apply CLI overrides.
    /// If the config file doesn't exist, writes a default one.
    fn resolve_config_path(explicit: Option<PathBuf>) -> PathBuf {
        explicit.unwrap_or_else(|| PathBuf::from(CONFIG_PATH))
    }

    fn yaml(path: &std::path::Path) -> bool {
        matches!(path.extension().and_then(|s| s.to_str()), Some("yaml" | "yml"))
    }

    fn encode(&self, path: &std::path::Path) -> Result<String, String> {
        if Self::yaml(path) {
            serde_yaml_ng::to_string(self).map_err(|e| e.to_string())
        } else {
            toml::to_string_pretty(self).map_err(|e| e.to_string())
        }
    }

    fn decode(path: &std::path::Path, contents: &str) -> Result<ConfigFile, String> {
        let mut file: ConfigFile = if Self::yaml(path) {
            serde_yaml_ng::from_str(contents).map_err(|e| e.to_string())?
        } else {
            toml::from_str(contents).map_err(|e| e.to_string())?
        };
        // Normalize previous names before restoring a saved Custom profile.
        if let Some(name) = &mut file.lighting {
            *name = Self::lighting_name(name).into();
        }
        if let Some(toml::Value::String(name)) = file.custom_profile.as_mut().and_then(|t| t.get_mut("lighting")) {
            *name = Self::lighting_name(name).into();
        }
        Ok(file)
    }

    pub fn load() -> Self {
        let cli = Cli::parse();
        let config_path = Self::resolve_config_path(cli.config.clone());

        if !config_path.exists() {
            let defaults = GameConfig::default();
            match defaults.encode(&config_path) {
                Ok(contents) => {
                    if let Some(parent) = config_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&config_path, &contents) {
                        Ok(()) => eprintln!("info: wrote default config to {}", config_path.display()),
                        Err(e) => eprintln!(
                            "warning: failed to write default config to {}: {e}",
                            config_path.display()
                        ),
                    }
                }
                Err(e) => eprintln!("warning: failed to serialize default config: {e}"),
            }
        }

        let file_cfg = std::fs::read_to_string(&config_path)
            .ok()
            .and_then(|contents| {
                Self::decode(&config_path, &contents)
                    .inspect_err(|e| eprintln!("warning: failed to parse {}: {e}", config_path.display()))
                    .ok()
            })
            .unwrap_or_else(|| ConfigFile {
                profile: Some(Profile::default()),
                ..Default::default()
            });

        Self::resolve(cli, file_cfg, config_path)
    }

    fn resolve(mut cli: Cli, mut file_cfg: ConfigFile, config_path: PathBuf) -> Self {
        let d = GameConfig::custom_defaults();

        let profile = cli.profile.or(file_cfg.profile).unwrap_or(Profile::Custom);
        // Restore the saved combination before resolving individual CLI overrides.
        if profile == Profile::Custom && file_cfg.profile != Some(Profile::Custom) {
            file_cfg.restore_custom();
        }
        let marker = config_path.with_added_extension("ran-once");
        let offer_setup = cli
            .welcome
            .unwrap_or_else(|| cli.profile.is_none() && !marker.is_file());
        let has_saved_input = file_cfg.input.is_some();
        let mut resolved = GameConfig {
            welcome: None,
            // Apply the requested preset as a transition from the saved profile.
            profile: file_cfg.profile.unwrap_or(profile),
            input: file_cfg.input.take().unwrap_or_default(),
            custom_profile: if file_cfg.profile == Some(Profile::Custom) {
                Some(Self::preferences(&file_cfg))
            } else {
                file_cfg.custom_profile
            },
            modern_hud: file_cfg.modern_hud.unwrap_or_default(),
            open_world: cli.open_world.or(file_cfg.open_world).unwrap_or_default(),
            weather: file_cfg.weather.unwrap_or_default(),
            weather_override: None,
            config_path: config_path.clone(),
            startup_marker: Some(marker),
            path_mm6: resolve!(None::<String>, file_cfg.path_mm6, d.path_mm6),
            path_mm7: file_cfg.path_mm7.unwrap_or(d.path_mm7),
            path_mm8: file_cfg.path_mm8.unwrap_or(d.path_mm8),
            game: cli.game,
            map: if cli.game == Game::Mm6 {
                cli.map.or(file_cfg.map).or(d.map)
            } else {
                cli.map
            },
            save: cli.save,
            time_scale: cli.time_scale.filter(|s| s.is_finite() && *s >= 0.).unwrap_or(1.),
            log_level: resolve!(cli.log_level, file_cfg.log_level, d.log_level),
            skip_intro: resolve!(cli.skip_intro, file_cfg.skip_intro, d.skip_intro),
            skip_logo: resolve!(cli.skip_logo, file_cfg.skip_logo, d.skip_logo),
            debug: resolve!(cli.debug, file_cfg.debug, d.debug),
            debug_play_area: resolve!(cli.debug_play_area, file_cfg.debug_play_area, d.debug_play_area),
            console: resolve!(cli.console, file_cfg.console, d.console),
            crosshair: resolve!(cli.crosshair, file_cfg.crosshair, d.crosshair),
            wireframe: resolve!(cli.wireframe, file_cfg.wireframe, d.wireframe),
            width: resolve!(cli.width, file_cfg.width, d.width),
            height: resolve!(cli.height, file_cfg.height, d.height),
            aspect_ratio: resolve!(cli.aspect_ratio, file_cfg.aspect_ratio, d.aspect_ratio),
            window_mode: resolve!(cli.window_mode, file_cfg.window_mode, d.window_mode),
            vsync: resolve!(cli.vsync, file_cfg.vsync, d.vsync),
            fps_cap: resolve!(cli.fps_cap, file_cfg.fps_cap, d.fps_cap),
            game_tick_rate: resolve!(None::<f64>, file_cfg.game_tick_rate, d.game_tick_rate),
            close_actor_range: resolve!(None::<f32>, file_cfg.close_actor_range, d.close_actor_range),
            medium_actor_range: resolve!(None::<f32>, file_cfg.medium_actor_range, d.medium_actor_range),
            render_scale: resolve!(cli.render_scale, file_cfg.render_scale, d.render_scale),
            draw_distance: resolve!(cli.draw_distance, file_cfg.draw_distance, d.draw_distance),
            fog_start: resolve!(cli.fog_start, file_cfg.fog_start, d.fog_start),
            fog_end: resolve!(cli.fog_end, file_cfg.fog_end, d.fog_end),
            music_volume: resolve!(cli.music_volume, file_cfg.music_volume, d.music_volume),
            sfx_volume: resolve!(cli.sfx_volume, file_cfg.sfx_volume, d.sfx_volume),
            always_run: resolve!(cli.always_run, file_cfg.always_run, d.always_run),
            mouse_look: resolve!(cli.mouse_look, file_cfg.mouse_look, d.mouse_look),
            mouse_sensitivity_x: resolve!(
                cli.mouse_sensitivity_x,
                file_cfg.mouse_sensitivity_x,
                d.mouse_sensitivity_x
            ),
            mouse_sensitivity_y: resolve!(
                cli.mouse_sensitivity_y,
                file_cfg.mouse_sensitivity_y,
                d.mouse_sensitivity_y
            ),
            always_strafe: resolve!(cli.always_strafe, file_cfg.always_strafe, d.always_strafe),
            movement_speed: file_cfg.movement_speed.filter(|v| (0.1..=8.).contains(v)).unwrap_or(
                if profile == Profile::Modern {
                    Self::MODERN_MOVEMENT_SPEED
                } else {
                    1.
                },
            ),
            turn_speed: resolve!(cli.turn_speed, file_cfg.turn_speed, d.turn_speed),
            mouse_look_fly: resolve!(cli.mouse_look_fly, file_cfg.mouse_look_fly, d.mouse_look_fly),
            mouse_wheel_fly: resolve!(cli.mouse_wheel_fly, file_cfg.mouse_wheel_fly, d.mouse_wheel_fly),
            capslock_toggle_mouse_look: resolve!(
                cli.capslock_toggle_mouse_look,
                file_cfg.capslock_toggle_mouse_look,
                d.capslock_toggle_mouse_look
            ),
            hud_filtering: resolve!(cli.hud_filtering, file_cfg.hud_filtering, d.hud_filtering),
            terrain_filtering: resolve!(cli.terrain_filtering, file_cfg.terrain_filtering, d.terrain_filtering),
            models_filtering: resolve!(cli.models_filtering, file_cfg.models_filtering, d.models_filtering),
            lighting: file_cfg.lighting.unwrap_or(d.lighting),
            antialiasing: file_cfg.antialiasing.unwrap_or(d.antialiasing),
            bloom: file_cfg.bloom.unwrap_or(d.bloom),
            bloom_intensity: resolve!(cli.bloom_intensity, file_cfg.bloom_intensity, d.bloom_intensity),
            flicker: file_cfg.flicker.unwrap_or(d.flicker),
            ssao_radius: cli
                .ssao_radius
                .or(file_cfg.ssao_radius)
                .filter(|r| r.is_finite() && *r > 0.)
                .unwrap_or(d.ssao_radius),
            ssao: resolve!(cli.ssao, file_cfg.ssao, d.ssao),
            contact_shadows: file_cfg.contact_shadows.unwrap_or(d.contact_shadows),
            light_shafts: file_cfg.light_shafts.unwrap_or(d.light_shafts),
            torch_shadows: file_cfg.torch_shadows.unwrap_or(d.torch_shadows),
            dungeon_shafts: file_cfg.dungeon_shafts.unwrap_or(d.dungeon_shafts),
            scorch_marks: file_cfg.scorch_marks.unwrap_or(d.scorch_marks),
            sharpening: file_cfg.sharpening.unwrap_or(d.sharpening),
            vignette: file_cfg.vignette.unwrap_or(d.vignette),
            chromatic_aberration: file_cfg.chromatic_aberration.unwrap_or(d.chromatic_aberration),
            auto_exposure: file_cfg.auto_exposure.unwrap_or(d.auto_exposure),
            occlusion_culling: resolve!(cli.occlusion_culling, file_cfg.occlusion_culling, d.occlusion_culling),
            tonemapping: file_cfg.tonemapping.unwrap_or(d.tonemapping),
            reflective_water: resolve!(cli.reflective_water, file_cfg.reflective_water, d.reflective_water),
            shadows: file_cfg.shadows.unwrap_or(d.shadows),
            fixed_sun: file_cfg.fixed_sun.unwrap_or(d.fixed_sun),
            visible_sun: file_cfg.visible_sun.unwrap_or(d.visible_sun),
            billboard_shadows: resolve!(cli.billboard_shadows, file_cfg.billboard_shadows, d.billboard_shadows),
            actor_shadows: resolve!(cli.actor_shadows, file_cfg.actor_shadows, d.actor_shadows),
            depth_of_field: resolve!(cli.depth_of_field, file_cfg.depth_of_field, d.depth_of_field),
            depth_of_field_distance: resolve!(
                cli.depth_of_field_distance,
                file_cfg.depth_of_field_distance,
                d.depth_of_field_distance
            ),
            depth_of_field_aperture: resolve!(
                cli.depth_of_field_aperture,
                file_cfg.depth_of_field_aperture,
                d.depth_of_field_aperture
            ),
            motion_blur: resolve!(cli.motion_blur, file_cfg.motion_blur, d.motion_blur),
            exposure: resolve!(cli.exposure, file_cfg.exposure, d.exposure),
            world_inspector: resolve!(cli.world_inspector, file_cfg.world_inspector, d.world_inspector),
            editor: cli.editor || file_cfg.editor.unwrap_or(d.editor),
        };
        // An explicit preset selects its bindings. Reopening a saved preset
        // keeps any input profile the player selected separately.
        if cli.profile.is_some() || !has_saved_input {
            resolved.apply_profile(profile);
        } else {
            resolved.apply_world_profile(profile);
        }
        if let Some(enabled) = cli.modern_hud {
            resolved.modern_hud = enabled;
        }
        macro_rules! override_setting {
            ($key:ident) => {
                if let Some(value) = cli.$key
                    && value != resolved.$key
                {
                    resolved.$key = value;
                    resolved.profile = Profile::Custom;
                }
            };
        }
        if profile == Profile::Modern {
            override_setting!(reflective_water);
        }
        override_setting!(tonemapping);
        override_setting!(antialiasing);
        override_setting!(ssao);
        if let Some(name) = &mut cli.lighting {
            *name = Self::lighting_name(name).into();
        }
        override_setting!(lighting);
        override_setting!(flicker);
        override_setting!(fixed_sun);
        override_setting!(visible_sun);
        override_setting!(shadows);
        override_setting!(weather);
        override_setting!(bloom);
        override_setting!(bloom_intensity);
        override_setting!(depth_of_field);
        override_setting!(motion_blur);
        override_setting!(contact_shadows);
        override_setting!(light_shafts);
        override_setting!(torch_shadows);
        override_setting!(dungeon_shafts);
        override_setting!(scorch_marks);
        override_setting!(sharpening);
        override_setting!(vignette);
        override_setting!(chromatic_aberration);
        override_setting!(auto_exposure);
        if !resolved.editor && resolved.map.is_none() && resolved.save.is_none() && offer_setup {
            resolved.welcome = Some(resolved.profile);
        }
        resolved.validate();
        resolved
    }

    pub(crate) fn controlled_by_profile(key: &str) -> bool {
        matches!(
            key,
            "lighting"
                | "antialiasing"
                | "ssao"
                | "reflective_water"
                | "visible_sun"
                | "fixed_sun"
                | "flicker"
                | "shadows"
                | "bloom"
                | "bloom_intensity"
                | "depth_of_field"
                | "motion_blur"
                | "weather"
                | "tonemapping"
                | "contact_shadows"
                | "light_shafts"
                | "torch_shadows"
                | "dungeon_shafts"
                | "scorch_marks"
                | "sharpening"
                | "vignette"
                | "chromatic_aberration"
                | "auto_exposure"
        )
    }

    /// Save only deliberate welcome-screen edits, never unrelated launch overrides.
    pub(crate) fn save_choices(&self, draft: &mut Self) -> Result<(), String> {
        let before = toml::Table::try_from(self).map_err(|e| e.to_string())?;
        let mut changes = toml::Table::try_from(&*draft).map_err(|e| e.to_string())?;
        // Custom no longer supplies the previous preset's values on the next launch.
        let leaving_preset = self.profile != Profile::Custom && draft.profile == Profile::Custom;
        changes.retain(|key, value| {
            before.get(key) != Some(value)
                || (leaving_preset && Self::controlled_by_profile(key))
                || (key == "input" && self.profile != draft.profile)
        });
        // TOML values widen f32 to f64. Keep the original precision in both files.
        for (key, value) in &mut changes {
            if key != "game_tick_rate"
                && let toml::Value::Float(n) = value
            {
                *n = (*n as f32).to_string().parse::<f64>().map_err(|e| e.to_string())?;
            }
        }
        let clear_map = self.map.is_some() && draft.map.is_none();
        if changes.is_empty() && !clear_map && draft.profile != Profile::Custom {
            return Ok(());
        }
        let path = &self.config_path;
        let input = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let saved = Self::decode(path, &input)?;
        if draft.profile == Profile::Custom && saved.profile != Some(Profile::Custom) {
            changes.insert("profile".into(), "custom".into());
        }
        // Preserve the last saved Custom settings before a preset overwrites
        // the flat keys. Read the file so temporary CLI overrides stay local.
        if draft.profile != Profile::Custom && saved.profile == Some(Profile::Custom) {
            let custom = Self::preferences(&saved);
            changes.insert("custom_profile".into(), toml::Value::Table(custom.clone()));
            draft.custom_profile = Some(custom);
        }
        let output = if Self::yaml(path) {
            let mut doc: serde_yaml_ng::Value = serde_yaml_ng::from_str(&input).map_err(|e| e.to_string())?;
            if clear_map && let Some(map) = doc.as_mapping_mut() {
                map.remove("map");
            }
            for (key, value) in changes {
                if key == "open_world"
                    && let Some(map) = doc.as_mapping_mut()
                {
                    map.remove("preload_outdoors");
                }
                doc[&key] = serde_yaml_ng::to_value(value).map_err(|e| e.to_string())?;
            }
            serde_yaml_ng::to_string(&doc).map_err(|e| e.to_string())?
        } else {
            let mut doc = input.parse::<toml_edit::DocumentMut>().map_err(|e| e.to_string())?;
            if clear_map {
                doc.remove("map");
            }
            for (key, value) in changes {
                if key == "open_world" {
                    doc.remove("preload_outdoors");
                }
                doc[&key] = match value {
                    toml::Value::Integer(v) => toml_edit::value(v),
                    toml::Value::Boolean(v) => toml_edit::value(v),
                    toml::Value::Float(v) => toml_edit::value(v),
                    toml::Value::String(v) => toml_edit::value(v),
                    toml::Value::Table(values) => {
                        let text = toml::to_string(&values).map_err(|e| e.to_string())?;
                        toml_edit::Item::Table(
                            text.parse::<toml_edit::DocumentMut>()
                                .map_err(|e| e.to_string())?
                                .into_table(),
                        )
                    }
                    _ => return Err(format!("Unsupported setting {key}")),
                };
            }
            doc.to_string()
        };
        let validated = Self::decode(path, &output)?;
        std::fs::write(path, &output).map_err(|e| e.to_string())?;
        if draft.profile == Profile::Custom {
            draft.custom_profile = Some(Self::preferences(&validated));
        }
        Ok(())
    }

    /// Save current config to disk.
    pub fn save(&self) -> Result<(), String> {
        let contents = self
            .encode(&self.config_path)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        if let Some(parent) = self.config_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&self.config_path, contents)
            .map_err(|e| format!("Failed to write {}: {e}", self.config_path.display()))
    }
}

impl GameConfig {
    fn validate(&self) {
        // Validate string enum fields
        if !matches!(
            self.log_level.to_lowercase().as_str(),
            "trace" | "debug" | "info" | "warn" | "error"
        ) {
            warn!("Unknown log_level '{}' — using 'info'", self.log_level);
        }
        if !matches!(self.window_mode.as_str(), "windowed" | "borderless" | "fullscreen") {
            warn!("Unknown window_mode '{}' — using 'windowed'", self.window_mode);
        }
        if !matches!(self.vsync.as_str(), "auto" | "fast" | "off") {
            warn!("Unknown vsync '{}' — using 'auto'", self.vsync);
        }
        if !matches!(self.hud_filtering.as_str(), "nearest" | "linear") {
            warn!("Unknown hud_filtering '{}' — using 'nearest'", self.hud_filtering);
        }
        if !matches!(self.terrain_filtering.as_str(), "nearest" | "linear") {
            warn!(
                "Unknown terrain_filtering '{}' — using 'linear'",
                self.terrain_filtering
            );
        }
        if !matches!(self.models_filtering.as_str(), "nearest" | "linear") {
            warn!("Unknown models_filtering '{}' — using 'linear'", self.models_filtering);
        }
        if !Self::LIGHTING_MODES.contains(&self.lighting.as_str()) {
            warn!("Unknown lighting '{}' — using 'basic'", self.lighting);
        }
        if !matches!(
            self.antialiasing.as_str(),
            "msaa2" | "msaa4" | "msaa8" | "fxaa" | "smaa" | "taa" | "off"
        ) {
            warn!("Unknown antialiasing '{}' — using 'msaa4'", self.antialiasing);
        }
        if !Self::TONE_MAPPERS.contains(&self.tonemapping.as_str()) {
            warn!("Unknown tonemapping '{}' — using 'agx'", self.tonemapping);
        }
        // Warn about incompatible combos
        if self.bloom && self.tonemapping == "none" {
            warn!("Bloom requires tonemapping — forcing AgX (set tonemapping to avoid this)");
        }
        if self.dungeon_shafts && !self.torch_shadows {
            warn!("Dungeon light shafts need torch shadows.");
        }
        if self.light_shafts && !self.shadows {
            warn!("Light shafts need sun shadows. Enable shadows to see them.");
        }
        if self.ssao && matches!(self.antialiasing.as_str(), "msaa2" | "msaa4" | "msaa8") {
            warn!("SSAO requires Msaa::Off — MSAA will be disabled (use fxaa/smaa/taa instead)");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_sun_can_be_overridden_for_comparisons() {
        assert!(!GameConfig::default().fixed_sun);
        let file: ConfigFile = toml::from_str("fixed_sun = true").unwrap();
        assert_eq!(file.fixed_sun, Some(true));
        let cli = Cli::try_parse_from(["openmm", "--fixed-sun", "false"]).unwrap();
        assert_eq!(cli.fixed_sun, Some(false));
    }

    #[test]
    fn reflective_water_can_be_overridden_in_file_or_cli() {
        assert!(GameConfig::default().reflective_water);
        let file: ConfigFile = toml::from_str("reflective_water = true").unwrap();
        assert_eq!(file.reflective_water, Some(true));
        let cli = Cli::try_parse_from(["openmm", "--reflective-water", "false"]).unwrap();
        assert_eq!(cli.reflective_water, Some(false));
        assert_eq!(
            Cli::try_parse_from(["openmm", "--reflective-water"])
                .unwrap()
                .reflective_water,
            Some(true)
        );
    }
}

#[test]
fn modern_accepts_each_camera_tone_mapper() {
    use bevy::core_pipeline::tonemapping::Tonemapping;
    let mut seen = Vec::new();
    for &mode in GameConfig::TONE_MAPPERS {
        let cli = Cli::try_parse_from([
            "openmm",
            "--profile",
            "modern",
            "--bloom",
            "false",
            "--tonemapping",
            mode,
        ])
        .unwrap();
        let cfg = GameConfig::resolve(cli, ConfigFile::default(), PathBuf::from("options.toml"));
        assert_eq!(cfg.tonemapping, mode);
        let mapper = crate::shared::engine::camera_tonemapping(&cfg);
        assert!(!seen.contains(&mapper), "duplicate tone mapper for {mode}");
        seen.push(mapper);
    }
    assert!(seen.contains(&Tonemapping::KhronosPbrNeutral));
    assert_eq!(seen.len(), 10);
}

#[test]
fn preset_antialiasing_respects_custom_and_explicit_overrides() {
    use crate::shared::engine::{camera_msaa, camera_smaa};
    let resolve = |profile: &str, extra: &[&str]| {
        let path = PathBuf::from("options.toml");
        let file = GameConfig::decode(&path, "profile = 'custom'\nantialiasing = 'fxaa'\nssao = true").unwrap();
        let cli = Cli::try_parse_from(
            ["openmm", "--profile", profile]
                .into_iter()
                .chain(extra.iter().copied()),
        )
        .unwrap();
        GameConfig::resolve(cli, file, path)
    };
    let classic = resolve("classic", &[]);
    assert!(!classic.ssao);
    assert_eq!(classic.lighting, "classic");
    assert!(classic.dynamic_lighting());
    assert_eq!(resolve("classic", &["--lighting", "basic"]).lighting, "basic");
    assert_eq!(resolve("custom", &["--lighting", "classic+"]).lighting, "classic");
    assert_eq!(camera_msaa(&classic), bevy::prelude::Msaa::Sample2);
    let modern = resolve("modern", &[]);
    assert_eq!(modern.lighting, "modern");
    assert_eq!(resolve("modern", &["--lighting", "enhanced"]).profile, Profile::Modern);
    assert!(modern.ssao && camera_smaa(&modern).is_some());
    assert_eq!(resolve("custom", &[]).antialiasing, "fxaa");
    let manual = resolve("modern", &["--antialiasing", "off"]);
    assert_eq!(manual.profile, Profile::Custom);
    assert_eq!(manual.antialiasing, "off");
}

#[test]
fn modern_glow_is_selective_and_respects_overrides() {
    use crate::shared::engine::{camera_bloom, camera_ssao};
    let mut cfg = GameConfig {
        depth_of_field: true,
        motion_blur: true,
        ..Default::default()
    };
    cfg.apply_profile(Profile::Modern);
    let bloom = camera_bloom(&cfg).unwrap();
    assert_eq!(bloom.intensity, 0.05);
    assert!(bloom.prefilter.threshold > 0.);
    assert!(camera_ssao(&cfg).is_some());
    assert!(!cfg.auto_exposure && !cfg.depth_of_field && !cfg.motion_blur);
    cfg.apply_profile(Profile::Classic);
    assert!(camera_bloom(&cfg).is_none() && camera_ssao(&cfg).is_none());
    let cli = Cli::try_parse_from([
        "openmm",
        "--profile",
        "modern",
        "--bloom-intensity",
        "0.12",
        "--depth-of-field",
        "true",
        "--ssao",
        "false",
    ])
    .unwrap();
    let manual = GameConfig::resolve(cli, ConfigFile::default(), PathBuf::from("options.toml"));
    assert_eq!(manual.profile, Profile::Custom);
    assert_eq!(camera_bloom(&manual).unwrap().intensity, 0.12);
    assert!(manual.depth_of_field && !manual.ssao);
}

#[test]
fn modern_defaults_and_saved_input_survive_restart() {
    let path = PathBuf::from("openmm.toml");
    let resolve = |text: &str, args: &[&str]| {
        let file = GameConfig::decode(&path, text).unwrap();
        let cli = Cli::try_parse_from(std::iter::once("openmm").chain(args.iter().copied())).unwrap();
        GameConfig::resolve(cli, file, path.clone())
    };
    let defaults = GameConfig::default();
    assert_eq!(defaults.profile, Profile::Modern);
    assert_eq!(defaults.input.profile, Profile::Modern);
    let loaded = resolve(&defaults.encode(&path).unwrap(), &["--welcome", "false"]);
    assert_eq!(loaded.profile, Profile::Modern);
    assert_eq!(loaded.movement_speed, GameConfig::MODERN_MOVEMENT_SPEED);
    assert!(loaded.input.modern());
    assert!(resolve("profile = 'modern'", &[]).input.modern());
    let saved = "profile = 'modern'\n[input]\nprofile = 'classic'";
    assert_eq!(resolve(saved, &[]).input.profile, Profile::Classic);
    assert!(resolve(saved, &["--profile", "modern"]).input.modern());
}

#[test]
fn profiles_round_trip_in_both_formats() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    assert!(cfg.bloom && cfg.visible_sun && cfg.shadows);
    for name in ["game.toml", "game.yaml", "game.yml"] {
        let path = std::path::Path::new(name);
        let file = GameConfig::decode(path, &cfg.encode(path).unwrap()).unwrap();
        assert_eq!(file.profile, Some(Profile::Modern));
        assert_eq!(file.weather, Some(WeatherStyle::Enhanced));
    }
    cfg.apply_profile(Profile::Classic);
    assert!(!cfg.bloom && !cfg.visible_sun && !cfg.shadows);
    assert_eq!(cfg.weather, WeatherStyle::Classic);
}

#[test]
fn movement_preset_loads_old_configs_and_preserves_modern_choices() {
    for (profile, speed, expected) in [
        ("classic", "movement_speed = 8", 1.),
        ("modern", "", 1.25),
        ("modern", "movement_speed = 1.25", 1.25),
        ("modern", "movement_speed = 2", 2.),
        ("modern", "movement_speed = 1.37", 1.37),
        ("modern", "movement_speed = 9", 1.25),
        ("custom", "movement_speed = 0.1", 0.1),
        ("custom", "movement_speed = 0", 1.),
        ("modern", "movement_speed = 1", 1.),
        ("modern", "movement_speed = 4", 4.),
        ("custom", "movement_speed = 8", 8.),
    ] {
        let path = PathBuf::from("options.toml");
        let file = GameConfig::decode(&path, &format!("profile = '{profile}'\n{speed}")).unwrap();
        let cfg = GameConfig::resolve(Cli::try_parse_from(["openmm"]).unwrap(), file, path);
        assert_eq!(cfg.movement_speed, expected);
    }
}

#[test]
fn weather_choices_are_modes_only() {
    for condition in ["clear", "overcast", "fog", "auto"] {
        assert!(Cli::try_parse_from(["openmm", "--weather", condition]).is_err());
    }
    for mode in ["classic", "enhanced"] {
        assert!(Cli::try_parse_from(["openmm", "--weather", mode]).is_ok());
    }
}

#[test]
fn command_line_overrides_named_profile_and_preserves_unrelated_options() {
    let path = PathBuf::from("options.yaml");
    let file = GameConfig::decode(&path, "profile: classic\nweather: clear\nfps_cap: 90").unwrap();
    let cli = Cli::try_parse_from(["openmm", "--profile", "modern", "--weather", "classic"]).unwrap();
    let cfg = GameConfig::resolve(cli, file, path);
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(cfg.shadows && cfg.bloom);
    assert_eq!(cfg.weather, WeatherStyle::Classic);
    assert_eq!(cfg.fps_cap, 90);
}

#[test]
fn modern_enables_reflections_unless_explicitly_overridden() {
    let path = PathBuf::from("options.toml");
    let resolve = |args: &[&str]| {
        let file = GameConfig::decode(&path, "profile = 'modern'\nreflective_water = false").unwrap();
        GameConfig::resolve(Cli::try_parse_from(args).unwrap(), file, path.clone())
    };
    assert!(resolve(&["openmm"]).uses_reflective_water());
    let cfg = resolve(&["openmm", "--reflective-water", "false"]);
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(!cfg.uses_reflective_water());
}

#[test]
fn classic_water_takes_priority_over_file_and_cli_opt_in() {
    for args in [vec!["openmm"], vec!["openmm", "--reflective-water"]] {
        let path = PathBuf::from("options.toml");
        let file = GameConfig::decode(&path, "profile = 'classic'\nreflective_water = true").unwrap();
        let mut cfg = GameConfig::resolve(Cli::try_parse_from(args).unwrap(), file, path);
        assert_eq!(cfg.profile, Profile::Classic);
        assert!(!cfg.uses_reflective_water());
        cfg.apply_profile(Profile::Modern);
        assert!(cfg.uses_reflective_water());
        cfg.apply_profile(Profile::Classic);
        assert!(!cfg.uses_reflective_water());
        cfg.apply_profile(Profile::Custom);
        assert!(cfg.uses_reflective_water());
    }
}

#[test]
fn welcome_only_precedes_normal_startup_and_can_be_reopened() {
    let path = std::env::temp_dir().join(format!("openmm-welcome-{}.toml", std::process::id()));
    let resolve = |args: &[&str]| {
        let cli = Cli::try_parse_from(std::iter::once("openmm").chain(args.iter().copied())).unwrap();
        GameConfig::resolve(cli, ConfigFile::default(), path.clone()).welcome
    };
    assert_eq!(resolve(&[]), Some(Profile::Custom));
    assert_eq!(resolve(&["--welcome", "false"]), None);
    assert_eq!(resolve(&["--profile", "modern"]), None);
    assert_eq!(resolve(&["--welcome", "true", "--map", "oute3"]), None);
    assert_eq!(resolve(&["--save", "autosave"]), None);
    let marker = path.with_added_extension("ran-once");
    std::fs::write(&marker, "").unwrap();
    assert_eq!(resolve(&[]), None);
    assert_eq!(resolve(&["--welcome", "true"]), Some(Profile::Custom));
    std::fs::remove_file(marker).unwrap();
}

#[test]
fn customizing_one_modern_setting_preserves_the_rest_after_restart() {
    let path = std::env::temp_dir().join(format!("openmm-custom-{}.yaml", std::process::id()));
    let input = "profile: modern\nmap: d01\nopen_world: true\nmodern_hud: true\n";
    std::fs::write(&path, input).unwrap();
    let load = |text| {
        GameConfig::resolve(
            Cli::try_parse_from(["openmm"]).unwrap(),
            GameConfig::decode(&path, text).unwrap(),
            path.clone(),
        )
    };
    let cfg = load(input);
    let mut draft = cfg.clone();
    draft.profile = Profile::Custom;
    draft.shadows = false;
    draft.map = None;
    cfg.save_choices(&mut draft).unwrap();
    let restored = load(&std::fs::read_to_string(&path).unwrap());
    assert_eq!(restored.profile, Profile::Custom);
    assert_eq!(restored.input.profile, Profile::Modern);
    assert!(!restored.shadows && restored.visible_sun);
    assert!(restored.streaming() && restored.use_modern_hud());
    assert_eq!(restored.weather, WeatherStyle::Enhanced);
    assert_eq!(restored.map, None);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn welcome_saves_only_chosen_preferences_in_both_formats() {
    for (ext, input) in [
        ("toml", "# keep this comment\nfps_cap = 90\nextra = 'keep'\n"),
        ("yaml", "fps_cap: 90\nextra: keep\n"),
    ] {
        let path = std::env::temp_dir().join(format!("openmm-choice-{}.{ext}", std::process::id()));
        std::fs::write(&path, input).unwrap();
        let cli = Cli::try_parse_from(["openmm", "--fps-cap", "0"]).unwrap();
        let cfg = GameConfig::resolve(cli, GameConfig::decode(&path, input).unwrap(), path.clone());
        assert_eq!(cfg.fps_cap, 0);
        let mut draft = cfg.clone();
        use bevy::prelude::{GamepadButton, KeyCode};
        use input::Action;
        assert_eq!(cfg.input.profile, Profile::Classic);
        draft.input.select(Profile::Modern);
        draft.input.bind(Action::Attack, Some(KeyCode::KeyE), None);
        draft.input.bind(Action::Cast, None, Some(GamepadButton::West));
        draft.input.select(Profile::Classic);
        assert_eq!(draft.input.keys(Action::Attack), &[KeyCode::KeyA]);
        draft.input.select(Profile::Custom);
        assert_eq!(draft.input.keys(Action::Forward), &[KeyCode::KeyW]);
        assert_eq!(draft.input.keys(Action::Attack), &[KeyCode::KeyE]);
        assert!(draft.input.keys(Action::Cast).is_empty());
        assert_eq!(draft.input.buttons(Action::Cast), &[GamepadButton::West]);
        assert!(draft.input.buttons(Action::Search).is_empty());
        draft.profile = Profile::Modern;
        draft.console = false;
        draft.reflective_water = true;
        draft.mouse_look = false;
        draft.width = 1366;
        draft.sfx_volume = 0.3;
        draft.window_mode = "windowed".into();
        draft.mouse_sensitivity_y = -1.5;
        draft.always_run = false;
        draft.crosshair = false;
        draft.debug_play_area = true;
        draft.open_world = true;
        cfg.save_choices(&mut draft).unwrap();
        let contents = std::fs::read_to_string(&path).unwrap();
        let file = GameConfig::decode(&path, &contents).unwrap();
        assert_eq!(file.input.as_ref(), Some(&draft.input));
        assert_eq!(file.profile, Some(Profile::Modern));
        assert_eq!(file.console, Some(false));
        assert_eq!(file.debug_play_area, Some(true));
        assert_eq!(file.open_world, Some(true));
        assert_eq!(file.debug, None);
        assert_eq!(file.mouse_look, Some(false));
        assert_eq!(file.width, Some(1366));
        assert_eq!(file.sfx_volume, Some(0.3));
        assert!(!contents.contains("0.3000000"));
        assert_eq!(file.window_mode.as_deref(), Some("windowed"));
        assert_eq!(file.mouse_sensitivity_y, Some(-1.5));
        assert_eq!(file.crosshair, Some(false));
        assert_eq!(file.always_run, Some(false));
        assert_eq!(file.reflective_water, Some(true));
        assert_eq!(file.fps_cap, Some(90));
        assert!(contents.contains("extra"));
        if ext == "toml" {
            assert!(contents.contains("# keep this comment"));
        }
        std::fs::write(&path, "[broken").unwrap();
        assert!(cfg.save_choices(&mut draft).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[broken");
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn debug_map_bounds_are_independent_of_the_hud() {
    let path = std::path::PathBuf::from("openmm.toml");
    let resolve = |args: &[&str]| {
        let file = GameConfig::decode(&path, "debug = true").unwrap();
        GameConfig::resolve(Cli::try_parse_from(args).unwrap(), file, path.clone())
    };
    let hud = resolve(&["openmm"]);
    assert!(hud.debug && !hud.debug_play_area);
    let bounds = resolve(&["openmm", "--debug", "false", "--debug-play-area", "true"]);
    assert!(!bounds.debug && bounds.debug_play_area);
}

#[test]
fn modern_hud_requires_opt_in_and_respects_cli_override() {
    let resolve = |settings: &str, args: &[&str]| {
        let path = PathBuf::from("settings.toml");
        let file = GameConfig::decode(&path, settings).unwrap();
        GameConfig::resolve(Cli::try_parse_from(args).unwrap(), file, path).use_modern_hud()
    };
    let modern = "profile = 'modern'";
    let enabled = "profile = 'modern'\nmodern_hud = true";
    assert!(!resolve(modern, &["openmm"]));
    assert!(!resolve("", &["openmm", "--profile", "modern"]));
    assert!(resolve(modern, &["openmm", "--modern-hud"]));
    let custom = "profile = 'custom'\nmodern_hud = true";
    assert!(!resolve(custom, &["openmm", "--profile", "modern"]));
    assert!(resolve(custom, &["openmm", "--profile", "modern", "--modern-hud"]));
    assert!(resolve(enabled, &["openmm"]));
    assert!(!resolve(enabled, &["openmm", "--modern-hud", "false"]));
}

#[test]
fn open_world_is_opt_in_and_cli_wins() {
    let path = PathBuf::from("settings.toml");
    let file = GameConfig::decode(&path, "profile = 'modern'\npreload_outdoors = true").unwrap();
    let cli = Cli::try_parse_from(["openmm", "--open-world", "false"]).unwrap();
    assert!(!GameConfig::resolve(cli, file, path).open_world);
    assert_eq!(
        Cli::try_parse_from(["openmm", "--preload-outdoors"])
            .unwrap()
            .open_world,
        Some(true)
    );
    assert_eq!(
        Cli::try_parse_from(["openmm", "--open-world"]).unwrap().open_world,
        Some(true)
    );
    assert!(!GameConfig::default().open_world);
}

#[test]
fn outdoor_streaming_keeps_opt_in_except_in_classic() {
    let mut cfg = GameConfig::default();
    cfg.open_world = true;
    for profile in [Profile::Classic, Profile::Modern, Profile::Custom] {
        cfg.apply_profile(profile);
        assert_eq!(cfg.streaming(), profile != Profile::Classic);
    }
}

#[test]
fn game_selection_keeps_mm6_map_defaults_out_of_other_campaigns() {
    let path = PathBuf::from("options.toml");
    let resolve = |args: &[&str]| {
        let file = GameConfig::decode(&path, "map = 'oute3'\npath_mm7 = 'seven'\npath_mm8 = 'eight'").unwrap();
        GameConfig::resolve(Cli::try_parse_from(args).unwrap(), file, path.clone())
    };
    let default = resolve(&["openmm"]);
    assert_eq!(default.game, Game::Mm6);
    assert_eq!(default.map.as_deref(), Some("oute3"));
    let seven = resolve(&["openmm", "--game", "7"]);
    assert_eq!(seven.game, Game::Mm7);
    assert_eq!(seven.path_mm7, "seven");
    assert_eq!(seven.map, None);
    let eight = resolve(&["openmm", "--game", "mm8", "--map", "out02"]);
    assert_eq!(eight.game, Game::Mm8);
    assert_eq!(eight.path_mm8, "eight");
    assert_eq!(eight.map.as_deref(), Some("out02"));
    assert!(Cli::try_parse_from(["openmm", "--game", "9"]).is_err());
}

/// Default base tick rate for gameplay systems (Hz).
pub(crate) const DEFAULT_GAME_TICK_RATE: f64 = 30.0;

/// Default distance threshold for "close" actors (Bevy units).
pub(crate) const DEFAULT_CLOSE_RANGE: f32 = 2000.0;

/// Default distance threshold for "medium" actors (Bevy units).
pub(crate) const DEFAULT_MEDIUM_RANGE: f32 = 5000.0;

#[test]
fn saved_custom_survives_presets_restart_and_cancel() {
    for (ext, input) in [("toml", "profile = 'modern'\n"), ("yaml", "profile: modern\n")] {
        let path = std::env::temp_dir().join(format!("openmm-presets-{}.{ext}", std::process::id()));
        std::fs::write(&path, input).unwrap();
        let load = |args: &[&str]| {
            GameConfig::resolve(
                Cli::try_parse_from(args).unwrap(),
                GameConfig::decode(&path, &std::fs::read_to_string(&path).unwrap()).unwrap(),
                path.clone(),
            )
        };
        let mut live = load(&["openmm"]);
        let mut custom = live.clone();
        custom.apply_profile(Profile::Custom);
        custom.shadows = false;
        custom.reflective_water = false;
        custom.crosshair = false;
        custom.open_world = true;
        custom.modern_hud = true;
        custom.sfx_volume = 0.25;
        custom.weather = WeatherStyle::Classic;
        live.save_choices(&mut custom).unwrap();
        live = load(&["openmm", "--fps-cap", "75"]);
        for profile in [Profile::Classic, Profile::Modern] {
            let mut preset = live.clone();
            preset.apply_profile(profile);
            preset.crosshair = true;
            preset.open_world = false;
            preset.modern_hud = false;
            preset.sfx_volume = 0.8;
            live.save_choices(&mut preset).unwrap();
            let saved = std::fs::read_to_string(&path).unwrap();
            live = load(&["openmm"]);
            assert_eq!(live.profile, profile);
            assert_eq!(live.uses_reflective_water(), profile == Profile::Modern);
            let cli = load(&["openmm", "--profile", "custom", "--fps-cap", "75"]);
            assert!(cli.streaming() && cli.use_modern_hud());
            assert_eq!(cli.sfx_volume, 0.25);
            assert_eq!(cli.fps_cap, 75);
            for mut draft in [preset, live.clone()] {
                draft.select_custom();
                assert!(draft.streaming() && draft.use_modern_hud());
                assert!(!draft.shadows && !draft.crosshair && !draft.uses_reflective_water());
                assert_eq!(draft.weather, WeatherStyle::Classic);
                assert_eq!(draft.sfx_volume, 0.25);
                assert_eq!(draft.fps_cap, GameConfig::default().fps_cap);
            }
            assert_eq!(std::fs::read_to_string(&path).unwrap(), saved);
        }
        let mut edited = live.clone();
        edited.select_custom();
        edited.shadows = true;
        live.save_choices(&mut edited).unwrap();
        let reopened = load(&["openmm"]);
        assert!(reopened.shadows && reopened.streaming());
        assert_eq!(reopened.profile, Profile::Custom);
        std::fs::remove_file(path).unwrap();
    }
}
