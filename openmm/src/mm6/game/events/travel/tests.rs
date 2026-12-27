use super::*;
use crate::mm6::game::{
    map::{
        CurrentMap,
        coords::{bevy_to_mm6_pitch, mm6_to_bevy_pitch, mm6_to_bevy_yaw},
    },
    player::spawn_player,
    save::campaign_tests::{campaign, reload},
    ui::{UiMode, UiState},
};
use bevy::ecs::system::RunSystemOnce;

fn cast(app: &mut App, panel: &'static str, slot: usize) {
    let spell = if panel == TOWN { 31 } else { 33 };
    app.insert_resource(Picker {
        spell,
        choice: Some((panel, slot)),
        ..default()
    });
    app.world_mut()
        .run_system_once(
            move |mut travel: Travel,
                  mut party: ResMut<Party>,
                  mut save: ResMut<ActiveSave>,
                  clock: Res<GameTime>,
                  assets: Res<GameAssets>| {
                assert!(travel.cast(
                    spell,
                    10,
                    2,
                    &mut party,
                    &mut save,
                    &clock,
                    false,
                    None,
                    &assets,
                    &mut Vec::new()
                ));
            },
        )
        .unwrap();
}

#[test]
#[ignore = "installed MM6 campaign and travel tables"]
fn beacon_restores_camera_through_both_event_paths() {
    let mut app = campaign();
    app.init_resource::<crate::system::config::GameConfig>();
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    let eye = app.world().resource::<PlayerSettings>().eye_height;
    let original = app.world().resource::<ActiveSave>().map_name.clone();
    let pose = Transform::from_xyz(0., eye, 0.).with_rotation(Quat::from_rotation_y(mm6_to_bevy_yaw(0)));
    let body = app.world_mut().spawn((Player, PlayerPhysics::default(), pose)).id();
    let camera = app.world_mut().spawn((PlayerCamera, Transform::default())).id();
    let view = |pitch| Transform::from_rotation(Quat::from_rotation_x(mm6_to_bevy_pitch(pitch)));
    let pitch = |tf: &Transform| bevy_to_mm6_pitch(tf.rotation.to_euler(EulerRot::YXZ).1);
    for (slot, angle) in [112, -83, 0].into_iter().enumerate() {
        app.world_mut().entity_mut(camera).insert(view(angle));
        cast(&mut app, SET, slot);
        reload(&mut app);
        app.world_mut()
            .entity_mut(body)
            .insert(Transform::from_xyz(17., 300., -45.));
        app.world_mut().entity_mut(camera).insert(view(34));
        cast(&mut app, RECALL, slot);
        app.update();
        let actual = app.world().get::<Transform>(body).unwrap();
        assert_eq!(actual.translation, pose.translation);
        assert_eq!(bevy_to_mm6_direction(actual.rotation.to_euler(EulerRot::YXZ).0), 0);
        assert_eq!(pitch(app.world().get::<Transform>(camera).unwrap()), angle);
    }
    // Same-map Town Portal keeps the current camera tilt.
    app.world_mut().entity_mut(camera).insert(view(34));
    cast(&mut app, TOWN, 0);
    app.update();
    assert_eq!(pitch(app.world().get::<Transform>(camera).unwrap()), 34);
    assert_eq!(app.world().get::<Transform>(body).unwrap().translation.x, -9705.);
    app.world_mut().despawn(body);
    app.world_mut().despawn(camera);
    // Stage a different map and run the actual player spawn after each transfer.
    for (slot, angle) in [112, -83, 0].into_iter().enumerate() {
        app.world_mut()
            .resource_mut::<ActiveSave>()
            .update_map(&openmm_data::utils::MapName::try_from("d01.blv").unwrap());
        cast(&mut app, RECALL, slot);
        app.update();
        assert_eq!(
            app.world()
                .resource::<crate::mm6::prepare::loading::LoadRequest>()
                .map_name,
            original
        );
        app.insert_resource(CurrentMap(original.clone()));
        app.world_mut().run_system_once(spawn_player).unwrap();
        let world = app.world_mut();
        let tf = world
            .query_filtered::<&Transform, With<PlayerCamera>>()
            .single(world)
            .unwrap();
        assert_eq!(pitch(tf), angle);
        assert_eq!(
            world
                .query_filtered::<&Transform, With<Player>>()
                .single(world)
                .unwrap()
                .translation,
            pose.translation
        );
        assert!(world.resource::<ActiveSave>().pending_beacon_pitch.is_none());
        let entity = world.query_filtered::<Entity, With<Player>>().single(world).unwrap();
        world.despawn(entity);
    }
}
