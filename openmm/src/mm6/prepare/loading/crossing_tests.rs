//! Installed-map regression tests for the connected outdoor grid.
use super::*;
use crate::system::config::Profile;

#[test]
fn startup_workers_respect_cpu_and_map_limits() {
    assert_eq!(startup_workers(1, 4), 1);
    assert_eq!(startup_workers(8, 9), 4);
    assert_eq!(startup_workers(32, 9), 6);
    assert_eq!(startup_workers(12, 4), 4);
    assert_eq!(startup_workers(12, 0), 0);
}

#[test]
#[ignore = "requires installed MM6 maps and new.lod"]
fn new_sorpigal_round_trip_preserves_slots_without_a_load() {
    round_trip(OdmName::default(), Profile::Custom);
}

#[test]
#[ignore = "requires installed MM6 maps and new.lod"]
fn outc3_outc2_round_trip_keeps_scenery_in_place() {
    round_trip("outc3".parse().unwrap(), Profile::Modern);
}

fn round_trip(home: OdmName, profile: Profile) {
    use crate::mm6::game::{
        actors::Actor,
        events::{MapEvents, scripting},
        map::outdoor as terrain,
        player::Player,
        save::actors::Origin,
        sound::music::PlayMusicEvent,
        sprites::material::SpriteMaterial,
        state::GameTime,
    };
    use bevy::ecs::system::RunSystemOnce;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin));
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    save.update_map(&MapName::Outdoor(home.clone()));
    let north = home.go_north().unwrap();
    let mut cfg = GameConfig::default();
    cfg.open_world = true;
    cfg.apply_profile(profile);
    let mut ws = WorldState::default();
    ws.map.name = MapName::Outdoor(home.clone());
    let distant = north.go_north().unwrap();
    let grid = GridLoad::from_keys(
        &home,
        &assets,
        &save,
        &ws,
        &cfg,
        [home.clone(), north.clone(), distant.clone(), distant.go_west().unwrap()].into_iter(),
    );
    let w = app.world_mut();
    w.insert_resource(State::new(GameState::Loading));
    w.init_resource::<NextState<GameState>>();
    w.init_resource::<GameTime>();
    w.init_resource::<crate::mm6::game::ui::UiState>();
    w.init_resource::<terrain::SpawnProgress>();
    w.init_resource::<Assets<Mesh>>();
    w.init_resource::<Assets<Image>>();
    w.init_resource::<Assets<StandardMaterial>>();
    w.init_resource::<Assets<SpriteMaterial>>();
    w.init_resource::<Messages<PlayMusicEvent>>();
    w.init_resource::<LoadingStep>();
    w.init_resource::<LoadingProgress>();
    w.insert_resource(LoadRequest {
        map_name: ws.map.name.clone(),
        spawn_position: None,
        spawn_yaw: None,
    });
    w.insert_resource(grid);
    w.insert_resource(cfg);
    w.insert_resource(save);
    w.insert_resource(ws);
    w.insert_resource(assets);
    let start = std::time::Instant::now();
    let mut previous = 0.;
    while let Some(progress) = w.get_resource::<LoadingProgress>() {
        let fraction = progress.fraction();
        assert!((previous..=1.).contains(&fraction));
        previous = fraction;
        assert!(start.elapsed().as_secs() < 90);
        w.run_system_once(loading_step).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let grid = w.resource::<GridLoad>();
    assert_eq!(grid.total, 2);
    assert!(grid.startup.is_none());
    assert_eq!(grid.prepared.load(Ordering::Relaxed), grid.total * (UNITS_PER_MAP - 1));
    assert_eq!(grid.pending.len(), 2);
    assert!(grid.pending.contains_key(&distant));
    assert!(grid.jobs.is_empty());
    w.insert_resource(State::new(GameState::Game));
    w.insert_resource(NextState::<GameState>::Unchanged);
    terrain::spawn_for_test(w);
    scripting::init_map_test(w);
    scripting::enter_outdoor(w);
    let lim = terrain::PLAY_WIDTH / 2.;
    let player = w.spawn((Player, Transform::from_xyz(0., 2600., -lim - 2.))).id();
    let slots = |w: &mut World| {
        w.query::<(Entity, &Origin)>()
            .iter(w)
            .map(|(e, _)| e)
            .collect::<std::collections::BTreeSet<_>>()
    };
    let event_count = |w: &World| w.resource::<MapEvents>().evt.as_ref().unwrap().events.len();
    let original = slots(w);
    let actor = *original.first().unwrap();
    w.get_mut::<Actor>(actor).unwrap().hp = 17;
    w.resource_mut::<WorldState>().game_vars.map_vars[96] = 9765;
    let events = event_count(w);
    let seam = |w: &World, row: usize| {
        let start = row * ODM_SIZE + (ODM_SIZE - ODM_PLAY_SIZE) / 2;
        w.resource::<PreparedWorld>().map.height_map[start..=start + ODM_PLAY_SIZE].to_vec()
    };
    let edge = seam(w, (ODM_SIZE - ODM_PLAY_SIZE) / 2);
    let scenery = |w: &mut World| {
        w.run_schedule(PostUpdate);
        let player_pos = w.get::<GlobalTransform>(player).unwrap().translation();
        let mut points = Vec::new();
        for (parent, tf, info) in w
            .query_filtered::<(
                &ChildOf,
                &GlobalTransform,
                Option<&crate::mm6::game::interaction::DecorationInfo>,
            ), (With<crate::mm6::game::sprites::Billboard>, With<Mesh3d>, Without<Actor>)>()
            .iter(w)
        {
            if info.is_some_and(|d| d.hidden) || w.get::<Visibility>(parent.parent()) == Some(&Visibility::Hidden) {
                continue;
            }
            let delta = tf.translation() - player_pos;
            points.push(delta.to_array().map(|n| (n * 16.).round() as i32));
        }
        points.sort_unstable();
        assert!(!points.is_empty());
        points
    };
    let before = scenery(w);
    w.init_resource::<crate::mm6::game::player::party::Party>();
    w.init_resource::<crate::mm6::game::player::PlayerSettings>();
    let slot = crate::mm6::game::save::write::autosave::Probe::install(w);
    terrain::cross_for_test(w);
    let saved = slot.read();
    assert_eq!(saved.map_name, MapName::Outdoor(home.clone()));
    assert_eq!(saved.party.position[1], lim as i32 - 1);
    assert_eq!(w.resource::<CurrentMap>().0, MapName::Outdoor(north));
    assert_ne!(event_count(w), events);
    let after = scenery(w);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a, b);
    }
    assert_eq!(edge, seam(w, (ODM_SIZE + ODM_PLAY_SIZE) / 2));
    assert_eq!(w.get::<Transform>(player).unwrap().translation.z, lim - 2.);
    assert_ne!(w.resource::<WorldState>().game_vars.map_vars[96], 9765);
    let away = slots(w);
    assert!(!away.is_empty() && away.is_disjoint(&original));
    // Finish a deferred neighbor after a handoff, while its parent map is live.
    let north_events = event_count(w);
    let map_tick = w.resource_ref::<CurrentMap>().last_changed();
    let evt_tick = w.resource_ref::<MapEvents>().added();
    let tracks = w.resource::<Messages<PlayMusicEvent>>().len();
    while w.contains_resource::<GridLoad>() {
        assert!(start.elapsed().as_secs() < 120);
        background(w);
        if let Some(grid) = w.get_resource::<GridLoad>() {
            assert!(grid.jobs.len() <= 1);
        }
        assert_eq!(w.resource_ref::<CurrentMap>().last_changed(), map_tick);
        assert_eq!(w.resource_ref::<MapEvents>().added(), evt_tick);
        assert_eq!(event_count(w), north_events);
        assert_eq!(slots(w), away);
        assert_eq!(w.resource::<Messages<PlayMusicEvent>>().len(), tracks);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    w.get_mut::<Transform>(player).unwrap().translation.z = -lim - 3.;
    terrain::cross_for_test(w);
    assert_eq!(w.resource::<CurrentMap>().0, MapName::Outdoor(distant));
    // SetTextureOutdoors resolves the original model and facet numbers.
    // Draining a batch must not restart those indices at zero.
    let root = w.resource::<terrain::continent::Root>().0;
    let map = w.resource::<PreparedWorld>().map.clone();
    assert!(w.resource::<PreparedWorld>().models.is_empty());
    let mut checked = 0;
    for (sub, parent) in w.query::<(&terrain::BspSubMesh, &ChildOf)>().iter(w) {
        if sub.root != root {
            continue;
        }
        let source = &map.bsp_models[sub.model_index as usize];
        assert_eq!(
            w.get::<Name>(parent.parent()).unwrap().as_str(),
            format!("model_{}", source.header.name)
        );
        assert!(
            sub.face_indices
                .iter()
                .all(|&face| (face as usize) < source.faces.len())
        );
        checked += 1;
    }
    assert!(checked > 0);
    w.get_mut::<Transform>(player).unwrap().translation.z = lim + 3.;
    terrain::cross_for_test(w);
    assert_eq!(slots(w), away);
    assert_eq!(event_count(w), north_events);
    w.get_mut::<Transform>(player).unwrap().translation.z = lim + 3.;
    let before = scenery(w);
    terrain::cross_for_test(w);
    assert_eq!(w.resource::<CurrentMap>().0, MapName::Outdoor(home));
    let after = scenery(w);
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a, b);
    }
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[96], 9765);
    assert_eq!(w.get::<Actor>(actor).unwrap().hp, 17);
    assert_eq!(slots(w), original);
    assert_eq!(event_count(w), events);
    assert!(!w.contains_resource::<LoadRequest>());
    assert!(matches!(w.resource::<NextState<GameState>>(), NextState::Unchanged));
}
