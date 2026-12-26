use super::*;
use crate::game::actors::{ActorParams, MonsterAiType};

fn monster() -> Actor {
    Actor::new(ActorParams {
        name: "Test".into(),
        hp: 1000,
        move_speed: 0.,
        position: Vec3::ZERO,
        hostile: true,
        sound_ids: [0; 4],
        tether_distance: 0.,
        attack_range: 1.,
        ddm_id: -1,
        group_id: 0,
        aggro_range: 0.,
        recovery_secs: 0.,
        sprite_half_height: 80.,
        collision_radius: 30.,
        can_fly: false,
        ai_type: MonsterAiType::Normal,
    })
}

#[test]
fn snapshot_tracks_source_slots_across_transitions_and_isolates_campaigns() {
    let source = super::super::slots::new_game_template();
    let mut save = ActiveSave::from_file(source.clone()).unwrap();
    let map = MapName::try_from("oute3.odm").unwrap();
    let dest = MapName::try_from("d01.blv").unwrap();
    save.session.spawn_seed = Some(1234);
    let stream = save.spawn_seed(&map);
    assert_ne!(stream, save.spawn_seed(&dest));
    save.update_map(&dest);
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(CurrentMap(map.clone()))
        .insert_resource(LoadRequest {
            map_name: dest.clone(),
            spawn_position: None,
            spawn_yaw: None,
        })
        .add_systems(Update, snapshot_outgoing);
    let mut actor = monster();
    actor.hp = 31;
    actor.alert();
    actor.attributes |= STAND_GROUND;
    actor.attack_timer = 2.5;
    actor.effects.paralyze_until(99);
    actor.group_id = 6;
    let position = Vec3::new(22.5, -100.25, 8.);
    app.world_mut().spawn((
        Origin::Placed(5),
        actor,
        Transform::from_translation(position),
        MonsterAiMode::Aggro,
    ));
    let mut dead = monster();
    dead.hp = -9;
    let corpse = app
        .world_mut()
        .spawn((Origin::Generated(5), dead, Transform::default(), MonsterAiMode::Wander))
        .id();
    app.update();
    app.world_mut().despawn(corpse);
    app.update();
    let save = app.world().resource::<ActiveSave>();
    assert!(save.actors_on(&dest).is_none());
    let mut world = crate::game::state::WorldState::default();
    let mut party = crate::game::player::party::Party::default();
    let mut clock = crate::game::state::GameTime::default();
    super::super::load::populate_state_from_save(save, &mut world, &mut party, &mut clock);
    let dir = std::env::temp_dir().join(format!(
        "openmm-actors-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let file =
        super::super::write::write_checkpoint(&dir, save, &world, &party, &clock, &Transform::default(), 0.).unwrap();
    let loaded = ActiveSave::from_file(file.clone()).unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
    assert_eq!(stream, loaded.spawn_seed(&map));
    let snapshots = loaded.actors_on(&map).unwrap();
    assert_eq!(snapshots[&Origin::Generated(5)].hp, 0);
    let mut restored = monster();
    restored.hostile = false;
    restored.aggro_range = 1024.;
    let mut pos = Vec3::ZERO;
    let mut mode = MonsterAiMode::Wander;
    snapshots[&Origin::Placed(5)].restore(&mut restored, &mut pos, &mut mode);
    assert_eq!((restored.hp, restored.max_hp, restored.group_id), (31, 1000, 6));
    assert!(restored.at_full_hostility());
    assert_ne!(restored.attributes & STAND_GROUND, 0);
    assert_eq!(restored.attack_timer, 2.5);
    assert!(restored.effects.incapacitated(98));
    assert_eq!(pos, position);
    assert!(mode == MonsterAiMode::Aggro);
    app.world_mut().remove_resource::<LoadRequest>();
    app.insert_resource(ActiveSave::from_file(source).unwrap());
    app.update();
    assert!(app.world().resource::<ActiveSave>().actors_on(&map).is_none());
    assert!(
        ron::from_str::<super::super::Session>("(active:1)")
            .unwrap()
            .actors
            .0
            .is_empty()
    );
}

#[test]
fn old_blv_damage_cannot_transfer_to_a_fixed_actor() {
    let mut history = History::default();
    let row = Snapshot::capture(&monster(), Vec3::ZERO, MonsterAiMode::Wander);
    for map in ["hive.blv", "oute3.odm"] {
        history.0.insert(
            map.to_owned(),
            MapActors::from([(Origin::Placed(0), row.clone()), (Origin::Summoned(0, 0), row.clone())]),
        );
    }
    history.migrate_blv_slots();
    assert!(history.0["oute3.odm"].contains_key(&Origin::Placed(0)));
    let rows = &history.0["hive.blv"];
    assert!(rows.contains_key(&Origin::Generated(0)));
    assert!(rows.contains_key(&Origin::Summoned(0, 0)));
    assert!(!rows.contains_key(&Origin::Placed(0)));
}
