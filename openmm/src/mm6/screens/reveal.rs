//! Keep the last loading frame above the HUD while Bevy prepares the new world.
use super::runtime::{ScreenLayer, ScreenLayers};
use crate::mm6::{
    GameState,
    game::map::{
        CurrentMap,
        outdoor::{SpawnProgress, TerrainMaterial},
    },
};
use bevy::{
    prelude::*,
    render::{
        ExtractSchedule, MainWorld, RenderApp, mesh::RenderMesh, render_asset::RenderAssets,
        render_resource::PipelineCache, texture::GpuImage,
    },
};

#[derive(Resource, Default)]
struct Reveal {
    stable: u8,
    elapsed: f32,
    resume: bool,
}

impl Reveal {
    // Extraction sees the previous render. Discard the loading-only sample
    // and allow material specialization to enqueue a pipeline after upload.
    const READY_FRAMES: u8 = 3;
    // Safeguard against a missing asset or a pipeline that can never compile.
    const TIMEOUT: f32 = 10.;
    fn sample(&mut self, ready: bool) {
        self.stable = if ready { self.stable.saturating_add(1) } else { 0 };
    }
}

#[derive(Component)]
struct Cover;

pub(super) fn register(app: &mut App) {
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(ExtractSchedule, poll_renderer);
    }
    app.add_systems(Last, uncover.run_if(resource_exists::<Reveal>))
        .add_systems(OnExit(GameState::Game), cancel.run_if(resource_exists::<Reveal>));
}

/// Leave only the image nodes. The game supplies its own UI camera and layers.
pub(super) fn hold(
    mut commands: Commands,
    mut layers: ResMut<ScreenLayers>,
    mut time: ResMut<Time<Virtual>>,
    entities: Query<(Entity, &ScreenLayer, Option<&ZIndex>)>,
) {
    for (entity, layer, z) in &entities {
        if matches!(layer.0.as_str(), "loading" | "map_loading")
            && let Some(z) = z
        {
            commands.entity(entity).insert((Cover, GlobalZIndex(1000 + z.0)));
        } else {
            commands.entity(entity).despawn();
        }
    }
    layers.screens.clear();
    layers.order.clear();
    commands.insert_resource(Reveal {
        resume: !time.is_paused(),
        ..default()
    });
    time.pause();
}

fn poll_renderer(
    mut world: ResMut<MainWorld>,
    pipelines: Res<PipelineCache>,
    meshes: Res<RenderAssets<RenderMesh>>,
    images: Res<RenderAssets<GpuImage>>,
) {
    if !world.contains_resource::<Reveal>() {
        return;
    }
    let mut ready = pipelines.waiting_pipelines().next().is_none();
    if ready && world.get_resource::<CurrentMap>().is_some_and(|map| !map.0.is_indoor()) {
        let terrain = world
            .query::<(&Mesh3d, &MeshMaterial3d<TerrainMaterial>)>()
            .iter(&world)
            .map(|(mesh, handle)| (mesh.id(), handle.id()))
            .collect::<Vec<_>>();
        ready = !terrain.is_empty()
            && terrain.into_iter().all(|(mesh, handle)| {
                meshes.get(mesh).is_some()
                    && world
                        .resource::<Assets<TerrainMaterial>>()
                        .get(handle)
                        .is_some_and(|mat| {
                            mat.base
                                .base_color_texture
                                .as_ref()
                                .is_some_and(|tex| images.get(tex.id()).is_some())
                                && images.get(mat.extension.water_texture.id()).is_some()
                                && images.get(mat.extension.water_mask.id()).is_some()
                                && images.get(mat.extension.terrain_mips.id()).is_some()
                        })
            })
            && world.get_resource::<SpawnProgress>().is_none_or(|p| p.done >= p.total);
    }
    world.resource_mut::<Reveal>().sample(ready);
}

fn uncover(
    mut commands: Commands,
    mut reveal: ResMut<Reveal>,
    real: Res<Time<Real>>,
    mut time: ResMut<Time<Virtual>>,
    cover: Query<Entity, With<Cover>>,
) {
    if !reveal.is_added() {
        reveal.elapsed += real.delta_secs();
    }
    if reveal.stable < Reveal::READY_FRAMES {
        if reveal.elapsed < Reveal::TIMEOUT {
            return;
        }
        warn!("World renderer readiness timed out");
    }
    for entity in &cover {
        commands.entity(entity).despawn();
    }
    info!("Revealing world after {:.0} ms", reveal.elapsed * 1000.);
    if reveal.resume {
        time.unpause();
    }
    commands.remove_resource::<Reveal>();
}

fn cancel(mut commands: Commands, reveal: Res<Reveal>, mut time: ResMut<Time<Virtual>>) {
    if reveal.resume {
        time.unpause();
    }
    commands.remove_resource::<Reveal>();
}

#[test]
fn pipeline_work_restarts_the_ready_window() {
    let mut reveal = Reveal::default();
    for ready in [true, true, false, true, true] {
        reveal.sample(ready);
        assert!(reveal.stable < Reveal::READY_FRAMES);
    }
    reveal.sample(true);
    assert_eq!(reveal.stable, Reveal::READY_FRAMES);
}

#[test]
fn cover_survives_camera_swap_and_respects_an_existing_pause() {
    for paused in [true, false] {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<ScreenLayers>()
            .add_systems(Startup, hold)
            .add_systems(Last, uncover.run_if(resource_exists::<Reveal>));
        if paused {
            app.world_mut().resource_mut::<Time<Virtual>>().pause();
        }
        let camera = app.world_mut().spawn(ScreenLayer("__camera__".into())).id();
        let image = app.world_mut().spawn((ScreenLayer("loading".into()), ZIndex(2))).id();
        app.update();
        assert!(app.world().get_entity(camera).is_err());
        assert!(app.world().get::<Cover>(image).is_some());
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        for _ in 0..Reveal::READY_FRAMES {
            app.world_mut().resource_mut::<Reveal>().sample(true);
            app.update();
        }
        assert!(app.world().get_entity(image).is_err());
        assert!(!app.world().contains_resource::<Reveal>());
        assert_eq!(app.world().resource::<Time<Virtual>>().is_paused(), paused);
    }
}
