//! The outdoor map axes are X right, Y forward, Z up. Bevy faces -Z.
pub(crate) fn map_position(x: i32, y: i32, z: i32) -> [f32; 3] {
    [x as f32, z as f32, -(y as f32)]
}

/// Inverse of [`map_position`], truncating toward zero.
pub(crate) fn bevy_to_map_position([x, y, z]: [f32; 3]) -> [i32; 3] {
    [x as i32, -z as i32, y as i32]
}

pub(crate) const DIRECTION_RANGE: f32 = 2048.0;

/// The map heading starts at east, a quarter turn points north.
pub(crate) fn map_yaw(direction: i32) -> f32 {
    direction as f32 * std::f32::consts::TAU / DIRECTION_RANGE - std::f32::consts::FRAC_PI_2
}

/// Pick the sprite direction index (0-4) and mirror flag from an entity's facing
/// yaw and the camera angle. Actor sprites have 5 pre-rendered views (0=front,
/// 1-4=rotations). Octants 5-7 mirror views 3-1 via negative X scale.
pub fn direction_for_angle(facing_yaw: f32, camera_angle: f32) -> (usize, bool) {
    let relative = (facing_yaw - camera_angle).rem_euclid(std::f32::consts::TAU);
    let octant = ((relative + std::f32::consts::FRAC_PI_8) / std::f32::consts::FRAC_PI_4) as usize % 8;
    match octant {
        0 => (0, false),
        1 => (1, false),
        2 => (2, false),
        3 => (3, false),
        4 => (4, false),
        5 => (3, true),
        6 => (2, true),
        7 => (1, true),
        _ => (0, false),
    }
}
