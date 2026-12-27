use bevy::prelude::{App, ChildOf, Commands, Component, Entity, Plugin, Query, With};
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
        match cfg.game {
            Game::Mm6 => mm6::install(app, cfg),
            Game::Mm7 => mm7::install(app, cfg),
            Game::Mm8 => mm8::install(app, cfg),
        }
    }
}

#[test]
fn map_cleanup_targets_only_the_highest_marked_ancestor() {
    use bevy::prelude::*;
    #[derive(Component)]
    struct Marked;
    let mut world = World::new();
    let outer = world.spawn_empty().id();
    let root = world.spawn((ChildOf(outer), Marked)).id();
    let branch = world.spawn(ChildOf(root)).id();
    world.spawn((ChildOf(branch), Marked));
    world.spawn((ChildOf(root), Marked));
    let mut query = world.query_filtered::<Entity, With<Marked>>();
    let mut parents = world.query::<&ChildOf>();
    let roots: Vec<_> = cleanup_roots(&query.query(&world), &parents.query(&world)).collect();
    assert_eq!(roots, [root]);
}

/// Despawning a parent recursively removes all its children, including
/// decorations carrying the same lifecycle marker as their map root.
fn cleanup_roots<'a, T: Component>(
    marked: &'a Query<Entity, With<T>>,
    parents: &'a Query<&ChildOf>,
) -> impl Iterator<Item = Entity> + 'a {
    marked.iter().filter(|&entity| {
        !parents
            .iter_ancestors::<ChildOf>(entity)
            .any(|ancestor| marked.contains(ancestor))
    })
}

pub fn despawn_all<T: Component>(to_despawn: Query<Entity, With<T>>, parents: Query<&ChildOf>, mut commands: Commands) {
    for entity in cleanup_roots(&to_despawn, &parents) {
        commands.entity(entity).despawn();
    }
}
