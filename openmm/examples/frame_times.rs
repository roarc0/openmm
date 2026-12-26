//! Windowed frame timing using the normal game and config arguments. See README.
use bevy::{
    input::{InputSystems, mouse::AccumulatedMouseMotion},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use std::time::Instant;

const WARMUP: usize = 150;
const SAMPLES: usize = 750;
const WALK_SECONDS: f64 = 6.0;

#[derive(Resource, Default)]
struct Trial {
    walk: bool,
    elapsed: f64,
    samples: Vec<f64>,
    distance: f32,
    last_position: Option<Vec3>,
}

fn main() {
    assert!(
        std::env::args().any(|a| a == "--map" || a.starts_with("--map=")),
        "Specify --map to benchmark a scene"
    );
    App::new()
        .add_plugins(openmm::GamePlugin)
        .insert_resource(Trial {
            walk: std::env::var_os("OPENMM_BENCH_WALK").is_some(),
            ..default()
        })
        .add_systems(PreUpdate, drive.after(InputSystems))
        .add_systems(Last, measure)
        .run();
}

// Exercise normal movement, collision and turning. Use elapsed seconds so
// faster renderers don't walk a shorter path. Reverse the turns on return.
fn route(seconds: f64) -> (KeyCode, Option<KeyCode>) {
    use KeyCode::*;
    let returning = seconds >= WALK_SECONDS / 2.;
    let phase = if returning { WALK_SECONDS - seconds } else { seconds };
    let turn = match phase {
        0.6..1.0 => Some(if returning { ArrowLeft } else { ArrowRight }),
        1.8..2.2 => Some(if returning { ArrowRight } else { ArrowLeft }),
        _ => None,
    };
    (if returning { ArrowDown } else { ArrowUp }, turn)
}

fn drive(trial: Res<Trial>, mut keys: ResMut<ButtonInput<KeyCode>>, mut motion: ResMut<AccumulatedMouseMotion>) {
    keys.reset_all();
    motion.delta = Vec2::ZERO;
    if trial.walk && trial.samples.len() >= WARMUP {
        let (step, turn) = route(trial.elapsed);
        keys.press(step);
        if let Some(key) = turn {
            keys.press(key);
        }
    }
}

fn measure(
    time: Res<Time<Virtual>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut player: Query<(&Name, &mut Transform), Without<Camera3d>>,
    mut previous: Local<Option<Instant>>,
    mut trial: ResMut<Trial>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    if cameras.is_empty() || time.is_paused() {
        *previous = None;
        *trial = Trial {
            walk: trial.walk,
            ..default()
        };
        return;
    }
    let now = Instant::now();
    let Some(last) = previous.replace(now) else {
        if let Ok(value) = std::env::var("OPENMM_BENCH_YAW") {
            let yaw = value.parse::<f32>().expect("OPENMM_BENCH_YAW must be degrees");
            assert!(yaw.is_finite(), "Expected a finite heading");
            let (_, mut transform) = player
                .iter_mut()
                .find(|(name, _)| name.as_str() == "player")
                .expect("Missing player");
            transform.rotation = Quat::from_rotation_y(yaw.to_radians());
        }
        return;
    };
    let dt = (now - last).as_secs_f64();
    trial.samples.push(dt * 1000.);
    if trial.samples.len() == WARMUP / 3
        && let Ok(path) = std::env::var("OPENMM_BENCH_SHOT")
    {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if trial.samples.len() < WARMUP {
        return;
    }
    let pos = cameras.single().expect("Expected one world camera").translation();
    if let Some(prev) = trial.last_position.replace(pos) {
        trial.distance += pos.xz().distance(prev.xz());
        trial.elapsed += dt;
    }
    if trial.walk && trial.elapsed < WALK_SECONDS || !trial.walk && trial.samples.len() < WARMUP + SAMPLES {
        return;
    }
    let distance = trial.distance;
    let data = &mut trial.samples[WARMUP..];
    data.sort_unstable_by(f64::total_cmp);
    let n = data.len();
    let median = (data[(n - 1) / 2] + data[n / 2]) * 0.5;
    let p95 = data[(n * 95).div_ceil(100) - 1];
    let p99 = data[(n * 99).div_ceil(100) - 1];
    println!(
        "{n} frames, {distance:.0} units, median {median:.3} ms ({:.1} FPS), p95 {p95:.3} ms, p99 {p99:.3} ms",
        1000. / median
    );
    if trial.walk && distance < 1. {
        eprintln!("No movement detected. Check focus, controls and spawn position.");
        exit.write(AppExit::error());
    } else {
        exit.write(AppExit::Success);
    }
}

#[test]
fn return_leg_reverses_the_turns() {
    use KeyCode::*;
    assert_eq!(route(0.8), (ArrowUp, Some(ArrowRight)));
    assert_eq!(route(5.2), (ArrowDown, Some(ArrowLeft)));
    assert_eq!(route(2.), (ArrowUp, Some(ArrowLeft)));
    assert_eq!(route(4.), (ArrowDown, Some(ArrowRight)));
}
