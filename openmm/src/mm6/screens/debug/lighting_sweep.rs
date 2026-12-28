//! `OPENMM_LIGHTING_SWEEP=<dir>` captures the start view at several clock
//! times, then exits. `OPENMM_LIGHTING_SWEEP_TIMES` overrides the comma
//! separated `HH:MM` list. Use with `map=` or `save=` to compare lighting.
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::path::PathBuf;

use crate::mm6::GameState;
use crate::mm6::game::state::time::GameTime;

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
}

pub(super) fn plugin(app: &mut App) {
    let Some(dir) = std::env::var_os("OPENMM_LIGHTING_SWEEP") else {
        return;
    };
    let times = std::env::var("OPENMM_LIGHTING_SWEEP_TIMES").unwrap_or_else(|_| DEFAULT_TIMES.into());
    app.insert_resource(Sweep {
        dir: dir.into(),
        times: times.split(',').map(|t| t.trim().to_string()).collect(),
        next: 0,
        wait: WARMUP,
        captured: false,
    })
    .add_systems(Update, step.run_if(in_state(GameState::Game)));
}

fn step(
    mut commands: Commands,
    mut sweep: ResMut<Sweep>,
    mut clock: ResMut<GameTime>,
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
