//! Shared headless campaign geometry, player input and physics.
use super::ActiveSave;
use crate::mm6::{
    assets::GameAssets,
    game::{
        map::{
            collision::BuildingColliders,
            indoor::{self, BlvDoors},
        },
        player::{Player, PlayerKeyBindings, PlayerPhysics, SpeedMultiplier, walk_schedule},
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
    let doors = w.remove_resource::<BlvDoors>().unwrap();
    indoor::install_geometry(
        &mut Commands::new(&mut queue, w),
        w.resource::<PreparedIndoorWorld>(),
        doors,
    );
    queue.apply(w);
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
        w.init_resource::<PlayerKeyBindings>();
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
