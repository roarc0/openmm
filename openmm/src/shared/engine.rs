use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::render::{
    RenderPlugin,
    settings::{MemoryHints, WgpuSettings},
};
use bevy::window::{PresentMode, Window, WindowMode, WindowResolution};
use bevy_framepace::{FramepacePlugin, FramepaceSettings, FrametimeLimit, Limiter};
use std::time::Duration;

use crate::APP_NAME;
use crate::system::config::GameConfig;
use crate::system::log::{log_level, log_level_name};

/// Presentation and frame pacing are independent, including after live edits.
pub fn present_mode(cfg: &GameConfig) -> PresentMode {
    match cfg.vsync.as_str() {
        "fast" => PresentMode::Mailbox,
        "off" => PresentMode::Immediate,
        _ => PresentMode::AutoVsync,
    }
}

#[test]
fn disabling_the_frame_limiter_preserves_the_requested_vsync() {
    let mut cfg = GameConfig::default();
    cfg.fps_cap = 0;
    assert!(matches!(limiter_from_cap(cfg.fps_cap), Limiter::Off));
    assert_eq!(present_mode(&cfg), PresentMode::AutoVsync);
    cfg.vsync = "off".into();
    assert_eq!(present_mode(&cfg), PresentMode::Immediate);
}

/// Converts an `fps_cap` config value into the framepace limiter strategy.
/// 0 disables limiting entirely.
fn limiter_from_cap(fps_cap: u32) -> Limiter {
    if fps_cap == 0 {
        Limiter::Off
    } else {
        Limiter::Manual(Duration::from_secs_f64(1.0 / fps_cap as f64))
    }
}

/// Syncs `FramepaceSettings` when `GameConfig::fps_cap` is mutated at runtime
/// (e.g. from the developer console). Tracks the previous cap so unrelated
/// config changes (volume, vsync, …) don't touch the framepace resource and
/// trigger downstream change-detection on its proxy.
fn sync_framepace_settings(
    cfg: Res<GameConfig>,
    mut settings: ResMut<FramepaceSettings>,
    limit: Res<FrametimeLimit>,
    mut last_cap: Local<Option<u32>>,
    mut log_timer: Local<f32>,
    time: Res<Time>,
) {
    // Log framepace diagnostics periodically.
    *log_timer -= time.delta_secs();
    if *log_timer <= 0.0 {
        *log_timer = 10.0;
        let current_limit = limit.0.try_lock().map(|l| format!("{l:?}")).unwrap_or("locked".into());
        let fps = 1.0 / time.delta_secs().max(0.0001);
        debug!(
            "Framepace: limiter={}, limit={current_limit}, actual_fps={fps:.0}",
            settings.limiter
        );
    }

    if *last_cap == Some(cfg.fps_cap) {
        return;
    }
    *last_cap = Some(cfg.fps_cap);
    let limiter = limiter_from_cap(cfg.fps_cap);
    info!("Framepace limiter set: {limiter} (fps_cap={})", cfg.fps_cap);
    settings.limiter = limiter;
}

pub struct EngineConfigPlugin;

fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut cfg: ResMut<GameConfig>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
    mut previous: Local<Option<WindowMode>>,
) {
    if !keys.just_pressed(KeyCode::F4) {
        return;
    }
    let Ok(mut window) = windows.single_mut() else { return };
    let next = if matches!(window.mode, WindowMode::Windowed) {
        previous.take().unwrap_or(WindowMode::Fullscreen(
            MonitorSelection::Current,
            VideoModeSelection::Current,
        ))
    } else {
        *previous = Some(window.mode);
        WindowMode::Windowed
    };
    cfg.window_mode = match next {
        WindowMode::Windowed => "windowed",
        WindowMode::BorderlessFullscreen(_) => "borderless",
        WindowMode::Fullscreen(..) => "fullscreen",
    }
    .into();
    window.mode = next;
}

impl Plugin for EngineConfigPlugin {
    fn build(&self, app: &mut App) {
        let cfg = app.world().resource::<GameConfig>().clone();

        // Present mode is purely controlled by the vsync setting. The
        // `fps_cap` is enforced independently by `bevy_framepace` so it works
        // regardless of vsync mode (otherwise vsync=off + fps_cap=60 would
        // silently spin the CPU at thousands of fps).
        let present_mode = present_mode(&cfg);

        let window_mode = match cfg.window_mode.as_str() {
            "borderless" => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            "fullscreen" => {
                WindowMode::Fullscreen(MonitorSelection::Current, bevy::window::VideoModeSelection::Current)
            }
            _ => WindowMode::Windowed,
        };

        let resolution = WindowResolution::new(cfg.width, cfg.height);

        // Build tracing filter: external crates → warn, our crates → configured level.
        // Format: "warn,openmm=info,lod=info"
        let level = log_level(&cfg);
        let level_str = log_level_name(level);
        let log_filter = format!("warn,openmm={level_str},lod={level_str}");

        // VI uploads thousands of small sprite frames. Favor smaller GPU
        // allocation blocks so unused capacity stays available to the system.
        let render = if cfg.game == openmm_data::games::Game::Mm6 {
            RenderPlugin {
                render_creation: WgpuSettings {
                    memory_hints: MemoryHints::MemoryUsage,
                    ..default()
                }
                .into(),
                ..default()
            }
        } else {
            RenderPlugin::default()
        };
        let plugins = DefaultPlugins
            .set(render)
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: APP_NAME.into(),
                    present_mode,
                    mode: window_mode,
                    resolution,
                    resize_constraints: bevy::window::WindowResizeConstraints {
                        min_width: 640.0,
                        min_height: 480.0,
                        ..default()
                    },
                    prevent_default_event_handling: false,
                    ..default()
                }),
                ..default()
            })
            .set(LogPlugin {
                filter: log_filter,
                level,
                ..default()
            });

        let initial_framepace = FramepaceSettings {
            limiter: limiter_from_cap(cfg.fps_cap),
        };

        app.add_plugins(plugins)
            .add_plugins(FramepacePlugin)
            .insert_resource(initial_framepace);
        install_background_dof(app.world().resource::<EmbeddedAssetRegistry>());

        // Pre-populate the FrametimeLimit so the render-thread limiter is active
        // from the very first frame. Without this, the limit stays at 0ns until
        // `get_display_refresh_rate` runs, causing an initial burst of uncapped
        // frames that spike CPU.
        if let Limiter::Manual(interval) = limiter_from_cap(cfg.fps_cap)
            && let Some(limit_res) = app.world().get_resource::<FrametimeLimit>()
            && let Ok(mut limit) = limit_res.0.try_lock()
        {
            *limit = interval;
            info!("Framepace: pre-set limit to {:?} (fps_cap={})", *limit, cfg.fps_cap);
        }

        app.add_systems(Update, (sync_framepace_settings, toggle_fullscreen));
    }
}

/// Returns the MSAA component to add to the 3D camera based on config.
pub fn camera_msaa(cfg: &GameConfig) -> Msaa {
    let wants_msaa = matches!(cfg.antialiasing.as_str(), "msaa2" | "msaa4" | "msaa8");

    let needs_msaa_off = cfg.ssao || cfg.bloom || cfg.auto_exposure;
    if needs_msaa_off && wants_msaa {
        warn!(
            "Post-processing (bloom/SSAO/DOF) requires Msaa::Off — disabling MSAA (antialiasing='{}' ignored)",
            cfg.antialiasing
        );
        return Msaa::Off;
    }
    if needs_msaa_off && !matches!(cfg.antialiasing.as_str(), "fxaa" | "smaa" | "taa" | "off") {
        warn!("Post-processing requires Msaa::Off — forcing Msaa::Off (set antialiasing to fxaa/smaa/taa)");
        return Msaa::Off;
    }

    match cfg.antialiasing.as_str() {
        "msaa2" => Msaa::Sample2,
        "msaa4" => Msaa::Sample4,
        "msaa8" => Msaa::Sample8,
        "off" => Msaa::Off,
        "fxaa" | "smaa" | "taa" => Msaa::Off,
        _ => Msaa::Sample4,
    }
}

/// Returns an optional FXAA component for the 3D camera.
pub fn camera_fxaa(cfg: &GameConfig) -> Option<bevy::anti_alias::fxaa::Fxaa> {
    if cfg.antialiasing == "fxaa" {
        Some(bevy::anti_alias::fxaa::Fxaa::default())
    } else {
        None
    }
}

/// Returns an optional SMAA component for the 3D camera.
pub fn camera_smaa(cfg: &GameConfig) -> Option<bevy::anti_alias::smaa::Smaa> {
    if cfg.antialiasing == "smaa" {
        Some(bevy::anti_alias::smaa::Smaa::default())
    } else {
        None
    }
}

/// Returns an optional TAA component for the 3D camera.
pub fn camera_taa(cfg: &GameConfig) -> Option<bevy::anti_alias::taa::TemporalAntiAliasing> {
    if cfg.antialiasing == "taa" {
        Some(bevy::anti_alias::taa::TemporalAntiAliasing::default())
    } else {
        None
    }
}

/// Returns an optional Bloom component.
pub fn camera_bloom(cfg: &GameConfig) -> Option<bevy::post_process::bloom::Bloom> {
    use bevy::post_process::bloom::Bloom;
    // Add only bright highlights in Modern. Unthresholded bloom softens the
    // entire palette, particularly on the shaded side of buildings.
    cfg.bloom.then(|| Bloom {
        intensity: cfg.bloom_intensity,
        ..if cfg.lighting == "modern" {
            Bloom::OLD_SCHOOL
        } else {
            Bloom::NATURAL
        }
    })
}

/// Returns the Tonemapping component from config.
pub fn camera_tonemapping(cfg: &GameConfig) -> bevy::core_pipeline::tonemapping::Tonemapping {
    use bevy::core_pipeline::tonemapping::Tonemapping;
    // The Classic preset keeps linear output with its balanced lighting.
    if cfg.profile == crate::system::config::Profile::Classic {
        return Tonemapping::Linear;
    }
    match cfg.tonemapping.as_str() {
        "none" if cfg.bloom => Tonemapping::AgX,
        // The linear pass applies exposure without adding a filmic curve.
        "none" if cfg.auto_exposure => Tonemapping::Linear,
        "none" => Tonemapping::None,
        "linear" => Tonemapping::Linear,
        "reinhard_luminance" => Tonemapping::ReinhardLuminance,
        "somewhat_boring" => Tonemapping::SomewhatBoringDisplayTransform,
        "pbr_neutral" => Tonemapping::KhronosPbrNeutral,
        "reinhard" => Tonemapping::Reinhard,
        "aces" => Tonemapping::AcesFitted,
        "blender_filmic" => Tonemapping::BlenderFilmic,
        "tony_mc_mapface" => Tonemapping::TonyMcMapface,
        _ => Tonemapping::AgX,
    }
}

/// Returns an optional SSAO component.
pub fn camera_ssao(cfg: &GameConfig) -> Option<bevy::pbr::ScreenSpaceAmbientOcclusion> {
    if cfg.ssao {
        Some(bevy::pbr::ScreenSpaceAmbientOcclusion {
            quality_level: bevy::pbr::ScreenSpaceAmbientOcclusionQualityLevel::Low,
            radius: cfg.ssao_radius,
            // Scale the rejection distance with the sampled neighborhood.
            constant_object_thickness: cfg.ssao_radius * (20. / 64.),
        })
    } else {
        None
    }
}

/// Effects that read scene depth. Removing one of them must not take the
/// prepass away from the others.
pub fn needs_depth_prepass(cfg: &GameConfig) -> bool {
    cfg.ssao || cfg.depth_of_field || cfg.motion_blur || cfg.contact_shadows || cfg.occlusion_culling
}

/// Returns an optional ContactShadows component. Lengths are world units,
/// where a person stands about 160 tall. Bevy's defaults assume meters.
pub fn camera_contact_shadows(cfg: &GameConfig) -> Option<bevy::pbr::ContactShadows> {
    cfg.contact_shadows.then_some(bevy::pbr::ContactShadows {
        linear_steps: 24,
        thickness: 16.,
        length: 120.,
    })
}

/// Returns the raymarching settings for light shafts. The scene already has
/// ambient light and distance fog, so only direct sunlight scatters.
pub fn camera_light_shafts(cfg: &GameConfig) -> Option<bevy::light::VolumetricFog> {
    (cfg.light_shafts && cfg.shadows).then_some(bevy::light::VolumetricFog {
        ambient_intensity: 0.,
        step_count: 64,
        ..default()
    })
}

/// Bevy runs these across the whole render texture and ignores the viewport.
/// Beside the HUD they land on the wrong pixels, and culling hides people and
/// buildings in plain view.
pub fn needs_own_target(cfg: &GameConfig) -> bool {
    cfg.contact_shadows
        || cfg.occlusion_culling
        || cfg.auto_exposure
        || cfg.vignette > 0.
        || cfg.chromatic_aberration > 0.
}

/// Returns an optional corner darkening.
pub fn camera_vignette(cfg: &GameConfig) -> Option<bevy::post_process::effect_stack::Vignette> {
    (cfg.vignette > 0.).then(|| bevy::post_process::effect_stack::Vignette {
        intensity: cfg.vignette.min(1.),
        ..default()
    })
}

/// Returns optional color fringes. Full strength is Bevy's default streak.
pub fn camera_fringes(cfg: &GameConfig) -> Option<bevy::post_process::effect_stack::ChromaticAberration> {
    (cfg.chromatic_aberration > 0.).then(|| bevy::post_process::effect_stack::ChromaticAberration {
        intensity: 0.02 * cfg.chromatic_aberration.min(1.),
        ..default()
    })
}

/// Returns an optional sharpening pass.
pub fn camera_sharpening(
    cfg: &GameConfig,
) -> Option<bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening> {
    (cfg.sharpening > 0.).then(
        || bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening {
            sharpening_strength: cfg.sharpening.min(1.),
            ..default()
        },
    )
}

/// Returns an optional MotionBlur component.
/// Bevy's default (half a frame, one sample) smears turning views and grains edges.
/// A quarter frame with four samples per side keeps camera turns readable.
pub fn camera_motion_blur(cfg: &GameConfig) -> Option<bevy::post_process::motion_blur::MotionBlur> {
    cfg.motion_blur.then_some(bevy::post_process::motion_blur::MotionBlur {
        shutter_angle: 0.25,
        samples: 4,
    })
}

// Bevy 0.20 exposes a far depth clamp but no way to exclude foreground
// pixels. Keep its passes and kernels, changing only the defocus term
// before the renderer first loads the embedded shader.
const DOF_SHADER: &str = "bevy_post_process/dof/dof.wesl";

fn install_background_dof(registry: &EmbeddedAssetRegistry) {
    let path = std::path::Path::new(DOF_SHADER);
    let Some(asset) = registry.remove_asset(path) else {
        warn!("Bevy depth of field shader missing, check the embedded path");
        return;
    };
    let source = std::str::from_utf8(asset.value()).expect("WESL is UTF-8");
    let background = source.replace("abs(depth - focus)", "max(depth - focus, 0.0)");
    if background == source {
        warn!("Bevy depth of field formula changed, using the stock shader");
    }
    registry.insert_asset(path.into(), path, background.into_bytes());
}

// MM6 positions go into Bevy without rescaling. Focus and lens dimensions
// must use the same map units (160 units from ground to eye level).
const DOF_SENSOR_HEIGHT: f32 = 10.0;

pub const DOF_DISTANCE: std::ops::RangeInclusive<f32> = 300.0..=20000.0;
pub const DOF_APERTURE: std::ops::RangeInclusive<f32> = 1.4..=22.0;

/// Bevy allows 64 px of blur, which smears the whole view at a short focus.
/// Keep it as a soft backdrop.
const DOF_MAX_BLUR_PIXELS: f32 = 3.0;

/// Returns an optional DepthOfField component tuned for MM6's world unit scale.
pub fn camera_dof(cfg: &GameConfig) -> Option<bevy::post_process::dof::DepthOfField> {
    cfg.depth_of_field.then(|| bevy::post_process::dof::DepthOfField {
        focal_distance: cfg
            .depth_of_field_distance
            .clamp(*DOF_DISTANCE.start(), *DOF_DISTANCE.end()),
        aperture_f_stops: cfg
            .depth_of_field_aperture
            .clamp(*DOF_APERTURE.start(), *DOF_APERTURE.end()),
        sensor_height: DOF_SENSOR_HEIGHT,
        // Keep sky pixels finite in the shader’s depth ratio.
        max_depth: 100_000.,
        max_circle_of_confusion_diameter: DOF_MAX_BLUR_PIXELS,
        ..default()
    })
}

/// Returns an Exposure component.
/// Base EV100 of 14.5 matches outdoor daylight with physically-based light values.
/// cfg.exposure adjusts relative to this base.
pub fn camera_exposure(cfg: &GameConfig) -> bevy::camera::Exposure {
    bevy::camera::Exposure {
        ev100: 9.7 + cfg.exposure,
    }
}

#[test]
fn depth_of_field_keeps_the_foreground_sharp() {
    let mut app = App::new();
    app.init_resource::<EmbeddedAssetRegistry>()
        .add_plugins(bevy::post_process::dof::DepthOfFieldPlugin);
    let registry = app.world().resource::<EmbeddedAssetRegistry>();
    install_background_dof(registry);
    let shader = registry.remove_asset(std::path::Path::new(DOF_SHADER)).unwrap();
    let source = std::str::from_utf8(shader.value()).unwrap();
    assert!(source.contains("max(depth - focus, 0.0)"));
    assert!(!source.contains("abs(depth - focus)"));

    let cfg = GameConfig {
        depth_of_field: true,
        ..default()
    };
    let dof = camera_dof(&cfg).unwrap();
    assert_eq!((dof.focal_distance, dof.aperture_f_stops), (800., 11.));
}

#[test]
fn depth_of_field_clamps_old_settings_and_caps_blur() {
    let mut cfg = GameConfig {
        depth_of_field: true,
        depth_of_field_distance: 30.,
        depth_of_field_aperture: 0.1,
        ..default()
    };
    let dof = camera_dof(&cfg).unwrap();
    assert_eq!((dof.focal_distance, dof.aperture_f_stops), (300., 1.4));
    assert_eq!(dof.max_circle_of_confusion_diameter, 3.);
    cfg.depth_of_field_distance = 1e6;
    cfg.depth_of_field_aperture = 128.;
    let dof = camera_dof(&cfg).unwrap();
    assert_eq!((dof.focal_distance, dof.aperture_f_stops), (20000., 22.));
    let defaults = GameConfig::default();
    assert!(DOF_DISTANCE.contains(&defaults.depth_of_field_distance));
    assert!(DOF_APERTURE.contains(&defaults.depth_of_field_aperture));
    cfg.depth_of_field = false;
    assert!(camera_dof(&cfg).is_none());
}

#[test]
fn f4_toggles_once_and_restores_the_original_display_mode() {
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, toggle_fullscreen);
    let id = app
        .world_mut()
        .spawn((
            Window {
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ))
        .id();
    for expected in ["windowed", "borderless"] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::F4);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        assert_eq!(app.world().resource::<GameConfig>().window_mode, expected);
        assert_eq!(
            matches!(app.world().get::<Window>(id).unwrap().mode, WindowMode::Windowed),
            expected == "windowed"
        );
    }
}
