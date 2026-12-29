//! One transparent mesh for MM6's viewport snow. Flake motion stays on the GPU.
use crate::mm6::{
    GameState,
    game::{InGame, map::is_outdoor},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

#[derive(Resource, Default)]
pub(crate) struct Snow(bool);

impl Snow {
    pub(crate) fn set(commands: &mut Commands, effect: u8, on: u8) {
        if effect == 0 {
            commands.insert_resource(Self(on != 0));
        }
    }
}
pub(crate) struct SnowPlugin;
impl Plugin for SnowPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<Flakes>::default())
            .init_resource::<Snow>()
            .add_systems(OnExit(GameState::Game), |mut snow: ResMut<Snow>| snow.0 = false)
            .add_systems(
                PostUpdate,
                apply
                    .run_if(in_state(GameState::Game))
                    .run_if(is_outdoor)
                    .run_if(resource_changed::<Snow>),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Flakes {
    #[uniform(0)]
    color: Vec4,
}
impl Material for Flakes {
    fn vertex_shader() -> ShaderRef {
        "mm6/shaders/snow.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "mm6/shaders/snow.wesl".into()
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

fn apply(
    mut commands: Commands,
    snow: Res<Snow>,
    existing: Query<Entity, With<MeshMaterial3d<Flakes>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Flakes>>,
) {
    if !snow.0 {
        for e in &existing {
            commands.entity(e).despawn();
        }
    } else if existing.is_empty() {
        commands.spawn((
            InGame,
            Mesh3d(meshes.add(flakes())),
            MeshMaterial3d(materials.add(Flakes {
                color: Vec4::new(0.94, 0.97, 1., 0.85),
            })),
            NoFrustumCulling,
        ));
    }
}

fn flakes() -> Mesh {
    // 0x4A75D0 initializes the draw loop to 700.
    particle_quads(700)
}

/// Each quad carries its particle index in Z. The shader supplies the pose.
pub(super) fn particle_quads(count: u16) -> Mesh {
    let mut positions = Vec::new();
    let mut indices = Vec::new();
    for i in 0..count {
        let base = i * 4;
        for [x, y] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            positions.push([x, y, f32::from(i)]);
        }
        indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_indices(Indices::U16(indices))
}

#[test]
#[ignore = "uses the installed OUTC1 and OUTD3 events"]
fn only_weather_selector_zero_changes_snow() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let mut world = World::new();
    let mut count = 0;
    for map in ["outc1", "outd3"] {
        for step in openmm_data::EvtFile::parse(&assets, map)
            .unwrap()
            .events
            .values()
            .flatten()
        {
            if let openmm_data::evt::GameEvent::SetSnow { effect, on } = step.event {
                Snow::set(&mut world.commands(), effect, on);
                world.flush();
                count += 1;
                assert!(world.resource::<Snow>().0);
            }
        }
    }
    assert_eq!(count, 2);
    assert_eq!(flakes().count_vertices(), 2800);
}
