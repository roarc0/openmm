//! `OPENMM_SHUFFLE_SEED=<n>` runs systems in a random but repeatable order
//! within their declared constraints. A failure that depends on the seed
//! means two systems need an explicit order.
use bevy::ecs::schedule::Schedules;
use bevy::prelude::*;

pub fn seed() -> Option<u64> {
    std::env::var("OPENMM_SHUFFLE_SEED").ok()?.parse().ok()
}

/// Call after every plugin has registered its systems.
pub fn apply(world: &mut World, seed: u64) {
    let mut schedules = world.resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        let mut settings = schedule.get_build_settings();
        settings.shuffle_seed = Some(seed);
        schedule.set_build_settings(settings);
    }
}

pub struct ShufflePlugin;

impl Plugin for ShufflePlugin {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        if let Some(seed) = seed() {
            info!("Shuffling system order with seed {seed}");
            apply(app.world_mut(), seed);
        }
    }
}

#[test]
fn seeds_reorder_free_systems_and_keep_declared_chains() {
    #[derive(Resource, Default)]
    struct Log(Vec<u8>);
    let run = |seed| {
        let mut app = App::new();
        app.init_resource::<Log>().add_systems(
            Update,
            (
                |mut log: ResMut<Log>| log.0.push(0),
                |mut log: ResMut<Log>| log.0.push(1),
                |mut log: ResMut<Log>| log.0.push(2),
                (
                    |mut log: ResMut<Log>| log.0.push(10),
                    |mut log: ResMut<Log>| log.0.push(11),
                )
                    .chain(),
            ),
        );
        app.edit_schedule(Update, |s| {
            s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        apply(app.world_mut(), seed);
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Log>().0)
    };
    let orders: std::collections::HashSet<_> = (0..16).map(run).collect();
    assert!(orders.len() > 1);
    assert_eq!(run(3), run(3));
    for order in orders {
        let at = |n| order.iter().position(|&v| v == n).unwrap();
        assert!(at(10) < at(11));
    }
}
