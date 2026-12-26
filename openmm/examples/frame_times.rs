//! Reproducible, windowed frame timing using the normal game and config arguments.
//! See README for the uncapped launch command. Leave the controls untouched.
use bevy::prelude::*;
use std::time::Instant;

const WARMUP: usize = 150;
const SAMPLES: usize = 750;

fn main() {
    assert!(
        std::env::args().any(|a| a == "--map" || a.starts_with("--map=")),
        "Specify --map to benchmark a scene"
    );
    App::new()
        .add_plugins(openmm::GamePlugin)
        .add_systems(Last, measure)
        .run();
}

fn measure(
    time: Res<Time<Virtual>>,
    cameras: Query<(), With<Camera3d>>,
    mut player: Query<(&Name, &mut Transform), Without<Camera3d>>,
    mut previous: Local<Option<Instant>>,
    mut samples: Local<Vec<f64>>,
    mut exit: MessageWriter<AppExit>,
) {
    if cameras.is_empty() || time.is_paused() {
        *previous = None;
        samples.clear();
        return;
    }
    let Some(last) = previous.replace(Instant::now()) else {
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
    samples.push(last.elapsed().as_secs_f64() * 1000.);
    if samples.len() == WARMUP + SAMPLES {
        let data = &mut samples[WARMUP..];
        data.sort_unstable_by(f64::total_cmp);
        let median = (data[SAMPLES / 2 - 1] + data[SAMPLES / 2]) * 0.5;
        let p95 = data[(SAMPLES * 95).div_ceil(100) - 1];
        println!(
            "{SAMPLES} frames, median {median:.3} ms ({:.1} FPS), p95 {p95:.3} ms",
            1000. / median
        );
        exit.write(AppExit::Success);
    }
}
