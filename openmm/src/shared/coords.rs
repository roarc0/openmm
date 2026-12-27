//! The outdoor map axes are X right, Y forward, Z up. Bevy faces -Z.
pub(crate) fn map_position(x: i32, y: i32, z: i32) -> [f32; 3] {
    [x as f32, z as f32, -(y as f32)]
}

pub(crate) const DIRECTION_RANGE: f32 = 2048.0;

/// The map heading starts at east, a quarter turn points north.
pub(crate) fn map_yaw(direction: i32) -> f32 {
    direction as f32 * std::f32::consts::TAU / DIRECTION_RANGE - std::f32::consts::FRAC_PI_2
}
