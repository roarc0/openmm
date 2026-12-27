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
    let dbg_left = vp_left + 20.0;
    let dbg_top = vp_top + 32.0;

    let display = hud_display(cfg.debug, false);

    commands
        .spawn((
            Node {
                display,
                position_type: PositionType::Absolute,
                left: Val::Px(dbg_left + 80.0),
                top: Val::Px(dbg_top),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            InGame,
            DebugHud,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("FPS: --"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                FpsText,
            ));
            parent.spawn((
                Text::new(" CPU: --%"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                CpuText,
            ));
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.3, 0.6, 1.0)),
                MapNameSpan,
            ));
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.7, 0.2)),
                ModeSpan,
            ));
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.85, 0.85)),
                PosSpan,
            ));
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                TileSpan,
            ));
        });

    commands
        .spawn((
            Node {
                display,
                position_type: PositionType::Absolute,
                left: Val::Px(dbg_left + 80.0),
                top: Val::Px(dbg_top + 25.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            InGame,
            DebugHud,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
                ChartMaxLabel,
            ));
            parent
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::FlexEnd,
                        height: Val::Px(FPS_CHART_HEIGHT),
                        column_gap: Val::Px(1.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.3)),
                ))
                .with_children(|bars| {
                    for i in 0..FPS_CHART_WIDTH {
                        bars.spawn((
                            Node {
                                width: Val::Px(FPS_CHART_BAR_W),
                                height: Val::Px(0.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.2, 1.0, 0.2)),
                            FpsChartBar(i),
                        ));
                    }
                });
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
                ChartMinLabel,
            ));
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
