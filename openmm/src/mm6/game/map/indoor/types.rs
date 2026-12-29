//! Door types, collision, and touch trigger data structures.

use bevy::prelude::*;

use openmm_data::blv::DoorState;

// --- Components ---

/// Marker component on door face entities for animation.
#[derive(Component)]
pub struct DoorFace {
    pub door_index: usize,
    /// Per triangle-vertex: whether it moves with the door.
    pub is_moving_vertex: Vec<bool>,
    /// Base vertex positions (Bevy coords) at door distance=0.
    /// Used directly for animation: moved_pos = base_pos + direction_bevy * distance.
    pub base_positions: Vec<[f32; 3]>,
    /// UV gradient along the door direction, in texture repeats per world unit.
    pub uv_rate: [f32; 2],
    /// Base UV values per triangle vertex (at distance=0).
    pub base_uvs: Vec<[f32; 2]>,
    /// Whether this face has the MOVES_BY_DOOR (FACE_TexMoveByDoor) attribute.
    pub moves_by_door: bool,
}

// --- Resources ---

/// Runtime state for a single door.
pub struct DoorRuntime {
    pub door_id: u32,
    /// Map-selected movement sample and the first vertex in world space.
    pub sound: Option<(u32, Vec3)>,
    /// Only a live trigger starts audio. Restoring a pose stays quiet.
    pub audible_motion: bool,
    /// Direction vector in MM6 coordinates.
    pub direction: [f32; 3],
    pub move_length: i32,
    pub open_speed: i32,
    pub close_speed: i32,
    pub state: DoorState,
    /// Milliseconds since last state change.
    pub time_since_triggered_ms: f32,
}

/// Resource holding all door runtime states for the current indoor map.
#[derive(Resource)]
pub struct BlvDoors {
    pub doors: Vec<DoorRuntime>,
}

/// Collision data for a single door face — a polygon that blocks movement.
pub struct DoorCollisionFace {
    pub door_index: usize,
    /// Base vertex positions (Bevy coords) at door distance=0.
    pub base_positions: Vec<Vec3>,
    /// Face normal in Bevy coords.
    pub normal: Vec3,
    /// Per-vertex: whether this vertex moves with the door.
    pub is_moving: Vec<bool>,
}

/// Dynamic collision resource for door faces.
/// Updated each frame by the door animation system.
#[derive(Resource, Default)]
pub struct DoorColliders {
    /// Source data for wall-like door faces (normal mostly horizontal).
    pub face_data: Vec<DoorCollisionFace>,
    /// Source data for horizontal door faces (floor/ceiling panels that block passage).
    pub horizontal_face_data: Vec<DoorCollisionFace>,
    /// Current collision walls (rebuilt from face_data + door positions).
    pub walls: Vec<crate::mm6::game::map::collision::CollisionWall>,
    /// Current dynamic ceiling triangles (rebuilt from horizontal_face_data when closed).
    /// Used to block the player from walking through closed horizontal panels.
    pub dynamic_ceilings: Vec<crate::mm6::game::map::collision::CollisionTriangle>,
}

impl DoorColliders {
    /// Returns true if the player body (from feet_y to eye_y, radius `r`) intersects a
    /// closed horizontal door panel. Used to block entry into areas closed off by rising
    /// or lowering door panels.
    ///
    /// Uses the panel AABB expanded by `r` so narrow panels (< 2*radius wide) still block
    /// the player even if their center never enters the exact triangle footprint.
    pub fn blocks_entry(&self, x: f32, z: f32, feet_y: f32, eye_y: f32, r: f32) -> bool {
        for ceil in &self.dynamic_ceilings {
            if !ceil.near_xz(x, z, r) {
                continue;
            }
            // Sample panel height at center; for near-edge (not exactly inside), approximate
            // with centroid. For horizontal panels all vertices have the same Y so this is exact.
            let panel_y = ceil
                .height_at_xz(x, z)
                .unwrap_or((ceil.v0.y + ceil.v1.y + ceil.v2.y) / 3.0);
            // Panel between feet and eyes -> body intersects it -> blocked
            if panel_y > feet_y && panel_y < eye_y {
                return true;
            }
        }
        false
    }

    /// Push the player out of any door wall they would penetrate.
    /// Same algorithm as BuildingColliders::resolve_movement.
    pub fn resolve_movement(&self, from: Vec3, to: Vec3, radius: f32, eye_height: f32) -> Vec3 {
        let mut result = to;
        let feet_y = from.y - eye_height;

        for _ in 0..3 {
            let prev = result;

            for wall in &self.walls {
                if feet_y > wall.max_y || from.y < wall.min_y {
                    continue;
                }
                // Check if player is within the face's XZ footprint
                if result.x + radius < wall.min_x
                    || result.x - radius > wall.max_x
                    || result.z + radius < wall.min_z
                    || result.z - radius > wall.max_z
                {
                    continue;
                }

                let dist_to = wall.normal.dot(result) - wall.plane_dist;
                if dist_to < radius && dist_to > -radius {
                    // We are penetrating or near the plane. Push out towards the side we came from.
                    let dist_from = wall.normal.dot(from) - wall.plane_dist;
                    let push = if dist_from >= 0.0 {
                        radius - dist_to
                    } else {
                        -radius - dist_to
                    };
                    result.x += wall.normal.x * push;
                    result.z += wall.normal.z * push;
                }
            }

            if (result.x - prev.x).abs() < 0.1 && (result.z - prev.z).abs() < 0.1 {
                break;
            }
        }

        result
    }
}

/// Info about a single touch-triggered indoor face.
pub struct TouchTriggerInfo {
    pub event_id: u16,
    pub center: Vec3,
    pub radius: f32,
}

/// Resource holding touch-triggered face data for the current indoor map.
#[derive(Resource)]
pub struct TouchTriggerFaces {
    pub faces: Vec<TouchTriggerInfo>,
    /// Track which events were already fired to avoid repeating every frame.
    pub fired: std::collections::HashSet<u16>,
}
