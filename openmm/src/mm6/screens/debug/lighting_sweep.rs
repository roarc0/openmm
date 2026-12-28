//! `OPENMM_LIGHTING_SWEEP=<dir>` captures the start view at several clock
//! times, then exits. `OPENMM_LIGHTING_SWEEP_TIMES` overrides the comma
//! separated `HH:MM` list. `OPENMM_LIGHTING_SWEEP_WEATHER` forces `clear`,
//! `overcast` or `fog`. `OPENMM_LIGHTING_SWEEP_POSE=x,y,z,yaw` moves the
//! party first, using the map coordinates printed by `pos` and degrees. Use with `map=` or `save=` to compare lighting.
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::path::PathBuf;

use crate::mm6::GameState;
use crate::mm6::game::state::time::GameTime;
use crate::system::config::{GameConfig, WeatherCondition};

const DEFAULT_TIMES: &str = "05:30,07:00,09:00,12:00,15:00,17:30,19:00,21:00,00:00";
/// Real seconds to let streaming finish before the first capture.
const WARMUP: f32 = 6.;
/// Real seconds between setting the clock and capturing. Lighting updates at
/// roughly 10 Hz and sprite tints only on threshold crossings.
const SETTLE: f32 = 1.;

#[derive(Resource)]
struct Sweep {
    dir: PathBuf,
    times: Vec<String>,
    next: usize,
    wait: f32,
    captured: bool,
    pose: Option<[f32; 4]>,
}

pub(super) fn plugin(app: &mut App) {
    let Some(dir) = std::env::var_os("OPENMM_LIGHTING_SWEEP") else {
        return;
    };
    let times = std::env::var("OPENMM_LIGHTING_SWEEP_TIMES").unwrap_or_else(|_| DEFAULT_TIMES.into());
    if let Ok(weather) = std::env::var("OPENMM_LIGHTING_SWEEP_WEATHER") {
        match <WeatherCondition as clap::ValueEnum>::from_str(&weather, true) {
            Ok(condition) => app.world_mut().resource_mut::<GameConfig>().weather_override = Some(condition),
            Err(_) => warn!("lighting sweep: unknown weather {weather}"),
        }
    }
    app.insert_resource(Sweep {
        dir: dir.into(),
        times: times.split(',').map(|t| t.trim().to_string()).collect(),
        next: 0,
        wait: WARMUP,
        captured: false,
        pose: std::env::var("OPENMM_LIGHTING_SWEEP_POSE").ok().and_then(|pose| {
            let values: Vec<f32> = pose.split(',').filter_map(|v| v.trim().parse().ok()).collect();
            values.try_into().ok()
        }),
    })
    .add_systems(Update, step.run_if(in_state(GameState::Game)));
}

fn step(
    mut commands: Commands,
    mut sweep: ResMut<Sweep>,
    mut clock: ResMut<GameTime>,
    mut party: Query<&mut Transform, With<crate::mm6::game::player::Player>>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    sweep.wait -= time.delta_secs();
    if sweep.wait > 0. {
        return;
    }
    if sweep.captured {
        let name = sweep.times[sweep.next].replace(':', "");
        let path = sweep.dir.join(format!("{name}.png"));
        info!("lighting sweep: {}", path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        sweep.next += 1;
        sweep.captured = false;
        sweep.wait = SETTLE;
        return;
    }
    if let Some([x, y, z, yaw]) = sweep.pose.take()
        && let Ok(mut party) = party.single_mut()
    {
        party.translation = crate::shared::coords::map_position(x as i32, y as i32, z as i32).into();
        party.rotation = Quat::from_rotation_y(yaw.to_radians());
        sweep.wait = WARMUP;
        return;
    }
    let Some(at) = sweep.times.get(sweep.next).cloned() else {
        exit.write(AppExit::Success);
        return;
    };
    if !clock.set_clock(&at) {
        warn!("lighting sweep: invalid time {at}");
        sweep.next += 1;
        return;
    }
    clock.set_paused(true);
    sweep.captured = true;
    sweep.wait = SETTLE;
}
