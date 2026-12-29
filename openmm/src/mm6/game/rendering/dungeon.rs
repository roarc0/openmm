//! Dungeon shadows use existing local lights. The wide party fill stays
//! unshadowed, and the eye-adjacent torch never scatters into the camera.
use super::flame::{self, Flame};
use crate::mm6::{
    GameState,
    game::{
        InGame,
        map::{indoor::IndoorLight, is_indoor},
        player::{PartyTorch, PlayerCamera},
        state::GameTime,
    },
};
use crate::system::config::GameConfig;
use bevy::{
    camera::visibility::NoFrustumCulling,
    light::{FogVolume, PointLightShadowMap, VolumetricFog, VolumetricLight},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

pub(super) fn register(app: &mut App) {
    // Cube maps render six faces per source. Only dungeon lights use them.
    app.insert_resource(PointLightShadowMap { size: 512 })
        .add_plugins(MaterialPlugin::<Dust>::default())
        .add_systems(
            Update,
            (lighting, dust)
                .chain()
                .run_if(in_state(GameState::Game))
                .run_if(is_indoor),
        );
}

pub(super) fn shafts(cfg: &GameConfig) -> Option<VolumetricFog> {
    (cfg.torch_shadows && cfg.dungeon_shafts).then_some(VolumetricFog {
        ambient_intensity: 0.,
        step_count: 12,
        ..default()
    })
}

// A point shadow costs six views. Keep the two strongest nearby sources and
// give the current pair a margin so adjacent lamps don't trade every step.
const LIMIT: usize = 2;
type LocalLight = (Or<(With<Flame>, With<IndoorLight>)>, Without<PartyTorch>);

type DungeonAir = (With<FogVolume>, Without<PartyTorch>);

type Lamp<'a> = (
    Entity,
    &'a mut PointLight,
    &'a GlobalTransform,
    &'a InheritedVisibility,
    Has<VolumetricLight>,
    Option<&'a Flame>,
);

fn lighting(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    camera: Query<&GlobalTransform, With<PlayerCamera>>,
    clock: Res<GameTime>,
    mut torches: Query<(&mut PointLight, &mut Transform), With<PartyTorch>>,
    mut lamps: Query<Lamp, LocalLight>,
    mut air: Query<(Entity, &mut Transform), DungeonAir>,
) {
    let Ok(cam) = camera.single() else { return };
    let center = cam.translation();
    for (mut light, mut pose) in &mut torches {
        let offset = if cfg.torch_shadows && cfg.flicker {
            let frame = flame::sample(&clock);
            let variation = crate::shared::sun::flame_variation;
            Vec3::new(variation(frame, 0., 1.), variation(frame, 2., 2.), 0.) * 22.
        } else {
            Vec3::ZERO
        };
        pose.set_if_neq(Transform::from_translation(Vec3::NEG_Y * 60. + offset));
        if light.shadow_maps_enabled != cfg.torch_shadows {
            light.shadow_maps_enabled = cfg.torch_shadows;
        }
    }
    let mut best = [(f32::INFINITY, Entity::PLACEHOLDER, Vec3::ZERO); LIMIT];
    if cfg.torch_shadows {
        for (id, light, pose, visible, _, flame) in &lamps {
            if !visible.get() || light.intensity <= 0. {
                continue;
            }
            let pos = pose.translation();
            let d = center.distance_squared(pos);
            if d > 1800_f32.powi(2) {
                continue;
            }
            // Rank by steady output so a flicker never reallocates a cubemap.
            let intensity = flame.map_or(light.intensity, |f| f.base);
            let score = (d + 10000.) / intensity * if light.shadow_maps_enabled { 0.8 } else { 1. };
            // A BLV light and a decoration can represent the same fixture.
            let slot = best
                .iter()
                .position(|&(s, _, p)| s.is_finite() && p.distance_squared(pos) < 16. * 16.)
                .unwrap_or(LIMIT - 1);
            if score < best[slot].0 {
                best[slot] = (score, id, pos);
                if best[1].0 < best[0].0 {
                    best.swap(0, 1);
                }
            }
        }
    }
    let mut lit_air = false;
    for (id, mut light, _, _, scattering, flame) in &mut lamps {
        let selected = best.iter().any(|&(_, e, _)| id == e);
        if light.shadow_maps_enabled != selected {
            light.shadow_maps_enabled = selected;
        }
        // Fixed map lights can be buried in masonry. Only actual flames
        // illuminate dust, avoiding a full-screen haze in unlit corridors.
        let scatter = selected && cfg.dungeon_shafts && flame.is_some();
        lit_air |= scatter;
        if scattering != scatter {
            if scatter {
                commands.entity(id).insert(VolumetricLight);
            } else {
                commands.entity(id).remove::<VolumetricLight>();
            }
        }
    }
    if !lit_air {
        for (id, _) in &air {
            commands.entity(id).despawn();
        }
    } else if let Ok((_, mut transform)) = air.single_mut() {
        transform.translation = center;
    } else {
        commands.spawn((
            InGame,
            FogVolume {
                density_factor: 0.00006,
                absorption: 0.,
                scattering: 1.,
                light_intensity: 1.4,
                ..default()
            },
            Transform::from_translation(center).with_scale(Vec3::splat(3000.)),
        ));
    }
}

// One depth-tested draw for both clouds. The game clock pauses the drift.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Dust {
    #[uniform(0)]
    lamps: [Vec4; LIMIT],
    #[uniform(1)]
    seconds: f32,
}

impl Material for Dust {
    fn vertex_shader() -> ShaderRef {
        "mm6/shaders/dust.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

fn dust(
    mut commands: Commands,
    clock: Res<GameTime>,
    sources: Query<(&GlobalTransform, &PointLight), With<VolumetricLight>>,
    clouds: Query<(Entity, &MeshMaterial3d<Dust>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Dust>>,
) {
    let mut lamps = [Vec4::ZERO; LIMIT];
    if sources.is_empty() {
        for (id, _) in &clouds {
            commands.entity(id).despawn();
        }
        return;
    }
    for (lamp, (pose, light)) in lamps.iter_mut().zip(&sources) {
        *lamp = pose.translation().extend((light.intensity / 15_000_000.).min(1.));
    }
    use openmm_data::utils::time::TICKS_PER_REAL_SECOND;
    let seconds = (clock.ticks() % (TICKS_PER_REAL_SECOND * 256)) as f32 / TICKS_PER_REAL_SECOND as f32;
    let dust = Dust { lamps, seconds };
    if let Ok((_, handle)) = clouds.single() {
        if let Some(mut material) = materials.get_mut(&handle.0) {
            *material = dust;
        }
    } else {
        commands.spawn((
            InGame,
            Mesh3d(meshes.add(super::snow::particle_quads(256))),
            MeshMaterial3d(materials.add(dust)),
            NoFrustumCulling,
        ));
    }
}

#[test]
fn dungeon_shadow_budget_tracks_real_flames_and_releases_disabled_effects() {
    let mut app = App::new();
    let mut cfg = GameConfig::default();
    cfg.torch_shadows = true;
    cfg.dungeon_shafts = true;
    cfg.shadows = false;
    assert!(shafts(&cfg).is_some());
    app.insert_resource(cfg)
        .init_resource::<GameTime>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Dust>>()
        .add_systems(Update, (lighting, dust).chain());
    let world = app.world_mut();
    world.spawn((PlayerCamera, GlobalTransform::IDENTITY));
    let core = world.spawn((PartyTorch, PointLight::default())).id();
    let fill = world.spawn(PointLight::default()).id();
    let spawn = |world: &mut World, x: f32, intensity| {
        world
            .spawn((
                IndoorLight { slot: 0, intensity },
                PointLight { intensity, ..default() },
                GlobalTransform::from_translation(Vec3::X * x),
                InheritedVisibility::VISIBLE,
            ))
            .id()
    };
    let weak = spawn(world, 101., 100.);
    let flame = spawn(world, 100., 500.);
    world.entity_mut(flame).insert(Flame::new(500., [0; 3], 2.));
    let fixed = spawn(world, 200., 500.);
    let third = spawn(world, 300., 500.);
    let casts = |app: &App, id| app.world().get::<PointLight>(id).unwrap().shadow_maps_enabled;
    app.update();
    assert!(casts(&app, core) && casts(&app, flame) && casts(&app, fixed));
    assert!(!casts(&app, fill) && !casts(&app, weak) && !casts(&app, third));
    assert!(app.world().get::<VolumetricLight>(flame).is_some());
    assert!(app.world().get::<VolumetricLight>(fixed).is_none());
    assert_eq!(app.world_mut().query::<&FogVolume>().iter(app.world()).count(), 1);
    app.world_mut().resource_mut::<GameConfig>().dungeon_shafts = false;
    app.update();
    assert!(casts(&app, flame));
    assert!(app.world().get::<VolumetricLight>(flame).is_none());
    assert_eq!(
        app.world_mut()
            .query::<&MeshMaterial3d<Dust>>()
            .iter(app.world())
            .count(),
        0
    );
    app.world_mut().resource_mut::<GameConfig>().dungeon_shafts = true;
    app.world_mut().get_mut::<PointLight>(flame).unwrap().intensity = 0.;
    app.update();
    assert!(!casts(&app, flame) && casts(&app, third));
    assert_eq!(app.world_mut().query::<&FogVolume>().iter(app.world()).count(), 0);
    app.world_mut().resource_mut::<GameConfig>().torch_shadows = false;
    app.update();
    assert!(!casts(&app, core) && !casts(&app, fixed));
    assert!(shafts(app.world().resource::<GameConfig>()).is_none());
}
