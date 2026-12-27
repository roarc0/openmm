//! Solar position, ambient fill and sprite color shared by outdoor renderers.
use bevy::prelude::*;
use openmm_data::utils::time::{daylight, sun_progress};
/// World-space direction from origin toward the sun for a given time of day.
/// Sun travels from the eastern horizon to the western horizon.
/// Shared between the directional light setup and the sky shader so the
/// visible disc stays locked to the shadow direction.
fn sun_direction_from_time(tod: f32) -> Vec3 {
    let sun_progress = sun_progress(tod);
    let angle = sun_progress * std::f32::consts::PI;
    Vec3::new(angle.cos(), angle.sin(), 0.0)
}

/// Compute sun transform, color, and illuminance from time of day [0, 1].
pub(crate) fn sun_from_time(tod: f32) -> (Transform, Color, f32) {
    let dir = sun_direction_from_time(tod);
    // The sun travels in XY. A fixed Z up vector avoids a singularity at noon.
    let transform = Transform::default().looking_to(-dir, Vec3::Z);
    let elevation = dir.y.max(0.0);

    // Warm orange at horizon → white at noon
    let r = 1.0_f32;
    let g = 0.75 + 0.25 * elevation;
    let b = 0.55 + 0.45 * elevation;
    let color = Color::srgb(r, g, b);

    // Illuminance in lux. 0 at night; peaks at noon.
    let illuminance = daylight(tod) * (300.0 + 900.0 * elevation);

    (transform, color, illuminance)
}

pub(crate) fn twilight(daylight: f32) -> f32 {
    4.0 * daylight * (1.0 - daylight)
}

/// Compute ambient light color and brightness from time of day [0, 1].
pub(crate) fn ambient_from_time(tod: f32) -> (Color, f32) {
    let day_amount = daylight(tod);
    let dawn_dusk = twilight(day_amount);

    let r = 0.15 + 0.65 * day_amount + 0.20 * dawn_dusk;
    let g = 0.15 + 0.60 * day_amount + 0.10 * dawn_dusk;
    let b = 0.25 + 0.55 * day_amount - 0.10 * dawn_dusk;
    // At noon the sky tint is about 0.55 in linear RGB. Compensate for
    // that tint to stay near Bevy's original white ambient level of 80.
    let brightness = 56.0 + 84.0 * day_amount;

    (
        Color::srgb(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0)),
        brightness,
    )
}

pub fn sprite_tint_from_time(tod: f32) -> Color {
    let day_amount = daylight(tod);
    let dawn_dusk = twilight(day_amount);

    // Night floor raised to roughly match the ambient light level terrain and
    // buildings receive at night — sprites are unlit so they only see this
    // tint, and a too-low floor leaves them visibly darker than the world
    // around them. (0.18, 0.18, 0.24) → noon white (~0.95).
    let r = (0.18 + 0.77 * day_amount + 0.05 * dawn_dusk).clamp(0.0, 1.0);
    let g = (0.18 + 0.77 * day_amount).clamp(0.0, 1.0);
    let b = (0.24 + 0.71 * day_amount - 0.05 * dawn_dusk).clamp(0.0, 1.0);

    Color::srgb(r, g, b)
}

pub(crate) fn flame_variation(frame: u64, phase: f32, rate: f32) -> f32 {
    // Integer flame rates and hundredth harmonics repeat every 100 seconds.
    let t = (frame % 1600) as f32 * std::f32::consts::TAU / 16. * rate;
    0.065 * (t + phase).sin() + 0.035 * (t * 1.73 + phase * 2.).sin() + 0.025 * (t * 0.43 - phase).sin()
}
