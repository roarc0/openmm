//! MM6 0x411468 pauses the simulation. Only resume a pause we own.
use crate::mm6::{
    GameState,
    screens::{debug::console::ConsoleState, runtime::ScreenLayers},
};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct Inspecting {
    pub held: bool,
    resume: bool,
}
impl Inspecting {
    fn set(&mut self, time: &mut Time<Virtual>, held: bool) {
        if held && !self.held {
            self.resume = !time.is_paused();
            time.pause();
        } else if !held && self.held && self.resume {
            time.unpause();
            self.resume = false;
        }
        self.held = held;
    }
}

#[test]
fn inspection_respects_existing_pauses() {
    for paused in [true, false] {
        let mut time = Time::<Virtual>::default();
        if paused {
            time.pause();
        }
        let mut state = Inspecting::default();
        state.set(&mut time, true);
        state.set(&mut time, true);
        assert!(time.is_paused());
        state.set(&mut time, false);
        assert_eq!(time.is_paused(), paused);
    }
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<Inspecting>()
        .add_systems(
            PreUpdate,
            update
                .after(bevy::input::InputSystems)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            OnExit(GameState::Game),
            |mut s: ResMut<Inspecting>, mut t: ResMut<Time<Virtual>>| s.set(&mut t, false),
        );
}

fn update(
    mut s: ResMut<Inspecting>,
    mut time: ResMut<Time<Virtual>>,
    buttons: Res<ButtonInput<MouseButton>>,
    input: crate::mm6::game::controls::Controls,
    console: Option<Res<ConsoleState>>,
    layers: Res<ScreenLayers>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    let held = window.single().is_ok_and(|w| w.focused)
        && layers.screens.contains_key("ingame")
        && !console.is_some_and(|c| c.open)
        && (buttons.pressed(MouseButton::Right) || input.held(crate::mm6::game::controls::Action::Inspect));
    s.set(&mut time, held);
}
