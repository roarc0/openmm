//! Optional camera effects. Each follows its own setting, so presets only
//! choose defaults and any combination can be tried live.
use bevy::{
    core_pipeline::prepass::DepthPrepass,
    curve::cubic_splines::LinearSpline,
    light::{FogVolume, VolumetricLight},
    post_process::auto_exposure::{AutoExposure, AutoExposureCompensationCurve},
    prelude::*,
    render::{camera::MipBias, occlusion_culling::OcclusionCulling},
};

use crate::mm6::{
    GameState,
    game::{
        InGame,
        map::{CurrentMap, is_outdoor},
        player::PlayerCamera,
        state::GameTime,
    },
};
use crate::{shared::engine, system::config::GameConfig};

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        super::dungeon::register(app);
        app.add_plugins(bevy::post_process::auto_exposure::AutoExposurePlugin)
            .add_systems(
                Update,
                (sync_camera, (sync_sun, light_air).run_if(is_outdoor)).run_if(in_state(GameState::Game)),
            );
    }
}

fn set<T: Component>(entity: &mut EntityCommands, effect: Option<T>) {
    if let Some(effect) = effect {
        entity.insert(effect);
    } else {
        entity.remove::<T>();
    }
}

// Bevy subtracts the measured log luminance from the curve value.
// Leave ordinary daylight near its authored brightness and allow at most
// half a stop of adaptation in dark interiors or bright reflections.
fn exposure_curve() -> AutoExposureCompensationCurve {
    AutoExposureCompensationCurve::from_curve(LinearSpline::new([
        Vec2::new(-7., -6.5),
        Vec2::new(-4., -4.),
        Vec2::new(-3., -3.),
        Vec2::new(1., 0.5),
    ]))
    .expect("increasing exposure control points")
}

fn sync_camera(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    map: Res<CurrentMap>,
    cameras: Query<(Entity, Ref<PlayerCamera>)>,
    mut curves: ResMut<Assets<AutoExposureCompensationCurve>>,
    mut curve: Local<Option<Handle<AutoExposureCompensationCurve>>>,
) {
    for (id, camera) in &cameras {
        if !cfg.is_changed() && !camera.is_added() {
            continue;
        }
        let mut entity = commands.entity(id);
        // Keep masonry legible while still filtering distant roofs. TAA owns its bias.
        let bias = match (cfg.antialiasing.as_str(), cfg.lighting.as_str()) {
            ("taa", _) => Some(MipBias::default()),
            (_, "classic") => Some(MipBias(-1.5)),
            (_, "modern") => Some(MipBias(-0.75)),
            _ => None,
        };
        set(&mut entity, bias);
        set(&mut entity, engine::camera_sharpening(&cfg));
        set(&mut entity, engine::camera_vignette(&cfg));
        set(&mut entity, engine::camera_fringes(&cfg));
        // Requires HDR. The bloom setting shares and releases it.
        let exposure = cfg.auto_exposure.then(|| AutoExposure {
            range: -7.0..=1.0,
            compensation_curve: curve.get_or_insert_with(|| curves.add(exposure_curve())).clone(),
            ..default()
        });
        set(&mut entity, exposure);
        set(&mut entity, cfg.occlusion_culling.then_some(OcclusionCulling));
        // Contact shadows are sunlight only. Dungeon shafts use local lights.
        let outdoor = !map.is_indoor();
        set(&mut entity, engine::camera_contact_shadows(&cfg).filter(|_| outdoor));
        set(
            &mut entity,
            if outdoor {
                engine::camera_light_shafts(&cfg)
            } else {
                super::dungeon::shafts(&cfg)
            },
        );
        // The systems owning SSAO, focus and water release the prepass
        // through the same check.
        if engine::needs_depth_prepass(&cfg) {
            entity.insert(DepthPrepass);
        }
    }
}

fn sync_sun(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    mut suns: Query<(Entity, &mut DirectionalLight, Has<VolumetricLight>)>,
) {
    let shafts = cfg.light_shafts && cfg.shadows;
    for (id, mut light, volumetric) in &mut suns {
        if light.contact_shadows_enabled != cfg.contact_shadows {
            light.contact_shadows_enabled = cfg.contact_shadows;
        }
        if volumetric != shafts {
            set(&mut commands.entity(id), shafts.then_some(VolumetricLight));
        }
    }
}

/// The lit air moves with the camera and ends inside the sun's shadow range,
/// because unshadowed samples scatter nothing.
const AIR_SIZE: Vec3 = Vec3::new(16000., 5000., 16000.);

/// Scattering per world unit. Shafts belong to a low sun and misty air, so
/// clear noon keeps its contrast.
fn air_density(sun_height: f32, haze: f32) -> f32 {
    let low = (1. - sun_height.clamp(0., 1.)).powi(2);
    2e-5 * (0.15 + low + 0.6 * haze)
}

fn light_air(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    clock: Res<GameTime>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    suns: Query<(&DirectionalLight, &GlobalTransform)>,
    mut air: Query<(Entity, &mut FogVolume, &mut Transform)>,
) {
    let sun = suns
        .iter()
        .next()
        .filter(|(light, _)| cfg.light_shafts && light.shadow_maps_enabled);
    // Air without sunlight would only darken the view.
    let (Some((_, sun)), Ok(camera)) = (sun, camera.single()) else {
        for (id, ..) in &air {
            commands.entity(id).despawn();
        }
        return;
    };
    let density = air_density(sun.back().y, cfg.weather_cover(clock.total_minutes()).1);
    let center = camera.translation();
    if let Ok((_, mut volume, mut transform)) = air.single_mut() {
        volume.density_factor = density;
        transform.translation = center;
        return;
    }
    commands.spawn((
        Name::new("lit_air"),
        FogVolume {
            density_factor: density,
            absorption: 0.,
            scattering: 1.,
            scattering_asymmetry: 0.6,
            // Brighter than physical, so shafts read without thick fog.
            light_intensity: 6.,
            ..default()
        },
        Transform::from_translation(center).with_scale(AIR_SIZE),
        InGame,
    ));
}

#[test]
fn effects_follow_their_settings_and_share_the_depth_prepass() {
    use bevy::{
        anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening, light::VolumetricFog, pbr::ContactShadows,
    };
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .init_resource::<Assets<AutoExposureCompensationCurve>>()
        .insert_resource(CurrentMap(openmm_data::utils::MapName::Outdoor(Default::default())))
        .add_systems(Update, (sync_camera, sync_sun));
    app.world_mut().resource_mut::<GameConfig>().ssao = false;
    app.world_mut().resource_mut::<GameConfig>().light_shafts = false;
    let camera = app.world_mut().spawn(PlayerCamera).id();
    let sun = app.world_mut().spawn(DirectionalLight::default()).id();
    app.update();
    let cam = app.world().entity(camera);
    assert!(!cam.contains::<ContactShadows>() && !cam.contains::<DepthPrepass>());

    let mut cfg = app.world_mut().resource_mut::<GameConfig>();
    cfg.auto_exposure = true;
    cfg.contact_shadows = true;
    cfg.light_shafts = true;
    cfg.sharpening = 0.4;
    cfg.lighting = "classic".into();
    app.update();
    let cam = app.world().entity(camera);
    assert!(cam.contains::<ContactShadows>() && cam.contains::<DepthPrepass>());
    assert!(cam.contains::<VolumetricFog>());
    assert_eq!(cam.get::<MipBias>().unwrap().0, -1.5);
    assert_eq!(
        cam.get::<ContrastAdaptiveSharpening>().unwrap().sharpening_strength,
        0.4
    );
    let exposure = cam.get::<AutoExposure>().unwrap();
    assert_eq!(exposure.range, -7.0..=1.0);
    assert!(
        app.world()
            .resource::<Assets<AutoExposureCompensationCurve>>()
            .contains(&exposure.compensation_curve)
    );
    let light = app.world().entity(sun);
    assert!(light.contains::<VolumetricLight>());
    assert!(light.get::<DirectionalLight>().unwrap().contact_shadows_enabled);

    // Shafts read the sun's shadow map, so they end with it.
    app.world_mut().resource_mut::<GameConfig>().auto_exposure = false;
    app.world_mut().resource_mut::<GameConfig>().shadows = false;
    app.world_mut().resource_mut::<GameConfig>().lighting = "modern".into();
    app.update();
    assert!(!app.world().entity(camera).contains::<VolumetricFog>());
    assert_eq!(app.world().entity(camera).get::<MipBias>().unwrap().0, -0.75);
    app.world_mut().resource_mut::<GameConfig>().lighting = "basic".into();
    app.update();
    assert!(!app.world().entity(camera).contains::<MipBias>());
    assert!(!app.world().entity(camera).contains::<AutoExposure>());
    assert!(!app.world().entity(sun).contains::<VolumetricLight>());
}

#[test]
fn low_sun_and_haze_thicken_the_air() {
    assert!(air_density(0.1, 0.) > 2. * air_density(0.9, 0.));
    assert!(air_density(0.9, 1.) > air_density(0.9, 0.));
}
