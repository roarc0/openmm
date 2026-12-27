//! Shortcut from the native Options screen to Advanced.
use super::ConsoleState;
use crate::mm6::{game::InGame, screens::runtime::ScreenLayers};
use bevy::{
    prelude::*,
    ui::{DeprecatedInteraction as Interaction, FocusPolicy},
};

#[derive(Component)]
pub(super) struct OpenAdvanced;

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

fn button(parent: &mut ChildSpawnerCommands, title: &str) {
    parent
        .spawn((
            OpenAdvanced,
            Interaction::None,
            FocusPolicy::Block,
            Node {
                padding: UiRect::axes(px(8), px(4)),
                ..row()
            },
            BackgroundColor::default(),
        ))
        .with_children(|p| {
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
            p.spawn(label(title));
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
            .with_children(|p| button(p, "Advanced"));
    } else if !show {
        for e in &existing {
            commands.entity(e).despawn();
        }
    }
}

#[derive(Component)]
pub(super) struct Shortcut;

pub(super) fn interact(
    mut buttons: Query<(&Interaction, &mut BackgroundColor), (With<OpenAdvanced>, Changed<Interaction>)>,
    mut state: ResMut<ConsoleState>,
) {
    for (&interaction, mut color) in &mut buttons {
        if interaction == Interaction::Pressed {
            state.options_requested = true;
        }
        color.0 = if interaction == Interaction::Hovered {
            Color::srgb(0.28, 0.35, 0.46)
        } else {
            Color::srgb(0.12, 0.16, 0.22)
        };
    }
}
