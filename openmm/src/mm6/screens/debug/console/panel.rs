//! Native dropdown controls. The Options shortcut opens the same settings page.
use super::{ConsoleOutput, ConsolePrompt, ConsoleState, commands};
use crate::mm6::{
    game::{InGame, state::GameTime},
    screens::runtime::ScreenLayers,
    system::config::{GameConfig, Profile, Weather},
};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    ui::{DeprecatedInteraction as Interaction, FocusPolicy},
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) enum Action {
    Open,
    Console,
    Settings,
    Close,
    Save,
    Profile(Profile),
    Weather(Weather),
    Cycle(bool),
    Sun,
    Flicker,
    Ssao,
    Shadows,
    Bloom,
    Lighting,
    Cap(u32),
    Vsync,
    DebugHud,
    Boundary,
}

#[derive(Component)]
pub(super) struct SettingsPage;
#[derive(Component)]
pub(super) struct Status;

#[derive(Component)]
pub(super) struct FrameStats;

pub(super) fn frame_stats(
    time: Res<Time<Real>>,
    diagnostics: Res<DiagnosticsStore>,
    mut label: Query<&mut Text, With<FrameStats>>,
    mut last: Local<f32>,
) {
    let Ok(mut text) = label.single_mut() else { return };
    let now = time.elapsed_secs();
    if now - *last < 0.25 && !text.is_empty() {
        return;
    }
    *last = now;
    if let Some(ms) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|d| d.average())
        && ms > 0.
    {
        **text = format!("{:.0} FPS  {:.1} ms  ", 1000. / ms, ms);
    }
}

fn label(value: &str) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(13.),
            ..default()
        },
        TextColor(Color::srgb(0.94, 0.96, 1.)),
    )
}

fn row() -> Node {
    Node {
        column_gap: px(4),
        align_items: AlignItems::Center,
        flex_shrink: 0.,
        ..default()
    }
}

fn button(parent: &mut ChildSpawnerCommands, action: Action, title: &str) {
    parent
        .spawn((
            action,
            Interaction::None,
            FocusPolicy::Block,
            Node {
                padding: UiRect::axes(px(8), px(4)),
                ..row()
            },
            BackgroundColor::default(),
        ))
        .with_children(|p| {
            if matches!(action, Action::Settings | Action::Open) {
                // Three slider tracks with staggered knobs, independent of font coverage.
                p.spawn(Node {
                    width: px(13),
                    height: px(12),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceAround,
                    ..default()
                })
                .with_children(|p| {
                    for x in [2, 8, 4] {
                        p.spawn((
                            Node {
                                width: px(13),
                                height: px(1),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ))
                        .with_children(|p| {
                            p.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(x),
                                    top: px(-1),
                                    width: px(3),
                                    height: px(3),
                                    ..default()
                                },
                                BackgroundColor(Color::WHITE),
                            ));
                        });
                    }
                });
            }
            p.spawn(label(title));
        });
}

pub(super) fn spawn(parent: &mut ChildSpawnerCommands, console: bool) {
    parent.spawn(row()).with_children(|p| {
        if console {
            button(p, Action::Console, "Console");
        }
        button(p, Action::Settings, "Settings");
        p.spawn(Node {
            flex_grow: 1.,
            ..default()
        });
        p.spawn((FrameStats, label("")));
        button(p, Action::Close, "Close");
    });
    parent
        .spawn((
            SettingsPage,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                padding: UiRect::top(px(6)),
                flex_grow: 1.,
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn(row()).with_children(|p| {
                p.spawn(label("Profile "));
                for profile in [Profile::Classic, Profile::Modern, Profile::Custom] {
                    button(p, Action::Profile(profile), &format!("{profile:?}"));
                }
            });
            p.spawn(row()).with_children(|p| {
                p.spawn(label("Weather "));
                for weather in [Weather::Auto, Weather::Clear, Weather::Overcast, Weather::Fog] {
                    button(p, Action::Weather(weather), &format!("{weather:?}"));
                }
            });
            p.spawn(row()).with_children(|p| {
                p.spawn(label("Effects "));
                button(p, Action::Lighting, "Dynamic light");
                button(p, Action::Shadows, "Shadows");
                button(p, Action::Bloom, "Bloom");
                button(p, Action::Flicker, "Flicker");
            });
            p.spawn(row()).with_children(|p| {
                p.spawn(label("Sky     "));
                button(p, Action::Cycle(true), "Day / night");
                button(p, Action::Cycle(false), "Fixed noon");
                button(p, Action::Sun, "Sun disc");
                button(p, Action::Ssao, "SSAO");
            });
            p.spawn(row()).with_children(|p| {
                p.spawn(label("FPS cap "));
                for cap in [60, 120, 0] {
                    button(
                        p,
                        Action::Cap(cap),
                        &if cap == 0 { "Off".into() } else { cap.to_string() },
                    );
                }
                button(p, Action::Vsync, "VSync");
            });
            p.spawn(row()).with_children(|p| {
                button(p, Action::DebugHud, "Debug HUD");
                button(p, Action::Boundary, "Map bounds");
            });
            p.spawn(row()).with_children(|p| {
                button(p, Action::Save, "Save settings");
                p.spawn((Status, label("")));
            });
        });
}

pub(super) fn shortcut(
    mut commands: Commands,
    layers: Res<ScreenLayers>,
    state: Res<ConsoleState>,
    existing: Query<Entity, With<Shortcut>>,
) {
    let show = !state.open && layers.top_modal_id() == Some("ingame_menu_options");
    if show && existing.is_empty() {
        commands
            .spawn((
                Shortcut,
                InGame,
                GlobalZIndex(99),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(12),
                    right: px(12),
                    ..default()
                },
            ))
            .with_children(|p| button(p, Action::Open, "World settings"));
    } else if !show {
        for e in &existing {
            commands.entity(e).despawn();
        }
    }
}

#[derive(Component)]
pub(super) struct Shortcut;

pub(super) fn interact(
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
    mut state: ResMut<ConsoleState>,
    mut cfg: ResMut<GameConfig>,
) {
    for (&action, &interaction) in &buttons {
        if interaction != Interaction::Pressed {
            continue;
        }
        match action {
            Action::Open | Action::Close => state.request = Some(action),
            Action::Console => state.settings = false,
            Action::Settings => state.settings = true,
            Action::Boundary => cfg.debug_play_area = !cfg.debug_play_area,
            Action::DebugHud => cfg.debug = !cfg.debug,
            Action::Save => {
                commands::cmd_save_cfg(&mut state, &cfg);
                state.notice = state.output.last().cloned();
            }
            Action::Profile(p) => cfg.apply_profile(p),
            Action::Weather(w) => {
                cfg.profile = Profile::Custom;
                cfg.weather = w;
            }
            Action::Cycle(enabled) => {
                commands::cmd_sky(&mut state, &mut cfg, "cycle", if enabled { "on" } else { "off" })
            }
            Action::Ssao => commands::cmd_ssao(&mut state, &mut cfg, ""),
            Action::Flicker => {
                let next = if cfg.flicker { "off" } else { "on" };
                commands::cmd_sky(&mut state, &mut cfg, "flicker", next);
            }
            Action::Sun => {
                let next = if cfg.visible_sun { "off" } else { "on" };
                commands::cmd_sky(&mut state, &mut cfg, "sun", next);
            }
            Action::Cap(cap) => commands::cmd_fps_cap(&mut state, &mut cfg, &cap.to_string()),
            Action::Vsync => {
                let next = if cfg.vsync == "off" { "auto" } else { "off" };
                commands::cmd_vsync(&mut state, &mut cfg, next);
            }
            Action::Shadows => commands::cmd_shadows(&mut state, &mut cfg, ""),
            Action::Bloom => commands::cmd_bloom(&mut state, &mut cfg, ""),
            Action::Lighting => {
                let next = if cfg.lighting == "enhanced" {
                    "classic"
                } else {
                    "enhanced"
                };
                commands::cmd_lighting(&mut state, &mut cfg, next);
            }
        }
        if action != Action::Save {
            state.notice = None;
        }
    }
}

pub(super) fn refresh(
    state: Res<ConsoleState>,
    cfg: Res<GameConfig>,
    clock: Res<GameTime>,
    mut buttons: Query<(&Action, &Interaction, &mut BackgroundColor)>,
    mut nodes: Query<
        (&mut Node, Has<SettingsPage>),
        Or<(With<ConsoleOutput>, With<ConsolePrompt>, With<SettingsPage>)>,
    >,

    mut status: Query<&mut Text, With<Status>>,
) {
    for (&action, &interaction, mut color) in &mut buttons {
        let active = match action {
            Action::Console => !state.settings,
            Action::Settings => state.settings,
            Action::Profile(p) => cfg.profile == p,
            Action::Weather(w) => cfg.weather == w,
            Action::Cycle(enabled) => enabled != cfg.fixed_sun,
            Action::Sun => cfg.visible_sun,
            Action::Ssao => cfg.ssao,
            Action::Flicker => cfg.flicker,
            Action::DebugHud => cfg.debug,
            Action::Boundary => cfg.debug_play_area,
            Action::Bloom => cfg.bloom,
            Action::Cap(cap) => cfg.fps_cap == cap,
            Action::Vsync => cfg.vsync != "off",
            Action::Shadows => cfg.shadows,
            Action::Lighting => cfg.lighting == "enhanced",
            _ => false,
        };
        color.set_if_neq(BackgroundColor(if interaction == Interaction::Hovered {
            Color::srgb(0.28, 0.35, 0.46)
        } else if active {
            Color::srgb(0.08, 0.38, 0.36)
        } else {
            Color::srgb(0.12, 0.16, 0.22)
        }));
    }
    for (mut node, settings) in &mut nodes {
        let display = if settings == state.settings {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in &mut status {
        let value = state.notice.clone().unwrap_or_else(|| {
            format!(
                "{:02}:{:02}  Outdoors: {:?}",
                clock.hour(),
                clock.minute(),
                cfg.weather.at(clock.total_minutes())
            )
        });
        if text.as_str() != value {
            **text = value;
        }
    }
}

#[test]
fn settings_buttons_apply_in_place_without_a_console_tab() {
    let mut app = App::new();
    app.init_resource::<ConsoleState>()
        .init_resource::<GameConfig>()
        .init_resource::<GameTime>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Node::default()).with_children(|p| spawn(p, false));
        })
        .add_systems(Update, (interact, refresh).chain());
    app.world_mut().resource_mut::<ConsoleState>().settings = true;
    app.update();
    let mut press = |action| {
        let world = app.world_mut();
        let mut query = world.query::<(&Action, &mut Interaction)>();
        for (&button, mut value) in query.iter_mut(world) {
            assert_ne!(button, Action::Console);
            *value = if button == action {
                Interaction::Pressed
            } else {
                Interaction::None
            };
        }
        app.update();
        app.world().resource::<GameConfig>().clone()
    };
    let hud = press(Action::DebugHud);
    assert!(hud.debug && !hud.debug_play_area);
    assert!(press(Action::Boundary).debug_play_area);
    assert!(press(Action::DebugHud).debug_play_area);
    assert!(!press(Action::Boundary).debug_play_area);
    assert_eq!(press(Action::Cap(0)).fps_cap, 0);
    assert_eq!(press(Action::Vsync).vsync, "off");
    assert_eq!(press(Action::Profile(Profile::Classic)).fps_cap, 0);
    assert_eq!(press(Action::Profile(Profile::Modern)).vsync, "off");
    assert!(!press(Action::Profile(Profile::Modern)).bloom);
    let custom = press(Action::Weather(Weather::Fog));
    assert_eq!(custom.profile, Profile::Custom);
    assert_eq!(custom.weather, Weather::Fog);
    assert!(press(Action::Cycle(false)).fixed_sun);
    assert!(!press(Action::Cycle(true)).fixed_sun);
    let clock = app.world().resource::<GameTime>();
    assert_eq!(clock.total_minutes(), GameTime::default().total_minutes());
    assert!(!clock.is_paused());
}
