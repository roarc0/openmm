//! One-time preferences before normal startup. No game screens or videos run underneath.
use super::{runtime::ScreenLayer, setup::ReturnToMenu, ui_assets::UiAssets};
use crate::{
    GameState,
    assets::GameAssets,
    system::config::{GameConfig, Profile},
};
use bevy::{
    prelude::*,
    ui::{DeprecatedInteraction as Interaction, FocusPolicy},
};

const GOLD: Color = Color::srgb(1., 0.82, 0.49);
const CREAM: Color = Color::srgb(0.94, 0.93, 0.87);
const MUTED: Color = Color::srgb(0.72, 0.78, 0.81);
const INK: Color = Color::srgb(0.06, 0.09, 0.13);
const LINE: Color = Color::srgb(0.27, 0.32, 0.36);

#[derive(Resource)]
struct Choices {
    profile: Profile,
    console: bool,
    water: bool,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Action {
    Select(Profile),
    Console,
    Water,
    Save,
    Skip,
}

#[derive(Component)]
struct Status(Action);
#[derive(Component)]
struct Notice;

pub(super) fn register(app: &mut App) {
    app.add_systems(Update, open_from_menu.run_if(in_state(GameState::Menu)))
        .add_systems(OnEnter(GameState::Welcome), spawn)
        .add_systems(Update, (input, paint).chain().run_if(in_state(GameState::Welcome)))
        .add_systems(OnExit(GameState::Welcome), |mut commands: Commands| {
            commands.remove_resource::<Choices>()
        });
}

#[derive(Component)]
struct Shortcut;

pub(super) fn shortcut(commands: &mut Commands, layer: ScreenLayer) {
    commands
        .spawn((
            Shortcut,
            layer,
            Interaction::None,
            FocusPolicy::Block,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                left: vmin(2),
                bottom: vmin(2),
                border: UiRect::all(px(1)),
                padding: UiRect::axes(vmin(2.4), vmin(1.2)),
                ..default()
            },
            BackgroundColor(INK),
            BorderColor::all(GOLD),
        ))
        .with_children(|row| {
            row.spawn(label("Setup  [S]", 2.6, GOLD));
        });
}

fn open_from_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut shortcut: Query<(&Interaction, &mut BackgroundColor), With<Shortcut>>,
    mut commands: Commands,
    mut next: ResMut<NextState<GameState>>,
) {
    let Ok((interaction, mut bg)) = shortcut.single_mut() else {
        return;
    };
    bg.0 = if *interaction == Interaction::None {
        INK
    } else {
        Color::srgb(0.25, 0.19, 0.10)
    };
    if *interaction == Interaction::Pressed || keys.just_pressed(KeyCode::KeyS) {
        commands.insert_resource(ReturnToMenu("menu"));
        next.set(GameState::Welcome);
    }
}

fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: FontSize::VMin(size),
            ..default()
        },
        TextColor(color),
    )
}

fn button(action: Action, height: f32) -> impl Bundle {
    (
        action,
        Interaction::None,
        FocusPolicy::Block,
        Node {
            height: vmin(height),
            padding: UiRect::horizontal(vmin(2)),
            border: UiRect::all(px(1)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(LINE),
        BackgroundColor(INK),
    )
}

fn spawn(
    mut commands: Commands,
    mut cfg: ResMut<GameConfig>,
    assets: Res<GameAssets>,
    mut ui: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.insert_resource(Choices {
        profile: cfg.welcome.take().unwrap_or(cfg.profile),
        console: cfg.console,
        water: cfg.reflective_water,
    });
    commands.spawn((Camera2d, DespawnOnExit(GameState::Welcome)));
    let full = Node {
        width: percent(100),
        height: percent(100),
        position_type: PositionType::Absolute,
        ..default()
    };
    if let Some(title) = ui.get_or_load("Title.pcx", &assets, &mut images, &cfg) {
        commands.spawn((
            full.clone(),
            ImageNode::new(title)
                .with_rect(Rect::new(0., 128., 475., 473.))
                .with_mode(NodeImageMode::Stretch)
                .with_color(Color::srgb(0.65, 0.65, 0.65)),
            DespawnOnExit(GameState::Welcome),
        ));
    }
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..full
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.06, 0.42)),
            DespawnOnExit(GameState::Welcome),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: vmin(108),
                    max_width: percent(96),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(vmin(3)),
                    row_gap: vmin(1.2),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.04, 0.065, 0.10)),
                BorderColor::all(GOLD),
            ))
            .with_children(|p| {
                p.spawn(label("Welcome to OpenMM", 4.4, GOLD));
                p.spawn(label(
                    "Choose a profile. Change it later in Options > World settings.",
                    2.05,
                    MUTED,
                ));
                for (profile, title, detail) in [
                    (
                        Profile::Classic,
                        "1   Classic",
                        "Original water, flat lighting and clear skies.",
                    ),
                    (
                        Profile::Modern,
                        "2   Modern",
                        "Dynamic lighting, smoother textures and changing weather.",
                    ),
                    (
                        Profile::Custom,
                        "3   Custom",
                        "Keep your current settings. Fine-tune them in game.",
                    ),
                ] {
                    let action = Action::Select(profile);
                    p.spawn(button(action, 10.8)).with_children(|row| {
                        row.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|col| {
                            col.spawn(label(title, 2.85, CREAM));
                            col.spawn(label(detail, 2.05, MUTED));
                        });
                        row.spawn((Status(action), label("", 2.2, GOLD)));
                    });
                }
                for (action, title) in [
                    (Action::Water, "W   Reflective water"),
                    (Action::Console, "C   Developer console"),
                ] {
                    p.spawn(button(action, 6.6)).with_children(|row| {
                        row.spawn(label(title, 2.25, CREAM));
                        row.spawn((Status(action), label("", 2.1, GOLD)));
                    });
                }
                p.spawn((Notice, label("", 2.05, GOLD)));
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(button(Action::Skip, 7.5)).with_children(|b| {
                        b.spawn(label("Esc   Cancel", 2.35, CREAM));
                    });
                    row.spawn(button(Action::Save, 7.5)).with_children(|b| {
                        b.spawn(label("Enter   Save and continue", 2.35, INK));
                    });
                });
            });
        });
}

fn input(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
    mut choices: ResMut<Choices>,
    mut cfg: ResMut<GameConfig>,
    mut next: ResMut<NextState<GameState>>,
    mut notice: Query<&mut Text, With<Notice>>,
) {
    let action = buttons
        .iter()
        .find_map(|(&a, i)| (*i == Interaction::Pressed).then_some(a))
        .or_else(|| {
            [
                (KeyCode::Digit1, Action::Select(Profile::Classic)),
                (KeyCode::Digit2, Action::Select(Profile::Modern)),
                (KeyCode::Digit3, Action::Select(Profile::Custom)),
                (KeyCode::KeyW, Action::Water),
                (KeyCode::KeyC, Action::Console),
                (KeyCode::Escape, Action::Skip),
                (KeyCode::Enter, Action::Save),
            ]
            .into_iter()
            .find_map(|(key, a)| keys.just_pressed(key).then_some(a))
        });
    match action {
        Some(Action::Select(profile)) => choices.profile = profile,
        Some(Action::Console) => choices.console = !choices.console,
        Some(Action::Water) if choices.profile != Profile::Classic => choices.water = !choices.water,
        Some(Action::Skip) => next.set(GameState::Menu),
        Some(Action::Save) => {
            if let Err(e) = cfg.save_choices(choices.profile, choices.console, choices.water) {
                warn!("Could not save welcome choices: {e}");
                **notice.single_mut().unwrap() =
                    "Could not save settings. Check file permissions or press Esc to skip.".into();
                return;
            }
            if choices.profile != cfg.profile {
                cfg.apply_profile(choices.profile);
            }
            cfg.console = choices.console;
            cfg.reflective_water = choices.water;
            next.set(GameState::Menu);
        }
        _ => {}
    }
}

fn paint(
    choices: Res<Choices>,
    mut buttons: Query<(&Action, &Interaction, &mut BackgroundColor, &mut BorderColor)>,
    mut statuses: Query<(&Status, &mut Text)>,
) {
    let classic = choices.profile == Profile::Classic;
    for (&action, interaction, mut bg, mut border) in &mut buttons {
        let active = action == Action::Select(choices.profile);
        let hover = *interaction != Interaction::None && !(classic && action == Action::Water);
        bg.0 = match action {
            Action::Save if hover => CREAM,
            Action::Save => GOLD,
            _ if active => Color::srgb(0.18, 0.23, 0.27),
            _ if hover => Color::srgb(0.12, 0.17, 0.21),
            _ => INK,
        };
        *border = BorderColor::all(if active || hover { GOLD } else { LINE });
    }
    if choices.is_changed() {
        for (status, mut text) in &mut statuses {
            **text = match status.0 {
                Action::Select(p) if p == choices.profile => "Selected",
                Action::Console if choices.console => "On    F1 opens the developer menu in game",
                Action::Console => "Off",
                Action::Water if classic => "Original water in Classic",
                Action::Water if choices.water => "On    Reflections and visible shallows",
                Action::Water => "Off",
                _ => "",
            }
            .into();
        }
    }
}

#[test]
fn menu_shortcut_returns_to_the_menu_without_replaying_movies() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<NextState<GameState>>()
        .add_systems(Update, open_from_menu);
    app.world_mut()
        .spawn((Shortcut, Interaction::Pressed, BackgroundColor(INK)));
    app.update();
    assert!(matches!(
        app.world().resource::<NextState<GameState>>(),
        NextState::Pending(GameState::Welcome)
    ));
    assert_eq!(app.world().resource::<ReturnToMenu>().0, "menu");
}
