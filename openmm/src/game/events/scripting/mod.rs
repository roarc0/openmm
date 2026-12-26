//! EVT scripting engine: event queue, control flow, and event dispatch.

mod control_flow;
pub(crate) mod decorations;
pub(crate) mod dispatch;
pub(crate) mod progress;
mod prompt;
mod queue;
mod summons;
mod timers;

pub use queue::EventQueue;

use crate::GameState;
use bevy::prelude::*;

pub struct EventDispatchPlugin;

impl Plugin for EventDispatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EventQueue>()
            .add_systems(OnEnter(GameState::Game), decorations::initialize)
            .add_systems(PostUpdate, decorations::apply.run_if(in_state(GameState::Game)))
            .init_resource::<summons::Cursor>()
            .add_systems(OnEnter(GameState::Game), summons::reset)
            .add_systems(
                Update,
                summons::spawn
                    .after(dispatch::process_events)
                    .run_if(in_state(GameState::Game)),
            )
            .init_resource::<timers::MapTimers>()
            .add_systems(Update, prompt::layout.run_if(in_state(GameState::Game)))
            .add_systems(PostUpdate, prompt::input.run_if(in_state(GameState::Game)))
            .add_systems(OnEnter(GameState::Game), timers::register)
            .add_systems(OnExit(GameState::Game), timers::leave)
            .add_systems(
                Update,
                timers::update
                    .before(dispatch::process_events)
                    .run_if(in_state(GameState::Game)),
            )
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
