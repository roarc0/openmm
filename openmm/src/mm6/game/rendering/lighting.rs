use bevy::light::{CascadeShadowConfigBuilder, SunDisk};
use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::InGame;
use crate::mm6::game::map::outdoor::{BspWaterMaterial, TerrainMaterial};
use crate::mm6::game::map::{CurrentMap, is_outdoor};
use crate::mm6::game::player::{Player, PlayerCamera};
use crate::mm6::game::sprites::Billboard;
use crate::mm6::game::sprites::tint_buffer::SpriteTintBuffers;
use crate::mm6::game::state::GameTime;
use crate::shared::sun::sun_from_time;
pub(crate) use crate::shared::sun::{sprite_tint_from_time, twilight};
use crate::system::config::{GameConfig, Profile};
use openmm_data::utils::time::daylight;

// ── Decoration point lights ─────────────────────────────────────────────────

/// Pre-scales applied to DSFT `light_radius` before building a `PointLight`.
/// campfireon: lr=256 × 8 = 2048 → range=4096, intensity=838M.
/// Keep range below indoor fog end (~2000) so the light cluster doesn't cover the whole dungeon.
const DSFT_ANIMATED_LR_SCALE: u16 = 8;
/// Static DSFT decorations (crystals, chandeliers, sconces) — slightly smaller scale.
const DSFT_STATIC_LR_SCALE: u16 = 6;

/// Source of the `light_radius` value used to build a decoration `PointLight`.
/// Baked into the helper so callers don't need to know about DSFT scale factors.
pub enum DecorationLight {
    /// `light_radius` comes directly from `DDeclist` (torches, signs) — no pre-scale.
    Ddeclist(u16),
    /// `light_radius` comes from an animated DSFT frame (campfireon, brazier).
    AnimatedDsft(u16),
    /// `light_radius` comes from a luminous static DSFT frame.
    StaticDsft(u16),
}

/// Build a `PointLight` bundle for a decoration.
///
/// MM6 `light_radius` values (256–512) were calibrated for the original software renderer
/// and map to small Bevy world-unit spheres without scaling. We decouple range from intensity:
/// - `range  = light_radius * RANGE_SCALE` — controls how far the light reaches.
/// - `intensity = light_radius² * 200`    — brightness, tied to the original radius so
///   doubling the range doesn't quadruple brightness.
///
/// RANGE_SCALE=2: torch (lr=512) → range=1024, campfire (DSFT lr=256×8=2048) → range=4096.
/// Keep RANGE_SCALE small — Bevy clusters every light by its range sphere; a light with
/// range=40960 in a 22000-unit dungeon touches every cluster and tanks frame time.
///
/// Decoration lights start unshadowed. Each shadow-casting point light
/// cube-maps the scene 6× per frame — with dozens of torches, braziers, and
/// campfires on a typical map, enabling them tanks frame rate from 120 to 40 fps.
/// Outdoors the sun casts shadows. Indoors the dungeon system budgets local casters.
pub fn decoration_point_light(source: DecorationLight) -> PointLight {
    const RANGE_SCALE: f32 = 2.0;
    let radius = match source {
        DecorationLight::Ddeclist(lr) => lr,
        DecorationLight::AnimatedDsft(lr) => lr.saturating_mul(DSFT_ANIMATED_LR_SCALE),
        DecorationLight::StaticDsft(lr) => lr.saturating_mul(DSFT_STATIC_LR_SCALE),
    };
    let lr = radius as f32;
    PointLight {
        color: Color::srgb(1.0, 0.78, 0.40),
        intensity: lr * lr * 200.0,
        range: lr * RANGE_SCALE,
        shadow_maps_enabled: false,
        ..default()
    }
}

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LightingState>()
            .add_systems(
                PostUpdate,
                super::actor_light::illuminate
                    .after(bevy::camera::visibility::VisibilitySystems::CheckVisibility)
                    .run_if(in_state(GameState::Game)),
            )
            .init_resource::<crate::shared::model_textures::ModelTextures>()
            .add_systems(
                PostUpdate,
                crate::shared::model_textures::switch.run_if(resource_changed::<GameConfig>),
            )
            .add_systems(
                Update,
                super::flame::animate
                    .after(crate::mm6::game::state::time::advance_game_time)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(OnEnter(GameState::Game), (reset_lighting, sun_setup.run_if(is_outdoor)))
            // The clock pauses in overlays, but graphics changes still apply.
            .add_systems(
                Update,
                animate_day_cycle
                    .after(crate::mm6::game::state::time::advance_game_time)
                    .run_if(in_state(GameState::Game)),
            );
    }
}

// A fresh map has new materials and lights even if time and mode stayed fixed.
fn reset_lighting(mut state: ResMut<LightingState>) {
    *state = LightingState::default();
}

pub(super) fn outdoor_lighting_time(clock: &GameTime, cfg: &GameConfig) -> f32 {
    if cfg.profile == Profile::Classic {
        // MM6 0x47b910 reads the integer hour and minute, even at twilight.
        let day = openmm_data::utils::time::MINS_PER_DAY;
        (clock.total_minutes() % day) as f32 / day as f32
    } else if cfg.fixed_sun {
        0.5
    } else {
        clock.lighting_time()
    }
}

/// Spawn the directional sun light. Outdoor only — gated by a `run_if` on
/// `PreparedIndoorWorld` absence. Indoor dungeons are lit entirely by the
/// party torch and decoration point lights, so skipping the sun entity avoids
/// running the shadow cascade pass on a light with 0 illuminance.
fn sun_setup(mut commands: Commands, cfg: Res<GameConfig>, game_time: Res<GameTime>) {
    let tod = outdoor_lighting_time(&game_time, &cfg);
    let light = enhanced_outdoor_light(tod);
    let (dir_transform, color) = (light.sun, light.sun_color);
    let illuminance = sun_illuminance(&cfg, light.lux);
    commands.spawn((
        Name::new("sun"),
        bevy::camera::visibility::RenderLayers::from_layers(&[0, crate::mm6::game::sprites::shadows::SUN_LAYER]),
        DirectionalLight {
            shadow_maps_enabled: cfg.shadows && illuminance > 0.0,
            illuminance,
            color,
            ..default()
        },
        if cfg.visible_sun { SunDisk::EARTH } else { SunDisk::OFF },
        CascadeShadowConfigBuilder {
            maximum_distance: 10000.0,
            // Two passes cover nearby architecture and the landscape. The old
            // 50-unit split barely reached beyond the player capsule.
            num_cascades: 2,
            first_cascade_far_bound: 1600.0,
            overlap_proportion: 0.2,
            ..default()
        }
        .build(),
        dir_transform,
        InGame,
    ));
}

fn sun_illuminance(cfg: &GameConfig, lux: f32) -> f32 {
    if cfg.dynamic_lighting() { lux } else { 0.0 }
}

/// Enhanced outdoor light for one clock time. VI has no directional light,
/// so this keeps the ground readable from dawn to midnight instead of
/// following physical daylight. The sun is white once it clears the horizon
/// and loses less strength with height than real sunlight, so late afternoon
/// stays lit under a full daytime sky. Night uses a blue moonlight fill.
pub(crate) struct OutdoorLight {
    pub sun: Transform,
    pub sun_color: Color,
    pub lux: f32,
    pub ambient: Color,
    pub fill: f32,
}

pub(crate) fn enhanced_outdoor_light(tod: f32) -> OutdoorLight {
    let (sun, ..) = sun_from_time(tod);
    let elevation = sun.back().y.max(0.);
    let day = daylight(tod);
    let dusk = twilight(day);
    let low = (1. - elevation).powf(2.5);
    let sky = Color::srgb(0.85, 0.90, 1.0).mix(&Color::srgb(1.0, 0.82, 0.68), 0.6 * dusk);
    OutdoorLight {
        sun,
        sun_color: Color::srgb(1.0, 0.97, 0.93).mix(&Color::srgb(1.0, 0.66, 0.40), low),
        lux: day * (800. + 500. * elevation),
        ambient: Color::srgb(0.55, 0.65, 1.0).mix(&sky, day),
        fill: 600. - 100. * day,
    }
}

/// Measured on lit terrain under AgX and Reinhard: one lux of overhead sun
/// matches about 0.8 units of ambient fill.
const SUN_PER_FILL: f32 = 0.8;

/// Linear light reaching an upright billboard, in ambient units.
fn billboard_light(tod: f32) -> Vec3 {
    let light = enhanced_outdoor_light(tod);
    let elevation = light.sun.back().y.max(0.35);
    let sun = light.sun_color.to_linear().to_vec3() * light.lux * elevation * SUN_PER_FILL;
    sun + light.ambient.to_linear().to_vec3() * light.fill
}

/// Unlit sprites follow the lit terrain. Noon matches the classic 0.95 white.
fn enhanced_sprite_tint(tod: f32) -> Color {
    let luminance = |c: Vec3| c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let tint = billboard_light(tod) * (0.95 / luminance(billboard_light(0.5)));
    let tint = tint.min(Vec3::ONE);
    Color::linear_rgb(tint.x, tint.y, tint.z)
}

// Lift the darkest Basic surfaces and billboards together, fading out by day.
const BASIC_NIGHT_LIFT: f32 = 0.02;

/// Billboards face the camera, so tint them independently of the rotating normal.
/// Return linear regular and self-lit colors plus the regular sRGB channels.
pub fn compute_sprite_tints(tod: f32, is_indoor: bool, mode: &str) -> (Vec4, Vec4, [f32; 3]) {
    let dynamic = matches!(mode, "classic" | "modern");
    let tint = if is_indoor && dynamic {
        Color::srgb(0.62, 0.59, 0.54)
    } else if is_indoor {
        Color::srgb(0.35, 0.30, 0.22)
    } else if mode == "classic" && daylight(tod) > 0. {
        // Keep the night fill and ease back toward the palette in daylight.
        enhanced_sprite_tint(tod)
            .to_srgba()
            .mix(&sprite_tint_from_time(tod).to_srgba(), 0.75 * daylight(tod))
            .into()
    } else if dynamic {
        enhanced_sprite_tint(tod)
    } else {
        let t = sprite_tint_from_time(tod).to_srgba();
        let lift = BASIC_NIGHT_LIFT * (1. - daylight(tod));
        Color::srgb(t.red + lift, t.green + lift, t.blue + lift)
    };
    let t = tint.to_srgba();
    let tint_rgb = [t.red, t.green, t.blue];

    let tl = tint.to_linear();
    let regular = Vec4::new(tl.red, tl.green, tl.blue, 1.0);

    // SelfLit sprites (campfires, torches) blend only a small fraction of
    // the ambient tint so they feel grounded in the scene rather than
    // floating at pure full-bright.
    const SELFLIT_TINT_BLEND: f32 = 0.12;
    let selflit_srgb = Color::srgb(
        1.0 - (1.0 - t.red) * SELFLIT_TINT_BLEND,
        1.0 - (1.0 - t.green) * SELFLIT_TINT_BLEND,
        1.0 - (1.0 - t.blue) * SELFLIT_TINT_BLEND,
    );
    let stl = selflit_srgb.to_linear();
    let selflit = Vec4::new(stl.red, stl.green, stl.blue, 1.0);

    (regular, selflit, tint_rgb)
}

/// Drive all frame-to-frame lighting state: sun direction/ambient, lit/unlit
/// mode toggle for terrain and models, and the two global sprite tint vec4s.
///
/// Upload shared sprite tints on lighting ticks. Indoor tints stay constant.
#[allow(clippy::too_many_arguments)]
fn animate_day_cycle(
    game_time: Res<GameTime>,
    cfg: Res<GameConfig>,
    mut lighting_state: ResMut<LightingState>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut terrain_materials: Option<ResMut<Assets<TerrainMaterial>>>,
    mut pools: Option<ResMut<Assets<BspWaterMaterial>>>,
    mut tint_buffers: ResMut<SpriteTintBuffers>,
    map: Res<CurrentMap>,
    indoor: Option<Res<crate::mm6::prepare::loading::PreparedIndoorWorld>>,
    // Non-billboard (terrain, BSP models) — toggled between lit/unlit on mode change.
    model_query: Query<&MeshMaterial3d<StandardMaterial>, Without<Billboard>>,
    mut sun_query: Query<(&mut Transform, &mut DirectionalLight, &mut SunDisk), Without<Player>>,
    mut ambient_query: Query<&mut AmbientLight, With<PlayerCamera>>,
    player_query: Query<&Transform, With<Player>>,
) {
    let is_indoor = map.is_indoor();
    let tod = if is_indoor {
        0.0
    } else {
        outdoor_lighting_time(&game_time, &cfg)
    };

    // Only re-upload flat materials during twilight, at most once per game minute.
    let flat_light = (daylight(tod) * 60.).round() / 60.;
    let linear_output = basic_linear_output(&cfg);
    if linear_output != lighting_state.linear_output
        || cfg.lighting != lighting_state.last_mode
        || (!is_indoor && cfg.lighting == "basic" && flat_light != lighting_state.flat_light)
    {
        lighting_state.linear_output = linear_output;
        lighting_state.flat_light = flat_light;
        apply_lighting_mode_switch(
            &cfg,
            &mut lighting_state,
            &mut std_materials,
            terrain_materials.as_deref_mut(),
            pools.as_deref_mut(),
            &model_query,
            is_indoor,
        );
    }

    let (cloud, _) = cfg.weather_cover(game_time.total_minutes());
    if lighting_state.last_lighting_time != Some(tod) || cfg.is_changed() || lighting_state.cloud != cloud {
        lighting_state.cloud = cloud;
        let (regular, selflit, _) = compute_sprite_tints(tod, is_indoor, &cfg.lighting);
        tint_buffers.set_if_neq(SpriteTintBuffers {
            regular,
            selflit,
            distance_filter: cfg.distance_filter(),
        });
        lighting_state.last_lighting_time = Some(tod);
    } else if !is_indoor {
        return;
    }

    update_sun_and_ambient(
        tod,
        &cfg,
        is_indoor,
        indoor.as_deref(),
        &mut lighting_state,
        &mut sun_query,
        &mut ambient_query,
        &player_query,
    );
}

pub(crate) enum Surface {
    Model,
    Pool,
    Terrain,
}

fn basic_linear_output(cfg: &GameConfig) -> bool {
    cfg.tonemapping == "linear" || (cfg.tonemapping == "none" && !cfg.bloom && !cfg.auto_exposure)
}

impl Surface {
    pub(crate) fn color(self, cfg: &GameConfig, daylight: f32) -> Color {
        // Match Classic daylight at the town gate. Horizontal terrain receives
        // more direct sun than walls and needs less compensation.
        let (classic, modern) = match self {
            Self::Model => (1.32, 1.4),
            Self::Pool => (1.6, 1.8),
            Self::Terrain => (0.94, 1.2),
        };
        let gain = match cfg.lighting.as_str() {
            "classic" => classic,
            "modern" => modern,
            _ => {
                // Basic with linear output uses the original calibration. Match the original VI noon
                // road and gate without boosting Custom's tone-mapped view.
                let white = if basic_linear_output(cfg) { 0.94 } else { 0.69 };
                let lift = BASIC_NIGHT_LIFT;
                return Color::srgb(0.16 + lift, 0.18 + lift, 0.26 + lift)
                    .mix(&Color::srgb(white, white, white), daylight);
            }
        };
        Color::srgb(gain, gain, gain)
    }
}

/// Toggle model/terrain materials between lit (enhanced) and unlit (flat) on mode change.
/// Also refresh flat colors when daylight changes. Indoor walls stay
/// PBR in every mode because they rely on the party torch + decoration point lights.
fn apply_lighting_mode_switch(
    cfg: &GameConfig,
    lighting_state: &mut LightingState,
    std_materials: &mut Assets<StandardMaterial>,
    terrain_materials: Option<&mut Assets<TerrainMaterial>>,
    pools: Option<&mut Assets<BspWaterMaterial>>,
    model_query: &Query<&MeshMaterial3d<StandardMaterial>, Without<Billboard>>,
    is_indoor: bool,
) {
    if lighting_state.last_mode != cfg.lighting {
        info!("Lighting mode: {}", cfg.lighting);
        lighting_state.last_mode.clone_from(&cfg.lighting);
    }
    lighting_state.last_lighting_time = None;
    let unlit = !cfg.dynamic_lighting();
    let surface = |kind: Surface| kind.color(cfg, lighting_state.flat_light);
    if !is_indoor {
        let mut toggled = std::collections::HashSet::new();
        for mat_handle in model_query.iter() {
            if toggled.insert(mat_handle.id())
                && let Some(mut mat) = std_materials.get_mut(mat_handle.id())
            {
                mat.unlit = unlit;
                mat.base_color = surface(Surface::Model);
            }
        }
        // Pool faces use an extended material, so the standard query
        // above cannot reach them. Keep them in sync even under an overlay.
        if let Some(pools) = pools {
            for (_, mat) in pools.iter_mut() {
                mat.base.unlit = unlit;
                mat.base.base_color = surface(Surface::Pool);
            }
        }
        if let Some(tm) = terrain_materials {
            for (_, mat) in tm.iter_mut() {
                mat.base.unlit = unlit;
                mat.base.base_color = surface(Surface::Terrain);
                mat.extension.distance_filter = cfg.distance_filter();
            }
        }
    }
}

/// Update the sun direction/colour and ambient light based on time of day and
/// (indoor) current sector. The sky and water read the same light from Bevy’s view bindings.
fn update_sun_and_ambient(
    tod: f32,
    cfg: &GameConfig,
    is_indoor: bool,
    indoor: Option<&crate::mm6::prepare::loading::PreparedIndoorWorld>,
    lighting_state: &mut LightingState,
    sun_query: &mut Query<(&mut Transform, &mut DirectionalLight, &mut SunDisk), Without<Player>>,
    ambient_query: &mut Query<&mut AmbientLight, With<PlayerCamera>>,
    player_query: &Query<&Transform, With<Player>>,
) {
    if !is_indoor {
        let light = enhanced_outdoor_light(tod);
        let (new_transform, sun_color, lux) = (light.sun, light.sun_color, light.lux);
        for (mut transform, mut light, mut disk) in sun_query.iter_mut() {
            *disk = if cfg.visible_sun && lighting_state.cloud < 0.6 {
                SunDisk::EARTH
            } else {
                SunDisk::OFF
            };
            transform.set_if_neq(new_transform);
            light.color = sun_color;
            light.illuminance = sun_illuminance(cfg, lux) * (1.0 - 0.85 * lighting_state.cloud);
            light.shadow_maps_enabled = cfg.shadows && light.illuminance > 0.0;
        }
    }

    if is_indoor {
        let base = indoor_sector_ambient_brightness(indoor, player_query, lighting_state);
        // Lift indirect lighting while retaining sector contrast and local lights.
        let ambient_brightness = if cfg.dynamic_lighting() { base * 4. } else { base };
        for mut ambient in ambient_query.iter_mut() {
            let color = if cfg.dynamic_lighting() {
                Color::srgb(0.92, 0.90, 0.86)
            } else {
                Color::srgb(0.85, 0.80, 0.70)
            };
            if ambient.color != color || ambient.brightness != ambient_brightness {
                ambient.color = color;
                ambient.brightness = ambient_brightness;
            }
        }
    } else {
        let (color, brightness) = if cfg.dynamic_lighting() {
            let light = enhanced_outdoor_light(tod);
            (light.ambient, light.fill)
        } else {
            (Color::WHITE, 3000.0)
        };
        for mut ambient in ambient_query.iter_mut() {
            if ambient.color != color || ambient.brightness != brightness {
                ambient.color = color;
                ambient.brightness = brightness;
            }
        }
    }
}

/// Look up the sector containing the player and return an ambient brightness based
/// on its `min_ambient_light` value. Indoor-only; falls back to the first sector
/// or a small default if the player is outside every bbox.
///
/// Uses `LightingState::last_sector_index` to short-circuit the common case
/// where the player is still inside the previously-found sector.
fn indoor_sector_ambient_brightness(
    indoor: Option<&crate::mm6::prepare::loading::PreparedIndoorWorld>,
    player_query: &Query<&Transform, With<Player>>,
    lighting_state: &mut LightingState,
) -> f32 {
    let Some(indoor_data) = indoor else {
        lighting_state.last_sector_index = None;
        return 0.0;
    };
    let Ok(player_tf) = player_query.single() else {
        return 0.0;
    };
    let pos = player_tf.translation;

    let contains = |s: &crate::mm6::prepare::loading::SectorAmbient| {
        pos.x >= s.bbox_min.x
            && pos.x <= s.bbox_max.x
            && pos.y >= s.bbox_min.y
            && pos.y <= s.bbox_max.y
            && pos.z >= s.bbox_min.z
            && pos.z <= s.bbox_max.z
    };

    // Fast path: player is still inside the cached sector's bbox.
    if let Some(idx) = lighting_state.last_sector_index
        && let Some(sector) = indoor_data.sector_ambients.get(idx)
        && contains(sector)
    {
        return sector.min_ambient as f32 * 0.8 + 25.0;
    }

    // Slow path: linear scan. Fall back to the first sector if the player is
    // outside every bbox (can happen near geometry seams).
    let found = indoor_data
        .sector_ambients
        .iter()
        .enumerate()
        .find(|(_, s)| contains(s));

    match found {
        Some((idx, s)) => {
            lighting_state.last_sector_index = Some(idx);
            s.min_ambient as f32 * 0.8 + 25.0
        }
        None => {
            // Don't cache fallbacks — keep re-scanning until the player is
            // inside a real sector again.
            lighting_state.last_sector_index = None;
            indoor_data
                .sector_ambients
                .first()
                .map_or(25.0, |s| s.min_ambient as f32 * 0.8 + 25.0)
        }
    }
}

/// Tracks applied lighting state to detect changes.
#[derive(Resource, Default)]
struct LightingState {
    last_mode: String,
    linear_output: bool,
    /// Last shared lighting sample, reset on map and mode changes.
    last_lighting_time: Option<f32>,
    flat_light: f32,
    cloud: f32,
    /// Index into `PreparedIndoorWorld::sector_ambients` of the sector the
    /// player was last known to be inside. Used to short-circuit the linear
    /// scan in `indoor_sector_ambient_brightness` — the cached sector is
    /// rechecked first and the scan only runs when the player leaves its bbox.
    last_sector_index: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enhanced_dungeons_lift_actors_without_changing_daylight() {
        let basic = compute_sprite_tints(0.5, true, "basic");
        let modern = compute_sprite_tints(0.5, true, "modern");
        assert_eq!(basic.2, [0.35, 0.30, 0.22]);
        assert!(modern.0.truncate().cmpgt(basic.0.truncate()).all());
    }

    #[test]
    fn enhanced_outdoors_stays_readable_and_sprites_follow_the_ground() {
        let at = |hour: f32| enhanced_outdoor_light(hour / 24.);
        let ground = |hour: f32| {
            let l = at(hour);
            l.lux * l.sun.back().y.max(0.) * SUN_PER_FILL + l.ambient.to_linear().green * l.fill
        };
        // Late afternoon keeps most of noon's light; night keeps a usable floor.
        assert!(ground(17.5) > 0.6 * ground(12.));
        assert!(ground(0.) > 0.1 * ground(12.));
        assert!(ground(0.) < 0.25 * ground(12.));
        // White sun by mid morning, golden only near the horizon.
        let warmth = |hour: f32| {
            let c = at(hour).sun_color.to_srgba();
            c.red - c.blue
        };
        assert!(warmth(12.) < 0.1);
        assert!(warmth(19.5) > 0.3);
        // Night fill is blue moonlight.
        let night = at(0.).ambient.to_srgba();
        assert!(night.blue > night.red);
        // Sprite tint tracks the same light. Noon matches the classic white.
        let noon = compute_sprite_tints(0.5, false, "modern").2;
        let basic = compute_sprite_tints(0.5, false, "basic").2;
        assert!(noon.iter().zip(basic).all(|(a, b)| (a - b).abs() < 0.06));
        let midnight = compute_sprite_tints(0., false, "modern").0;
        let ratio = midnight.y / compute_sprite_tints(0.5, false, "modern").0.y;
        assert!((ratio - ground(0.) / ground(12.)).abs() < 0.03);
    }
    #[test]
    fn player_view_owns_the_ambient_light() {
        let mut world = World::new();
        let camera = world.spawn((Camera3d::default(), PlayerCamera));
        assert!(camera.contains::<AmbientLight>());
    }

    #[test]
    fn fixed_sun_stays_overhead_while_the_clock_advances() {
        let mut clock = GameTime::default();
        for _ in 0..24 {
            assert_eq!(
                outdoor_lighting_time(
                    &clock,
                    &GameConfig {
                        fixed_sun: true,
                        ..default()
                    }
                ),
                0.5
            );
            assert_eq!(
                outdoor_lighting_time(
                    &clock,
                    &GameConfig {
                        fixed_sun: false,
                        ..default()
                    }
                ),
                clock.time_of_day()
            );
            clock.advance_hours(1.0);
        }
    }

    #[test]
    fn evening_stays_lit_until_native_dusk() {
        assert!(sun_from_time(19. / 24.).2 > 0.);
        assert_eq!(sun_from_time(21. / 24.).2, 0.);
        assert_eq!(sprite_tint_from_time(19. / 24.), sprite_tint_from_time(0.5));
        assert_eq!(sprite_tint_from_time(21. / 24.), sprite_tint_from_time(0.));
    }

    #[test]
    fn noon_does_not_flip_the_shadow_camera() {
        let before = sun_from_time(0.49999).0;
        let after = sun_from_time(0.50001).0;
        assert!(before.right().dot(*after.right()) > 0.999);
    }

    #[test]
    fn daylight_fill_stays_near_the_original_camera_level() {
        use crate::shared::sun::ambient_from_time;
        let (color, brightness) = ambient_from_time(0.5);
        let noon_fill = color.to_linear().green * brightness;
        let baseline = AmbientLight::default().brightness;
        assert!((0.8 * baseline..=1.2 * baseline).contains(&noon_fill));
        let (night, brightness) = ambient_from_time(0.0);
        assert!(night.to_linear().green * brightness < noon_fill);
    }

    #[test]
    fn basic_daylight_calibration_tracks_tone_mapping() {
        let mut cfg = GameConfig::default();
        cfg.lighting = "basic".into();
        cfg.tonemapping = "none".into();
        cfg.bloom = false;
        let night = Surface::Terrain.color(&cfg, 0.);
        assert!((night.to_srgba().green - 0.20).abs() < 1e-5);
        assert!((compute_sprite_tints(0., false, "basic").2[1] - 0.20).abs() < 1e-5);
        assert!((compute_sprite_tints(0.5, false, "basic").2[1] - 0.95).abs() < 1e-5);
        for surface in [Surface::Model, Surface::Terrain, Surface::Pool] {
            assert_eq!(surface.color(&cfg, 1.), Color::srgb(0.94, 0.94, 0.94));
        }
        cfg.tonemapping = "tony_mc_mapface".into();
        assert_eq!(Surface::Terrain.color(&cfg, 0.), night);
        assert_eq!(Surface::Terrain.color(&cfg, 1.), Color::srgb(0.69, 0.69, 0.69));
    }

    #[test]
    fn classic_uses_whole_minutes_across_twilight_and_clock_jumps() {
        let mut cfg = GameConfig::default();
        cfg.apply_profile(Profile::Classic);
        let mut clock = GameTime::default();
        for (time, light) in [
            ("05:00", 0.),
            ("05:30", 0.5),
            ("06:00", 1.),
            ("20:00", 1.),
            ("20:30", 0.5),
            ("21:00", 0.),
            ("00:00", 0.),
        ] {
            assert!(clock.set_clock(time));
            let sample = outdoor_lighting_time(&clock, &cfg);
            assert!((daylight(sample) - light).abs() < 0.00001);
            clock.advance_hours(0.75 / 60.);
            assert_eq!(outdoor_lighting_time(&clock, &cfg), sample);
        }
    }

    #[test]
    fn classic_keeps_night_and_indoor_fill_and_preserves_daytime_color() {
        for (tod, indoor) in [(0., false), (0.5, true)] {
            assert_eq!(
                compute_sprite_tints(tod, indoor, "classic").0,
                compute_sprite_tints(tod, indoor, "modern").0
            );
        }
        let noon = |mode| compute_sprite_tints(0.5, false, mode).0;
        let delta = |mode| noon(mode).distance(noon("basic"));
        assert!(delta("classic") < delta("modern"));
    }

    #[test]
    fn switching_lighting_refreshes_all_surfaces_with_a_stationary_clock() {
        use crate::mm6::game::map::outdoor::{bsp_water::BspWaterExtension, spawn_terrain::WaterExtension};
        let mut app = App::new();
        app.insert_resource(CurrentMap("oute3.odm".try_into().unwrap()))
            .init_resource::<GameConfig>()
            .init_resource::<GameTime>()
            .init_resource::<LightingState>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<SpriteTintBuffers>()
            .add_systems(Update, animate_day_cycle);

        let model = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        app.world_mut().spawn(MeshMaterial3d(model.clone()));
        let mut terrain = Assets::default();
        let ground = terrain.add(TerrainMaterial {
            base: default(),
            extension: WaterExtension {
                water_texture: default(),
                water_mask: default(),
                reflective_overlay: 1,
                terrain_mips: default(),
                distance_filter: 0.,
            },
        });
        let mut pools = Assets::default();
        let pool = pools.add(BspWaterMaterial {
            base: default(),
            extension: BspWaterExtension::default(),
        });
        app.insert_resource(terrain).insert_resource(pools);
        for (lighting, smooth) in [("basic", 0.), ("modern", 1.), ("classic", 0.4), ("basic", 0.)] {
            app.world_mut().resource_mut::<GameConfig>().lighting = lighting.into();
            app.update();
            let world = app.world();
            let terrain = world.resource::<Assets<TerrainMaterial>>().get(&ground).unwrap();
            let pool = world.resource::<Assets<BspWaterMaterial>>().get(&pool).unwrap();
            let wall = world.resource::<Assets<StandardMaterial>>().get(&model).unwrap();
            for surface in [wall, &terrain.base, &pool.base] {
                assert_eq!(surface.unlit, lighting == "basic");
            }
            assert_eq!(terrain.extension.distance_filter, smooth);
            assert_eq!(terrain.extension.reflective_overlay, 1);
            assert_eq!(world.resource::<SpriteTintBuffers>().distance_filter, smooth);
            assert_eq!(
                sun_illuminance(world.resource::<GameConfig>(), 100.) > 0.,
                lighting != "basic"
            );
        }
    }

    #[test]
    fn basic_mode_starts_without_shadow_work() {
        let mut app = App::new();
        app.insert_resource(GameConfig {
            lighting: "basic".into(),
            shadows: true,
            ..default()
        })
        .init_resource::<GameTime>()
        .add_systems(Startup, sun_setup);
        app.update();
        let world = app.world_mut();
        let sun = world.query::<&DirectionalLight>().single(world).unwrap();
        assert_eq!(sun.illuminance, 0.0);
        assert!(!sun.shadow_maps_enabled);
    }
}
