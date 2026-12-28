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

#[test]
#[ignore = "installed MM6 campaign and Town Portal records"]
fn master_town_portal_routes_all_six_choices_through_map_events() {
    use crate::mm6::prepare::loading::LoadRequest;
    use openmm_data::utils::MapName;

    let mut app = campaign();
    app.init_resource::<crate::system::config::GameConfig>();
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    // In picker order, independently of the arrival table's row order.
    let destinations = [
        ("oute3.odm", [-9705, -6858, 161], 1536),
        ("oute2.odm", [3489, -14582, 257], 0),
        ("outd1.odm", [13146, -9194, 1], 0),
        ("outc2.odm", [6991, 13438, 97], 0),
        ("outb2.odm", [-15079, 12878, 161], 1536),
        ("outc1.odm", [-9138, 14518, 97], 0),
    ];
    for (slot, (map, position, facing)) in destinations.into_iter().enumerate() {
        app.world_mut()
            .resource_mut::<ActiveSave>()
            .update_map(&MapName::try_from("d01.blv").unwrap());
        cast(&mut app, TOWN, slot);
        app.update();
        let request = app.world_mut().remove_resource::<LoadRequest>().unwrap();
        assert_eq!(request.map_name, MapName::try_from(map).unwrap());
        assert_eq!(bevy_to_mm6_position(request.spawn_position.unwrap().into()), position);
        assert_eq!(bevy_to_mm6_direction(request.spawn_yaw.unwrap()), facing);
        let save = app.world().resource::<ActiveSave>();
        assert_eq!(save.map_name, request.map_name);
        assert_eq!(bevy_to_mm6_position(save.spawn_position), position);
    }
}

#[test]
#[ignore = "installed MM6 campaign and travel tables"]
fn beacon_keeps_partial_minutes_across_checkpoint_and_expires_at_the_exact_tick() {
    let mut app = campaign();
    app.init_resource::<crate::system::config::GameConfig>();
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    let eye = app.world().resource::<PlayerSettings>().eye_height;
    app.world_mut()
        .spawn((Player, PlayerPhysics::default(), Transform::from_xyz(0., eye, 0.)));
    app.world_mut().spawn((PlayerCamera, Transform::default()));
    let start = 540 * TICKS_PER_MINUTE + 37;
    app.insert_resource(GameTime::from_ticks(start));
    cast(&mut app, SET, 0);
    reload(&mut app);
    let deadline = start + 10 * 7 * 24 * 60 * TICKS_PER_MINUTE;
    let world = app.world();
    let assets = world.resource::<GameAssets>();
    let caster = &world.resource::<ActiveSave>().party.characters[0];
    for (tick, minutes) in [
        (deadline - 257, Some(2)),
        (deadline - 256, Some(1)),
        (deadline - 1, Some(1)),
        (deadline, None),
        (deadline + 1, None),
    ] {
        assert_eq!(
            caster.recall_at_tick(assets.assets(), 0, tick).map(|(_, left)| left),
            minutes
        );
    }
}

#[test]
#[ignore = "installed MM6 beacon book and map archive"]
fn beacon_rechecks_expiry_before_spending_mana_or_queueing_travel() {
    // A valid picker selection may have gone stale by the time the command runs.
    let deadline = 540 * TICKS_PER_MINUTE + 37;
    for (tick, accepted) in [(deadline - 1, true), (deadline, false), (deadline + 1, false)] {
        let mut app = casting::learned_spell(14, 332, 33, 300);
        app.init_resource::<EventQueue>()
            .insert_resource(GameTime::from_ticks(tick))
            .insert_resource(Picker {
                spell: 33,
                choice: Some((RECALL, 0)),
                ..default()
            });
        let destination = Destination {
            map: "d01.blv".into(),
            position: [1, 2, 3],
            direction: 512,
            pitch: -83,
        };
        app.world_mut().resource_scope(|world, mut save: Mut<ActiveSave>| {
            let assets = world.resource::<GameAssets>();
            assert!(save.party.characters[0].mark_until_tick(assets.assets(), 0, &destination, deadline));
        });
        app.world_mut()
            .write_message(casting::Command::Begin { caster: 0, id: 33 });
        app.update();
        let world = app.world_mut();
        let remaining = if accepted { 270 } else { 300 };
        assert_eq!(world.resource::<Party>().members[0].sp, remaining);
        let caster = &world.resource::<ActiveSave>().party.characters[0];
        assert_eq!(caster.sp, i32::from(remaining));
        assert_eq!(caster.recovery_delay > 0, accepted);
        let mut queue = world.resource_mut::<EventQueue>();
        assert_eq!(queue.pop().map(|event| event.beacon), accepted.then_some(true));
        assert!(queue.pop().is_none());
    }
}

#[test]
#[ignore = "installed MM6 portal and beacon destinations"]
fn autosave_cross_map_spells_keep_the_source_and_same_map_recall_skips_writing() {
    use crate::mm6::game::{save::write::autosave::Probe, state::WorldState};
    let mut app = campaign();
    app.init_resource::<crate::system::config::GameConfig>();
    let w = app.world_mut();
    let slot = Probe::install(w);
    w.resource_mut::<UiState>().mode = UiMode::World;
    let eye = w.resource::<PlayerSettings>().eye_height;
    w.spawn((
        Player,
        PlayerPhysics::default(),
        Transform::from_xyz(11., eye + 18., -42.),
    ));
    w.spawn((PlayerCamera, Transform::default()));
    cast(&mut app, SET, 0);
    cast(&mut app, RECALL, 0);
    app.update();
    assert!(!slot.0.exists());
    cast(&mut app, TOWN, 1);
    app.update();
    let saved = slot.read();
    assert_eq!(saved.map_name.filename(), "oute3.odm");
    assert_eq!(saved.party.position, [11, 42, 18]);
    assert_eq!(app.world().resource::<WorldState>().map.name.filename(), "oute2.odm");
    cast(&mut app, RECALL, 0);
    app.update();
    assert_eq!(slot.read().map_name.filename(), "oute2.odm");
    assert_eq!(app.world().resource::<WorldState>().map.name.filename(), "oute3.odm");
}
