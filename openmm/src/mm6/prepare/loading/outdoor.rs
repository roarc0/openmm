//! Outdoor (ODM) loading steps — terrain, atlas, BSP models, billboards, and finalization.
use crate::shared::{
    water::{water_mask_image, water_mips},
    world::{self, terrain_mesh},
};
use bevy::prelude::*;
use openmm_data::odm::OdmData;

use super::{LoadRequest, LoadingProgress, PreparedWorld, StartPoint, helpers};
use crate::mm6::{GameState, assets::GameAssets, game::map::CurrentMap, game::map::coords::mm6_position_to_bevy};

pub(super) fn step_build_terrain(progress: &mut LoadingProgress) {
    if let (Some(odm), Some(tile_table)) = (&progress.odm, &progress.tile_table) {
        progress.terrain_mesh = Some(terrain_mesh(OdmData::new(odm, tile_table)));
        progress.step = progress.step.next();
    }
}

pub(super) fn step_build_atlas(progress: &mut LoadingProgress, game_assets: &GameAssets) {
    if let Some(tile_table) = &progress.tile_table {
        match tile_table.atlas_image(game_assets.assets()) {
            Ok(mut atlas) => {
                let mask = openmm_data::image::extract_water_mask(&mut atlas);
                progress.terrain_texture = Some(crate::mm6::assets::dynamic_to_bevy_image(atlas));
                progress.water_mask = Some(water_mask_image(mask));

                // Load water texture
                progress.water_texture = game_assets.lod().bitmap("wtrtyl").map(water_mips);

                progress.step = progress.step.next();
            }
            Err(e) => {
                error!("Failed to build atlas: {}", e);
            }
        }
    }
}

/// Build outdoor (ODM) BSP model meshes from the parsed ODM data.
pub(super) fn step_build_models_outdoor(progress: &mut LoadingProgress, game_assets: &GameAssets) {
    let odm = progress.odm.as_ref().unwrap();
    let lod = game_assets.lod();
    let textures = world::load_model_textures(world::model_texture_names(&odm.bsp_models), |name| lod.bitmap(name));
    progress.models = Some(world::prepare_models(
        &odm.bsp_models,
        &textures,
        helpers::outdoor_material,
    ));
    progress.step = progress.step.next();
}

pub(super) fn step_build_billboards(progress: &mut LoadingProgress, game_assets: &GameAssets) {
    if let Some(odm) = &progress.odm {
        let lod = game_assets.lod();
        let mut start_points = Vec::new();

        // Extract start/teleport markers from raw billboard list (Decorations filters these out)
        // Use a scoped block to release the immutable borrow before assigning to progress.
        let decorations = {
            for bb in &odm.billboards {
                if bb.data.is_original_invisible() {
                    continue;
                }
                let is_marker = lod
                    .billboard_item(bb.data.declist_id)
                    .map(|item| item.is_marker() || item.is_no_draw())
                    .unwrap_or(false);
                let name_lower = bb.declist_name.to_lowercase();
                if name_lower.contains("start") || is_marker {
                    let pos = Vec3::from(mm6_position_to_bevy(
                        bb.data.position[0],
                        bb.data.position[1],
                        bb.data.position[2],
                    ));
                    let yaw = bb.data.direction_degrees as f32 * std::f32::consts::PI / 1024.0;
                    start_points.push(StartPoint {
                        name: bb.declist_name.clone(),
                        position: pos,
                        yaw,
                    });
                }
            }
            // Decorations::new filters invisible/marker/no-draw entries automatically
            openmm_data::assets::Decorations::load(game_assets.assets(), &odm.billboards).ok()
        };
        progress.start_points = Some(start_points);
        progress.decorations = decorations;
        progress.step = progress.step.next();
    }
}

pub(super) fn step_done(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    commands: &mut Commands,
    game_state: &mut NextState<GameState>,
) {
    install(progress, game_assets, load_request, commands);
    commands.remove_resource::<LoadingProgress>();
    commands.remove_resource::<LoadRequest>();
    game_state.set(GameState::Game);
}

pub(super) fn install(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    commands: &mut Commands,
) {
    // Move all prepared data into PreparedWorld resource
    let odm = progress.odm.take();
    let terrain_mesh = progress.terrain_mesh.take();
    let terrain_texture = progress.terrain_texture.take();
    let models = progress.models.take();

    if let (Some(map), Some(mesh), Some(texture), Some(models)) = (odm, terrain_mesh, terrain_texture, models) {
        let water_cells = progress.water_cells.take().unwrap_or_default();
        let water_texture = progress.water_texture.take();
        let map_base = match &load_request.map_name {
            openmm_data::utils::MapName::Outdoor(odm) => odm.base_name(),
            other => other.to_string(),
        };
        // Build collision resources during loading so they're available at
        // spawn time (needed for probe_ground_height on bridges/BSP floors).
        commands.insert_resource(crate::mm6::game::map::collision::TerrainHeightMap {
            heights: map.height_map.to_vec(),
        });
        commands.insert_resource(crate::mm6::game::map::collision::build_outdoor_colliders(
            &map.bsp_models,
        ));
        commands.insert_resource(crate::mm6::game::map::collision::WaterMap { cells: water_cells });
        commands.init_resource::<crate::mm6::game::map::collision::WaterWalking>();

        crate::mm6::game::events::load_map_events(commands, game_assets, &map_base);
        commands.insert_resource(PreparedWorld {
            textures: progress.textures.take(),
            terrain_mesh: mesh,
            terrain_texture: texture,
            water_bed_layer: progress
                .tile_table
                .as_ref()
                .map(|t| t.water_bed_layer(map.tile_data[0])),
            map,
            water_mask: progress.water_mask.take(),
            water_texture,
            models,
            decorations: progress
                .decorations
                .take()
                .unwrap_or_else(openmm_data::assets::Decorations::empty),
            resolved_actors: progress.resolved_actors.take(),
            resolved_monsters: progress.resolved_monsters.take(),
            start_points: progress.start_points.take().unwrap_or_default(),
            sprite_cache: progress.sprite_cache.take().unwrap_or_default(),
            dec_sprite_cache: progress.dec_sprite_cache.take().unwrap_or_default(),
            terrain_lookup: progress
                .terrain_lookup
                .take()
                .unwrap_or_else(openmm_data::terrain::TerrainLookup::empty),
            music_track: progress.music_track,
        });
        commands.insert_resource(CurrentMap(load_request.map_name.clone()));
    }
}
