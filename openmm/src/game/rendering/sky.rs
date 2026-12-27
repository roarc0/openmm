use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::GameState;
use crate::assets::GameAssets;
use crate::game::InGame;
use crate::game::map::{is_indoor, is_outdoor};
use crate::prepare::loading::PreparedWorld;

/// Custom unlit material for the sky with time-scrolling UVs.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub atmosphere: Vec4,
    #[uniform(3)]
    pub moon: Vec4,
    #[uniform(4)]
    pub sky_top: Vec4,
    #[uniform(5)]
    pub horizon: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub sky_texture: Handle<Image>,
}

impl Material for SkyMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        // ClearColor = fog/sky target. Updated on the same clock as the sun.
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default())
            .add_systems(OnEnter(GameState::Menu), set_black_clear_color)
            .add_systems(OnEnter(GameState::Loading), set_black_clear_color)
            .add_systems(
                OnEnter(GameState::Game),
                (spawn_sky.run_if(is_outdoor), set_black_clear_color.run_if(is_indoor)),
            )
            .add_systems(
                Update,
                (update_sky_color.run_if(is_outdoor), sync_fog_to_sky)
                    .chain()
                    .after(crate::game::state::time::advance_game_time)
                    .run_if(in_state(GameState::Game)),
            );
    }
}

/// Reset the background color to black. Used for menus, loading, and dungeons.
fn set_black_clear_color(mut clear_color: ResMut<ClearColor>) {
    clear_color.0 = Color::BLACK;
}

/// Spawn the sky dome — a large inverted cylinder around the camera
/// textured with the map's sky texture from the LOD.
fn spawn_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut sky_materials: ResMut<Assets<SkyMaterial>>,
    prepared: Option<Res<PreparedWorld>>,
    game_assets: Res<GameAssets>,
) {
    // Determine sky texture name from ODM, fallback to plansky1
    let sky_name = prepared
        .as_ref()
        .map(|p| p.map.sky_texture.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("plansky1");
    info!("Sky: loading texture '{}'", sky_name);

    // Load sky texture from LOD
    let sky_img = game_assets
        .lod()
        .bitmap(sky_name)
        .or_else(|| game_assets.lod().bitmap("plansky1"));
    info!("Sky: texture loaded = {}", sky_img.is_some());

    let sky_tex_handle = if let Some(img) = sky_img {
        let mut bevy_img = crate::assets::dynamic_to_bevy_image(img);
        bevy_img.sampler = crate::assets::repeat_linear_sampler();
        images.add(bevy_img)
    } else {
        images.add(Image::default())
    };

    // Sky plane — a large flat quad above the camera. Perspective naturally
    // creates the MM6-style foreshortening (clouds compressed at the horizon,
    // spread out overhead). No complex UV math needed.
    // Size must be large enough that edges are always beyond the fog end distance.
    let mesh = build_sky_plane(SKY_SIZE, SKY_UV_REPEAT);

    let sky_mat = sky_materials.add(SkyMaterial {
        atmosphere: Vec4::Y,
        moon: Vec4::ZERO,
        sky_top: Vec4::ZERO,
        horizon: Vec4::ZERO,
        sky_texture: sky_tex_handle,
    });

    commands.spawn((
        Name::new("sky_plane"),
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(sky_mat),
        // The vertex shader positions this mesh relative to the current view.
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        InGame,
    ));
}

/// Build a flat horizontal plane mesh for the sky.
/// Coordinates are relative to the camera. The underside faces the player.
pub(crate) fn build_sky_plane(size: f32, uv_repeat: f32) -> Mesh {
    let half = size / 2.0;
    let height = SKY_HEIGHT_ABOVE_CAMERA;
    let positions = vec![
        [-half, height, -half],
        [half, height, -half],
        [half, height, half],
        [-half, height, half],
    ];
    let normals = vec![[0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0]];
    let uvs = vec![[0.0, 0.0], [uv_repeat, 0.0], [uv_repeat, uv_repeat], [0.0, uv_repeat]];
    let indices = vec![0u32, 1, 2, 0, 2, 3];

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Keep the sky plane centered on the camera, always a fixed height above.
const SKY_HEIGHT_ABOVE_CAMERA: f32 = 3000.0;
const SKY_SIZE: f32 = 300000.0;
const SKY_UV_REPEAT: f32 = 12.0;

/// Height, UV scale and center UV for intersecting the sky plane in reflections.
pub(super) const SKY_PROJECTION: Vec4 = Vec4::new(
    SKY_HEIGHT_ABOVE_CAMERA,
    SKY_UV_REPEAT / SKY_SIZE,
    SKY_UV_REPEAT * 0.5,
    0.0,
);

/// Update the clear color (sky background) based on time of day.
/// Outdoor only — gated by `run_if` on `PreparedIndoorWorld` absence.
fn update_sky_color(
    mut clear_color: ResMut<ClearColor>,
    game_time: Res<crate::game::state::GameTime>,
    cfg: Res<crate::system::config::GameConfig>,
    assets: Option<Res<GameAssets>>,
    mut last_sample: Local<Option<(f32, f32, f32, Vec4)>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    mut fogs: Query<&mut DistanceFog, With<crate::game::player::PlayerCamera>>,
) {
    let tod = super::lighting::outdoor_lighting_time(&game_time, &cfg);
    let (cloud, haze) = cfg.weather.cover(game_time.total_minutes());
    let moon = if cfg.lighting == "enhanced" && openmm_data::utils::time::daylight(tod) < 1. && cloud < 1. {
        moon_sample(game_time.total_minutes())
    } else {
        Vec4::ZERO
    };
    let sample = (tod, cloud, haze, moon);
    let weather_changed = cfg.is_changed()
        || fogs.iter_mut().any(|fog| fog.is_added())
        || last_sample.is_none_or(|(_, c, h, _)| (c, h) != (cloud, haze));
    if *last_sample == Some(sample) && !clear_color.is_changed() && !weather_changed {
        return;
    }
    let day_amount = openmm_data::utils::time::daylight(tod);
    let classic = cfg.profile == crate::system::config::Profile::Classic;
    let [top, horizon] = if classic {
        let colors = assets
            .as_ref()
            .map(|assets| assets.data().sky_colors)
            .unwrap_or_default();
        colors.at(day_amount).map(|[r, g, b]| Color::srgb_u8(r, g, b))
    } else {
        [Color::NONE; 2]
    };
    if weather_changed
        || last_sample.is_none_or(|(last, _, _, previous)| {
            previous != moon || openmm_data::utils::time::daylight(last) != day_amount
        })
    {
        for (_, sky) in materials.iter_mut() {
            let stars = if cfg.lighting == "enhanced" {
                (1. - day_amount) * (1. - cloud)
            } else {
                0.
            };
            sky.sky_top = top.to_linear().to_vec4();
            sky.horizon = horizon.to_linear().to_vec4();
            sky.moon = moon;
            sky.atmosphere = Vec4::new(cloud, day_amount, stars, 0.);
        }
    }
    if weather_changed {
        for mut fog in &mut fogs {
            fog.falloff = bevy::pbr::FogFalloff::Linear {
                start: cfg.fog_start * (1.0 - 0.95 * haze),
                end: cfg.fog_end * (1.0 - 0.78 * haze),
            };
        }
    }
    *last_sample = Some(sample);

    if classic {
        if clear_color.0 != horizon {
            clear_color.0 = horizon;
        }
        return;
    }
    let dawn_dusk = super::lighting::twilight(day_amount);

    // Fog/sky blend color matching plansky2 horizon + terrain tones.
    // Day: hazy blue-green (0.38, 0.43, 0.52). Night: dark. Dawn/dusk: warm.
    let r: f32 = 0.10 + 0.28 * day_amount + 0.40 * dawn_dusk;
    let g: f32 = 0.10 + 0.33 * day_amount + 0.18 * dawn_dusk;
    let b: f32 = 0.14 + 0.38 * day_amount - 0.08 * dawn_dusk;

    let color = Color::srgb(r.clamp(0.06, 0.80), g.clamp(0.06, 0.70), b.clamp(0.08, 0.65));
    let color = color.mix(&Color::srgb(g * 0.85, g * 0.9, g), cloud);
    if clear_color.0 != color {
        clear_color.0 = color;
    }
}

/// Keep fog color in sync with the sky so distant objects fade into the horizon.
fn sync_fog_to_sky(clear_color: Res<ClearColor>, mut fog_query: Query<&mut DistanceFog>) {
    let sky = clear_color.0;
    for mut fog in fog_query.iter_mut() {
        if fog.color != sky {
            fog.color = sky;
        }
    }
}

#[test]
fn weather_updates_a_paused_camera_and_restores_configured_range() {
    use crate::{
        game::{player::PlayerCamera, state::GameTime},
        system::config::{GameConfig, Weather},
    };
    use bevy::pbr::FogFalloff;
    let mut app = App::new();
    app.init_resource::<ClearColor>()
        .init_resource::<GameTime>()
        .init_resource::<GameConfig>()
        .init_resource::<Assets<SkyMaterial>>()
        .add_systems(Update, update_sky_color);
    app.world_mut().resource_mut::<GameTime>().set_paused(true);
    let entity = app.world_mut().spawn((PlayerCamera, DistanceFog::default())).id();
    for weather in [Weather::Clear, Weather::Fog, Weather::Clear] {
        app.world_mut().resource_mut::<GameConfig>().weather = weather;
        app.update();
        let fog = app.world().get::<DistanceFog>(entity).unwrap();
        let FogFalloff::Linear { start, end } = fog.falloff else {
            panic!("expected linear weather fog")
        };
        let cfg = app.world().resource::<GameConfig>();
        if weather == Weather::Fog {
            assert!(start < cfg.fog_start && end < cfg.fog_end && start < end);
        } else {
            assert_eq!((start, end), (cfg.fog_start, cfg.fog_end));
        }
    }
}

/// An artistic orbit, full at the epoch, one lunation per MM6 month.
/// xyz aims the disc across the sky. w is the phase angle in radians.
fn moon_sample(minutes: u64) -> Vec4 {
    use openmm_data::utils::time::{DAYS_PER_MONTH, MINS_PER_DAY};
    use std::f32::consts::TAU;
    let month = MINS_PER_DAY * DAYS_PER_MONTH;
    let phase = TAU * (minutes % month) as f32 / month as f32;
    let hour_angle = TAU * (minutes % MINS_PER_DAY) as f32 / MINS_PER_DAY as f32;
    let (east, alt) = hour_angle.sin_cos();
    let axis = Vec3::new(-0.81, 0., -0.59);
    let tangent = Vec3::new(-axis.z, 0., axis.x);
    (axis * 0.88 + tangent * east + Vec3::Y * alt * 0.47)
        .normalize()
        .extend(phase)
}

#[test]
fn lunar_orbit_replays_and_phase_tracks_the_calendar() {
    use openmm_data::utils::time::{DAYS_PER_MONTH, MINS_PER_DAY};
    let month = MINS_PER_DAY * DAYS_PER_MONTH;
    assert_eq!(moon_sample(0), moon_sample(month));
    assert!(moon_sample(0).y > 0.);
    assert!(moon_sample(MINS_PER_DAY / 2).y < 0.);
    assert!((moon_sample(month / 2).w.cos() + 1.).abs() < 1e-5);
    assert!(moon_sample(month / 4).w.cos().abs() < 1e-5);
}
