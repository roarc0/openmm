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
    use crate::game::map::collision::sample_terrain_height;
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
        stitch(&mut maps, assets);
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

#[cfg(test)]
#[path = "crossing_tests.rs"]
mod crossing_tests;
