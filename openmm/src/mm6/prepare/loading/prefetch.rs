//! Stage the visible neighborhood, then stream the rest. No script runs and no live
//! campaign state is modified while preparing inactive maps.
use super::*;
use crate::mm6::game::{
    map::outdoor::{Continent, OdmName},
    save::ActiveSave,
    state::WorldState,
};
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on};
use openmm_data::odm::{ODM_PLAY_SIZE, ODM_SIZE, OdmData};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};

type Maps = BTreeMap<OdmName, Odm>;

// Use the same height at both copies of each border sample (four at a
// corner). Include the exterior strips so there is no slit out to sea.
fn stitch(maps: &mut Maps, assets: &GameAssets) {
    let lod = assets.lod();
    let mut samples = BTreeMap::<_, (usize, usize)>::new();
    let inset = (ODM_SIZE - ODM_PLAY_SIZE) / 2;
    for write in [false, true] {
        for (name, map) in maps.iter_mut() {
            let original = map.height_map;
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
            if write {
                for billboard in &mut map.billboards {
                    let [x, y, z] = billboard.data.position;
                    let shift = ground_shift(&original, &map.height_map, x, y, z);
                    if shift != 0
                        && lod
                            .billboard_item(billboard.data.declist_id)
                            .is_some_and(|item| !item.is_marker() && !item.is_no_draw())
                    {
                        billboard.data.position[2] += shift;
                    }
                }
            }
        }
    }
}

// Carry the authored ground offset across the seam. Raised lights, wall
// fixtures and decorations on platforms must keep their absolute elevation.
fn ground_shift(before: &[u8], after: &[u8], x: i32, y: i32, z: i32) -> i32 {
    use crate::mm6::game::map::collision::sample_terrain_height;
    let height = |map: &[u8]| sample_terrain_height(map, x as f32, -(y as f32));
    let old = height(before);
    if (z as f32 - old).abs() > openmm_data::odm::ODM_HEIGHT_SCALE {
        return 0;
    }
    (height(after) - old).round() as i32
}

#[test]
fn grounded_scenery_follows_the_seam_without_moving_elevated_props() {
    use openmm_data::odm::{ODM_HEIGHT_SCALE, ODM_TILE_SCALE};
    let before = vec![0; ODM_SIZE * ODM_SIZE];
    let mut after = before.clone();
    let row = (ODM_SIZE - ODM_PLAY_SIZE) / 2;
    after[row * ODM_SIZE + ODM_SIZE / 2] = 4;
    let north = (ODM_PLAY_SIZE as f32 * ODM_TILE_SCALE / 2.) as i32;
    assert_eq!(ground_shift(&before, &after, 0, north, 0), 4 * ODM_HEIGHT_SCALE as i32);
    assert_eq!(
        ground_shift(&before, &after, 0, north - ODM_TILE_SCALE as i32 / 2, 0),
        2 * ODM_HEIGHT_SCALE as i32
    );
    assert_eq!(ground_shift(&before, &after, 0, -north, 0), 0);
    assert_eq!(ground_shift(&before, &after, 0, north, 500), 0);
}

#[path = "grid_assets.rs"]
mod grid_assets;
use crate::mm6::game::map::outdoor::{continent::PartialScene, lazy_spawn::PendingSpawns};
use crate::mm6::game::sprites::material::SpriteMaterial;
use grid_assets::Sprites;
pub(crate) use grid_assets::Textures;

type Job = Task<Result<(LoadingProgress, Sprites), String>>;
struct Work {
    map: Odm,
    snapshot: Option<openmm_data::assets::provider::actors::MapStateSnapshot>,
}

fn distance(a: &OdmName, b: &OdmName) -> u32 {
    (a.x as u32).abs_diff(b.x as u32).max((a.y as u32).abs_diff(b.y as u32))
}

// Atlas, scene geometry, texture preparation, sprite decoding, then installation.
const UNITS_PER_MAP: usize = 5;

fn startup_workers(cpus: usize, maps: usize) -> usize {
    (cpus / 2).clamp(1, 6).min(maps)
}

#[derive(Resource)]
pub(crate) struct GridLoad {
    uploading: Option<(OdmName, LoadingProgress, Sprites)>,
    building: Option<PartialScene>,
    jobs: VecDeque<(OdmName, Job)>,
    pending: BTreeMap<OdmName, Work>,
    home: OdmName,
    save: Arc<ActiveSave>,
    total: usize,
    shared: crate::mm6::game::sprites::loading::ResidentGroups,
    prepared: Arc<AtomicUsize>,
    startup: Option<bevy::tasks::TaskPool>,
}

impl GridLoad {
    pub(super) fn start(
        home: &OdmName,
        assets: &GameAssets,
        save: &ActiveSave,
        world: &WorldState,
        cfg: &GameConfig,
    ) -> Self {
        Self::from_keys(home, assets, save, world, cfg, OdmName::all())
    }

    fn from_keys(
        home: &OdmName,
        assets: &GameAssets,
        save: &ActiveSave,
        world: &WorldState,
        cfg: &GameConfig,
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
        stitch(&mut maps, assets);
        // Keep long-running jobs off Bevy's shared pools while the loading screen renders.
        let nearby = maps.keys().filter(|key| distance(key, home) <= 1).count();
        let workers = startup_workers(bevy::tasks::available_parallelism(), nearby);
        let mut grid = Self {
            home: home.clone(),
            uploading: None,
            building: None,
            jobs: default(),
            pending: default(),
            save: Arc::new(save.clone()),
            total: 0,
            shared: default(),
            prepared: default(),
            startup: (workers > 0).then(|| {
                bevy::tasks::TaskPoolBuilder::new()
                    .num_threads(workers)
                    .thread_name("MM6 map loading".into())
                    .build()
            }),
        };
        for (key, map) in maps {
            let snapshot = save.legacy_deaths(&MapName::Outdoor(key.clone()), world);
            let work = Work { map, snapshot };
            if distance(&key, home) <= 1 {
                grid.submit(key, work, assets, cfg);
            } else {
                grid.pending.insert(key, work);
            }
        }
        grid.total = grid.jobs.len();
        info!(
            "Outdoor startup: {} nearby maps, {} deferred",
            grid.total,
            grid.pending.len()
        );
        grid
    }

    fn submit(&mut self, key: OdmName, Work { map, snapshot }: Work, assets: &GameAssets, cfg: &GameConfig) {
        let assets = assets.clone();
        let save = self.save.clone();
        let cfg = cfg.clone();
        let name = key.clone();
        let map_name = MapName::Outdoor(key.clone());
        let prepared = self.prepared.clone();
        let resident = self.shared.clone();
        let pool = self.startup.as_ref().unwrap_or_else(|| AsyncComputeTaskPool::get());
        let task = pool.spawn(async move {
            let tiles = map.tile_table(assets.assets()).map_err(|e| e.to_string())?;
            let mesh = crate::shared::world::terrain_mesh(OdmData::connected(&map, &tiles, &name));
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
            prepared.fetch_add(1, Ordering::Relaxed);
            outdoor::step_build_models_outdoor(&mut p, &assets);
            outdoor::step_build_billboards(&mut p, &assets);
            let request = LoadRequest {
                map_name,
                spawn_position: None,
                spawn_yaw: None,
            };
            prepared.fetch_add(1, Ordering::Relaxed);
            build_preload_queue(&mut p, &assets, &request, snapshot, &save);
            if p.music_track != 0 {
                assets.preload_music(&p.music_track.to_string());
            }
            p.textures = Some(Textures::build(&mut p, &cfg));
            prepared.fetch_add(1, Ordering::Relaxed);
            let sprites = Sprites::decode(&p, &assets, resident);
            prepared.fetch_add(1, Ordering::Relaxed);
            p.preload_queue = None;
            p.step = LoadingStep::Done;
            Ok((p, sprites))
        });
        if key == self.home {
            self.jobs.push_back((key, task));
        } else {
            self.jobs.push_front((key, task));
        }
    }

    pub(super) fn advance(
        &mut self,
        progress: &mut LoadingProgress,
        commands: &mut Commands,
        state: &mut NextState<GameState>,
        images: &mut Assets<Image>,
        materials: &mut Assets<SpriteMaterial>,
        meshes: &mut Assets<Mesh>,
    ) -> bool {
        if progress.step == LoadingStep::Done {
            return true;
        }
        if self.jobs.is_empty() {
            commands.remove_resource::<GridLoad>();
            commands.remove_resource::<LoadRequest>();
            state.set(GameState::Menu);
            return false;
        }
        // This is a progress hint only. Joining the tasks still gates installation.
        let installed = self.total - self.jobs.len();
        progress.grid = Some((
            self.prepared.load(Ordering::Relaxed) + installed,
            self.total * UNITS_PER_MAP,
        ));
        // Home installs through the ordinary reveal path after all neighbors.
        let Some(i) = self
            .jobs
            .iter()
            .position(|(key, j)| (key != &self.home || self.jobs.len() == 1) && j.is_finished())
        else {
            return false;
        };
        let (key, task) = self.jobs.remove(i).unwrap();
        match block_on(task) {
            Ok((mut p, mut sprites)) => {
                sprites.reuse(&self.shared);
                sprites.upload(images, materials, usize::MAX);
                sprites.publish(&mut p, meshes, &mut self.shared);
                if key == self.home {
                    self.startup.take();
                    *progress = p;
                    return true;
                }
                commands.queue(move |world: &mut World| assert!(stage(world, key, p).is_none()));
            }
            Err(e) => warn!("Could not prepare {key}: {e}"),
        }
        false
    }
}

fn stage(world: &mut World, key: OdmName, mut p: LoadingProgress) -> Option<PartialScene> {
    let assets = world.resource::<GameAssets>().clone();
    let request = LoadRequest {
        map_name: MapName::Outdoor(key.clone()),
        spawn_position: None,
        spawn_yaw: None,
    };
    Continent::stage(world, key, move |commands| {
        outdoor::install(&mut p, &assets, &request, commands)
    })
}

pub(super) fn background(world: &mut World) {
    if !world.resource::<GameConfig>().streaming()
        || world.contains_resource::<PendingSpawns>()
        || world.contains_resource::<LoadRequest>()
    {
        return;
    }
    let MapName::Outdoor(center) = world.resource::<CurrentMap>().0.clone() else {
        return;
    };
    let mut grid = world.remove_resource::<GridLoad>().unwrap();
    let assets = world.resource::<GameAssets>();
    let cfg = world.resource::<GameConfig>();
    // Decode one map ahead while the previous one uploads. A second queued
    // result keeps another map's pixels, meshes and sprite masks resident.
    if grid.jobs.is_empty()
        && let Some(key) = grid
            .pending
            .keys()
            .min_by_key(|k| {
                (
                    distance(k, &center),
                    (k.x as u32).abs_diff(center.x as u32) + (k.y as u32).abs_diff(center.y as u32),
                )
            })
            .cloned()
    {
        let work = grid.pending.remove(&key).unwrap();
        grid.submit(key, work, assets, cfg);
    }
    if let Some(part) = grid.building.take() {
        grid.building = Continent::resume(world, part);
    } else if let Some((key, mut p, mut sprites)) = grid.uploading.take() {
        let done = world.resource_scope(|world, mut images: Mut<Assets<Image>>| {
            if !sprites.upload(&mut images, &mut world.resource_mut::<Assets<SpriteMaterial>>(), 32) {
                return false;
            }
            p.textures
                .as_mut()
                .is_none_or(|t| t.upload(&mut images, world.resource::<GameConfig>(), 16))
        });
        if done {
            sprites.publish(&mut p, &mut world.resource_mut::<Assets<Mesh>>(), &mut grid.shared);
            grid.building = stage(world, key, p);
        } else {
            grid.uploading = Some((key, p, sprites));
        }
    } else if let Some(i) = grid.jobs.iter().position(|(_, job)| job.is_finished()) {
        let (key, task) = grid.jobs.remove(i).unwrap();
        match block_on(task) {
            Ok((p, mut sprites)) => {
                sprites.reuse(&grid.shared);
                grid.uploading = Some((key, p, sprites));
            }
            Err(e) => warn!("Could not prepare {key}: {e}"),
        }
    }
    if grid.building.is_some() || grid.uploading.is_some() || !grid.pending.is_empty() || !grid.jobs.is_empty() {
        world.insert_resource(grid);
    }
}
#[cfg(test)]
#[path = "crossing_tests.rs"]
mod crossing_tests;
