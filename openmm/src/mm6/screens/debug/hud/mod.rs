use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::{
    camera::visibility::RenderLayers,
    gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore},
    pbr::wireframe::{WireframeConfig, WireframePlugin},
    prelude::*,
};

pub mod chart;
pub mod common;
pub mod cpu;
pub mod fps;
pub mod player;

use crate::mm6::GameState;
use crate::mm6::game::InGame;
use crate::mm6::game::map::is_outdoor;
use crate::system::config::GameConfig;

use self::chart::*;
use self::common::*;
use self::cpu::*;
use self::fps::*;
use self::player::*;

pub struct DebugHudPlugin;

impl Plugin for DebugHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<super::DebugKeyBindings>()
            .init_resource::<FpsHistory>()
            .init_resource::<HudThrottle>()
            .init_resource::<super::cpu_usage::CpuStats>()
            .add_plugins((WireframePlugin::default(), FrameTimeDiagnosticsPlugin::default()))
            .add_systems(
                Update,
                (
                    super::debug_input.run_if(not(crate::mm6::screens::welcome::is_open)),
                    tick_fps_history,
                    (
                        super::cpu_usage::update_cpu_stats_system,
                        update_fps_text,
                        update_cpu_text,
                        update_map_info_text,
                        update_player_mode_text,
                        update_position_text,
                        update_tile_text.run_if(is_outdoor),
                        update_chart_labels,
                        update_fps_chart,
                    )
                        .run_if(
                            |cfg: Res<GameConfig>, console: Res<super::console::ConsoleState>| {
                                hud_display(cfg.debug, console.open) == Display::Flex
                            },
                        ),
                    super::debug_log,
                )
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                (
                    super::draw_play_area.run_if(is_outdoor),
                    super::draw_events,
                    super::draw_colliders,
                    super::debug_screenshot,
                )
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(OnEnter(GameState::Game), debug_setup);
    }
}

fn debug_setup(
    mut commands: Commands,
    mut wireframe_config: ResMut<WireframeConfig>,
    mut gizmo_config_store: ResMut<GizmoConfigStore>,
    mut world_state: ResMut<crate::mm6::game::state::WorldState>,
    cfg: Res<GameConfig>,
    ui_assets: Res<crate::mm6::screens::ui_assets::UiAssets>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    wireframe_config.global = cfg.wireframe;
    wireframe_config.default_color = Color::srgba(0.8, 0.2, 0.6, 0.35);

    // Render debug gizmos only into the player 3D camera (which includes this layer).
    let (gizmo_cfg, _) = gizmo_config_store.config_mut::<DefaultGizmoConfigGroup>();
    gizmo_cfg.render_layers = RenderLayers::layer(super::DEBUG_GIZMO_RENDER_LAYER);

    world_state.debug.show_events = cfg.debug;

    let (vp_left, vp_top) = windows
        .single()
        .map(|w| {
            let (l, t, _, _) = crate::mm6::game::rendering::viewport::viewport_rect(w, &cfg, &ui_assets);
            (l, t)
        })
        .unwrap_or((0.0, 0.0));
    spawn_hud(
        &mut commands,
        vp_left + 12.0,
        vp_top + 12.0,
        hud_display(cfg.debug, false),
    );
}

fn label(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn spawn_hud(commands: &mut Commands, left: f32, top: f32, display: Display) {
    let muted = Color::srgb(0.71, 0.78, 0.84);
    let hairline = Color::srgba(0.8, 0.9, 1.0, 0.18);
    commands
        .spawn((
            Node {
                display,
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(352),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(10), px(7)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                row_gap: px(3),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.065, 0.10, 0.84)),
            BorderColor::all(hairline),
            // Keep the entire panel above the classic frame and crosshair, below the console.
            GlobalZIndex(90),
            InGame,
            DebugHud,
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        ..default()
                    })
                    .with_children(|stats| {
                        stats.spawn((label("-- FPS", 16.0, Color::WHITE), FpsText)).with_child((
                            TextSpan::new(""),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(muted),
                            LowFpsText,
                        ));
                        stats.spawn((label("CPU --%   SYS --%", 12.0, muted), CpuText));
                    });
                    row.spawn(Node {
                        align_items: AlignItems::FlexEnd,
                        height: px(FPS_CHART_HEIGHT),
                        column_gap: px(1),
                        ..default()
                    })
                    .with_children(|bars| {
                        for i in 0..FPS_CHART_WIDTH {
                            bars.spawn((
                                Node {
                                    width: px(FPS_CHART_BAR_W),
                                    height: px(0),
                                    ..default()
                                },
                                BackgroundColor(Color::NONE),
                                FpsChartBar(i),
                            ));
                        }
                    });
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        width: px(26),
                        justify_content: JustifyContent::SpaceBetween,
                        height: px(FPS_CHART_HEIGHT),
                        ..default()
                    })
                    .with_children(|scale| {
                        scale.spawn((label("", 11.0, muted), ChartMaxLabel));
                        scale.spawn((label("", 11.0, muted), ChartMinLabel));
                    });
                });
            panel
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        padding: UiRect::top(px(4)),
                        border: UiRect::top(px(1)),
                        ..default()
                    },
                    BorderColor::all(hairline),
                ))
                .with_children(|row| {
                    row.spawn((label("", 13.0, Color::WHITE), MapNameSpan));
                    row.spawn((label("", 12.0, Color::srgb(1.0, 0.81, 0.5)), ModeSpan));
                    row.spawn((label("", 12.0, muted), TileSpan));
                });
            panel.spawn((label("", 12.0, muted), PosSpan));
        });
}

#[derive(Component)]
pub struct DebugHud;

pub(super) fn hud_display(enabled: bool, console_open: bool) -> Display {
    if enabled && !console_open {
        Display::Flex
    } else {
        Display::None
    }
}

#[test]
fn hidden_hud_skips_layout_and_diagnostics_updates() {
    assert_eq!(hud_display(false, false), Display::None);
    assert_eq!(hud_display(true, true), Display::None);
    assert_eq!(hud_display(true, false), Display::Flex);
}

#[test]
fn debug_panel_stacks_above_game_ui_and_below_console() {
    let mut world = World::new();
    spawn_hud(&mut world.commands(), 12.0, 12.0, Display::Flex);
    world.flush();
    let layer = world
        .query_filtered::<&GlobalZIndex, With<DebugHud>>()
        .single(&world)
        .unwrap();
    assert!(layer.0 > 50 && layer.0 < 99);
}
