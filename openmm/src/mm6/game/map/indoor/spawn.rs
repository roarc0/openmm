//! Indoor world spawning — meshes, doors, decorations, lights, monsters.

use bevy::prelude::*;

use crate::mm6::game::InGame;
use crate::mm6::game::map::coords::mm6_position_to_bevy;
use crate::mm6::game::spawn::SpawnCtx;
use crate::mm6::game::spawn::actor::{ActorKind, ActorSpawnParams, spawn_actor};
use crate::mm6::game::sprites::loading as sprites;
use crate::mm6::game::sprites::material::SpriteMaterial;
use crate::mm6::prepare::loading::PreparedIndoorWorld;
use crate::shared::model_textures::ModelTextures;

use super::types::{
    BlvDoors, DoorColliders, DoorCollisionFace, DoorFace, DoorRuntime, TouchTriggerFaces, TouchTriggerInfo,
};
use super::{OccluderFaceInfo, OccluderFaces};

/// Install the playable geometry independently of rendering and actor spawning.
pub(crate) fn install_geometry(commands: &mut Commands, prepared: &PreparedIndoorWorld, doors: BlvDoors) {
    let mut colliders = build_door_colliders(prepared);
    let mut occlusion = build_occluder_faces(prepared);
    super::doors::rebuild_geometry(&doors, &mut colliders, Some(&mut occlusion));
    let mut targets = build_clickable_faces(prepared);
    super::doors::move_click_targets(&doors, prepared, &mut targets);
    commands.insert_resource(doors);
    commands.insert_resource(colliders);
    commands.insert_resource(occlusion);
    commands.insert_resource(targets);

    commands.insert_resource(build_touch_triggers(prepared));
}

/// Main entry point: spawn the entire indoor world from prepared data.
pub(crate) fn spawn_indoor_world(
    save: Res<crate::mm6::game::save::ActiveSave>,
    current: Res<crate::mm6::game::map::CurrentMap>,
    world: Res<crate::mm6::game::state::WorldState>,
    mut prepared: ResMut<PreparedIndoorWorld>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sprite_materials: ResMut<Assets<SpriteMaterial>>,
    game_assets: Res<crate::mm6::assets::GameAssets>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    let mut textures = ModelTextures::new(&cfg);
    spawn_static_meshes(
        &mut textures,
        &mut prepared,
        &mut commands,
        &mut images,
        &mut meshes,
        &mut materials,
        &cfg,
    );
    spawn_door_faces(
        &mut textures,
        &mut prepared,
        &mut commands,
        &mut images,
        &mut meshes,
        &mut materials,
        &cfg,
    );
    commands.insert_resource(textures);
    let mut doors = build_blv_doors(&prepared.doors);
    save.restore_doors(&current.0, &mut doors);
    if let Some(id) = game_assets.data().door_sound(&current.0.filename()) {
        for (runtime, panel) in doors.doors.iter_mut().zip(&prepared.doors) {
            runtime.sound = door_origin(panel).map(|pos| (id, pos));
        }
    }
    install_geometry(&mut commands, &prepared, doors);
    spawn_decorations(
        &prepared,
        &mut commands,
        &mut images,
        &mut meshes,
        &mut sprite_materials,
        &game_assets,
        &cfg,
    );
    spawn_blv_lights(
        &prepared,
        &mut commands,
        world.game_vars.indoor_lights.get(&current.0.to_string()),
    );
    let mut ctx = SpawnCtx {
        actors: save.actors_on(&current.0),
        game_assets: &game_assets,
        images: &mut images,
        meshes: &mut meshes,
        sprite_materials: &mut sprite_materials,
        sprite_cache: &mut sprites::SpriteCache::default(),
        billboard_shadows: cfg.billboard_shadows,
        actor_shadows: cfg.actor_shadows,
    };
    spawn_indoor_monsters(
        &mut commands,
        &mut ctx,
        &world,
        prepared.placed_actors.as_ref(),
        prepared.resolved_actors.as_ref(),
    );
}

/// Spawn all static face meshes (grouped by texture).
fn spawn_static_meshes(
    textures: &mut ModelTextures,
    prepared: &mut PreparedIndoorWorld,
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    cfg: &crate::system::config::GameConfig,
) {
    for model in std::mem::take(&mut prepared.models) {
        for sub in model.sub_meshes {
            let mut mat = sub.material;
            if let Some(ref tex) = sub.texture {
                mat.base_color_texture = Some(textures.get(images, &sub.texture_name, tex, cfg, false));
            }
            let mut entity = commands.spawn((Mesh3d(meshes.add(sub.mesh)), MeshMaterial3d(materials.add(mat)), InGame));
            if let &[id] = sub.face_indices.as_slice() {
                entity.insert(super::effects::Facet(id as usize));
            }
        }
    }
}

/// Spawn door face entities individually (for animation).
fn spawn_door_faces(
    textures: &mut ModelTextures,
    prepared: &mut PreparedIndoorWorld,
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    cfg: &crate::system::config::GameConfig,
) {
    for df in std::mem::take(&mut prepared.door_face_meshes) {
        let mut mat = df.material;
        if let Some(ref tex) = df.texture {
            mat.base_color_texture = Some(textures.get(images, &df.texture_name, tex, cfg, true));
        }
        commands.spawn((
            Mesh3d(meshes.add(df.mesh)),
            MeshMaterial3d(materials.add(mat)),
            super::effects::Facet(df.face_index),
            DoorFace {
                door_index: df.door_index,
                is_moving_vertex: df.is_moving_vertex,
                base_positions: df.base_positions,
                uv_rate: df.uv_rate,
                base_uvs: df.base_uvs,
                moves_by_door: df.moves_by_door,
            },
            InGame,
        ));
    }
}

/// Build BlvDoors resource from prepared door data.
/// Preserves indices so DoorFace.door_index matches directly.
pub(crate) fn build_blv_doors(source: &[openmm_data::blv::BlvDoor]) -> BlvDoors {
    use openmm_data::blv::DoorState;

    let door_runtimes: Vec<DoorRuntime> = source
        .iter()
        .map(|door| DoorRuntime {
            door_id: door.door_id,
            sound: None,
            audible_motion: false,
            direction: door.direction,
            move_length: door.move_length,
            open_speed: door.open_speed,
            close_speed: door.close_speed,
            state: door.state,
            time_since_triggered_ms: match door.state {
                DoorState::Open | DoorState::Closed if door.move_length > 0 && door.open_speed > 0 => {
                    (door.move_length as f32 / door.open_speed as f32) * 1000.0
                }
                _ => 0.0,
            },
        })
        .collect();

    BlvDoors { doors: door_runtimes }
}

/// Build DoorColliders from precomputed door collision geometry.
///
/// Includes invisible blocking surfaces excluded from door_face_meshes. Uses stored
/// BLV normals for correct classification — cross-product from base positions gives
/// wrong normals when all base vertices share the same Y (floor-level retracted position).
/// Wall-like faces (normal.y < 0.7) -> collision walls blocking XZ movement.
/// Horizontal faces (normal.y >= 0.7) -> dynamic ceiling panels blocking vertical passage.
fn build_door_colliders(prepared: &PreparedIndoorWorld) -> DoorColliders {
    let mut door_collision_faces = Vec::new();
    let mut door_horizontal_faces = Vec::new();
    for dc in &prepared.door_collision_geometry {
        if dc.base_positions.len() < 3 {
            continue;
        }
        if dc.normal.y.abs() > 0.7 {
            door_horizontal_faces.push(DoorCollisionFace {
                door_index: dc.door_index,
                base_positions: dc.base_positions.clone(),
                normal: dc.normal,
                is_moving: dc.is_moving.clone(),
            });
        } else {
            door_collision_faces.push(DoorCollisionFace {
                door_index: dc.door_index,
                base_positions: dc.base_positions.clone(),
                normal: dc.normal,
                is_moving: dc.is_moving.clone(),
            });
        }
    }
    DoorColliders {
        face_data: door_collision_faces,
        horizontal_face_data: door_horizontal_faces,
        walls: Vec::new(),
        dynamic_ceilings: Vec::new(),
    }
}

/// Build clickable face resource for indoor interaction raycasts.
fn build_clickable_faces(prepared: &PreparedIndoorWorld) -> crate::mm6::game::interaction::clickable::Faces {
    let faces: Vec<crate::mm6::game::interaction::clickable::FaceInfo> = prepared
        .clickable_faces
        .iter()
        .map(|cf| crate::mm6::game::interaction::clickable::FaceInfo {
            event_id: cf.event_id,
            normal: cf.normal,
            plane_dist: cf.plane_dist,
            vertices: cf.vertices.clone(),
        })
        .collect();
    crate::mm6::game::interaction::clickable::Faces { faces }
}

/// Build OccluderFaces resource — all solid indoor geometry for ray occlusion.
fn build_occluder_faces(prepared: &PreparedIndoorWorld) -> OccluderFaces {
    let occ_faces: Vec<OccluderFaceInfo> = prepared
        .occluder_faces
        .iter()
        .map(|f| OccluderFaceInfo {
            normal: f.normal,
            plane_dist: f.plane_dist,
            vertices: f.vertices.clone(),
        })
        .collect();
    OccluderFaces::new(occ_faces)
}

/// Build TouchTriggerFaces resource for proximity-based event dispatch.
fn build_touch_triggers(prepared: &PreparedIndoorWorld) -> TouchTriggerFaces {
    let touch_faces: Vec<TouchTriggerInfo> = prepared
        .touch_trigger_faces
        .iter()
        .map(|tf| TouchTriggerInfo {
            event_id: tf.event_id,
            center: tf.center,
            radius: tf.radius,
        })
        .collect();
    if !touch_faces.is_empty() {
        info!("Indoor map has {} touch-trigger faces", touch_faces.len());
    }
    TouchTriggerFaces {
        faces: touch_faces,
        fired: std::collections::HashSet::new(),
    }
}

/// Spawn decorations from BLV decoration list using the shared spawn_decoration helper.
fn spawn_decorations(
    prepared: &PreparedIndoorWorld,
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    sprite_materials: &mut Assets<SpriteMaterial>,
    game_assets: &crate::mm6::assets::GameAssets,
    cfg: &crate::system::config::GameConfig,
) {
    let mut sprite_cache = sprites::SpriteCache::default();
    let mut dec_sprite_cache = crate::mm6::game::spawn::decoration::DecSpriteCache::default();

    let mut ctx = SpawnCtx {
        actors: None,
        game_assets,
        images,
        meshes,
        sprite_materials,
        sprite_cache: &mut sprite_cache,
        billboard_shadows: cfg.billboard_shadows,
        actor_shadows: cfg.actor_shadows,
    };

    for dec in prepared.decorations.entries() {
        let dec_pos = Vec3::from(mm6_position_to_bevy(dec.position[0], dec.position[1], dec.position[2]));
        crate::mm6::game::spawn::decoration::spawn_decoration(
            commands,
            &mut ctx,
            dec,
            dec_pos,
            None,
            &mut dec_sprite_cache,
        );
    }
}

#[derive(Component)]
pub(crate) struct IndoorLight {
    pub slot: usize,
    pub intensity: f32,
}

fn spawn_blv_lights(
    prepared: &PreparedIndoorWorld,
    commands: &mut Commands,
    overrides: Option<&std::collections::HashMap<usize, bool>>,
) {
    // Range and intensity are decoupled: range scales linearly so small lights don't get
    // a range boost from a high-intensity formula.

    const BLV_LIGHT_RANGE_SCALE: f32 = 5.0;
    const BLV_LIGHT_INTENSITY_SCALE: f32 = 300.0;
    for (slot, &(pos, brightness, initial)) in prepared.blv_lights.iter().enumerate() {
        if brightness == 0 {
            continue;
        }
        let enabled = overrides.and_then(|m| m.get(&slot)).copied().unwrap_or(initial);
        let b = brightness as f32;
        let range = b * BLV_LIGHT_RANGE_SCALE;
        let intensity = b * b * BLV_LIGHT_INTENSITY_SCALE;
        commands.spawn((
            IndoorLight { slot, intensity },
            PointLight {
                color: Color::srgb(1.0, 0.76, 0.38),
                intensity: if enabled { intensity } else { 0. },
                range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos),
            InGame,
        ));
    }
}

/// Keep fixed DLV slots separate from generated BLV encounters.
pub(crate) fn spawn_indoor_monsters(
    commands: &mut Commands,
    ctx: &mut SpawnCtx,
    world: &crate::mm6::game::state::WorldState,
    placed: Option<&openmm_data::assets::Actors>,
    generated: Option<&openmm_data::assets::Actors>,
) {
    use crate::mm6::game::{events::hive::Boss, save::actors::Origin};
    for (roster, origin) in [
        (placed, Origin::Placed as fn(usize) -> Origin),
        (generated, Origin::Generated),
    ] {
        let Some(roster) = roster else { continue };
        for mon in roster.get_actors() {
            if Boss::from_index(mon.monlist_id).is_some_and(|boss| world.game_vars.has_qbit(boss.bit())) {
                continue;
            }
            let params = monster_params(mon, origin(mon.source_index));
            if spawn_actor(commands, ctx, &params, None).is_some() {
                debug!("Spawned indoor monster '{}' at {:?}", mon.name, params.ground_pos);
            }
        }
    }
}

pub(crate) fn monster_params(
    mon: &openmm_data::assets::provider::actors::Actor,
    origin: crate::mm6::game::save::actors::Origin,
) -> ActorSpawnParams<'_> {
    let [bx, by, bz] = mm6_position_to_bevy(mon.position[0], mon.position[1], mon.position[2]);
    let ground_pos = Vec3::new(bx, by, bz);

    ActorSpawnParams {
        kind: ActorKind::Monster(mon.combat),
        name: &mon.name,
        standing_sprite: &mon.standing_sprite,
        walking_sprite: &mon.walking_sprite,
        attacking_sprite: &mon.attacking_sprite,
        dying_sprite: &mon.dying_sprite,
        variant: mon.variant,
        palette_id: mon.palette_id,
        ground_pos,
        hp: mon.hp,
        move_speed: mon.move_speed as f32,
        sound_ids: mon.sound_ids,
        tether_distance: mon.tether_distance as f32,
        attack_range: mon.radius as f32,
        aggro_range: mon.aggro_range,
        recovery_secs: mon.recovery_secs,
        can_fly: mon.can_fly,
        ai_type: &mon.ai_type,
        origin,
        native: Some(mon),
        group_id: mon.group,
        hostile: mon.combat.hostile,
    }
}

// VI 0x48f2ee uses the first stored vertex offsets for spatial audio.
fn door_origin(panel: &openmm_data::blv::BlvDoor) -> Option<Vec3> {
    if panel.vertex_ids.is_empty()
        || panel
            .door_attributes()
            .contains(openmm_data::enums::DoorAttributes::NO_SOUND)
    {
        return None;
    }
    Some(
        mm6_position_to_bevy(
            i32::from(*panel.x_offsets.first()?),
            i32::from(*panel.y_offsets.first()?),
            i32::from(*panel.z_offsets.first()?),
        )
        .into(),
    )
}

#[test]
#[ignore = "installed MM6 dungeon geometry"]
fn dungeon_door_origins_use_installed_panels_and_ignore_silent_ones() {
    use openmm_data::{blv::Blv, dlv::Dlv, enums::DoorAttributes};
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    for map in ["d01.blv", "d02.blv"] {
        let blv = Blv::load(&assets, map).unwrap();
        let mut doors = Dlv::new(&assets, map, blv.door_count, blv.doors_data_size)
            .unwrap()
            .doors;
        blv.initialize_doors(&mut doors);
        let panel = doors.iter_mut().find(|p| p.door_id == 1).unwrap();
        let origin = door_origin(panel).expect("first door is audible");
        assert_ne!(origin, Vec3::ZERO);
        panel.attributes |= DoorAttributes::NO_SOUND.bits();
        assert_eq!(door_origin(panel), None);
    }
}
