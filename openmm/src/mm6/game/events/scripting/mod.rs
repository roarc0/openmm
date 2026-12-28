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

use crate::mm6::GameState;
use bevy::prelude::*;

pub struct EventDispatchPlugin;

impl Plugin for EventDispatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EventQueue>()
            .add_message::<super::reactions::PortraitEffect>()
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
            .init_resource::<super::houses::audio::Visit>()
            .add_systems(OnExit(GameState::Game), super::houses::audio::reset)
            .add_systems(
                Update,
                super::houses::audio::update
                    .after(dispatch::process_events)
                    .after(super::houses::handle)
                    .before(super::reactions::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                super::reactions::update
                    .after(dispatch::process_events)
                    .after(super::houses::handle)
                    // Overland confirmation runs in PreUpdate, before the transition to Loading.
                    .run_if(
                        |state: Res<State<GameState>>, events: Res<Messages<super::reactions::Reaction>>| {
                            *state.get() == GameState::Game
                                || (*state.get() == GameState::Loading && !events.is_empty())
                        },
                    ),
            )
            .add_systems(Update, super::houses::handle.run_if(in_state(GameState::Game)))
            .add_systems(OnExit(GameState::Game), |mut queue: ResMut<EventQueue>| queue.clear())
            .add_systems(OnEnter(GameState::Game), dispatch::dispatch_on_map_reload)
            .add_systems(Update, dispatch::process_events.run_if(in_state(GameState::Game)));
    }
}

#[cfg(test)]
pub(crate) fn spawn_pending_groups(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    if !world.contains_resource::<summons::Cursor>() {
        world.init_resource::<summons::Cursor>();
        world.run_system_once(summons::reset).unwrap();
    }
    world.run_system_once(summons::spawn).unwrap();
}

#[cfg(test)]
pub(crate) fn trap_timer(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.init_resource::<timers::MapTimers>();
    world.run_system_once(timers::register).unwrap();
    world
        .resource_mut::<crate::mm6::game::state::GameTime>()
        .advance_hours(24.);
    world.run_system_once(timers::update).unwrap();
}

#[cfg(test)]
pub(crate) fn advance_map_timers(world: &mut World, seconds: f64) {
    use bevy::ecs::system::RunSystemOnce;
    if !world.contains_resource::<timers::MapTimers>() {
        world.init_resource::<timers::MapTimers>();
        world.run_system_once(timers::register).unwrap();
    }
    world
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f64(seconds));
    world
        .run_system_once(crate::mm6::game::state::time::advance_game_time)
        .unwrap();
    world.run_system_once(timers::update).unwrap();
}

/// Outdoor borders retain the game state, so run just the map lifecycle.
pub(crate) fn leave_outdoor(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.run_system_once(timers::leave).unwrap();
    world.resource_mut::<EventQueue>().clear();
}

pub(crate) fn enter_outdoor(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.run_system_once(decorations::initialize).unwrap();
    world.run_system_once(summons::reset).unwrap();
    world.run_system_once(timers::register).unwrap();
    world.run_system_once(dispatch::dispatch_on_map_reload).unwrap();
}

#[cfg(test)]
pub(crate) fn init_map_test(world: &mut World) {
    world.init_resource::<EventQueue>();
    world.init_resource::<summons::Cursor>();
    world.init_resource::<timers::MapTimers>();
}
