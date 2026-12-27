//! MM6 → Bevy coordinate conversions.
//!
//! MM6 uses a right-handed system with X right, Y forward, Z up.
//! Bevy uses a right-handed system with X right, Y up, -Z forward.
//! The conversion is `(x, y, z) -> (x, z, -y)`.
//!
//! These helpers live in the engine crate (not `openmm-data`) so the
//! data crate stays free of engine-specific knowledge.

/// Convert an MM6 integer position to a Bevy float position.
///
/// MM6 stores world positions as `i32` in `(X right, Y forward, Z up)`.
/// Bevy uses `f32` in `(X right, Y up, -Z forward)`. This performs the
/// axis swap with no scaling — units are preserved 1:1.
pub fn mm6_position_to_bevy(x: i32, y: i32, z: i32) -> [f32; 3] {
    [x as f32, z as f32, -(y as f32)]
}

/// Convert an MM6 fixed-point 16.16 plane normal `[nx, ny, nz]` (raw `i32`s
/// from BSP/BLV face data) into a Bevy-axis float normal.
///
/// Performs the same axis swap as [`mm6_position_to_bevy`] plus the
/// `/65536` fixed-point unscale that MM6 needs to recover the unit vector.
pub fn mm6_fixed_normal_to_bevy(normal: [i32; 3]) -> [f32; 3] {
    const FIXED_ONE: f32 = 65536.0;
    [
        normal[0] as f32 / FIXED_ONE,
        normal[2] as f32 / FIXED_ONE,
        -(normal[1] as f32) / FIXED_ONE,
    ]
}

/// MM6 direction range: 0-2047 maps to a full circle (TAU radians).
const MM6_DIRECTION_RANGE: f32 = 2048.0;

/// Convert MM6 direction (0=east, 512=north, counterclockwise) to Bevy yaw.
/// Bevy rotation_y: 0 = -Z (north), positive = counterclockwise from above.
pub(crate) fn mm6_to_bevy_yaw(mm6_dir: i32) -> f32 {
    (mm6_dir as f32) * std::f32::consts::TAU / MM6_DIRECTION_RANGE - std::f32::consts::FRAC_PI_2
}

/// Convert Bevy yaw back to MM6 direction (0-2047).
pub(crate) fn bevy_to_mm6_direction(yaw: f32) -> i32 {
    let raw = ((yaw + std::f32::consts::FRAC_PI_2) * MM6_DIRECTION_RANGE / std::f32::consts::TAU).round() as i32;
    raw.rem_euclid(MM6_DIRECTION_RANGE as i32)
}

#[test]
fn heading_roundtrips_and_points_along_the_map_axes() {
    use bevy::prelude::*;
    for dir in 0..2048 {
        assert_eq!(bevy_to_mm6_direction(mm6_to_bevy_yaw(dir)), dir);
    }
    for (dir, expected) in [(0, Vec3::X), (512, Vec3::NEG_Z), (1024, Vec3::NEG_X), (1536, Vec3::Z)] {
        assert!((Quat::from_rotation_y(mm6_to_bevy_yaw(dir)) * Vec3::NEG_Z).distance(expected) < 1e-5);
    }
}

/// party.bin uses signed vertical angles, with zero looking straight ahead.
pub(crate) fn mm6_to_bevy_pitch(angle: i32) -> f32 {
    angle.clamp(-256, 256) as f32 * std::f32::consts::TAU / MM6_DIRECTION_RANGE
}

pub(crate) fn bevy_to_mm6_pitch(radians: f32) -> i32 {
    ((radians * MM6_DIRECTION_RANGE / std::f32::consts::TAU).round() as i32).clamp(-256, 256)
}

#[test]
fn saved_camera_pitch_is_signed_and_level_at_zero() {
    assert_eq!(mm6_to_bevy_pitch(0), 0.);
    for angle in [-256, -128, -25, 0, 20, 25, 128, 256] {
        assert_eq!(bevy_to_mm6_pitch(mm6_to_bevy_pitch(angle)), angle);
    }
}
