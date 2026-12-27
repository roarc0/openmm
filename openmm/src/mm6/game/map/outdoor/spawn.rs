//! `spawn_world` orchestrates the one-time outdoor map spawn at `OnEnter(Game)`.
//!
//! Builds the terrain entity, parents BSP buildings under it, computes the
//! distance-sorted spawn order for decorations / actors / monsters, then hands
//! off to [`super::lazy_spawn`] for time-budgeted per-frame spawning.

use bevy::prelude::*;

use crate::mm6::game::optional::OptionalWrite;

use crate::mm6::prepare::loading::PreparedWorld;

use super::bsp;
use super::spawn_terrain;

use super::lazy_spawn::{PendingSpawns, SpawnProgress, sort_by_distance_mm6};

pub(super) fn spawn_world(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    staging: Option<Res<super::continent::Staging>>,
    current: Res<crate::mm6::game::map::CurrentMap>,
    mut terrain_materials: Option<ResMut<Assets<spawn_terrain::TerrainMaterial>>>,
    mut bsp_water_materials: Option<ResMut<Assets<super::bsp_water::BspWaterMaterial>>>,
    mut prepared: ResMut<PreparedWorld>,
    active_save: Res<crate::mm6::game::save::ActiveSave>,
    cfg: Res<crate::system::config::GameConfig>,
    mut music_events: Option<bevy::ecs::message::MessageWriter<crate::mm6::game::sound::music::PlayMusicEvent>>,
) {
    let prepared = prepared.as_mut();

    let (terrain_tex_handle, extension) = spawn_terrain::prepare_terrain_textures(prepared, &mut images, &cfg);

    let terrain_entity_id = spawn_terrain::spawn_terrain(
        &mut commands,
        &mut meshes,
        &mut materials,
        terrain_materials.as_deref_mut(),
        std::mem::replace(
            &mut prepared.terrain_mesh,
            Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, default()),
        ),
        terrain_tex_handle,
        extension,
    );

    let mut textures = if let Some(mut batch) = prepared.textures.take() {
        batch.upload(&mut images, &cfg, usize::MAX);
        batch.uploaded
    } else {
        crate::shared::model_textures::ModelTextures::new(&cfg)
    };
    if !staging.as_ref().is_some_and(|s| s.background) {
        bsp::spawn_bsp_models(
            &mut commands,
            terrain_entity_id,
            prepared,
            &mut textures,
            usize::MAX,
            &mut meshes,
            &mut materials,
            bsp_water_materials.as_deref_mut(),
            &mut images,
            &cfg,
        );
    }
    commands.insert_resource(textures);
    let player_spawn = active_save.spawn_position;
    let mut orders = compute_all_sprites_spawns(prepared, player_spawn);
    if cfg.streaming()
        && let openmm_data::utils::MapName::Outdoor(key) = &current.0
    {
        // Filter spawn indices only. EVT selectors address the original billboard slots.
        orders
            .billboard
            .retain(|&i| owns_scenery(key, prepared.decorations.entries()[i].position));
    }

    commands.insert_resource(super::continent::Root(terrain_entity_id));
    if staging.is_none() {
        music_events.try_write(crate::mm6::game::sound::music::PlayMusicEvent {
            track: prepared.music_track,
            volume: cfg.music_volume,
        });
    }

    let total = orders.billboard.len() + orders.actor.len() + orders.monster.len();
    commands.insert_resource(SpawnProgress { total, done: 0 });
    commands.insert_resource(PendingSpawns {
        billboard_order: orders.billboard,
        actor_order: orders.actor,
        idx: 0,
        frames_elapsed: 0,
        sprite_cache: std::mem::take(&mut prepared.sprite_cache),
        dec_sprite_cache: std::mem::take(&mut prepared.dec_sprite_cache),
        decorations: prepared.decorations.clone(),
        actors: prepared.resolved_actors.take(),
        monsters: prepared.resolved_monsters.take(),
        monster_order: orders.monster,
        terrain_entity: terrain_entity_id,
    });

    bsp::spawn_bsp_clickable_faces(&mut commands, prepared);
}

/// Distance-sorted spawn orders for the three entity kinds.
struct SpawnSprites {
    billboard: Vec<usize>,
    actor: Vec<usize>,
    monster: Vec<usize>,
}

fn compute_all_sprites_spawns(prepared: &PreparedWorld, player_spawn: Vec3) -> SpawnSprites {
    let billboard = sort_by_distance_mm6(
        prepared.decorations.entries(),
        player_spawn,
        |d| d.position[0] as f32,
        |d| d.position[1] as f32,
    );

    let actor = prepared
        .resolved_actors
        .as_ref()
        .map(|a| {
            sort_by_distance_mm6(
                a.get_actors(),
                player_spawn,
                |actor| actor.position[0] as f32,
                |actor| actor.position[1] as f32,
            )
        })
        .unwrap_or_default();

    let monster = prepared
        .resolved_monsters
        .as_ref()
        .map(|m| {
            sort_by_distance_mm6(
                m.entries(),
                player_spawn,
                |mon| mon.spawn_position[0] as f32,
                |mon| mon.spawn_position[1] as f32,
            )
        })
        .unwrap_or_default();

    SpawnSprites {
        billboard,
        actor,
        monster,
    }
}

/// Original maps include scenery in their non-playable apron. In connected
/// mode that ground belongs to the neighbor. MM6 positive Y points north.
fn owns_scenery(key: &super::OdmName, [x, y, _]: [i32; 3]) -> bool {
    let edge = (super::PLAY_WIDTH / 2.) as i32;
    (x >= -edge || key.go_west().is_none())
        && (x <= edge || key.go_east().is_none())
        && (y >= -edge || key.go_south().is_none())
        && (y <= edge || key.go_north().is_none())
}

#[test]
fn connected_scenery_follows_the_playable_edges_in_mm6_coordinates() {
    let center = "outc2".parse().unwrap();
    let edge = (super::PLAY_WIDTH / 2.) as i32;
    for [x, y] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        assert!(owns_scenery(&center, [x * edge, y * edge, 0]));
        assert!(!owns_scenery(&center, [x * (edge + 1), y * (edge + 1), 0]));
    }
    let southeast = super::OdmName::default();
    assert!(owns_scenery(&southeast, [edge + 1, -edge - 1, 0]));
    assert!(!owns_scenery(&southeast, [edge + 1, edge + 1, 0]));
    // New Sorpigal's western Tree01 stands on a different map's ground.
    assert!(!owns_scenery(&southeast, [-22900, -11912, 0]));
}
