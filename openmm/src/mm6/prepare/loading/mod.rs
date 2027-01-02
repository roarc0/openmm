//! Map loading pipeline — step-based loader that parses, builds, and preloads map data.
mod helpers;
pub(crate) use helpers::indoor_material;
pub(crate) mod indoor;
mod outdoor;
pub(crate) mod prefetch;
use std::sync::Arc;

use bevy::prelude::*;

use crate::despawn_all;
use crate::mm6::{GameState, assets::GameAssets, game::map::CurrentMap, system::config::GameConfig};
use openmm_data::{
    blv::Blv,
    dtile::{Dtile, TileTable},
    odm::Odm,
    utils::MapName,
};

// Re-export types so existing `crate::states::loading::X` paths keep working.
pub use super::prepared::{
    ClickableFaceData, OccluderFaceData, PreparedDoorCollision, PreparedDoorFace, PreparedIndoorWorld, PreparedModel,
    PreparedSubMesh, PreparedWorld, SectorAmbient, StartPoint, TouchTriggerFaceData, texture_emissive,
};

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(GameState::Loading),
            (
                crate::mm6::game::save::actors::snapshot_outgoing,
                despawn_all::<crate::mm6::game::InGame>,
                loading_setup,
            )
                .chain(),
        )
        .add_systems(Update, loading_step.run_if(in_state(GameState::Loading)))
        .add_systems(
            Last,
            prefetch::background
                .run_if(in_state(GameState::Game))
                .run_if(resource_exists::<prefetch::GridLoad>),
        )
        .add_systems(OnExit(GameState::Game), |mut commands: Commands| {
            commands.remove_resource::<prefetch::GridLoad>();
        })
        .add_systems(OnExit(GameState::Loading), cleanup_loading_step);
    }
}

fn cleanup_loading_step(mut commands: Commands) {
    commands.remove_resource::<LoadingStep>();
    commands.remove_resource::<LoadingTimeline>();
}

/// Requested map to load. Insert this resource before transitioning to Loading state.
#[derive(Resource)]
pub struct LoadRequest {
    pub map_name: MapName,
    /// Optional spawn position override (Bevy coords). When set, this takes
    /// priority over save_data for indoor spawn. Set by MoveToMap events.
    pub spawn_position: Option<[f32; 3]>,
    /// Optional spawn yaw override (radians).
    pub spawn_yaw: Option<f32>,
}

/// Tracks which step of the loading pipeline we're on.
#[derive(Resource, Default)]
pub(crate) struct LoadingProgress {
    grid: Option<(usize, usize)>,
    textures: Option<prefetch::Textures>,
    pub(crate) step: LoadingStep,
    pub(crate) odm: Option<Arc<Odm>>,
    pub(crate) tile_table: Option<Arc<TileTable>>,
    pub(crate) terrain_mesh: Option<Mesh>,
    pub(crate) terrain_texture: Option<Image>,
    pub(crate) water_mask: Option<Image>,
    pub(crate) water_texture: Option<Image>,
    pub(crate) models: Option<Vec<PreparedModel>>,
    pub(crate) decorations: Option<openmm_data::assets::Decorations>,
    pub(crate) resolved_actors: Option<openmm_data::assets::Actors>,
    pub(crate) resolved_monsters: Option<openmm_data::assets::Monsters>,
    pub(crate) start_points: Option<Vec<StartPoint>>,
    pub(crate) sprite_cache: Option<crate::mm6::game::sprites::loading::SpriteCache>,
    pub(crate) dec_sprite_cache: Option<
        std::collections::HashMap<
            String,
            (
                Handle<crate::mm6::game::sprites::material::SpriteMaterial>,
                Handle<Mesh>,
                f32,
                f32,
                std::sync::Arc<crate::mm6::game::sprites::loading::AlphaMask>,
            ),
        >,
    >,
    pub(crate) water_cells: Option<Vec<bool>>,
    pub(crate) terrain_lookup: Option<openmm_data::terrain::TerrainLookup>,
    pub(crate) music_track: u8,
    pub(crate) blv: Option<Blv>,
    /// Queued sprite preload work, processed in batches across frames.
    pub(crate) preload_queue: Option<PreloadQueue>,
}

/// Queued sprite preload work items, processed across multiple frames.
pub(crate) struct PreloadQueue {
    /// (sprite_root, variant, palette_id) triples to preload into SpriteCache.
    pub(crate) sprite_roots: Vec<(String, u8, u16)>,
    /// Index into progress.decorations.entries() for billboard preloading.
    pub(crate) billboard_idx: usize,
    /// Current position in sprite_roots.
    pub(crate) sprite_idx: usize,
    /// Whether music track has been resolved.
    pub(crate) music_resolved: bool,
}

/// Current loading pipeline step — published as a resource so the screen
/// binding system can drive the loading animation independently.
#[derive(Default, Clone, Copy, PartialEq, Eq, Resource)]
pub enum LoadingStep {
    #[default]
    ParseMap,
    BuildTerrain,
    BuildAtlas,
    BuildModels,
    BuildBillboards,
    PreloadSprites,
    Done,
}

impl LoadingStep {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ParseMap => "Parsing map...",
            Self::BuildTerrain => "Building terrain...",
            Self::BuildAtlas => "Building textures...",
            Self::BuildModels => "Building models...",
            Self::BuildBillboards => "Loading decorations...",
            Self::PreloadSprites => "Loading sprites...",
            Self::Done => "Done!",
        }
    }

    /// Ordinal index (0-based) for animation frame sequencing.
    pub fn index(&self) -> usize {
        match self {
            Self::ParseMap => 0,
            Self::BuildTerrain => 1,
            Self::BuildAtlas => 2,
            Self::BuildModels => 3,
            Self::BuildBillboards => 4,
            Self::PreloadSprites => 5,
            Self::Done => 6,
        }
    }

    pub(crate) fn next(&self) -> Self {
        match self {
            Self::ParseMap => Self::BuildTerrain,
            Self::BuildTerrain => Self::BuildAtlas,
            Self::BuildAtlas => Self::BuildModels,
            Self::BuildModels => Self::BuildBillboards,
            Self::BuildBillboards => Self::PreloadSprites,
            Self::PreloadSprites => Self::Done,
            Self::Done => Self::Done,
        }
    }
}

fn loading_setup(
    current: Option<Res<CurrentMap>>,
    mut started: Local<bool>,
    assets: Res<GameAssets>,
    mut commands: Commands,
    load_request: Option<Res<LoadRequest>>,
    mut active_save: ResMut<crate::mm6::game::save::ActiveSave>,
    cfg: Res<GameConfig>,

    mut world_state: ResMut<crate::mm6::game::state::WorldState>,
    mut party: ResMut<crate::mm6::game::player::party::Party>,
    mut game_time: ResMut<crate::mm6::game::state::GameTime>,
) {
    // Clean up resources from previous map (indoor or outdoor)
    commands.remove_resource::<PreparedWorld>();
    commands.remove_resource::<PreparedIndoorWorld>();
    commands.remove_resource::<crate::mm6::game::interaction::clickable::Faces>();
    commands.remove_resource::<crate::mm6::game::map::indoor::BlvDoors>();
    commands.remove_resource::<crate::mm6::game::map::indoor::DoorColliders>();
    commands.remove_resource::<crate::mm6::game::map::indoor::TouchTriggerFaces>();
    commands.remove_resource::<crate::mm6::game::map::indoor::OccluderFaces>();
    commands.remove_resource::<crate::mm6::game::map::collision::BuildingColliders>();
    commands.remove_resource::<crate::mm6::game::map::collision::TerrainHeightMap>();
    commands.remove_resource::<crate::mm6::game::map::collision::WaterMap>();
    commands.remove_resource::<CurrentMap>();

    // Consume and remove LoadRequest so it doesn't persist and block boundary crossing.
    // Only a new session should restore party.bin. A map crossing keeps the
    // current clock, party, NPC changes, quest bits and transactions.
    if load_request.is_none() {
        crate::mm6::game::save::load::restore_session(
            &active_save,
            &assets,
            &mut world_state,
            &mut party,
            &mut game_time,
        );
    }
    // --map only selects the initial scene. Later explicit loads own their map.
    let first_load = !std::mem::replace(&mut *started, true);
    let (map_name, spawn_position, spawn_yaw) = if let Some(ref r) = load_request {
        (r.map_name.clone(), r.spawn_position, r.spawn_yaw)
    } else {
        let name = cfg
            .map
            .as_ref()
            .filter(|_| first_load)
            .and_then(|m| {
                MapName::try_from(m.as_str())
                    .inspect_err(|e| eprintln!("warning: invalid map in config: {e}"))
                    .ok()
            })
            .unwrap_or_else(|| active_save.map_name.clone());
        (name, None, None)
    };

    // Transition handlers may already have changed WorldState and the save header.
    // CurrentMap is still the source until the deferred removal above is applied.
    let source = if load_request.is_some() {
        current.as_ref().map(|m| &m.0)
    } else {
        Some(&active_save.map_name)
    };
    if let Some(source) = source {
        world_state.game_vars.cross_map(source, &map_name);
    }
    let crossing = (load_request.is_some() || map_name.is_indoor()) && source.is_some_and(|from| from != &map_name);
    if let Some(info) = assets.data().mapstats.get(&map_name.filename()) {
        active_save.enter_encounter_map(&map_name, game_time.total_minutes(), info.respawn_days, crossing);
    }
    // Keep world_state in sync so spawn_world sees the correct map name
    world_state.map.name = map_name.clone();
    world_state.map.display_name = assets
        .data()
        .mapstats
        .get(&map_name.to_string())
        .map(|map| map.name.clone());
    if let MapName::Outdoor(ref odm) = map_name {
        world_state.map.map_x = odm.x;
        world_state.map.map_y = odm.y;
    }
    commands.remove_resource::<prefetch::GridLoad>();
    commands.remove_resource::<crate::mm6::game::map::outdoor::Continent>();
    if cfg.streaming()
        && let MapName::Outdoor(home) = &map_name
    {
        commands.insert_resource(prefetch::GridLoad::start(
            home,
            &assets,
            &active_save,
            &world_state,
            &cfg,
        ));
    }
    commands.insert_resource(LoadingProgress::default());

    // Keep the load request around as context (preserve spawn position from MoveToMap)
    commands.insert_resource(LoadRequest {
        map_name,
        spawn_position,
        spawn_yaw,
    });

    // Publish loading step so the screen binding can drive the animation.
    commands.insert_resource(LoadingStep::default());
}

/// Fresh per load. Pace fast loads so both the cast and the impact get
/// rendered. Never advance past completed work, or skip a frame on a stall.
#[derive(Resource)]
pub(crate) struct LoadingTimeline {
    pub(crate) tick: u16,
    last: u16,
    elapsed: f32,
}

impl LoadingTimeline {
    pub(crate) fn new(last: u16) -> Self {
        Self {
            tick: 0,
            last,
            elapsed: 0.,
        }
    }

    fn advance(&mut self, completed: f32, delta: f32) -> bool {
        const FRAME_SECONDS: f32 = 1. / 30.;
        self.elapsed += delta;
        if self.elapsed < FRAME_SECONDS {
            return false;
        }
        if self.tick == self.last {
            return true;
        }
        let target = (completed.clamp(0., 1.) * f32::from(self.last)).floor() as u16;
        if self.tick < target {
            self.tick += 1;
            // Carry fractional frame time at high refresh rates without skipping animation ticks.
            self.elapsed %= FRAME_SECONDS;
        }
        false
    }
}

impl LoadingProgress {
    pub(crate) fn fraction(&self) -> f32 {
        let stages = LoadingStep::Done.index() as f32;
        let mut completed = self.step.index() as f32;
        if self.step == LoadingStep::PreloadSprites
            && let Some(queue) = &self.preload_queue
        {
            let total = queue.sprite_roots.len() + self.decorations.as_ref().map_or(0, |d| d.len());
            if total > 0 {
                completed += (queue.sprite_idx + queue.billboard_idx) as f32 / total as f32;
            }
        }
        let fraction = completed / stages;
        self.grid
            .map_or(fraction, |(done, total)| (done as f32 + fraction) / total as f32)
    }
}

pub(crate) fn loading_step(
    mut grid: Option<ResMut<prefetch::GridLoad>>,
    time: Res<Time<Real>>,
    mut timeline: Option<ResMut<LoadingTimeline>>,
    mut progress: ResMut<LoadingProgress>,
    game_assets: Res<GameAssets>,
    load_request: Res<LoadRequest>,
    mut game_state: ResMut<NextState<GameState>>,
    mut commands: Commands,
    mut step_res: ResMut<LoadingStep>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sprite_materials: Option<ResMut<Assets<crate::mm6::game::sprites::material::SpriteMaterial>>>,
    world_state: Option<Res<crate::mm6::game::state::WorldState>>,
    active_save: Res<crate::mm6::game::save::ActiveSave>,
) {
    // Keep the public resource in sync with internal progress.
    step_res.set_if_neq(progress.step);
    let animation_done = timeline
        .as_mut()
        .is_none_or(|t| t.advance(progress.fraction(), time.delta_secs()));

    if let Some(grid) = grid.as_deref_mut()
        && !grid.advance(
            &mut progress,
            &mut commands,
            &mut game_state,
            &mut images,
            sprite_materials.as_deref_mut().unwrap(),
            &mut meshes,
        )
    {
        return;
    }
    match progress.step {
        LoadingStep::ParseMap => {
            step_parse_map(
                &mut progress,
                &game_assets,
                &load_request,
                &mut commands,
                &mut game_state,
            );
        }
        LoadingStep::BuildTerrain => {
            outdoor::step_build_terrain(&mut progress);
        }
        LoadingStep::BuildAtlas => {
            outdoor::step_build_atlas(&mut progress, &game_assets);
        }
        LoadingStep::BuildModels => {
            step_build_models(
                &mut progress,
                &game_assets,
                &load_request,
                &mut commands,
                &active_save,
                world_state.as_deref(),
            );
        }
        LoadingStep::BuildBillboards => {
            outdoor::step_build_billboards(&mut progress, &game_assets);
        }
        LoadingStep::PreloadSprites => {
            step_preload_sprites(
                &mut progress,
                &game_assets,
                &load_request,
                &mut images,
                &mut meshes,
                sprite_materials.as_deref_mut(),
                world_state.as_deref(),
                &active_save,
            );
        }
        LoadingStep::Done if !animation_done => {}
        LoadingStep::Done if progress.blv.is_some() => {
            commands.remove_resource::<LoadingProgress>();
            commands.remove_resource::<LoadRequest>();
            game_state.set(GameState::Game);
        }
        LoadingStep::Done => {
            outdoor::step_done(
                &mut progress,
                &game_assets,
                &load_request,
                &mut commands,
                &mut game_state,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Step helpers — one per LoadingStep variant. Each receives only the subset
// of system params it actually needs.
// ---------------------------------------------------------------------------

fn step_parse_map(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    commands: &mut Commands,
    game_state: &mut NextState<GameState>,
) {
    let map_name = load_request.map_name.to_string();
    if load_request.map_name.is_indoor() {
        match Blv::load(game_assets.assets(), &map_name) {
            Ok(blv) => {
                progress.blv = Some(blv);
                // Skip terrain — jump straight to BuildModels
                progress.step = LoadingStep::BuildModels;
            }
            Err(e) => {
                error!("Failed to parse indoor map {}: {}", map_name, e);
                commands.remove_resource::<LoadRequest>();
                game_state.set(GameState::Menu);
            }
        }
        return;
    }
    match Odm::load(game_assets.assets(), &map_name).and_then(|map| {
        let tiles = map.tile_table(game_assets.assets())?;
        Ok((map, tiles))
    }) {
        Ok((map, tiles)) => {
            progress.odm = Some(Arc::new(map));
            progress.tile_table = Some(Arc::new(tiles));
        }
        Err(e) => {
            error!("Failed to load {map_name}: {e}");
            commands.remove_resource::<LoadRequest>();
            game_state.set(GameState::Menu);
            return;
        }
    }
    water_data(progress, game_assets);
    progress.step = LoadingStep::BuildTerrain;
}

fn water_data(progress: &mut LoadingProgress, game_assets: &GameAssets) {
    if let Some(odm) = &progress.odm
        && let Ok(dtile) = Dtile::load(game_assets.assets())
    {
        progress.water_cells = Some(odm.tile_map.iter().map(|&idx| dtile.is_deep_water_tile(idx)).collect());
        progress.terrain_lookup = Some(openmm_data::terrain::TerrainLookup::new(&dtile, odm.tile_data));
    }
}

pub(crate) fn step_build_models(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    commands: &mut Commands,
    active_save: &crate::mm6::game::save::ActiveSave,
    world_state: Option<&crate::mm6::game::state::WorldState>,
) {
    if progress.blv.is_some() {
        indoor::step_build_models_indoor(progress, game_assets, load_request, commands, active_save, world_state);
        return;
    }
    if progress.odm.is_some() {
        outdoor::step_build_models_outdoor(progress, game_assets);
    }
}

fn step_preload_sprites(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    mut sprite_materials: Option<&mut Assets<crate::mm6::game::sprites::material::SpriteMaterial>>,
    world_state: Option<&crate::mm6::game::state::WorldState>,
    active_save: &crate::mm6::game::save::ActiveSave,
) {
    // Time-budgeted sprite preloading: process a batch each frame so
    // the window event loop keeps running and GNOME doesn't flag us.
    const PRELOAD_BUDGET_MS: f32 = 8.0;
    let frame_start = std::time::Instant::now();

    // First frame: build the preload queue from map-specific data
    if progress.preload_queue.is_none() {
        build_preload_queue(
            progress,
            game_assets,
            load_request,
            world_state.and_then(|ws| active_save.legacy_deaths(&load_request.map_name, ws)),
            active_save,
        );
    }

    // Resolve music track (cheap, do once)
    {
        let queue = progress.preload_queue.as_mut().unwrap();
        if !queue.music_resolved {
            queue.music_resolved = true;
            if let Some(cfg) = game_assets.data().mapstats.get(&load_request.map_name.to_string()) {
                progress.music_track = cfg.music_track;
            }
        }
    }

    // Preload sprite textures in batches
    if let Some(ref mut sprite_materials) = sprite_materials {
        let mut cache = progress.sprite_cache.take().unwrap_or_default();
        let queue = progress.preload_queue.as_mut().unwrap();
        while queue.sprite_idx < queue.sprite_roots.len() {
            if frame_start.elapsed().as_secs_f32() * 1000.0 > PRELOAD_BUDGET_MS {
                break;
            }
            let (root, variant, palette_id) = &queue.sprite_roots[queue.sprite_idx];
            cache.preload(
                &[(root.as_str(), *variant, *palette_id)],
                game_assets.assets(),
                images,
                sprite_materials,
                false,
            );
            queue.sprite_idx += 1;
        }
        progress.sprite_cache = Some(cache);
    } else {
        // Sprite materials plugin disabled — skip all sprite + billboard preloading.
        let queue = progress.preload_queue.as_mut().unwrap();
        queue.sprite_idx = queue.sprite_roots.len();
        queue.billboard_idx = progress.decorations.as_ref().map_or(0, |d| d.len());
    }
    if let Some(sprite_materials) = sprite_materials {
        let sprites_done = progress.preload_queue.as_ref().unwrap().sprite_idx
            >= progress.preload_queue.as_ref().unwrap().sprite_roots.len();
        if sprites_done {
            let mut bb_cache = progress.dec_sprite_cache.take().unwrap_or_default();
            let lod = game_assets.lod();
            // Take decorations to allow simultaneous mutable borrow of preload_queue
            let decorations = progress.decorations.take();
            if let Some(ref decs) = decorations {
                let queue = progress.preload_queue.as_mut().unwrap();
                {
                    while queue.billboard_idx < decs.len() {
                        if frame_start.elapsed().as_secs_f32() * 1000.0 > PRELOAD_BUDGET_MS {
                            break;
                        }
                        let dec = &decs.entries()[queue.billboard_idx];
                        queue.billboard_idx += 1;
                        if dec.is_directional || dec.num_frames > 1 {
                            continue;
                        } // directional and animated sprites loaded at spawn time
                        if bb_cache.contains_key(&dec.sprite_name) {
                            continue;
                        }
                        if let Some(sprite) = lod.billboard(&dec.sprite_name, dec.declist_id) {
                            let (w, h) = sprite.dimensions();
                            let rgba = sprite.image.to_rgba8();
                            let (m, mask) = crate::mm6::game::sprites::loading::sprite_to_material_with_mask(
                                rgba,
                                images,
                                sprite_materials,
                                false,
                            );
                            let q = meshes.add(Rectangle::new(w, h));
                            bb_cache.insert(dec.sprite_name.clone(), (m, q, w, h, mask));
                        }
                    }
                }
            }
            progress.decorations = decorations;
            progress.dec_sprite_cache = Some(bb_cache);
        }
    }

    // Check if all preloading is done
    let queue = progress.preload_queue.as_ref().unwrap();
    let dec_len = progress.decorations.as_ref().map_or(0, |d| d.len());
    if queue.sprite_idx >= queue.sprite_roots.len() && queue.billboard_idx >= dec_len {
        progress.preload_queue = None;
        progress.step = progress.step.next();
    }
}

/// Try loading DDM actors from the active save file. Returns `Some(Actors)` if the save
/// contains a DDM for this map (i.e. the map was previously visited and saved), `None` otherwise.
pub(super) fn try_load_actors_from_save(
    active_save: &crate::mm6::game::save::ActiveSave,
    map_name: &MapName,
    state: Option<&openmm_data::assets::provider::actors::MapStateSnapshot>,
    game_assets: &GameAssets,
) -> Option<openmm_data::assets::Actors> {
    if !active_save.use_saved_actors() || active_save.rebuilt_roster(map_name) {
        return None;
    }
    let save_file = openmm_data::save::SaveFile::open(&active_save.path).ok()?;
    save_file.actors(&map_name.filename(), game_assets.assets(), state, game_assets.data())
}

/// First-frame initialization for PreloadSprites: resolve actors and monsters,
/// collect unique sprite roots, and build the preload queue.
fn build_preload_queue(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    snapshot: Option<openmm_data::assets::provider::actors::MapStateSnapshot>,
    active_save: &crate::mm6::game::save::ActiveSave,
) {
    let mut sprite_roots: Vec<(String, u8, u16)> = Vec::new();
    let mut seen = std::collections::HashSet::new();

    let map_key = load_request.map_name.to_string();

    // Try loading DDM/DLV from save file first (preserves killed monster state),
    // fall back to LOD archives for maps not yet visited.
    let mut loaded_from_save = false;
    let lod_actors = try_load_actors_from_save(active_save, &load_request.map_name, snapshot.as_ref(), game_assets)
        .inspect(|actors| {
            loaded_from_save = true;
            let dead = actors.get_actors().iter().filter(|a| a.hp <= 0).count();
            let moved = actors.get_actors().len();
            info!("loaded {} actors from save DDM ({} dead)", moved, dead);
        })
        .or_else(|| {
            warn!("no save DDM for '{}' — falling back to fresh LOD", map_key);
            openmm_data::assets::Actors::new(game_assets.assets(), &map_key, snapshot.as_ref(), game_assets.data()).ok()
        });

    // Collect unique sprite roots from a set of entities with sprite fields.
    let mut collect_sprites = |sprites: &[(String, String, String, String, u8, u16)]| {
        for (standing, walking, attacking, dying, variant, palette_id) in sprites {
            for root in [standing, walking, attacking, dying] {
                let key = format!("{}@v{}p{}", root, variant, palette_id);
                if seen.insert(key) {
                    sprite_roots.push((root.clone(), *variant, *palette_id));
                }
            }
        }
    };

    if let Some(ref actors) = lod_actors {
        let entries: Vec<_> = actors
            .get_actors()
            .iter()
            .map(|a| {
                (
                    a.standing_sprite.clone(),
                    a.walking_sprite.clone(),
                    a.attacking_sprite.clone(),
                    a.dying_sprite.clone(),
                    a.variant,
                    a.palette_id,
                )
            })
            .collect();
        collect_sprites(&entries);
    }

    progress.resolved_actors = lod_actors;

    // Spawn-point monsters (outdoor only — indoor transitions directly to Game).
    // Skip if we already loaded the entire map state from a save file.
    let lod_monsters = if load_request.map_name.is_outdoor() && !loaded_from_save {
        openmm_data::assets::Monsters::load_seeded(
            game_assets.assets(),
            &load_request.map_name.to_string(),
            game_assets.data(),
            active_save.spawn_plan(
                &load_request.map_name,
                progress.resolved_actors.as_ref().map_or(0, |a| a.get_actors().len()),
            ),
        )
        .ok()
    } else {
        None
    };

    if let Some(ref monsters) = lod_monsters {
        let entries: Vec<_> = monsters
            .entries()
            .iter()
            .map(|m| {
                (
                    m.standing_sprite.clone(),
                    m.walking_sprite.clone(),
                    m.attacking_sprite.clone(),
                    m.dying_sprite.clone(),
                    m.variant,
                    m.palette_id,
                )
            })
            .collect();
        collect_sprites(&entries);
    }
    progress.resolved_monsters = lod_monsters;

    // Outdoor decorations
    if let Some(ref _odm) = progress.odm {
        let entries: Vec<_> = progress
            .decorations
            .as_ref()
            .unwrap()
            .entries()
            .iter()
            .map(|d| (d.sprite_name.clone(), String::new(), String::new(), String::new(), 1, 0))
            .collect();
        collect_sprites(&entries);

        // Map music track
        progress.music_track = game_assets
            .data()
            .mapstats
            .get(&load_request.map_name.to_string())
            .map(|mi| mi.music_track)
            .unwrap_or(0);
    }

    progress.preload_queue = Some(PreloadQueue {
        sprite_roots,
        billboard_idx: 0,
        sprite_idx: 0,
        music_resolved: false,
    });
}

#[cfg(test)]
mod timeline_tests {
    use super::LoadingTimeline;

    #[test]
    fn fast_loads_keep_the_animation_at_thirty_ticks_per_second() {
        let mut timeline = LoadingTimeline::new(21);
        let frames = (1..=144).find(|_| timeline.advance(1., 1. / 144.)).unwrap();
        assert!((105..=107).contains(&frames));
    }

    #[test]
    fn stalls_cannot_skip_impact_or_advance_beyond_loaded_work() {
        let mut timeline = LoadingTimeline::new(4);
        for _ in 0..5 {
            assert!(!timeline.advance(0.5, 1.0));
        }
        assert_eq!(timeline.tick, 2);
        for tick in 3..=4 {
            assert!(!timeline.advance(1.0, 1.0));
            assert_eq!(timeline.tick, tick);
        }
        assert!(!timeline.advance(1.0, 0.0));
        assert!(timeline.advance(1.0, 1.0));
        assert_eq!(LoadingTimeline::new(4).tick, 0);
    }
}

#[test]
#[ignore = "installed MM6 campaign and outdoor rosters"]
fn imported_outdoor_refill_replaces_the_native_population_at_expiry() {
    use crate::mm6::game::save::{ActiveSave, slots};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    // Play rewrites the installed new.lod. Build the imported population from
    // the shipped map: a known day and five extra actors beside the fixed ones.
    const COUNT: usize = 1944;
    const ACTOR: usize = 548;
    for (name, fixed) in [("oute3", 38), ("outd3", 33)] {
        let day = 40u32;
        let mut delta = assets.assets().get_decompressed(format!("games/{name}.ddm")).unwrap();
        assert_eq!(delta[COUNT..COUNT + 4], (fixed as u32).to_le_bytes());
        delta[4..8].copy_from_slice(&day.to_le_bytes());
        delta[COUNT..COUNT + 4].copy_from_slice(&(fixed as u32 + 5).to_le_bytes());
        let extra = delta[COUNT + 4..COUNT + 4 + ACTOR].repeat(5);
        let end = COUNT + 4 + fixed * ACTOR;
        delta.splice(end..end, extra);
        let path = std::env::temp_dir().join(format!(
            "openmm-refill-{name}-{}-{}.mm6",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ));
        let ddm = format!("{name}.ddm");
        openmm_data::save::SaveFile::write_patched(&slots::new_game_template(), &path, &[(ddm.as_str(), delta)])
            .unwrap();
        let mut save = ActiveSave::from_file(path.clone()).unwrap();
        let map = MapName::try_from(format!("{name}.odm").as_str()).unwrap();
        let interval = assets.data().mapstats.get(&map.filename()).unwrap().respawn_days;
        let deadline = (u64::from(day) - 1 + u64::from(interval)) * 1440;
        let request = LoadRequest {
            map_name: map.clone(),
            spawn_position: None,
            spawn_yaw: None,
        };
        let load = |save: &ActiveSave| {
            let mut progress = LoadingProgress::default();
            build_preload_queue(&mut progress, &assets, &request, None, save);
            progress
        };
        assert!(!save.enter_encounter_map(&map, deadline - 1, interval, false));
        let before = load(&save);
        assert!(before.resolved_monsters.is_none());
        assert_eq!(before.resolved_actors.unwrap().get_actors().len(), fixed + 5);
        assert!(save.enter_encounter_map(&map, deadline, interval, false));
        assert!(save.actors_on(&map).is_none());
        let after = load(&save);
        assert_eq!(after.resolved_actors.unwrap().get_actors().len(), fixed);
        let pack = after.resolved_monsters.unwrap();
        assert!(pack.len() > 100 && pack.iter().all(|actor| actor.hp > 0));
        assert!(!save.enter_encounter_map(&map, deadline + 1, interval, true));
        assert_eq!(load(&save).resolved_monsters.unwrap().len(), pack.len());
        std::fs::remove_file(path).unwrap();
    }
}
