//! Low-frequency intensity animation for existing lights. No extra light sources.
use crate::mm6::{game::state::GameTime, system::config::GameConfig};
use bevy::prelude::*;
use openmm_data::utils::time::TICKS_PER_MINUTE;

#[derive(Component)]
pub(crate) struct Flame {
    base: f32,
    phase: f32,
    rate: f32,
}

impl Flame {
    pub fn new(base: f32, position: [i32; 3], rate: f32) -> Self {
        let [x, y, z] = position;
        let phase = (x as f32 * 0.137 + y as f32 * 0.031 + z as f32 * 0.013).rem_euclid(std::f32::consts::TAU);
        Self {
            base,
            phase,
            rate: if rate > 0. { rate } else { 3. },
        }
    }
}

// One game minute lasts a second. Sample at 16 Hz and pause with the clock.
pub(super) fn sample(clock: &GameTime) -> u64 {
    clock.ticks() / (TICKS_PER_MINUTE / 16)
}

fn variation(frame: u64, phase: f32, rate: f32) -> f32 {
    // Integer flame rates and hundredth harmonics repeat every 100 seconds.
    let t = (frame % 1600) as f32 * std::f32::consts::TAU / 16. * rate;
    0.065 * (t + phase).sin() + 0.035 * (t * 1.73 + phase * 2.).sin() + 0.025 * (t * 0.43 - phase).sin()
}

pub(crate) fn party_factor(clock: &GameTime) -> f32 {
    1. + 0.34 * variation(sample(clock), 0., 2.)
}

pub(super) fn animate(
    clock: Res<GameTime>,
    cfg: Res<GameConfig>,
    mut last: Local<Option<u64>>,
    mut lights: Query<(&Flame, &mut PointLight, Option<&InheritedVisibility>)>,
) {
    let frame = sample(&clock);
    if !cfg.is_changed() && (!cfg.flicker || *last == Some(frame)) {
        return;
    }
    *last = Some(frame);
    for (flame, mut light, visibility) in &mut lights {
        // Still restore culled lights when the user turns flicker off.
        if cfg.flicker && visibility.is_some_and(|v| !v.get()) {
            continue;
        }
        let scale = if cfg.flicker {
            1. + variation(frame, flame.phase, flame.rate)
        } else {
            1.
        };
        let target = flame.base * scale;
        if target != light.intensity {
            light.intensity = target;
        }
    }
}

#[test]
fn disabling_flicker_restores_the_original_light_without_drift() {
    let mut app = App::new();
    app.init_resource::<GameTime>()
        .init_resource::<GameConfig>()
        .add_systems(Update, animate);
    let id = app
        .world_mut()
        .spawn((
            PointLight::default(),
            InheritedVisibility::VISIBLE,
            Flame::new(500., [54, 18, 3], 3.),
        ))
        .id();
    app.world_mut().resource_mut::<GameConfig>().flicker = true;
    app.update();
    let intensity = app.world().get::<PointLight>(id).unwrap().intensity;
    assert!((437.5..=562.5).contains(&intensity));
    app.update();
    assert_eq!(app.world().get::<PointLight>(id).unwrap().intensity, intensity);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    app.update();
    assert_ne!(app.world().get::<PointLight>(id).unwrap().intensity, intensity);
    app.world_mut().resource_mut::<GameConfig>().flicker = false;
    app.update();
    assert_eq!(app.world().get::<PointLight>(id).unwrap().intensity, 500.);
}
