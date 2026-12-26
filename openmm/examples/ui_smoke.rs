//! Exercise the title menu on a real renderer, or pass --map oute3 for the HUD.
use bevy::{
    input::InputSystems,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use openmm::GamePlugin;

fn main() {
    let mut app = App::new();
    app.add_plugins(GamePlugin);
    if std::env::args().any(|arg| arg == "--map") {
        app.add_systems(PreUpdate, exercise.after(InputSystems));
    } else {
        app.add_systems(PreUpdate, menu.after(InputSystems).before(bevy::ui::UiSystems::Focus));
    }
    app.run();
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
        KeyCode::KeyC,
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

fn menu(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    const STEP: u32 = 60;
    *frame += 1;
    const MENU_SIZE: Vec2 = Vec2::new(640., 480.);
    let scale = window.size() / MENU_SIZE;
    let step = *frame / STEP;
    let phase = *frame % STEP;
    let point = match step {
        1 => Some((540., 90.)),
        3 => Some((540., 150.)),
        5 => Some((540., 30.)),
        6 => Some((170., 452.)),
        _ => None,
    };
    if let Some((x, y)) = point {
        window
            .bypass_change_detection()
            .set_cursor_position(Some(Vec2::new(x, y) * scale));
        match phase {
            5 => mouse.press(MouseButton::Left),
            7 => mouse.release(MouseButton::Left),
            _ => {}
        }
    } else if matches!(step, 2 | 4 | 7) {
        match phase {
            0 => keys.press(KeyCode::Escape),
            1 => keys.release(KeyCode::Escape),
            _ => {}
        }
    } else if step >= 8 {
        exit.write(AppExit::Success);
    }
}
