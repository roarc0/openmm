//! Build the outdoor grid during the first load. No script runs and no live
//! campaign state is modified while preparing inactive maps.
use super::*;
use crate::game::{
    map::outdoor::{Continent, OdmName},
    save::ActiveSave,
    state::WorldState,
};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};
use openmm_data::odm::{ODM_PLAY_SIZE, ODM_SIZE, OdmData};
use std::collections::{BTreeMap, VecDeque};

type Maps = BTreeMap<OdmName, Odm>;

// Use the same height at both copies of each border sample (four at a
// corner). Include the exterior strips so there is no slit out to sea.
fn stitch(maps: &mut Maps) {
    let mut samples = BTreeMap::<_, (usize, usize)>::new();
    let inset = (ODM_SIZE - ODM_PLAY_SIZE) / 2;
    for write in [false, true] {
        for (name, map) in maps.iter_mut() {
            for z in 0..ODM_SIZE {
                for x in 0..ODM_SIZE {
                    if ![inset, inset + ODM_PLAY_SIZE].contains(&x) && ![inset, inset + ODM_PLAY_SIZE].contains(&z) {
                        continue;
                    }
                    let key = (name.x as usize * ODM_PLAY_SIZE + x, name.y as usize * ODM_PLAY_SIZE + z);
                    let h = &mut map.height_map[z * ODM_SIZE + x];
                    let (sum, n) = samples.entry(key).or_default();
                    if write {
                        *h = ((*sum + *n / 2) / *n) as u8;
                    } else {
                        *sum += *h as usize;
                        *n += 1;
                    }
                }
            }
        }
    }
}

type Job = Task<Result<LoadingProgress, String>>;
#[derive(Resource)]
pub(crate) struct GridLoad {
    jobs: VecDeque<(OdmName, Job)>,
    current: Option<OdmName>,
    home: OdmName,
    total: usize,
    cache: Option<crate::game::sprites::loading::SpriteCache>,
}

impl GridLoad {
    pub(super) fn start(home: &OdmName, assets: &GameAssets, save: &ActiveSave, world: &WorldState) -> Self {
        Self::from_keys(home, assets, save, world, OdmName::all())
    }

    fn from_keys(
        home: &OdmName,
        assets: &GameAssets,
        save: &ActiveSave,
        world: &WorldState,
        keys: impl Iterator<Item = OdmName>,
    ) -> Self {
        let mut maps = Maps::new();
        for key in keys {
            match Odm::load(assets.assets(), &key.to_string()) {
                Ok(map) => {
                    maps.insert(key, map);
                }
                Err(e) => warn!("Missing outdoor {key}: {e}"),
            }
        }
        stitch(&mut maps);
        let mut jobs = VecDeque::new();
        let save = Arc::new(save.clone());
        for (key, map) in maps {
            let assets = assets.clone();
            let save = save.clone();
            let name = key.clone();
            let map_name = MapName::Outdoor(key.clone());
            let snapshot = save.legacy_deaths(&map_name, world);
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let tiles = map.tile_table(assets.assets()).map_err(|e| e.to_string())?;
                let mesh = outdoor::terrain_mesh(OdmData::connected(&map, &tiles, &name));
                let mut p = LoadingProgress {
                    step: LoadingStep::BuildAtlas,
                    terrain_mesh: Some(mesh),
                    tile_table: Some(Arc::new(tiles)),
                    odm: Some(Arc::new(map)),
                    ..default()
                };
                water_data(&mut p, &assets);
                outdoor::step_build_atlas(&mut p, &assets);
                if p.terrain_texture.is_none() {
                    return Err(format!("Missing atlas for {name}"));
                }
                outdoor::step_build_models_outdoor(&mut p, &assets);
                outdoor::step_build_billboards(&mut p, &assets);
                let request = LoadRequest {
                    map_name,
                    spawn_position: None,
                    spawn_yaw: None,
                };
                build_preload_queue(&mut p, &assets, &request, snapshot, &save);
                if p.music_track != 0 {
                    assets.preload_music(&p.music_track.to_string());
                }
                Ok(p)
            });
            if key == *home {
                jobs.push_back((key, task));
            } else {
                jobs.push_front((key, task));
            }
        }
        Self {
            total: jobs.len(),
            cache: None,
            jobs,
            current: None,
            home: home.clone(),
        }
    }

    pub(crate) fn recycle(&mut self, sprites: crate::game::sprites::loading::SpriteCache) {
        self.cache = Some(sprites);
    }

    pub(super) fn advance(
        &mut self,
        progress: &mut LoadingProgress,
        assets: &GameAssets,
        commands: &mut Commands,
        state: &mut NextState<GameState>,
    ) -> bool {
        if let Some(key) = &self.current {
            if progress.step != LoadingStep::Done || key == &self.home {
                return true;
            }
            let key = self.current.take().unwrap();
            let request = LoadRequest {
                map_name: MapName::Outdoor(key.clone()),
                spawn_position: None,
                spawn_yaw: None,
            };
            outdoor::install(progress, assets, &request, commands);
            let home = self.home.clone();
            commands.queue(move |world: &mut World| {
                Continent::stage(world, key, &home);
            });
            *progress = LoadingProgress {
                grid: Some((self.total - self.jobs.len(), self.total)),
                ..default()
            };
            return false;
        }
        let Some((_, task)) = self.jobs.front() else {
            commands.remove_resource::<GridLoad>();
            commands.remove_resource::<LoadRequest>();
            state.set(GameState::Menu);
            return false;
        };
        if !task.is_finished() {
            return false;
        }
        let (key, task) = self.jobs.pop_front().unwrap();
        match block_on(task) {
            Ok(mut p) => {
                p.grid = Some((self.total - self.jobs.len() - 1, self.total));
                p.sprite_cache = self.cache.take();
                *progress = p;
                self.current = Some(key);
            }
            Err(e) => warn!("Could not prepare {key}: {e}"),
        }
        false
    }
}

#[test]
#[ignore = "requires installed MM6 maps and new.lod"]
fn new_sorpigal_round_trip_preserves_slots_without_a_load() {
    use crate::game::{
        actors::Actor,
        events::{MapEvents, scripting},
        map::outdoor as terrain,
        player::Player,
        save::actors::Origin,
        sound::music::PlayMusicEvent,
        sprites::material::SpriteMaterial,
        state::GameTime,
    };
    use crate::system::config::Profile;
    use bevy::ecs::system::RunSystemOnce;
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let home = OdmName::default();
    let north = home.go_north().unwrap();
    let mut cfg = GameConfig::default();
    cfg.preload_outdoors = true;
    cfg.apply_profile(Profile::Modern);
    let mut ws = WorldState::default();
    ws.map.name = MapName::Outdoor(home.clone());
    let grid = GridLoad::from_keys(&home, &assets, &save, &ws, [home.clone(), north.clone()].into_iter());
    let w = app.world_mut();
    w.insert_resource(State::new(GameState::Loading));
    w.init_resource::<NextState<GameState>>();
    w.init_resource::<GameTime>();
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
    while w.contains_resource::<LoadingProgress>() {
        assert!(start.elapsed().as_secs() < 90);
        w.run_system_once(loading_step).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    w.remove_resource::<GridLoad>();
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
    terrain::cross_for_test(w);
    assert_eq!(w.resource::<CurrentMap>().0, MapName::Outdoor(north));
    assert_ne!(event_count(w), events);
    assert_eq!(edge, seam(w, (ODM_SIZE + ODM_PLAY_SIZE) / 2));
    assert_eq!(w.get::<Transform>(player).unwrap().translation.z, lim - 2.);
    assert_ne!(w.resource::<WorldState>().game_vars.map_vars[96], 9765);
    let away = slots(w);
    assert!(!away.is_empty() && away.is_disjoint(&original));
    w.get_mut::<Transform>(player).unwrap().translation.z = lim + 3.;
    terrain::cross_for_test(w);
    assert_eq!(w.resource::<CurrentMap>().0, MapName::Outdoor(home));
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[96], 9765);
    assert_eq!(w.get::<Actor>(actor).unwrap().hp, 17);
    assert_eq!(slots(w), original);
    assert_eq!(event_count(w), events);
    assert!(!w.contains_resource::<LoadRequest>());
    assert!(matches!(w.resource::<NextState<GameState>>(), NextState::Unchanged));
}
