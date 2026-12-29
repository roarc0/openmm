//! Door animation and triggering.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use openmm_data::blv::DoorState;

use super::types::{BlvDoors, DoorColliders, DoorFace, DoorRuntime};
use super::{OccluderFaceInfo, OccluderFaces};
use crate::mm6::game::sound::effects::{PlayOnceSoundEvent, SoundSource};
use crate::mm6::{game::interaction::clickable::Faces, prepare::loading::PreparedIndoorWorld};

/// Trigger a door state change. Called from event_dispatch when ChangeDoorState fires.
///
/// MM6 SetDoorState actions (from MMExtension):
///   0 = go to state (0) = Open position (initial)
///   1 = go to state (1) = Closed position (alternate)
///   2 = toggle if door isn't moving
///   3 = toggle always
pub fn trigger_door(doors: &mut BlvDoors, door_id: u32, action: u8) {
    // For toggle (action=2 or 3), resolve to open/close first
    let resolved_action = if action == 2 || action == 3 {
        let Some(door) = doors.doors.iter().find(|d| d.door_id == door_id) else {
            warn!("trigger_door: no door with id={}", door_id);
            return;
        };
        // action=2: only toggle if fully open/closed (not moving)
        if action == 2 && matches!(door.state, DoorState::Opening | DoorState::Closing) {
            return;
        }
        match door.state {
            DoorState::Closed | DoorState::Closing => 0u8, // -> Open (state 0)
            DoorState::Open | DoorState::Opening => 1u8,   // -> Close (state 1)
        }
    } else {
        action
    };

    let Some(door) = doors.doors.iter_mut().find(|d| d.door_id == door_id) else {
        warn!("trigger_door: no door with id={}", door_id);
        return;
    };

    match resolved_action {
        0 => {
            // Go to state (0) = Open position
            match door.state {
                DoorState::Closed | DoorState::Closing => {
                    if door.state == DoorState::Closing && door.move_length > 0 && door.open_speed > 0 {
                        let total_close_time = (door.move_length as f32 / door.close_speed as f32) * 1000.0;
                        let progress = (door.time_since_triggered_ms / total_close_time).clamp(0.0, 1.0);
                        let total_open_time = (door.move_length as f32 / door.open_speed as f32) * 1000.0;
                        door.time_since_triggered_ms = total_open_time * (1.0 - progress);
                    } else {
                        door.time_since_triggered_ms = 0.0;
                    }
                    door.audible_motion = door.move_length > 0;
                    door.state = DoorState::Opening;
                }
                _ => {}
            }
        }
        1 => {
            // Go to state (1) = Closed position
            match door.state {
                DoorState::Open | DoorState::Opening => {
                    if door.state == DoorState::Opening && door.move_length > 0 && door.close_speed > 0 {
                        let total_open_time = (door.move_length as f32 / door.open_speed as f32) * 1000.0;
                        let progress = (door.time_since_triggered_ms / total_open_time).clamp(0.0, 1.0);
                        let total_close_time = (door.move_length as f32 / door.close_speed as f32) * 1000.0;
                        door.time_since_triggered_ms = total_close_time * (1.0 - progress);
                    } else {
                        door.time_since_triggered_ms = 0.0;
                    }
                    door.audible_motion = door.move_length > 0;
                    door.state = DoorState::Closing;
                }
                _ => {}
            }
        }
        _ => {
            warn!("trigger_door: unknown action={}", resolved_action);
        }
    }
}

/// Calculate the slide distance for a door based on its current state and time.
///
/// Returns the displacement from the "open" (base) position:
///   0.0 = fully open (vertices at BLV positions)
///   move_length = fully closed (vertices displaced by direction * move_length)
fn door_slide_distance(door: &DoorRuntime) -> f32 {
    match door.state {
        DoorState::Open => 0.0,
        DoorState::Closed => door.move_length as f32,
        DoorState::Opening => {
            // Opening = moving toward Open (displacement decreasing: move_length -> 0)
            let total_time = if door.open_speed > 0 {
                (door.move_length as f32 / door.open_speed as f32) * 1000.0
            } else {
                0.0
            };
            let progress = if total_time > 0.0 {
                (door.time_since_triggered_ms / total_time).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (1.0 - progress) * door.move_length as f32
        }
        DoorState::Closing => {
            // Closing = moving toward Closed (displacement increasing: 0 -> move_length)
            let total_time = if door.close_speed > 0 {
                (door.move_length as f32 / door.close_speed as f32) * 1000.0
            } else {
                0.0
            };
            let progress = if total_time > 0.0 {
                (door.time_since_triggered_ms / total_time).clamp(0.0, 1.0)
            } else {
                1.0
            };
            progress * door.move_length as f32
        }
    }
}

/// A retracted panel must not intercept clicks through its old doorway.
/// Keep the original polygon order for winding tests, including any fixed trim.
pub(super) fn move_click_targets(doors: &BlvDoors, prepared: &PreparedIndoorWorld, targets: &mut Faces) {
    for (base, live) in prepared.clickable_faces.iter().zip(&mut targets.faces) {
        let Some((index, moving)) = &base.door_motion else {
            continue;
        };
        let Some(door) = doors.doors.get(*index) else { continue };
        let [x, y, z] = door.direction;
        let offset = Vec3::new(x, z, -y) * door_slide_distance(door);
        for ((vertex, &origin), &moves) in live.vertices.iter_mut().zip(&base.vertices).zip(moving) {
            *vertex = if moves { origin + offset } else { origin };
        }
        live.plane_dist = live.normal.dot(live.vertices[0]);
    }
}

/// Advance door animations, update mesh vertex positions, and rebuild door collision.
pub(crate) fn door_animation_system(
    time: Res<Time>,
    mut sounds: Option<MessageWriter<PlayOnceSoundEvent>>,
    mut blv_doors: Option<ResMut<BlvDoors>>,
    door_faces: Query<(&DoorFace, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut door_colliders, mut occlusion): (Option<ResMut<DoorColliders>>, Option<ResMut<OccluderFaces>>),
    (prepared, targets): (Option<Res<PreparedIndoorWorld>>, Option<ResMut<Faces>>),
) {
    let Some(ref mut doors) = blv_doors else { return };
    // A freshly restored map needs its initial pose applied even if all doors
    // are at rest. Subsequent idle frames can reuse mesh and collision data.
    if !doors.is_added()
        && !doors
            .doors
            .iter()
            .any(|d| matches!(d.state, DoorState::Opening | DoorState::Closing))
    {
        return;
    }
    let dt_ms = time.delta_secs() * 1000.0;

    // First pass: advance door timers
    for (index, door) in doors.doors.iter_mut().enumerate() {
        match door.state {
            DoorState::Opening => {
                door.time_since_triggered_ms += dt_ms;
                let total_time = if door.open_speed > 0 {
                    (door.move_length as f32 / door.open_speed as f32) * 1000.0
                } else {
                    0.0
                };
                if door.time_since_triggered_ms >= total_time {
                    door.time_since_triggered_ms = total_time;
                    door.state = DoorState::Open;
                }
            }
            DoorState::Closing => {
                door.time_since_triggered_ms += dt_ms;
                let total_time = if door.close_speed > 0 {
                    (door.move_length as f32 / door.close_speed as f32) * 1000.0
                } else {
                    0.0
                };
                if door.time_since_triggered_ms >= total_time {
                    door.time_since_triggered_ms = total_time;
                    door.state = DoorState::Closed;
                }
            }
            _ => continue,
        }
        // VI 0x46046b–0x460547 asks for the movement sample while moving
        // and its successor at either endpoint. The mixer keeps a playing
        // sample on the same door and replaces it on arrival.
        let stopped = matches!(door.state, DoorState::Open | DoorState::Closed);
        if door.audible_motion
            && dt_ms > 0.
            && let Some((id, position)) = door.sound
            && let Some(writer) = sounds.as_mut()
        {
            writer.write(PlayOnceSoundEvent {
                source: SoundSource::Door(index),
                sound_id: id + u32::from(stopped),
                position,
            });
        }
        if stopped {
            door.audible_motion = false;
        }
    }

    // Second pass: update mesh positions for all door faces
    for (face, mesh_handle) in door_faces.iter() {
        let Some(door) = doors.doors.get(face.door_index) else {
            continue;
        };

        let distance = door_slide_distance(door);

        // Convert MM6 direction to Bevy coords: mm6(x,y,z) -> bevy(x,z,-y)
        let dir = [door.direction[0], door.direction[2], -door.direction[1]];

        let Some(mut mesh) = meshes.get_mut(&mesh_handle.0) else {
            continue;
        };

        // Update vertex positions using stored base positions (Bevy coords).
        // base_positions are the BLV (deployed/blocking) positions; retracted = base + dir * distance.
        if let Some(VertexAttributeValues::Float32x3(positions)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
            for (vi, pos) in positions.iter_mut().enumerate() {
                if !face.is_moving_vertex.get(vi).copied().unwrap_or(false) {
                    continue;
                }
                let Some(base) = face.base_positions.get(vi) else {
                    continue;
                };
                pos[0] = base[0] + dir[0] * distance;
                pos[1] = base[1] + dir[1] * distance;
                pos[2] = base[2] + dir[2] * distance;
            }
        }

        // A vertex moves relative to the texture only when one travels and the other stays put.
        // On a sliding panel, keep the moving edge's UV and scroll the fixed edge under the lintel.
        // On stationary trim the moving edge instead samples farther along the wall.
        if face.uv_rate != [0.0, 0.0]
            && let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0)
        {
            let travel = if face.moves_by_door { -distance } else { distance };
            let offset = Vec2::from(face.uv_rate) * travel;
            for ((uv, base), &moving) in uvs.iter_mut().zip(&face.base_uvs).zip(&face.is_moving_vertex) {
                if moving != face.moves_by_door {
                    *uv = (Vec2::from(*base) + offset).into();
                }
            }
        }
    }

    if let (Some(prepared), Some(mut targets)) = (prepared, targets) {
        move_click_targets(doors, &prepared, &mut targets);
    }
    if let Some(colliders) = door_colliders.as_deref_mut() {
        rebuild_geometry(doors, colliders, occlusion.as_deref_mut());
    }
}

/// Movement, targeting and projectile sweeps use the same displaced vertices.
/// Rebuild at map entry as well, before the first fixed combat tick.
pub(super) fn rebuild_geometry(doors: &BlvDoors, colliders: &mut DoorColliders, occlusion: Option<&mut OccluderFaces>) {
    use crate::mm6::game::map::collision::{CollisionTriangle, CollisionWall};
    colliders.walls.clear();
    colliders.dynamic_ceilings.clear();
    let mut panels = Vec::new();
    for face in colliders.face_data.iter().chain(&colliders.horizontal_face_data) {
        let Some(door) = doors.doors.get(face.door_index) else {
            continue;
        };
        let distance = door_slide_distance(door);
        if distance >= door.move_length as f32 - 1. {
            continue;
        }
        let [x, y, z] = door.direction;
        let offset = Vec3::new(x, z, -y) * distance;
        let horizontal = face.normal.y.abs() > 0.7;
        let mut vertices = Vec::new();
        for (i, base) in face.base_positions.as_chunks::<3>().0.iter().enumerate() {
            let tri: [Vec3; 3] = std::array::from_fn(|k| {
                if face.is_moving.get(3 * i + k).copied().unwrap_or(false) {
                    base[k] + offset
                } else {
                    base[k]
                }
            });
            if horizontal {
                colliders
                    .dynamic_ceilings
                    .push(CollisionTriangle::new(tri[0], tri[1], tri[2]));
            }
            // The prepared triangle fan repeats its first vertex and shared edge.
            for v in tri {
                if !vertices.iter().any(|u: &Vec3| u.distance_squared(v) < 1.) {
                    vertices.push(v);
                }
            }
        }
        if vertices.len() < 3 {
            continue;
        }
        let normal = face.normal;
        let plane_dist = normal.dot(vertices[0]);
        if !horizontal {
            colliders.walls.push(CollisionWall::new(normal, plane_dist, &vertices));
        }
        panels.push(OccluderFaceInfo {
            normal,
            plane_dist,
            vertices,
        });
    }
    if let Some(rays) = occlusion {
        rays.set_panels(panels);
    }
}

#[test]
fn sliding_door_carries_panel_art_past_a_fixed_lintel() {
    use bevy::mesh::PrimitiveTopology;

    // The bottom rises 32 units under a fixed top. Both faces start one tile tall.
    let mut app = App::new();
    let mut meshes = Assets::<Mesh>::default();
    let mut spawn = |moves_by_door| {
        let face = DoorFace {
            door_index: 0,
            is_moving_vertex: vec![true, true, false],
            base_positions: vec![[0., 0., 0.], [64., 0., 0.], [0., 128., 0.]],
            base_uvs: vec![[0., 1.], [0.5, 1.], [0., 0.]],
            uv_rate: [0., -1. / 128.],
            moves_by_door,
        };
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, face.base_positions.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, face.base_uvs.clone());
        let handle = meshes.add(mesh);
        app.world_mut().spawn((face, Mesh3d(handle.clone())));
        handle
    };
    let panel = spawn(true);
    let frame = spawn(false);
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(250));
    app.insert_resource(time)
        .insert_resource(meshes)
        .insert_resource(BlvDoors {
            doors: vec![DoorRuntime {
                door_id: 1,
                sound: None,
                audible_motion: false,
                direction: [0., 0., 1.],
                move_length: 128,
                open_speed: 128,
                close_speed: 128,
                state: DoorState::Closing,
                time_since_triggered_ms: 0.,
            }],
        })
        .add_systems(Update, door_animation_system);
    app.update();
    let check = |app: &App, height: f32, panel_v: [f32; 2], frame_v: [f32; 2]| {
        let meshes = app.world().resource::<Assets<Mesh>>();
        for (handle, expected) in [(&panel, panel_v), (&frame, frame_v)] {
            let mesh = meshes.get(handle).unwrap();
            let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!()
            };
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
                panic!()
            };
            assert_eq!([p[0][1], p[2][1]], [height, 128.]);
            assert_eq!([uv[0][1], uv[2][1]], expected);
        }
    };
    check(&app, 32., [1., 0.25], [0.75, 0.]);
    trigger_door(&mut app.world_mut().resource_mut::<BlvDoors>(), 1, 0);
    app.update();
    check(&app, 0., [1., 0.], [1., 0.]);
}

#[test]
fn door_events_move_the_same_barrier_for_bodies_and_rays() {
    use super::types::DoorCollisionFace;
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(500));
    let vertices = [
        (0., -50.),
        (100., -50.),
        (100., 50.),
        (0., -50.),
        (100., 50.),
        (0., 50.),
    ]
    .map(|(y, z)| Vec3::new(100., y, z));
    app.insert_resource(time)
        .init_resource::<Assets<Mesh>>()
        .init_resource::<OccluderFaces>()
        .add_message::<PlayOnceSoundEvent>()
        .insert_resource(BlvDoors {
            doors: vec![DoorRuntime {
                door_id: 7,
                sound: Some((30, Vec3::X * 100.)),
                audible_motion: false,
                direction: [0., 0., 1.],
                move_length: 100,
                open_speed: 100,
                close_speed: 100,
                state: DoorState::Open,
                time_since_triggered_ms: 0.,
            }],
        })
        .insert_resource(DoorColliders {
            face_data: vec![DoorCollisionFace {
                door_index: 0,
                base_positions: vertices.to_vec(),
                normal: Vec3::X,
                is_moving: vec![true; 6],
            }],
            ..default()
        })
        .add_systems(Update, door_animation_system);
    let check = |w: &mut World, low: bool, high: bool| {
        let mut rays = w.resource_mut::<OccluderFaces>();
        for (height, blocked) in [(25., low), (75., high)] {
            let a = Vec3::Y * height;
            let b = a + 200. * Vec3::X;
            assert_eq!(rays.blocked(a, b), blocked);
            assert_eq!(rays.blocked(b, a), blocked);
            assert_eq!(rays.min_hit_t_max(a, Vec3::X, 200.), if blocked { 100. } else { 200. });
        }
        assert_eq!(!w.resource::<DoorColliders>().walls.is_empty(), high);
    };
    let cues = |world: &mut World| {
        world
            .resource_mut::<Messages<PlayOnceSoundEvent>>()
            .drain()
            .map(|event| {
                assert_eq!(event.position, Vec3::X * 100.);
                event.sound_id
            })
            .collect::<Vec<_>>()
    };
    app.update();
    assert!(cues(app.world_mut()).is_empty());
    check(app.world_mut(), true, true);
    trigger_door(&mut app.world_mut().resource_mut::<BlvDoors>(), 7, 1);
    app.update();
    check(app.world_mut(), false, true);
    assert_eq!(cues(app.world_mut()), [30]);
    app.update();
    check(app.world_mut(), false, false);
    assert_eq!(cues(app.world_mut()), [31]);
    trigger_door(&mut app.world_mut().resource_mut::<BlvDoors>(), 7, 0);
    app.update();
    check(app.world_mut(), false, true);
    assert_eq!(cues(app.world_mut()), [30]);
    app.update();
    check(app.world_mut(), true, true);
    assert_eq!(cues(app.world_mut()), [31]);
    trigger_door(&mut app.world_mut().resource_mut::<BlvDoors>(), 7, 0);
    app.update();
    assert!(cues(app.world_mut()).is_empty());

    // A checkpoint can restore a panel in mid-travel without a live trigger.
    {
        let mut doors = app.world_mut().resource_mut::<BlvDoors>();
        let door = &mut doors.doors[0];
        door.state = DoorState::Closing;
        door.time_since_triggered_ms = 500.;
    }
    app.update();
    assert!(cues(app.world_mut()).is_empty());
}
