//! Speculative work has no access to the party, encounter rolls or event state.
use std::{collections::HashMap, sync::Arc};

use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, block_on},
};
use openmm_data::utils::OdmName;

use super::{CurrentMap, GameAssets, GameConfig, MapName, Odm, TileTable, outdoor};
use crate::{
    game::{map::outdoor::PLAY_WIDTH, player::Player},
    system::config::Profile,
};

#[derive(Clone)]
pub(super) struct MapData {
    pub map: Arc<Odm>,
    pub tiles: Arc<TileTable>,
}

impl MapData {
    pub fn load(assets: &openmm_data::Assets, name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let map = Odm::load(assets, name)?;
        let tiles = map.tile_table(assets)?;
        Ok(Self {
            map: Arc::new(map),
            tiles: Arc::new(tiles),
        })
    }
}

type Maps = HashMap<OdmName, MapData>;

fn read_maps(assets: &openmm_data::Assets) -> Maps {
    let start = std::time::Instant::now();
    let mut maps = Maps::new();
    for name in OdmName::all() {
        match MapData::load(assets, &name.to_string()) {
            Ok(data) => {
                maps.insert(name, data);
            }
            Err(err) => warn!("Could not preload {name}: {err}"),
        }
    }
    info!("Preloaded {} outdoor maps in {:?}", maps.len(), start.elapsed());
    maps
}

#[derive(Resource, Default)]
pub(crate) struct OutdoorCache {
    reading: Option<Task<Maps>>,
    maps: Option<Maps>,
    terrain: Option<(OdmName, Task<Mesh>)>,
}

fn enabled(cfg: &GameConfig) -> bool {
    cfg.profile == Profile::Modern && cfg.preload_outdoors
}

impl OutdoorCache {
    pub(super) fn destination(&mut self, cfg: &GameConfig, name: &MapName) -> (Option<MapData>, Option<Mesh>) {
        if !enabled(cfg) {
            *self = Self::default();
            return (None, None);
        }
        let terrain = self.terrain.take();
        let MapName::Outdoor(key) = name else {
            return (None, None);
        };
        let data = self.maps.as_ref().and_then(|maps| maps.get(key)).cloned();
        // Never wait on unfinished speculation during travel.
        let mesh = terrain
            .filter(|(target, task)| target == key && task.is_finished())
            .map(|(_, task)| block_on(task));
        info!(
            "Outdoor preload {key}: map={}, terrain={}",
            data.is_some(),
            mesh.is_some()
        );
        (data, mesh)
    }
}

// Start halfway from the center to the edge. Keep the last prediction
// when backing away, so small movements don't continually rebuild a mesh.
fn predict(map: &OdmName, pos: Vec3) -> Option<OdmName> {
    if pos.x.abs().max(pos.z.abs()) < PLAY_WIDTH / 4. {
        return None;
    }
    match (pos.x.abs() >= pos.z.abs(), pos.x > 0., pos.z > 0.) {
        (true, true, _) => map.go_east(),
        (true, false, _) => map.go_west(),
        (false, _, true) => map.go_south(),
        (false, _, false) => map.go_north(),
    }
}

pub(super) fn update(
    cfg: Res<GameConfig>,
    assets: Res<GameAssets>,
    current: Option<Res<CurrentMap>>,
    player: Query<&Transform, With<Player>>,
    mut cache: ResMut<OutdoorCache>,
) {
    if !enabled(&cfg) {
        if cfg.is_changed() {
            *cache = OutdoorCache::default();
        }
        return;
    }
    if cache.maps.is_none() {
        let task = cache.reading.get_or_insert_with(|| {
            let assets = assets.shared_assets();
            AsyncComputeTaskPool::get().spawn(async move { read_maps(&assets) })
        });
        if !task.is_finished() {
            return;
        }
        cache.maps = cache.reading.take().map(block_on);
    }
    let Some(CurrentMap(MapName::Outdoor(map))) = current.as_deref() else {
        return;
    };
    let Ok(player) = player.single() else { return };
    let Some(target) = predict(map, player.translation) else {
        return;
    };
    if let Some((previous, task)) = &cache.terrain
        && (previous == &target || !task.is_finished())
    {
        return;
    }
    let Some(data) = cache.maps.as_ref().and_then(|maps| maps.get(&target)).cloned() else {
        return;
    };
    cache.terrain = Some((
        target,
        AsyncComputeTaskPool::get().spawn(async move { outdoor::terrain_mesh(&data.map, &data.tiles) }),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predicts_only_near_a_valid_border() {
        let map = OdmName::default();
        let edge = PLAY_WIDTH * 0.49;
        assert_eq!(predict(&map, Vec3::ZERO), None);
        assert_eq!(predict(&map, Vec3::X * edge), None);
        assert_eq!(predict(&map, Vec3::Z * edge), None);
        assert_eq!(predict(&map, Vec3::NEG_Z * edge), map.go_north());
        assert_eq!(predict(&map, Vec3::NEG_X * edge), map.go_west());
    }

    #[test]
    fn only_modern_can_use_preloaded_maps() {
        let mut cfg = GameConfig::default();
        cfg.preload_outdoors = true;
        for profile in [Profile::Classic, Profile::Custom, Profile::Modern] {
            cfg.apply_profile(profile);
            assert_eq!(enabled(&cfg), profile == Profile::Modern);
        }
    }

    #[test]
    #[ignore = "requires installed MM6 maps and builds a full terrain mesh"]
    fn preloads_grid_and_consumes_only_matching_terrain() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let mut cfg = GameConfig::default();
        cfg.apply_profile(Profile::Modern);
        cfg.preload_outdoors = true;
        let home = OdmName::default();
        let west = home.go_west().unwrap();
        app.insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
            .insert_resource(cfg.clone())
            .insert_resource(CurrentMap(MapName::Outdoor(home.clone())))
            .init_resource::<OutdoorCache>()
            .add_systems(Update, update);
        app.world_mut()
            .spawn((Player, Transform::from_translation(Vec3::NEG_X * PLAY_WIDTH * 0.49)));
        let start = std::time::Instant::now();
        loop {
            app.update();
            if app
                .world()
                .resource::<OutdoorCache>()
                .terrain
                .as_ref()
                .is_some_and(|(_, task)| task.is_finished())
            {
                break;
            }
            assert!(start.elapsed().as_secs() < 90);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let mut cache = app.world_mut().resource_mut::<OutdoorCache>();
        let maps = cache.maps.as_ref().unwrap();
        assert_eq!(maps.len(), OdmName::all().count());
        let expected = maps[&west].map.clone();
        let dest = MapName::Outdoor(west);
        let hit = std::time::Instant::now();
        let (data, mesh) = cache.destination(&cfg, &dest);
        eprintln!(
            "Grid plus one mesh {:?}, cache lookup {:?}",
            start.elapsed(),
            hit.elapsed()
        );
        assert!(Arc::ptr_eq(&expected, &data.unwrap().map));
        assert!(mesh.unwrap().count_vertices() > 0);
        assert!(cache.destination(&cfg, &dest).1.is_none());
        cfg.apply_profile(Profile::Classic);
        assert!(cache.destination(&cfg, &dest).0.is_none());
        assert!(cache.maps.is_none());
    }
}
