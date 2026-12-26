//! Exercise HUD shortcuts on a real renderer. Run with --map oute3 from the workspace.
use bevy::{
    input::InputSystems,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use openmm::GamePlugin;

fn main() {
    App::new()
        .add_plugins(GamePlugin)
        .add_systems(PreUpdate, exercise.after(InputSystems))
        .run();
}

fn exercise(
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    // The game confines the cursor on entry. Count rendered updates from then on.
    if *frame == 0 && !cursor.single().is_ok_and(|c| c.grab_mode == CursorGrabMode::Confined) {
        return;
    }
    *frame += 1;
    let sequence = [
        KeyCode::KeyQ,
        KeyCode::Escape,
        KeyCode::KeyM,
        KeyCode::Escape,
        KeyCode::KeyT,
        KeyCode::Escape,
        KeyCode::KeyZ,
        KeyCode::Escape,
        KeyCode::KeyI,
        KeyCode::Escape,
    ];
    let step = (*frame / 60) as usize;
    if step == 0 {
        return;
    }
    let Some(&key) = sequence.get(step - 1) else {
        exit.write(AppExit::Success);
        return;
    };
    match *frame % 60 {
        0 => keys.press(key),
        1 => keys.release(key),
        _ => {}
    }
}
