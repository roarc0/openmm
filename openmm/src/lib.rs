use bevy::prelude::{App, Commands, Component, Plugin, With};
use openmm_data::games::Game;
use system::config::GameConfig;

mod mm6;
mod mm7;
mod mm8;
mod shared;
mod system;

const APP_NAME: &str = "openmm";

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let cfg = GameConfig::load();
        #[cfg(feature = "shuffle")]
        app.add_plugins(system::shuffle::ShufflePlugin);
        match cfg.game {
            Game::Mm6 => mm6::install(app, cfg),
            Game::Mm7 => mm7::install(app, cfg),
            Game::Mm8 => mm8::install(app, cfg),
        }
    }
}

/// Bevy's bulk despawn takes children along and skips marked entities that
/// already went with their parent.
pub fn despawn_all<T: Component>(mut commands: Commands) {
    commands.queue(bevy::ecs::system::command::despawn_all::<With<T>>());
}

#[test]
fn map_cleanup_removes_marked_trees_and_keeps_unmarked_ancestors() {
    use bevy::prelude::*;
    #[derive(Component)]
    struct Marked;
    let mut world = World::new();
    let outer = world.spawn_empty().id();
    let root = world.spawn((ChildOf(outer), Marked)).id();
    let branch = world.spawn(ChildOf(root)).id();
    let nested = world.spawn((ChildOf(branch), Marked)).id();
    let child = world.spawn((ChildOf(root), Marked)).id();
    let other = world.spawn_empty().id();
    world.run_system_cached(despawn_all::<Marked>).unwrap();
    for gone in [root, branch, nested, child] {
        assert!(world.get_entity(gone).is_err());
    }
    assert!(world.get_entity(outer).is_ok() && world.get_entity(other).is_ok());
    assert!(world.get::<Children>(outer).is_none_or(|c| c.is_empty()));
}
