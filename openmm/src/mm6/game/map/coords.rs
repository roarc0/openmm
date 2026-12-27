//! VI save orientation and compatibility names for common map coordinates.
use crate::shared::coords::DIRECTION_RANGE as MM6_DIRECTION_RANGE;
pub(crate) use crate::shared::coords::{
    bevy_to_map_position as bevy_position_to_mm6, map_position as mm6_position_to_bevy, map_yaw as mm6_to_bevy_yaw,
};
pub use openmm_data::bsp_model::fixed_normal_to_yup as mm6_fixed_normal_to_bevy;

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
