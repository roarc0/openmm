//! Typed access to the persisted options. Startup arguments stay out of the draft editor.

use super::{GameConfig, Profile};
use crate::system::config::WeatherStyle;

pub(super) enum Kind {
    Toggle,
    Select(&'static [&'static str]),
    Number(f64, f64, f64),
    Text,
}
use Kind::*;

pub(super) struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub get: fn(&GameConfig) -> String,
    set: fn(&mut GameConfig, &str) -> Option<()>,
}
macro_rules! field {
    ($name:ident, $label:literal, $kind:expr) => {
        Field {
            key: stringify!($name),
            label: $label,
            kind: $kind,
            get: |c| c.$name.to_string(),
            set: |c, s| {
                c.$name = s.parse().ok()?;
                Some(())
            },
        }
    };
}
const FILTER: Kind = Select(&["nearest", "linear"]);
const UNIT: Kind = Number(0., 1., 0.05);
use crate::system::config::input::StickAxis;

const AXIS_NAMES: &[&str] = &["Left X", "Left Y", "Right X", "Right Y", "Off"];
const AXIS_VALUES: [StickAxis; 5] = [
    StickAxis::LeftX,
    StickAxis::LeftY,
    StickAxis::RightX,
    StickAxis::RightY,
    StickAxis::Off,
];

const fn axis<const I: usize>(key: &'static str, label: &'static str) -> Field {
    Field {
        key,
        label,
        kind: Select(AXIS_NAMES),
        get: |cfg| AXIS_NAMES[AXIS_VALUES.iter().position(|v| *v == cfg.input.axes[I]).unwrap()].into(),
        set: |cfg, value| {
            let axis = AXIS_VALUES[AXIS_NAMES.iter().position(|v| *v == value)?];
            // Swap axes to keep a single stick motion from firing two actions.
            if axis != StickAxis::Off
                && let Some(other) = cfg.input.axes.iter().position(|v| *v == axis)
            {
                cfg.input.axes[other] = cfg.input.axes[I];
            }
            cfg.input.axes[I] = axis;
            Some(())
        },
    }
}

pub(super) const AXES: &[Field] = &[
    axis::<0>("stick_strafe", "Stick strafe"),
    axis::<1>("stick_move", "Stick forward / back"),
    axis::<2>("stick_turn", "Stick turn"),
    axis::<3>("stick_pitch", "Stick look up / down"),
];

pub(super) const SECTIONS: &[(&str, &[Field])] = &[
    (
        "Display",
        &[
            field!(
                window_mode,
                "Window mode",
                Select(&["windowed", "borderless", "fullscreen"])
            ),
            field!(width, "Width", Number(640., 16384., 80.)),
            field!(height, "Height", Number(480., 16384., 45.)),
            field!(aspect_ratio, "Aspect ratio", Text),
            field!(vsync, "VSync", Select(&["auto", "fast", "off"])),
            field!(fps_cap, "FPS limit (0 = off)", Number(0., 1000., 10.)),
            field!(render_scale, "Render scale", Number(0.1, 1., 0.1)),
            field!(
                antialiasing,
                "Anti-aliasing",
                Select(&["off", "msaa2", "msaa4", "msaa8", "fxaa", "smaa", "taa"])
            ),
            field!(hud_filtering, "HUD filtering", FILTER),
            field!(terrain_filtering, "Terrain filtering", FILTER),
            field!(models_filtering, "Model filtering", FILTER),
            field!(occlusion_culling, "GPU occlusion culling", Toggle),
        ],
    ),
    (
        "Input",
        &[
            Field {
                key: "input",
                label: "Input profile",
                kind: Select(&["Classic", "Modern", "Custom"]),
                get: |c| format!("{:?}", c.input.profile),
                set: |c, s| {
                    c.input.select(<Profile as clap::ValueEnum>::from_str(s, true).ok()?);
                    Some(())
                },
            },
            field!(mouse_look, "Mouse look", Toggle),
            field!(mouse_sensitivity_x, "Sensitivity X", Number(-20., 20., 0.1)),
            field!(mouse_sensitivity_y, "Sensitivity Y", Number(-20., 20., 0.1)),
            field!(turn_speed, "Turn speed", Number(1., 2000., 5.)),
            field!(crosshair, "Crosshair", Toggle),
            field!(movement_speed, "Movement speed (×)", Number(0.1, 8., 0.05)),
            field!(always_run, "Always run", Toggle),
            field!(always_strafe, "Always strafe", Toggle),
            field!(capslock_toggle_mouse_look, "Enable mouse look shortcut", Toggle),
            field!(mouse_look_fly, "Look to fly (inactive)", Toggle),
            field!(mouse_wheel_fly, "Wheel flight (inactive)", Toggle),
        ],
    ),
    (
        "World",
        &[
            field!(modern_hud, "Compact HUD (experimental)", Toggle),
            field!(open_world, "Open world", Toggle),
            Field {
                key: "weather",
                label: "Weather style",
                kind: Select(&["classic", "enhanced"]),
                get: |c| format!("{:?}", c.weather).to_lowercase(),
                set: |c, s| {
                    c.weather = <WeatherStyle as clap::ValueEnum>::from_str(s, true).ok()?;
                    Some(())
                },
            },
            field!(reflective_water, "Reflective water", Toggle),
            field!(draw_distance, "Draw distance", Number(1., 200000., 1000.)),
            field!(fog_start, "Fog start", Number(0., 200000., 500.)),
            field!(fog_end, "Fog end", Number(1., 200000., 500.)),
            field!(close_actor_range, "Near actors", Number(0., 200000., 250.)),
            field!(medium_actor_range, "Medium actors", Number(0., 200000., 250.)),
            field!(game_tick_rate, "Ticks per second", Number(1., 240., 1.)),
        ],
    ),
    (
        "Lighting",
        &[
            field!(lighting, "Lighting", Select(GameConfig::LIGHTING_MODES)),
            field!(visible_sun, "Visible sun", Toggle),
            field!(flicker, "Torch flicker", Toggle),
            field!(torch_shadows, "Torch shadows", Toggle),
            field!(dungeon_shafts, "Dungeon shafts (needs torch shadows)", Toggle),
            field!(shadows, "Sun shadows", Toggle),
            field!(actor_shadows, "Actor shadows", Toggle),
            field!(billboard_shadows, "Sprite shadows", Toggle),
            field!(exposure, "Exposure", Number(-20., 20., 0.1)),
            field!(tonemapping, "Tone mapping", Select(GameConfig::TONE_MAPPERS)),
        ],
    ),
    (
        "Effects",
        &[
            field!(bloom, "Bloom", Toggle),
            field!(bloom_intensity, "Bloom intensity", Number(0., 1., 0.01)),
            field!(ssao, "Ambient occlusion", Toggle),
            field!(ssao_radius, "Occlusion radius", Number(0.1, 1024., 2.)),
            field!(contact_shadows, "Contact shadows (experimental)", Toggle),
            field!(light_shafts, "Sun shafts", Toggle),
            field!(scorch_marks, "Scorch marks", Toggle),
            field!(sharpening, "Sharpening (0 = off)", UNIT),
            field!(vignette, "Vignette (0 = off)", UNIT),
            field!(chromatic_aberration, "Color fringes (0 = off)", UNIT),
            field!(auto_exposure, "Auto exposure", Toggle),
            field!(depth_of_field, "Depth of field", Toggle),
            field!(depth_of_field_distance, "Focus distance", Number(300., 20000., 100.)),
            field!(depth_of_field_aperture, "Aperture", Number(1.4, 22., 0.1)),
            field!(motion_blur, "Motion blur", Toggle),
        ],
    ),
    (
        "Audio",
        &[
            field!(music_volume, "Music volume", UNIT),
            field!(sfx_volume, "Effects volume", UNIT),
        ],
    ),
    (
        "Startup",
        &[
            field!(skip_logo, "Skip logos", Toggle),
            field!(skip_intro, "Skip intro", Toggle),
            field!(path_mm6, "MM6 folder", Text),
            field!(path_mm7, "MM7 folder", Text),
            field!(path_mm8, "MM8 folder", Text),
            Field {
                key: "map",
                label: "Start map",
                kind: Text,
                get: |c| c.map.clone().unwrap_or_default(),
                set: |c, s| {
                    c.map = (!s.is_empty()).then(|| s.to_owned());
                    Some(())
                },
            },
        ],
    ),
    (
        "Developer",
        &[
            field!(console, "Console", Toggle),
            field!(debug, "Debug HUD", Toggle),
            field!(debug_play_area, "Map boundaries", Toggle),
            field!(wireframe, "Wireframe", Toggle),
            field!(
                log_level,
                "Log level",
                Select(&["error", "warn", "info", "debug", "trace"])
            ),
            field!(world_inspector, "World inspector", Toggle),
            Field {
                key: "time_scale",
                label: "Game clock speed (this session)",
                // MM6 days last 48 real minutes, so 48x runs one in a minute.
                kind: Select(&["1x", "2x", "4x", "8x", "16x", "24x", "48x"]),
                get: |c| format!("{}x", c.time_scale),
                set: |c, s| {
                    let speed = s.trim_end_matches('x').parse::<f32>().ok()?;
                    c.time_scale = (speed.is_finite() && speed >= 0.).then_some(speed)?;
                    Some(())
                },
            },
        ],
    ),
];

/// Classic ignores these options. They read as off until the profile changes.
const OFF_IN_CLASSIC: &[&str] = &["open_world", "modern_hud", "reflective_water"];

impl Field {
    /// The value in effect, which Classic forces off for some options.
    pub fn shown(&self, cfg: &GameConfig) -> String {
        if cfg.profile == Profile::Classic && OFF_IN_CLASSIC.contains(&self.key) {
            "false".into()
        } else {
            (self.get)(cfg)
        }
    }

    pub fn edit(&self, cfg: &mut GameConfig, typed: Option<&str>, step: i32) -> Option<()> {
        let old = self.shown(cfg);
        let value = match self.kind {
            Toggle => (old != "true").to_string(),
            Select(options) => {
                let current = options.iter().position(|v| *v == old).unwrap_or_default() as i32;
                options[(current + step).rem_euclid(options.len() as i32) as usize].to_string()
            }
            Number(min, max, delta) => {
                let n = if let Some(s) = typed {
                    s.parse::<f64>().ok()?
                } else {
                    ((old.parse::<f64>().ok()? + delta * f64::from(step)) * 10000.).round() / 10000.
                };
                if !n.is_finite() || !(min..=max).contains(&n) {
                    return None;
                }
                n.to_string()
            }
            // Keep partial edits. The sheet applies them once paths and ratio validate.
            Text => typed?.to_string(),
        };
        // Editing a Classic-only-off option leaves Classic. The others stay off as they were.
        if cfg.profile == Profile::Classic
            && (OFF_IN_CLASSIC.contains(&self.key) || (self.key == "movement_speed" && old != value))
        {
            for key in OFF_IN_CLASSIC {
                if let Some(field) = fields().find(|f| f.key == *key) {
                    (field.set)(cfg, "false")?;
                }
            }
            cfg.profile = Profile::Custom;
        }
        (self.set)(cfg, &value)?;
        if old != value && GameConfig::controlled_by_profile(self.key) {
            cfg.profile = Profile::Custom;
        }
        Some(())
    }
}

/// Game folders identify the installation, so Reset keeps them.
const KEPT_ON_RESET: &[&str] = &["path_mm6", "path_mm7", "path_mm8"];

fn fields() -> impl Iterator<Item = &'static Field> {
    SECTIONS.iter().flat_map(|(_, fields)| *fields)
}

/// True when the profile and every option shown on the sheet match.
pub(super) fn same(a: &GameConfig, b: &GameConfig) -> bool {
    a.input == b.input
        && a.profile == b.profile
        && a.custom_profile == b.custom_profile
        && fields().all(|f| (f.get)(a) == (f.get)(b))
}

/// The Classic preset over the defaults, with the game folders kept.
pub(super) fn reset(cfg: &mut GameConfig) {
    let defaults = reset_defaults();
    cfg.profile = defaults.profile;
    cfg.input = defaults.input.clone();
    for field in fields().filter(|f| !KEPT_ON_RESET.contains(&f.key)) {
        (field.set)(cfg, &(field.get)(&defaults));
    }
}

fn reset_defaults() -> GameConfig {
    let mut defaults = GameConfig::default();
    defaults.apply_profile(Profile::Classic);
    defaults
}

/// Console commands apply immediately. Carry their changes into the draft so
/// applying another setting cannot revert them or persist unrelated live overrides.
pub(super) fn sync_command(draft: &mut GameConfig, before: &GameConfig, live: &GameConfig) {
    draft.weather_override = live.weather_override;
    if before.profile != live.profile {
        draft.profile = live.profile;
    }
    for field in fields() {
        let value = (field.get)(live);
        if (field.get)(before) != value {
            (field.set)(draft, &value);
        }
    }
}

#[test]
fn weather_style_never_selects_a_condition() {
    let field = SECTIONS
        .iter()
        .flat_map(|(_, fields)| *fields)
        .find(|f| f.key == "weather")
        .unwrap();
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Classic);
    cfg.weather_override = Some(crate::system::config::WeatherCondition::Fog);
    for expected in [WeatherStyle::Enhanced, WeatherStyle::Classic] {
        field.edit(&mut cfg, None, 1).unwrap();
        assert_eq!(cfg.weather, expected);
        assert_eq!(cfg.weather_override, Some(crate::system::config::WeatherCondition::Fog));
    }
    for condition in ["clear", "overcast", "fog", "auto"] {
        assert!((field.set)(&mut cfg, condition).is_none());
    }
}

#[test]
fn command_changes_survive_an_unrelated_draft_edit() {
    let before = GameConfig::default();
    let mut draft = before.clone();
    draft.crosshair = !before.crosshair;
    let mut live = before.clone();
    live.fps_cap = 123;
    sync_command(&mut draft, &before, &live);
    assert_eq!(draft.fps_cap, 123);
    assert_ne!(draft.crosshair, before.crosshair);
}

#[test]
fn catalog_matches_serialized_settings() {
    let cfg = GameConfig::default();
    let mut keys = toml::Table::try_from(&cfg).unwrap();
    keys.insert("map".into(), "".into());
    // Offered for the running session, never written to the file.
    assert!(keys.insert("time_scale".into(), "".into()).is_none());
    keys.remove("profile");
    keys.remove("custom_profile");
    // A comparison switch for openmm.toml and the console, not a player choice.
    keys.remove("fixed_sun");
    for (_, fields) in SECTIONS {
        for f in *fields {
            assert!(keys.remove(f.key).is_some(), "{}", f.key);
            let mut draft = cfg.clone();
            draft.profile = Profile::Modern;
            let current = (f.get)(&cfg);
            assert!(f.edit(&mut draft, Some(&current), 1).is_some(), "{}", f.key);
        }
    }
    assert!(keys.is_empty(), "{keys:?}");
}

#[test]
fn typed_options_reject_bad_input_and_can_remove_start_map() {
    let mut draft = GameConfig::default();
    let find = |key: &str| {
        SECTIONS
            .iter()
            .flat_map(|(_, fields)| *fields)
            .find(|f| f.key == key)
            .unwrap()
    };
    for (key, value) in [
        ("width", "0"),
        ("width", "2.5"),
        ("sfx_volume", "NaN"),
        ("game_tick_rate", "0"),
    ] {
        assert!(find(key).edit(&mut draft, Some(value), 0).is_none());
    }
    find("map").edit(&mut draft, Some("d01"), 0).unwrap();
    assert_eq!(draft.map.as_deref(), Some("d01"));
    find("map").edit(&mut draft, Some(""), 0).unwrap();
    assert_eq!(draft.map, None);
}

#[test]
fn movement_preset_keeps_combat_and_clock_independent() {
    let field = fields().find(|f| f.key == "movement_speed").unwrap();
    let mut cfg = GameConfig::default();
    let clocks = (cfg.time_scale, cfg.game_tick_rate);
    cfg.apply_profile(Profile::Modern);
    assert_eq!(cfg.movement_speed, 1.25);
    field.edit(&mut cfg, None, 1).unwrap();
    assert_eq!(cfg.movement_speed, 1.30);
    for value in ["0.1", "1.37", "8"] {
        field.edit(&mut cfg, Some(value), 0).unwrap();
        assert_eq!(field.shown(&cfg), value);
        assert_eq!(cfg.profile, Profile::Modern);
    }
    cfg.apply_profile(Profile::Classic);
    for invalid in ["0", "8.01", "NaN"] {
        assert!(field.edit(&mut cfg, Some(invalid), 0).is_none());
        assert_eq!(cfg.profile, Profile::Classic);
        assert_eq!(cfg.movement_speed, 1.);
    }
    field.edit(&mut cfg, Some("1.37"), 0).unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert_eq!(cfg.movement_speed, 1.37);
    assert_eq!((cfg.time_scale, cfg.game_tick_rate), clocks);
}

#[test]
fn clock_speed_steps_from_normal_to_a_day_per_minute_and_reset_restores_it() {
    use openmm_data::utils::time::{MINS_PER_DAY, TICKS_PER_MINUTE, TICKS_PER_REAL_SECOND};
    let field = fields().find(|f| f.key == "time_scale").unwrap();
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Classic);
    assert_eq!(field.shown(&cfg), "1x");
    field.edit(&mut cfg, None, -1).unwrap();
    assert_eq!(field.shown(&cfg), "48x");
    let day = MINS_PER_DAY as f32 * TICKS_PER_MINUTE as f32 / TICKS_PER_REAL_SECOND as f32;
    assert_eq!(day / cfg.time_scale, 60.);
    // A development aid keeps the chosen profile.
    assert_eq!(cfg.profile, Profile::Classic);
    reset(&mut cfg);
    assert_eq!(cfg.time_scale, 1.);
}

#[test]
fn optional_effects_belong_to_presets_except_culling() {
    let mut cfg = GameConfig::default();
    for (key, managed) in [
        ("antialiasing", true),
        ("ssao", true),
        ("bloom_intensity", true),
        ("depth_of_field", true),
        ("motion_blur", true),
        ("light_shafts", true),
        ("torch_shadows", true),
        ("dungeon_shafts", true),
        ("scorch_marks", true),
        ("contact_shadows", true),
        ("sharpening", true),
        ("vignette", true),
        ("chromatic_aberration", true),
        ("auto_exposure", true),
        ("occlusion_culling", false),
    ] {
        cfg.apply_profile(Profile::Modern);
        let before = cfg.occlusion_culling;
        fields()
            .find(|f| f.key == key)
            .unwrap()
            .edit(&mut cfg, None, 1)
            .unwrap();
        assert_eq!(cfg.profile == Profile::Custom, managed, "{key}");
        assert_eq!(cfg.occlusion_culling != before, !managed, "{key}");
    }
    cfg.apply_profile(Profile::Classic);
    assert!(!cfg.torch_shadows && !cfg.dungeon_shafts);
    assert!(!cfg.light_shafts && !cfg.scorch_marks);
    cfg.apply_profile(Profile::Modern);
    assert!(cfg.torch_shadows && cfg.dungeon_shafts);
    assert!(cfg.light_shafts && cfg.scorch_marks && !cfg.contact_shadows);
    assert_eq!((cfg.sharpening, cfg.vignette, cfg.chromatic_aberration), (0., 0., 0.));
}

#[test]
fn tuning_modern_keeps_world_options_editable() {
    let mut cfg = GameConfig::default();
    let toggle = |cfg: &mut GameConfig, key| {
        SECTIONS
            .iter()
            .flat_map(|(_, fields)| *fields)
            .find(|f| f.key == key)
            .unwrap()
            .edit(cfg, None, 1)
    };
    cfg.apply_profile(Profile::Modern);
    toggle(&mut cfg, "open_world").unwrap();
    toggle(&mut cfg, "modern_hud").unwrap();
    toggle(&mut cfg, "shadows").unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(cfg.streaming() && cfg.use_modern_hud());
    for key in ["modern_hud", "open_world", "reflective_water"] {
        toggle(&mut cfg, key).unwrap();
    }
    assert!(!cfg.streaming() && !cfg.use_modern_hud());
    cfg.apply_profile(Profile::Classic);
    toggle(&mut cfg, "open_world").unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(cfg.streaming());
}

#[test]
fn disabling_modern_reflections_selects_custom() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    assert!(cfg.uses_reflective_water());
    fields()
        .find(|f| f.key == "reflective_water")
        .unwrap()
        .edit(&mut cfg, None, 1)
        .unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(!cfg.uses_reflective_water());
}

#[test]
fn editing_an_option_classic_ignores_switches_to_custom() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Classic);
    cfg.modern_hud = true;
    cfg.open_world = true;
    let field = |key| fields().find(|f| f.key == key).unwrap();
    assert_eq!(field("modern_hud").shown(&cfg), "false");
    field("reflective_water").edit(&mut cfg, None, 1).unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert!(cfg.uses_reflective_water());
    // Hidden values stay off, as Classic showed them.
    assert!(!cfg.use_modern_hud() && !cfg.streaming());
    assert_eq!(field("modern_hud").shown(&cfg), "false");
}

#[test]
fn reset_restores_classic_defaults_except_game_folders() {
    let defaults = reset_defaults();
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    cfg.fps_cap = 144;
    cfg.actor_shadows = !defaults.actor_shadows;
    cfg.map = Some("d01".into());
    cfg.path_mm6 = "/games/mm6".into();
    cfg.path_mm7 = "/games/mm7".into();
    reset(&mut cfg);
    assert_eq!(cfg.profile, Profile::Classic);
    assert_eq!(cfg.path_mm6, "/games/mm6");
    assert_eq!(cfg.path_mm7, "/games/mm7");
    for field in fields().filter(|f| !KEPT_ON_RESET.contains(&f.key)) {
        assert_eq!((field.get)(&cfg), (field.get)(&defaults), "{}", field.key);
    }
    cfg.path_mm6 = defaults.path_mm6.clone();
    cfg.path_mm7 = defaults.path_mm7.clone();
    cfg.custom_profile = None;
    assert!(same(&cfg, &defaults));
}

#[test]
fn presets_choose_their_tone_mapping_and_editing_it_leaves_the_preset() {
    use bevy::core_pipeline::tonemapping::Tonemapping;
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    assert_eq!(
        crate::shared::engine::camera_tonemapping(&cfg),
        Tonemapping::TonyMcMapface
    );
    cfg.apply_profile(Profile::Classic);
    assert_eq!(crate::shared::engine::camera_tonemapping(&cfg), Tonemapping::Linear);
    let field = fields().find(|f| f.key == "tonemapping").unwrap();
    field.edit(&mut cfg, None, 1).unwrap();
    assert_eq!(cfg.profile, Profile::Custom);
    assert_eq!(crate::shared::engine::camera_tonemapping(&cfg), Tonemapping::Reinhard);
}

#[test]
fn custom_stick_swap_keeps_presets_intact() {
    use bevy::math::Vec2;
    let mut cfg = GameConfig::default();
    cfg.input.select(Profile::Custom);
    AXES[0].edit(&mut cfg, None, 2).unwrap();
    let read = |cfg: &GameConfig| cfg.input.sticks(Vec2::X, Vec2::NEG_X);
    assert_eq!(read(&cfg), [-1., 0., 1., 0.]);
    cfg.input.select(Profile::Classic);
    assert_eq!(read(&cfg), [1., 0., -1., 0.]);
    cfg.input.select(Profile::Custom);
    assert_eq!(read(&cfg), [-1., 0., 1., 0.]);
}
