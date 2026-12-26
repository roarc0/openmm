//! EVT scripting engine: event queue, control flow, and event dispatch.

mod control_flow;
pub(crate) mod dispatch;
mod progress;
mod queue;

pub use queue::EventQueue;

use crate::GameState;
use bevy::prelude::*;

pub struct EventDispatchPlugin;

impl Plugin for EventDispatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EventQueue>()
            .add_message::<super::gear::Command>()
            .add_systems(
                Update,
                super::gear::handle
                    .before(super::reactions::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<super::houses::HouseAction>()
            .add_message::<super::reactions::Reaction>()
            .add_systems(
                Update,
                super::reactions::update
                    .after(dispatch::process_events)
                    .after(super::houses::handle)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(Update, super::houses::handle.run_if(in_state(GameState::Game)))
            .add_systems(OnExit(GameState::Game), |mut queue: ResMut<EventQueue>| queue.clear())
            .add_systems(OnEnter(GameState::Game), dispatch::dispatch_on_map_reload)
            .add_systems(Update, dispatch::process_events.run_if(in_state(GameState::Game)));
    }
}
