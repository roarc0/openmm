//! World simulation state: persistent variables, player/map runtime, and game time.

pub mod state;
pub mod tick;
pub mod time;
pub(in crate::mm6::game) mod variables;

pub use state::WorldState;
pub use time::GameTime;

use bevy::prelude::*;

/// Core world state plugin: time and persistent state.
pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((time::GameTimePlugin, state::WorldStatePlugin, tick::GameTickPlugin))
            .add_systems(Update, tick::sync_tick_config);
    }
}
