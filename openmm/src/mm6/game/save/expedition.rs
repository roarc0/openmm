//! Shared headless campaign geometry, player input and physics.
use super::ActiveSave;
use crate::mm6::{
    assets::GameAssets,
    game::{
        interaction::clickable::Faces,
        map::{
            collision::BuildingColliders,
            indoor::{self, BlvDoors},
        },
        player::{Player, PlayerPhysics, SpeedMultiplier, walk_schedule},
        state::WorldState,
        ui::{UiMode, UiState},
    },
    prepare::loading::{LoadRequest, LoadingProgress, PreparedIndoorWorld, step_build_models},
};
use bevy::{
    ecs::world::CommandQueue,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use openmm_data::blv::Blv;

// The recorded walks, chest interactions and strafes use Classic keys and speed.
pub(super) fn classic_config() -> crate::system::config::GameConfig {
    use crate::system::config::{GameConfig, Profile};
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Classic);
    cfg
}

pub(super) fn prepare(w: &mut World) {
    let save = w.resource::<ActiveSave>();
    let request = LoadRequest {
        map_name: save.map_name.clone(),
        spawn_position: Some(save.spawn_position.into()),
        spawn_yaw: Some(save.spawn_yaw),
    };
    let assets = w.resource::<GameAssets>();
    let mut progress = LoadingProgress::default();
    progress.blv = Some(Blv::load(assets.assets(), &request.map_name.filename()).unwrap());
    let mut queue = CommandQueue::default();
    step_build_models(
        &mut progress,
        assets,
        &request,
        &mut Commands::new(&mut queue, w),
        save,
        w.get_resource::<WorldState>(),
    );
    queue.apply(w);
    let doors = w.remove_resource::<BlvDoors>().unwrap_or_else(|| {
        let save = w.resource::<ActiveSave>();
        let mut doors = indoor::build_blv_doors(&w.resource::<PreparedIndoorWorld>().doors);
        save.restore_doors(&save.map_name, &mut doors);
        doors
    });
    indoor::install_geometry(
        &mut Commands::new(&mut queue, w),
        w.resource::<PreparedIndoorWorld>(),
        doors,
    );
    queue.apply(w);
}

pub(super) fn unload(w: &mut World) {
    w.remove_resource::<PreparedIndoorWorld>();
    w.remove_resource::<crate::mm6::game::map::collision::BuildingColliders>();
    w.remove_resource::<indoor::DoorColliders>();
    w.remove_resource::<indoor::OccluderFaces>();
    w.remove_resource::<indoor::TouchTriggerFaces>();
    w.remove_resource::<Faces>();
}

pub(super) fn pick(w: &mut World, origin: Vec3, ray: Vec3) -> Option<u16> {
    let limit = w
        .resource_mut::<indoor::OccluderFaces>()
        .min_hit_t_max(origin, ray, 512.);
    w.resource::<Faces>()
        .faces
        .iter()
        .filter_map(|f| f.hit_distance(origin, ray, limit).map(|t| (t, f.event_id)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, event)| event)
}

/// Stage a floor-supported view of an installed target. This checks local
/// sight and reach, not whether the party can walk here from the entrance.
pub(super) fn nearby_view(w: &mut World, target: Vec3, face_event: Option<u16>) -> Option<Transform> {
    let height = w.resource::<crate::mm6::game::player::PlayerSettings>().eye_height;
    for offset in [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X] {
        let mut eye = target + offset * 240.;
        let Some(floor) = w
            .resource::<BuildingColliders>()
            .floor_height_at(eye.x, eye.z, target.y, 0.)
        else {
            continue;
        };
        eye.y = floor + height;
        if eye.distance(target) >= 512. {
            continue;
        }
        let pose = Transform::from_translation(eye).looking_at(target, Vec3::Y);
        let visible = match face_event {
            Some(id) => pick(w, eye, *pose.forward()) == Some(id),
            None => !w.resource_mut::<indoor::OccluderFaces>().blocked(eye, target),
        };
        if visible {
            return Some(pose);
        }
    }
    None
}

/// Use a staged camera pose but run the same visibility, sprite and interaction
/// systems as a player. A transparent pixel or nearer wall can reject the hit.
pub(super) fn interact(w: &mut World, pose: Transform, key: KeyCode) {
    use crate::mm6::game::{
        interaction::world_interact::world_interact_system,
        map::spatial_index::{EntitySpatialIndex, rebuild_and_cull},
        player::PlayerCamera,
        sprites::loading::update_sprite_sheets,
    };
    use bevy::camera::CameraProjection;
    w.init_resource::<crate::system::config::GameConfig>();
    #[cfg(feature = "perf_log")]
    w.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
    w.init_resource::<EntitySpatialIndex>();
    w.init_resource::<ButtonInput<MouseButton>>();
    w.init_resource::<ButtonInput<KeyCode>>();
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection {
        fov: 60_f32.to_radians(),
        ..default()
    }
    .get_clip_from_view();
    let view = w.spawn((PlayerCamera, camera, GlobalTransform::from(pose))).id();
    w.resource_mut::<ButtonInput<KeyCode>>().press(key);
    let mut frame = Schedule::default();
    frame.add_systems((rebuild_and_cull, update_sprite_sheets, world_interact_system).chain());
    frame.run(w);
    w.resource_mut::<ButtonInput<KeyCode>>().reset(key);
    w.despawn(view);
}

pub(super) struct Walker {
    player: Entity,
    window: Entity,
    tick: Schedule,
}

impl Walker {
    pub(super) fn new(w: &mut World, eye: Vec3) -> Self {
        let player = w.spawn((Player, Transform::from_translation(eye))).id();
        Self::attach(w, player)
    }

    pub(super) fn attach(w: &mut World, player: Entity) -> Self {
        assert!(w.contains_resource::<BuildingColliders>());
        w.resource_mut::<UiState>().mode = UiMode::World;
        assert!(!w.resource::<WorldState>().player.fly_mode);
        w.init_resource::<SpeedMultiplier>();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowUp);
        if w.resource::<WorldState>().player.is_running {
            keys.press(KeyCode::ShiftLeft);
        }
        w.insert_resource(keys);
        let window = w
            .spawn((
                PrimaryWindow,
                CursorOptions {
                    grab_mode: CursorGrabMode::Locked,
                    ..default()
                },
            ))
            .id();
        w.entity_mut(player).insert(PlayerPhysics::default());
        Self {
            player,
            window,
            tick: walk_schedule(),
        }
    }

    pub(super) fn advance(&mut self, w: &mut World) {
        self.tick.run(w);
        w.resource_mut::<ButtonInput<KeyCode>>().clear();
    }

    pub(super) fn towards(&mut self, w: &mut World, destination: Vec2) -> Vec3 {
        use crate::mm6::game::player::party::turns::Round;
        w.init_resource::<Round>();
        for _ in 0..1800 {
            let eye = w.get::<Transform>(self.player).unwrap().translation;
            let delta = destination - eye.xz();
            if delta.length() <= 12. {
                return eye;
            }
            w.get_mut::<Transform>(self.player)
                .unwrap()
                .look_to(Vec3::new(delta.x, 0., delta.y), Vec3::Y);
            w.resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f64(1. / 60.));
            self.advance(w);
            // Waypoint walks bypass Update. Combat callers of advance() already
            // run turns::update and must not spend the same recovery ticks twice.
            let dt = w.resource::<Time>().delta_secs();
            w.resource_scope(|w, mut round: Mut<Round>| {
                round.advance_recovery(&mut w.resource_mut::<ActiveSave>(), dt);
            });
            let after = w.resource::<WorldState>().player.position;
            assert!(
                eye.xz().distance(after.xz()) <= 24.,
                "unexpected step {eye:?} -> {after:?}"
            );
        }
        panic!(
            "blocked walking to {destination:?} at {:?}",
            w.resource::<WorldState>().player.position
        );
    }

    pub(super) fn finish(self, w: &mut World) -> Vec3 {
        let eye = w.get::<Transform>(self.player).unwrap().translation;
        w.despawn(self.player);
        w.despawn(self.window);
        w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        eye
    }
}
