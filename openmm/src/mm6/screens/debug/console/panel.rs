//! Console chrome and the Options shortcut. Both open the shared Advanced sheet.
use super::ConsoleState;
use crate::mm6::{game::InGame, screens::runtime::ScreenLayers};
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    ui::{DeprecatedInteraction as Interaction, FocusPolicy},
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(super) enum Action {
    Open,
    Close,
}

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
            if action == Action::Open {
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

pub(super) fn spawn(parent: &mut ChildSpawnerCommands) {
    parent.spawn(row()).with_children(|p| {
        p.spawn(label("Console"));
        button(p, Action::Open, "Advanced");
        p.spawn(Node {
            flex_grow: 1.,
            ..default()
        });
        p.spawn((FrameStats, label("")));
        button(p, Action::Close, "Close");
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
            .with_children(|p| button(p, Action::Open, "Advanced"));
    } else if !show {
        for e in &existing {
            commands.entity(e).despawn();
        }
    }
}

#[derive(Component)]
pub(super) struct Shortcut;

pub(super) fn interact(
    mut buttons: Query<(&Action, &Interaction, &mut BackgroundColor), Changed<Interaction>>,
    mut state: ResMut<ConsoleState>,
) {
    for (&action, &interaction, mut color) in &mut buttons {
        if interaction == Interaction::Pressed {
            state.request = Some(action);
        }
        color.0 = if interaction == Interaction::Hovered {
            Color::srgb(0.28, 0.35, 0.46)
        } else {
            Color::srgb(0.12, 0.16, 0.22)
        };
    }
}
