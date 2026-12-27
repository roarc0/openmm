//! Indoor (BLV) model building — meshes, doors, collision, clickable faces, spawn points.
use crate::shared::world;
use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};
use openmm_data::{blv::Blv, utils::OdmName};

use super::{
    ClickableFaceData, LoadRequest, LoadingProgress, PreparedDoorCollision, PreparedDoorFace, PreparedIndoorWorld,
    PreparedModel, PreparedSubMesh, SectorAmbient, StartPoint, TouchTriggerFaceData, helpers,
};
use crate::mm6::prepare::build_indoor::{blv_face_normal, blv_face_verts, extract_blv_collision};
use crate::mm6::{
    assets::GameAssets,
    game::map::coords::{mm6_position_to_bevy, mm6_to_bevy_yaw},
};

/// Build indoor (BLV) geometry: meshes, doors, collision, clickable/touch/occluder faces,
/// spawn points, lights, and sector ambient data. The common completion step hands off to the game.
pub(super) fn step_build_models_indoor(
    progress: &mut LoadingProgress,
    game_assets: &GameAssets,
    load_request: &LoadRequest,
    commands: &mut Commands,
    active_save: &crate::mm6::game::save::ActiveSave,
    world_state: Option<&crate::mm6::game::state::WorldState>,
) {
    let blv = progress.blv.as_ref().unwrap();
    let map_key = load_request.map_name.to_string();
    let snapshot = world_state.and_then(|ws| active_save.legacy_deaths(&load_request.map_name, ws));

    let lod = game_assets.lod();
    let textures = world::load_model_textures(blv.texture_names.iter().map(String::as_str), |name| lod.bitmap(name));
    let texture_sizes = world::texture_sizes(&textures);
    let dlv_result = openmm_data::dlv::Dlv::new(game_assets.assets(), &map_key, blv.door_count, blv.doors_data_size);
    // A native save contains both fixed actors and rolled encounters. The
    // installation DLV contains only the fixed slots alongside BLV encounters.
    let mut saved = super::try_load_actors_from_save(active_save, &map_key, snapshot.as_ref(), game_assets);
    let rebuild = active_save.rebuilt_indoor(&load_request.map_name) && dlv_result.is_ok();
    if rebuild && let (Some(roster), Ok(base)) = (&mut saved, &dlv_result) {
        roster.retain_fixed_slots(base.actors.len());
    }
    let encounters = if saved.is_none() || rebuild {
        openmm_data::assets::Monsters::load_for_blv_seeded(
            &blv.spawn_points,
            &map_key,
            game_assets.data(),
            game_assets.assets(),
            active_save.spawn_plan(
                &load_request.map_name,
                dlv_result.as_ref().map_or(0, |d| d.actors.len()),
            ),
        )
        .ok()
    } else {
        None
    };
    let placed_actors = saved.or_else(|| {
        let dlv = dlv_result.as_ref().ok()?;
        openmm_data::assets::Actors::from_raw_actors(
            game_assets.assets(),
            &map_key,
            &dlv.actors,
            snapshot.as_ref(),
            game_assets.data(),
        )
        .ok()
    });
    let mut dlv_doors = dlv_result.as_ref().map(|d| d.doors.clone()).unwrap_or_default();

    // Fill in any doors missing face/vertex data from BLV geometry.
    // Some DLV files have fully populated door data; others need
    // runtime initialization (matching the original engine's InitializeDoors).
    blv.initialize_doors(&mut dlv_doors);

    // Exclude door faces from batched geometry
    let door_faces = openmm_data::blv::Blv::door_face_set(&dlv_doors, &blv.faces);
    let map_base = match &load_request.map_name {
        openmm_data::utils::MapName::Indoor(name) => name.clone(),
        _ => load_request.map_name.to_string().replace(".blv", ""),
    };
    let mutable = crate::mm6::game::events::load_map_events(commands, game_assets, &map_base);
    let textured = blv.scripted_meshes(&texture_sizes, &door_faces, &mutable);

    // Generate individual door face meshes
    let door_face_meshes_raw = blv.door_face_meshes(&dlv_doors, &texture_sizes);
    let prepared_door_faces: Vec<PreparedDoorFace> = door_face_meshes_raw
        .into_iter()
        .map(|dfm| {
            // Door meshes need MAIN_WORLD to retain vertex data for animation
            let mut mesh = Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            );
            // Capture base positions before consuming them into the mesh.
            let base_positions = dfm.positions.clone();
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, dfm.positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, dfm.normals);
            let base_uvs = dfm.uvs.clone();
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, dfm.uvs);
            let texture = textures.get(&dfm.texture_name).cloned();
            PreparedDoorFace {
                face_index: dfm.face_index,
                door_index: dfm.door_index,
                mesh,
                material: helpers::indoor_material(&dfm.texture_name),
                texture_name: dfm.texture_name,
                texture,
                is_moving_vertex: dfm.is_moving,
                base_positions,
                uv_rate: dfm.uv_rate,
                base_uvs,
                moves_by_door: dfm.moves_by_door,
            }
        })
        .collect();

    // Build door collision geometry for ALL faces in door_face_set (including
    // invisible/empty-texture ones). These blocking surfaces are excluded from
    // door_face_meshes but still need dynamic collision (e.g. face[1944] in d01
    // is an invisible VerticalWall with empty texture that is the actual blocker).
    // Build reverse map: face_index -> door_index
    let mut face_to_door: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
    for (di, door) in dlv_doors.iter().enumerate() {
        for &fid in &door.face_ids {
            let fi = fid as usize;
            if door_faces.contains(&fi) {
                face_to_door.insert(fi, di);
            }
        }
    }
    let door_collision_geometry: Vec<PreparedDoorCollision> = {
        face_to_door
            .iter()
            .filter_map(|(&face_idx, &door_index)| {
                let face = blv.faces.get(face_idx)?;
                if face.num_vertices < 3 || face.is_portal() {
                    return None;
                }
                let door = dlv_doors.get(door_index)?;
                let moving_vids: std::collections::HashSet<u16> = door.vertex_ids.iter().copied().collect();

                let verts = blv_face_verts(face, blv);
                if verts.len() < 3 {
                    return None;
                }

                // Fan triangulate: tris [0,1,2], [0,2,3], ...
                let nv = verts.len();
                let mut base_positions = Vec::with_capacity((nv - 2) * 3);
                let mut is_moving = Vec::with_capacity((nv - 2) * 3);
                for i in 0..nv - 2 {
                    let idxs = [0usize, i + 1, i + 2];
                    for &k in &idxs {
                        base_positions.push(verts[k]);
                        is_moving.push(moving_vids.contains(&face.vertex_ids[k]));
                    }
                }

                // Stored BLV normal in Bevy coords (no ceiling rendering sign flip
                // — for collision we use the raw geometric normal).
                let normal = blv_face_normal(face);
                Some(PreparedDoorCollision {
                    door_index,
                    base_positions,
                    normal,
                    is_moving,
                })
            })
            .collect()
    };

    // Collect clickable faces
    let clickable_faces: Vec<ClickableFaceData> = blv
        .faces
        .iter()
        .enumerate()
        .filter(|(_, f)| f.is_clickable() && f.event_id != 0 && f.num_vertices >= 3)
        .filter_map(|(index, face)| {
            let verts = blv_face_verts(face, blv);
            if verts.len() < 3 {
                return None;
            }
            let normal = blv_face_normal(face);
            let plane_dist = normal.dot(verts[0]);
            let door_motion = face_to_door.get(&index).map(|&door| {
                let moving = &dlv_doors[door].vertex_ids;
                (door, face.vertex_ids.iter().map(|id| moving.contains(id)).collect())
            });
            Some(ClickableFaceData {
                door_motion,
                event_id: face.event_id,
                normal,
                plane_dist,
                vertices: verts,
            })
        })
        .collect();

    // Collect touch-triggered faces (EVENT_BY_TOUCH flag)
    let touch_trigger_faces: Vec<TouchTriggerFaceData> = blv
        .faces
        .iter()
        .filter(|f| f.is_touch_trigger() && f.event_id != 0 && f.num_vertices >= 3)
        .filter_map(|face| {
            let verts = blv_face_verts(face, blv);
            if verts.len() < 3 {
                return None;
            }
            let center = verts.iter().copied().sum::<Vec3>() / verts.len() as f32;
            // Use half bounding box diagonal as trigger radius
            let min = verts.iter().copied().reduce(|a, b| a.min(b))?;
            let max = verts.iter().copied().reduce(|a, b| a.max(b))?;
            let radius = (max - min).length() * 0.5;
            Some(TouchTriggerFaceData {
                event_id: face.event_id,
                center,
                radius: radius.max(128.0), // minimum trigger radius
            })
        })
        .collect();

    // Collect all solid faces for ray occlusion (wall/floor/ceiling, no portals, no door faces).
    let occluder_faces = crate::mm6::prepare::build_indoor::occluder_faces(blv, &door_faces);

    let models = vec![PreparedModel {
        sub_meshes: textured
            .into_iter()
            .map(|tm| {
                let mesh = world::build_textured_mesh(tm.positions, tm.normals, tm.uvs);
                let texture = textures.get(&tm.texture_name).cloned();
                PreparedSubMesh {
                    mesh,
                    material: helpers::indoor_material(&tm.texture_name),
                    texture,
                    texture_name: tm.texture_name.clone(),
                    face_indices: tm.face_indices.clone(),
                }
            })
            .collect(),
        name: "blv_faces".to_string(),
    }];
    // Spawn position: prefer LoadRequest.spawn_position (set by MoveToMap),
    // then try the map's own EVT for a self-referencing MoveToMap (entry point),
    // finally fall back to sector center.
    let (spawn_pos, spawn_yaw) = if let Some(pos) = load_request.spawn_position {
        info!("Indoor spawn from MoveToMap event: pos={:?}", pos);
        (Vec3::from(pos), load_request.spawn_yaw.unwrap_or(0.0))
    } else {
        resolve_indoor_spawn(blv, load_request, game_assets)
    };
    let start_points = vec![StartPoint {
        name: "indoor_start".to_string(),
        position: spawn_pos,
        yaw: spawn_yaw,
    }];
    // Extract collision geometry from BLV faces, excluding animated door faces.
    // Door face geometry is animated separately; their collision would block
    // the player even after a door opens.
    let (collision_walls, collision_floors, collision_ceilings) = extract_blv_collision(blv, &door_faces);

    // Build collision resources during loading so they're available at spawn time.
    let colliders = crate::mm6::game::map::collision::build_indoor_colliders(
        collision_walls.clone(),
        collision_floors.clone(),
        collision_ceilings.clone(),
    );
    let resolved_actors = encounters.map(|mut roster| {
        roster.validate_indoor_positions(|center, point| {
            valid_spawn(
                &colliders,
                |face| blv.faces.get(face).map(|f| f.sector_id),
                center,
                point,
            )
        });
        openmm_data::assets::Actors::from_monsters(&roster)
    });
    commands.insert_resource(colliders);

    // Resolve BLV decorations (torches, chests, etc.)
    let decorations = openmm_data::assets::Decorations::from_blv(game_assets.assets(), &blv.decorations)
        .unwrap_or_else(|e| {
            warn!("Failed to resolve indoor decorations: {e}");
            openmm_data::assets::Decorations::empty()
        });

    // Per-sector ambient data for the lighting system.
    // Sector 0 is always a sentinel "void" sector — skip it.
    let sector_ambients: Vec<SectorAmbient> = blv
        .sectors
        .iter()
        .skip(1)
        .filter(|s| s.floor_count > 0)
        .map(|s| {
            let [x0, y0, z0] = s.bbox_min.map(|v| v as i32);
            let [x1, y1, z1] = s.bbox_max.map(|v| v as i32);
            let bmin = Vec3::from(mm6_position_to_bevy(x0, y0, z0));
            let bmax = Vec3::from(mm6_position_to_bevy(x1, y1, z1));
            // mm6_position_to_bevy flips Y/Z, so ensure min ≤ max on all axes.
            SectorAmbient {
                bbox_min: bmin.min(bmax),
                bbox_max: bmin.max(bmax),
                min_ambient: s.min_ambient_light.clamp(0, 255) as u8,
            }
        })
        .collect();

    // Collect BLV static lights (designer-placed — campfires, braziers, etc.).
    let blv_lights = blv
        .lights
        .iter()
        .map(|l| {
            let [x, y, z] = l.position;
            let pos = Vec3::from(mm6_position_to_bevy(x as i32, y as i32, z as i32));
            (pos, l.radius.max(0) as u16, l.enabled())
        })
        .collect();

    commands.insert_resource(PreparedIndoorWorld {
        map_edges: crate::mm6::prepare::build_indoor::map_edges(blv),
        models,
        start_points,
        collision_walls,
        collision_floors,
        collision_ceilings,
        doors: dlv_doors,
        door_face_meshes: prepared_door_faces,
        door_collision_geometry,
        clickable_faces,
        touch_trigger_faces,
        occluder_faces,
        map_base,
        decorations,
        placed_actors,
        resolved_actors,
        blv_lights,
        sector_ambients,
    });
    commands.insert_resource(crate::mm6::game::map::CurrentMap(load_request.map_name.clone()));
    progress.step = super::LoadingStep::Done;
}

/// Search outdoor EVT files for a MoveToMap targeting this BLV, or fall back
/// to sector center. Returns (position, yaw) in Bevy coords.
fn resolve_indoor_spawn(blv: &Blv, load_request: &LoadRequest, game_assets: &GameAssets) -> (Vec3, f32) {
    let blv_name = match &load_request.map_name {
        openmm_data::utils::MapName::Indoor(name) => format!("{}.blv", name),
        _ => String::new(),
    };
    // Search all outdoor map EVT files for a spawn point matching this indoor map.
    let outdoor_bases: Vec<String> = OdmName::all().map(|o| o.base_name()).collect();
    let evt_entry = outdoor_bases.iter().find_map(|base| {
        openmm_data::evt::EvtFile::parse(game_assets.assets(), base)
            .ok()
            .and_then(|evt| {
                evt.events.values().flatten().find_map(|s| {
                    if let openmm_data::evt::GameEvent::MoveToMap {
                        x,
                        y,
                        z,
                        direction,
                        map_name,
                        ..
                    } = &s.event
                    {
                        if map_name.eq_ignore_ascii_case(&blv_name) {
                            Some((*x, *y, *z, *direction))
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                })
            })
    });
    if let Some((x, y, z, dir)) = evt_entry {
        let pos = Vec3::from(mm6_position_to_bevy(x, y, z));
        let yaw = mm6_to_bevy_yaw(dir);
        info!(
            "Indoor spawn from outdoor MoveToMap: mm6=({},{},{}) dir={}",
            x, y, z, dir
        );
        (pos, yaw)
    } else {
        // Final fallback: center of sector with most floors
        let spawn_sector = blv.sectors.iter().skip(1).max_by_key(|s| s.floor_count);
        let pos = if let Some(sector) = spawn_sector {
            let cx = (sector.bbox_min[0] as i32 + sector.bbox_max[0] as i32) / 2;
            let cy = (sector.bbox_min[1] as i32 + sector.bbox_max[1] as i32) / 2;
            let floor_z = sector.bbox_min[2].min(sector.bbox_max[2]) as i32;
            info!("Indoor spawn from sector center: floors={}", sector.floor_count);
            Vec3::from(mm6_position_to_bevy(cx, cy, floor_z))
        } else {
            Vec3::ZERO
        };
        (pos, 0.0)
    }
}

// 0x455E1B..0x455E5F rejects a new sector, missing floor or a
// vertical displacement greater than 1024. Use the same geometry as movement.
pub(crate) fn valid_spawn(
    scene: &crate::mm6::game::map::collision::BuildingColliders,
    sector: impl Fn(usize) -> Option<u16>,
    center: [i32; 3],
    point: [i32; 3],
) -> bool {
    let support = |[x, y, z]: [i32; 3]| {
        let (height, face) = scene.floor_contact(
            x as f32,
            -(y as f32),
            z as f32,
            crate::mm6::game::map::collision::MAX_STEP_UP,
        )?;
        Some((height, sector(face?)?))
    };
    let (Some((_, origin)), Some((floor, dest))) = (support(center), support(point)) else {
        return false;
    };
    origin == dest && (floor - center[2] as f32).abs() <= 1024.
}

#[test]
fn indoor_spawn_checks_sector_and_support() {
    use crate::mm6::game::map::collision::{CollisionTriangle, build_indoor_colliders};
    let patch = |x: f32, y: f32, id| {
        let mut tri = CollisionTriangle::new(
            Vec3::new(x - 24., y, -24.),
            Vec3::new(x + 24., y, -24.),
            Vec3::new(x, y, 24.),
        );
        tri.blv_face = Some(id);
        tri
    };
    let scene = build_indoor_colliders(
        vec![],
        vec![
            patch(0., 0., 0),
            patch(64., 0., 1),
            patch(128., -1024., 2),
            patch(192., -1025., 3),
        ],
        vec![],
    );
    let valid = |x| valid_spawn(&scene, |face| Some(if face == 1 { 2 } else { 1 }), [0; 3], [x, 0, 0]);
    assert!(valid(0));
    assert!(!valid(64));
    assert!(valid(128));
    assert!(!valid(192));
    assert!(!valid(320));
}

#[test]
#[ignore = "uses the installed Goblinwatch geometry and encounter tables"]
fn goblinwatch_seeded_offsets_stay_in_the_source_sector() {
    use openmm_data::{assets::Monsters, blv::Blv, dlv::Dlv};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let map = "d01.blv";
    let blv = Blv::load(assets.assets(), map).unwrap();
    let mut dlv = Dlv::new(assets.assets(), map, blv.door_count, blv.doors_data_size).unwrap();
    blv.initialize_doors(&mut dlv.doors);
    let doors = Blv::door_face_set(&dlv.doors, &blv.faces);
    let (walls, floors, ceilings) = extract_blv_collision(&blv, &doors);
    let scene = crate::mm6::game::map::collision::build_indoor_colliders(walls, floors, ceilings);
    let accepts = |center, point| valid_spawn(&scene, |face| blv.faces.get(face).map(|f| f.sector_id), center, point);
    let mut offsets = 0;
    for seed in [1, 224, 12345] {
        let mut group =
            Monsters::load_for_blv_seeded(&blv.spawn_points, map, assets.data(), assets.assets(), Some(seed)).unwrap();
        let initial: Vec<_> = group.iter().map(|m| m.position()).collect();
        assert!(!initial.is_empty());
        group.validate_indoor_positions(accepts);
        for (m, rolled) in group.iter().zip(initial) {
            if accepts(m.spawn_position, rolled) {
                assert_eq!(m.position(), rolled);
                offsets += 1;
            } else {
                assert_eq!(m.position(), m.spawn_position);
            }
        }
    }
    assert!(offsets > 0);
}

#[test]
#[ignore = "requires installed MM6 Goblinwatch and new.lod"]
fn goblinwatch_transfers_render_data_and_keeps_door_geometry() {
    use crate::mm6::game::{map::indoor, save::ActiveSave, sprites::material::SpriteMaterial, state::WorldState};
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::utils::MapName;

    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let request = LoadRequest {
        map_name: MapName::Indoor("d01".into()),
        spawn_position: None,
        spawn_yaw: None,
    };
    save.update_map(&request.map_name);
    let mut progress = LoadingProgress {
        blv: Some(Blv::load(assets.assets(), &request.map_name.filename()).unwrap()),
        ..default()
    };
    let mut w = World::new();
    step_build_models_indoor(&mut progress, &assets, &request, &mut w.commands(), &save, None);
    w.flush();
    let prepared = w.resource::<PreparedIndoorWorld>();
    let count = prepared.door_face_meshes.len();
    let geometry = prepared.door_collision_geometry.len();
    assert!(count > 0 && geometry > 0 && !prepared.models.is_empty());
    let mut bitmaps = std::collections::HashMap::new();
    let mut bytes = 0usize;
    for texture in prepared
        .models
        .iter()
        .flat_map(|m| &m.sub_meshes)
        .filter_map(|s| s.texture.as_ref())
        .chain(prepared.door_face_meshes.iter().filter_map(|d| d.texture.as_ref()))
    {
        let size = texture.data.as_ref().unwrap().len();
        bytes += size;
        bitmaps.insert(std::sync::Arc::as_ptr(texture), size);
    }
    let unique = bitmaps.values().sum::<usize>();
    eprintln!("Goblinwatch bitmap bytes across faces {bytes}, shared {unique}");
    assert!(unique > 0 && unique < bytes);
    w.insert_resource(save);
    w.insert_resource(assets);
    w.init_resource::<WorldState>();
    w.init_resource::<crate::system::config::GameConfig>();
    w.init_resource::<Assets<Image>>();
    w.init_resource::<Assets<Mesh>>();
    w.init_resource::<Assets<StandardMaterial>>();
    w.init_resource::<Assets<SpriteMaterial>>();
    w.init_resource::<Time>();
    w.run_system_once(indoor::spawn_indoor_world).unwrap();
    w.run_system_once(indoor::door_animation_system).unwrap();
    let live = w
        .query::<&crate::mm6::game::actors::Actor>()
        .iter(&w)
        .filter(|a| a.hp > 0 && a.hostile)
        .count();
    assert!(live > 0, "fresh Goblinwatch must spawn hostile actors");
    let prepared = w.resource::<PreparedIndoorWorld>();
    assert!(prepared.models.is_empty() && prepared.door_face_meshes.is_empty());
    assert_eq!(prepared.door_collision_geometry.len(), geometry);
    assert!(w.resource::<Assets<Mesh>>().len() >= count);
}
