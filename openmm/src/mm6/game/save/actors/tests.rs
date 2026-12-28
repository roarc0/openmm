use super::*;
use crate::mm6::game::actors::{ActorParams, MonsterAiType};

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
    let dir = std::env::temp_dir().join(format!(
        "openmm-actors-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let source = super::super::test_template(&dir);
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
    actor.knockback = Vec3::X * 500.;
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
    let mut world = crate::mm6::game::state::WorldState::default();
    let mut party = crate::mm6::game::player::party::Party::default();
    let mut clock = crate::mm6::game::state::GameTime::default();
    super::super::load::populate_state_from_save(save, &mut world, &mut party, &mut clock);
    let file =
        super::super::write::write_checkpoint(&dir, save, &world, &party, &clock, &Transform::default(), 0.).unwrap();
    let loaded = ActiveSave::from_file(file.clone()).unwrap();
    std::fs::remove_file(file).unwrap();
    assert_eq!(stream, loaded.spawn_seed(&map));
    let snapshots = loaded.actors_on(&map).unwrap();
    assert_eq!(snapshots[&Origin::Generated(5)].hp, 0);
    let mut restored = monster();
    restored.hostile = false;
    restored.aggro_range = 1024.;
    let mut pos = Vec3::ZERO;
    let mut mode = MonsterAiMode::Wander;
    snapshots[&Origin::Placed(5)].restore(&mut restored, &mut pos, &mut mode, 0);
    assert_eq!((restored.hp, restored.max_hp, restored.group_id), (31, 1000, 6));
    assert!(restored.at_full_hostility());
    assert_ne!(restored.attributes & STAND_GROUND, 0);
    assert_eq!(restored.attack_timer, 2.5);
    assert_eq!(restored.knockback, Vec3::X * 500.);
    assert!(restored.effects.incapacitated(98));
    assert_eq!(pos, position);
    assert!(mode == MonsterAiMode::Aggro);
    app.world_mut().remove_resource::<LoadRequest>();
    app.insert_resource(ActiveSave::from_file(source.clone()).unwrap());
    std::fs::remove_file(source).unwrap();
    std::fs::remove_dir(dir).unwrap();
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

#[test]
#[ignore = "installed MM6 campaign template"]
fn imported_dungeon_uses_native_day_until_refilled() {
    let mut save = ActiveSave::from_file(super::super::slots::new_game_template()).unwrap();
    let map = MapName::Indoor("d01".into());
    let mut header = [0; 8];
    header[4..].copy_from_slice(&12u32.to_le_bytes());
    save.session = Default::default();
    let refill = save.session.refills.entry(map.filename()).or_default();
    refill.import_day(&header);
    assert!(!save.enter_encounter_map(&map, 17 * 1440, 7, false));
    assert!(!save.rebuilt_roster(&map));
    assert!(save.enter_encounter_map(&map, 18 * 1440, 7, false));
    let seed = save.spawn_seed(&map);
    save.session = ron::from_str(&ron::to_string(&save.session).unwrap()).unwrap();
    save.session
        .refills
        .get_mut(&map.filename())
        .unwrap()
        .import_day(&header);
    assert!(save.rebuilt_roster(&map));
    assert!(!save.enter_encounter_map(&map, 19 * 1440, 7, true));
    assert_eq!(seed, save.spawn_seed(&map));
    assert!(save.enter_encounter_map(&map, 25 * 1440, 7, true));
    assert_ne!(seed, save.spawn_seed(&map));
}

#[test]
#[ignore = "uses the installed campaign and map table"]
fn encounter_refills_use_elapsed_days_and_preserve_quest_slots() {
    let assets = crate::mm6::assets::GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let map = save.map_name.clone();
    let interval = assets.data().mapstats.get(&map.filename()).unwrap().respawn_days;
    assert_eq!(interval, 168);
    save.collect_ground_item(&map, 38);
    save.session = ron::from_str(&ron::to_string(&save.session).unwrap()).unwrap();
    let deadline = u64::from(interval) * 1440;
    let seed = save.spawn_seed(&map);
    assert!(!save.enter_encounter_map(&map, 540, interval, false));
    let row = Snapshot::capture(&monster(), Vec3::ZERO, MonsterAiMode::Wander);
    save.session.actors.0.insert(
        map.filename(),
        [Origin::Generated(0), Origin::Placed(0), Origin::Summoned(0, 0)]
            .into_iter()
            .map(|id| (id, row.clone()))
            .collect(),
    );
    assert!(!save.spawn_plan(&map, 0).legacy_slots);
    // Previous checkpoints have generated slots but no complete_packs field.
    save.session
        .refills
        .insert(map.filename(), ron::from_str("(day:1,generation:0)").unwrap());
    assert!(save.spawn_plan(&map, 0).legacy_slots);
    assert!(!save.enter_encounter_map(&map, deadline - 1, interval, true));
    save.session = ron::from_str(&ron::to_string(&save.session).unwrap()).unwrap();
    assert!(!save.enter_encounter_map(&map, deadline - 1, interval, false));
    assert_eq!(seed, save.spawn_seed(&map));
    let rows = save.ground_items(assets.assets(), &map);
    assert_eq!(rows.len(), 41);
    assert!(!rows.iter().any(|r| r.slot == 38));
    assert!(save.enter_encounter_map(&map, deadline, interval, true));
    assert_eq!(save.ground_items(assets.assets(), &map).len(), 42);
    assert_ne!(seed, save.spawn_seed(&map));
    assert!(!save.spawn_plan(&map, 0).legacy_slots);
    assert!(!save.enter_encounter_map(&map, deadline + 1, interval, true));
    let slots = save.actors_on(&map).unwrap();
    assert!(!slots.contains_key(&Origin::Generated(0)));
    assert!(slots.contains_key(&Origin::Placed(0)) && slots.contains_key(&Origin::Summoned(0, 0)));
}

#[test]
#[ignore = "installed MM6 save000 New Sorpigal roster"]
fn imported_checkpoint_writes_only_the_native_placed_slot() {
    use openmm_data::{assets::ddm::Ddm, save::file::SaveFile};
    let path = std::path::PathBuf::from(openmm_data::get_data_path())
        .parent()
        .unwrap()
        .join("Saves/save000.mm6");
    let original = std::fs::read(&path).unwrap();
    let before = SaveFile::open(&path).unwrap().get_file_ci("oute3.ddm").unwrap();
    let mut save = ActiveSave::from_file(path.clone()).unwrap();
    let mut actor = monster();
    actor.hp = 0;
    actor.alert();
    let row = Snapshot::capture(&actor, Vec3::new(10., 130., -20.), MonsterAiMode::Wander);
    save.session.actors.0.insert(
        "oute3.odm".into(),
        MapActors::from([(Origin::Placed(1), row.clone()), (Origin::Generated(0), row)]),
    );
    let mut world = crate::mm6::game::state::WorldState::default();
    let mut party = crate::mm6::game::player::party::Party::default();
    let mut clock = crate::mm6::game::state::GameTime::default();
    super::super::load::populate_state_from_save(&save, &mut world, &mut party, &mut clock);
    let dir = std::env::temp_dir().join(format!(
        "openmm-native-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let file =
        super::super::write::write_checkpoint(&dir, &save, &world, &party, &clock, &Transform::default(), 0.).unwrap();
    let mut after = SaveFile::open(&file).unwrap().get_file_ci("oute3.ddm").unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
    let actors = Ddm::parse_from_data(&after).unwrap();
    assert_eq!(actors[1].position, [10, 20, 50]);
    assert_eq!((actors[1].hp, actors[1].ai_state), (0, 5));
    let base = 1948 + 548;
    assert_eq!(after[base + 0x3e], 4);
    for range in [0x28..0x2a, 0x3e..0x3f, 0x7e..0x84, 0xa0..0xa4] {
        let span = base + range.start..base + range.end;
        after[span.clone()].copy_from_slice(&before[span]);
    }
    assert!(after == before);
    assert!(std::fs::read(path).unwrap() == original);
}

#[test]
#[ignore = "installed MM6 imported outdoor map"]
fn imported_chest_and_actor_share_one_native_delta() {
    use openmm_data::{
        assets::ddm::Ddm,
        save::{file::SaveFile, inventory::chest::Chest},
    };
    let assets = crate::mm6::assets::GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let path = std::path::PathBuf::from(openmm_data::get_data_path())
        .parent()
        .unwrap()
        .join("Saves/save000.mm6");
    let original = std::fs::read(&path).unwrap();
    let mut save = ActiveSave::from_file(path.clone()).unwrap();
    let map = MapName::try_from("oute3.odm").unwrap();
    let mut actor = monster();
    actor.hp = 0;
    let row = Snapshot::capture(&actor, Vec3::new(10., 130., -20.), MonsterAiMode::Wander);
    save.session
        .actors
        .0
        .insert(map.filename(), MapActors::from([(Origin::Placed(1), row)]));
    let a = assets.assets();
    // The imported save can already have an empty chest. Start from the
    // same placed map fixture regardless of the player's earlier choices.
    let chest = Chest::load(a, &mut save.party, None, &map, 1, |n| match n {
        100 => 25,
        5 => 1,
        _ => 0,
    })
    .unwrap();
    save.session.chests.insert((map.filename(), 1), chest);
    let (chest, party) = save.chest(a, &map, 1).unwrap();
    chest.flags &= !1;
    let (cell, _) = chest.items().find(|&(_, id)| id == 197).unwrap();
    chest.take(a, cell, &mut party.characters[0]).unwrap();
    let mut expected = chest.items().collect::<Vec<_>>();
    assert!(!expected.is_empty());
    let mut world = crate::mm6::game::state::WorldState::default();
    let mut party = crate::mm6::game::player::party::Party::default();
    let mut clock = crate::mm6::game::state::GameTime::default();
    super::super::load::populate_state_from_save(&save, &mut world, &mut party, &mut clock);
    let dir = std::env::temp_dir().join(format!(
        "openmm-native-chest-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let file =
        super::super::write::write_checkpoint(&dir, &save, &world, &party, &clock, &Transform::default(), 0.).unwrap();
    let native = SaveFile::open(&file).unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
    let delta = native.get_file_ci("oute3.ddm").unwrap();
    assert_eq!(Ddm::parse_from_data(&delta).unwrap()[1].hp, 0);
    let chest = Chest::load(a, &mut save.party, Some(&native), &map, 1, |_| 0).unwrap();
    assert_eq!(chest.flags & 1, 0);
    let mut found = chest.items().collect::<Vec<_>>();
    found.sort_unstable();
    expected.sort_unstable();
    assert_eq!(found, expected);
    assert!(std::fs::read(path).unwrap() == original);
}

#[test]
fn native_pack_old_lizard_snapshots_keep_deaths_and_real_damage() {
    for (hp, max, expected) in [(1, 1, 280), (0, 1, 0), (1, 280, 1)] {
        let mut old = monster();
        old.hp = hp;
        old.max_hp = max;
        let row = Snapshot::capture(&old, Vec3::ZERO, MonsterAiMode::Wander);
        let mut actual = monster();
        actual.max_hp = 280;
        let mut pos = Vec3::ZERO;
        let mut mode = MonsterAiMode::Wander;
        row.restore(&mut actual, &mut pos, &mut mode, 31);
        assert_eq!((actual.hp, actual.max_hp), (expected, 280));
    }
}

#[test]
fn pending_corpse_keeps_the_roll_and_reads_legacy_ids() {
    use openmm_data::save::inventory::rewards::LootItem;
    let mut actor = monster();
    let mut record = [0; 28];
    record[0] = 50;
    record[4] = 2;
    record[8] = 7;
    actor.reanimated = true;
    actor.pending_loot = Some((LootItem::Generated(record), true));
    let snapshot = Snapshot::capture(&actor, Vec3::ZERO, MonsterAiMode::Wander);
    let restored: Snapshot = ron::from_str(&ron::to_string(&snapshot).unwrap()).unwrap();
    let mut loaded = monster();
    restored.restore(&mut loaded, &mut Vec3::default(), &mut MonsterAiMode::Wander, 1);
    assert!(loaded.reanimated);
    assert_eq!(loaded.pending_loot, actor.pending_loot);
    assert_eq!(
        ron::from_str::<(LootItem, bool)>("(301,false)").unwrap(),
        (LootItem::Fixed(301), false)
    );
}

#[test]
#[ignore = "installed MM6 campaign and map table"]
fn dungeon_refill_replaces_fixed_and_generated_slots_on_load() {
    let assets = crate::mm6::assets::GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    for name in ["d01", "d02"] {
        let map = MapName::Indoor(name.into());
        let interval = assets.data().mapstats.get(&map.filename()).unwrap().respawn_days;
        assert_eq!(interval, 672);
        assert!(!save.enter_encounter_map(&map, 540, interval, true));
        let seed = save.spawn_seed(&map);
        let mut row = Snapshot::capture(&monster(), Vec3::ZERO, MonsterAiMode::Wander);
        row.removed = true;
        save.session.actors.0.insert(
            map.filename(),
            [Origin::Generated(0), Origin::Placed(0)]
                .into_iter()
                .map(|id| (id, row.clone()))
                .collect(),
        );
        save.session = ron::from_str(&ron::to_string(&save.session).unwrap()).unwrap();
        let deadline = 1440 * u64::from(interval);
        assert!(!save.enter_encounter_map(&map, deadline - 1, interval, true));
        assert!(save.actors_on(&map).unwrap()[&Origin::Placed(0)].removed);
        assert!(save.enter_encounter_map(&map, deadline, interval, false));
        assert!(save.rebuilt_roster(&map));
        assert!(save.actors_on(&map).is_none());
        assert_ne!(seed, save.spawn_seed(&map));
        assert!(!save.enter_encounter_map(&map, deadline + 1, interval, false));
    }
}
