//! Drop-down developer console (Quake-style, toggled with F1).
//!
//! Renders a semi-transparent overlay at the top of the viewport with scrollable
//! output lines and a text input prompt. Uses Bevy native text for crisp rendering.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;

use bevy::pbr::wireframe::WireframeConfig;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

use crate::mm6::GameState;
use crate::mm6::game::InGame;
use crate::mm6::game::map::outdoor::OdmName;
use crate::mm6::game::rendering::viewport::viewport_inner_rect;
use crate::mm6::game::save::ActiveSave;
use crate::mm6::game::state::WorldState;
use crate::mm6::screens::debug::hud::DebugHud;
use crate::mm6::screens::{ui_assets::UiAssets, welcome};
use crate::system::config::GameConfig;
use openmm_data::utils::MapName;

mod commands;
mod panel;

const FONT_SIZE: f32 = 14.0;
const MAX_OUTPUT_LINES: usize = 50;
pub(super) const NEEDS_RELOAD: &str = "(run 'reload' to apply)";
const CONSOLE_HEIGHT_FRACTION: f32 = 0.6;

/// Console state resource.
#[derive(Resource, Default)]
pub struct ConsoleState {
    pub open: bool,
    request: Option<panel::Action>,
    previous_cursor: Option<(bevy::window::CursorGrabMode, bool)>,
    pub input: String,
    history: Vec<String>,
    history_index: Option<usize>,
    saved_input: String,
    output: Vec<String>,
    generation: u64,
}

impl ConsoleState {
    fn push_output(&mut self, line: String) {
        self.output.push(line);
        if self.output.len() > MAX_OUTPUT_LINES {
            self.output.remove(0);
        }
        self.generation += 1;
    }
}

#[derive(Component)]
struct ConsoleUI;

#[derive(Component)]
struct ConsoleOutput;

#[derive(Component)]
struct ConsolePrompt;

pub struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleState>()
            .add_systems(OnExit(GameState::Game), |mut state: ResMut<ConsoleState>| {
                state.open = false;
                state.previous_cursor = None;
                state.request = None;
            })
            .add_systems(
                Update,
                (
                    panel::interact.run_if(not(welcome::is_open)),
                    toggle_console,
                    panel::shortcut,
                    console_input,
                    update_console_ui,
                    panel::frame_stats,
                    toggle_debug_hud,
                    sync_config_to_scene,
                )
                    .chain()
                    .run_if(in_state(GameState::Game)),
            );
    }
}

fn console_toggle_pressed(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::F1)
}

/// F1 toggles the console. Escape only closes it.
fn toggle_console(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<ConsoleState>,
    mut commands: Commands,
    existing: Query<Entity, With<ConsoleUI>>,
    advanced: Option<Res<welcome::Advanced>>,
    mut cursors: Query<&mut bevy::window::CursorOptions, With<PrimaryWindow>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cfg: Res<GameConfig>,
    ui_assets: Res<UiAssets>,
) {
    if advanced.is_some() {
        return;
    }
    let request = state.request;
    let open_advanced = request == Some(panel::Action::Open);
    // Options opens Advanced without a command prompt. Once the sheet closes,
    // release input and the cursor back to Options.
    let finished = state.open && existing.is_empty();
    let toggle = console_toggle_pressed(&keys) && (cfg.console || state.open);
    if request.is_none() && !finished && !toggle && !(state.open && keys.just_pressed(KeyCode::Escape)) {
        return;
    }
    state.request = None;
    if open_advanced {
        welcome::open(&mut commands);
        if state.open {
            return;
        }
    }
    state.open = !state.open;
    if let Ok(mut cursor) = cursors.single_mut() {
        if state.open {
            state.previous_cursor = Some((cursor.grab_mode, cursor.visible));
            cursor.grab_mode = bevy::window::CursorGrabMode::None;
            cursor.visible = true;
        } else if let Some((grab, visible)) = state.previous_cursor.take() {
            cursor.grab_mode = grab;
            cursor.visible = visible;
        }
    }

    if open_advanced {
        return;
    }
    if state.open {
        let Ok(window) = windows.single() else { return };
        let (left, top, vp_w, vp_h) = viewport_inner_rect(window, &cfg, &ui_assets);
        let console_h = vp_h * CONSOLE_HEIGHT_FRACTION;

        commands
            .spawn((
                Name::new("console_ui"),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(top),
                    width: Val::Px(vp_w),
                    height: Val::Px(console_h),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::End,
                    padding: UiRect::all(Val::Px(6.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.88)),
                GlobalZIndex(100),
                bevy::ui::FocusPolicy::Block,
                ConsoleUI,
                InGame,
            ))
            .with_children(|parent| {
                panel::spawn(parent);
                parent.spawn((
                    Name::new("console_output"),
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(FONT_SIZE),
                        ..default()
                    },
                    TextColor(Color::srgba(0.7, 0.9, 0.7, 0.9)),
                    Node {
                        flex_grow: 1.0,
                        overflow: Overflow::clip_y(),
                        ..default()
                    },
                    ConsoleOutput,
                ));
                parent.spawn((
                    Name::new("console_prompt"),
                    Text::new("> _"),
                    TextFont {
                        font_size: FontSize::Px(FONT_SIZE),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    ConsolePrompt,
                ));
            });

        state.generation += 1;
    } else {
        for entity in existing.iter() {
            commands.entity(entity).despawn();
        }
    }
}

/// Handle keyboard input when console is open.
fn console_input(
    advanced: Option<Res<welcome::Advanced>>,
    mut state: ResMut<ConsoleState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboard_events: MessageReader<KeyboardInput>,
    mut exit: MessageWriter<AppExit>,
    mut world_state: ResMut<WorldState>,
    mut active_save: ResMut<ActiveSave>,
    mut commands: Commands,
    mut game_state: ResMut<NextState<GameState>>,
    mut cfg: ResMut<GameConfig>,
    mut wireframe_config: ResMut<WireframeConfig>,
    game_assets: Res<crate::mm6::GameAssets>,
    mut game_time: ResMut<crate::mm6::game::state::GameTime>,
    mut speed_mul: ResMut<crate::mm6::game::player::SpeedMultiplier>,
) {
    if !state.open || advanced.is_some() {
        keyboard_events.clear();
        return;
    }

    for event in keyboard_events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }

        match event.key_code {
            KeyCode::Enter => {
                let cmd = state.input.trim().to_string();
                if !cmd.is_empty() {
                    state.history.push(cmd.clone());
                    if state.history.len() > 100 {
                        state.history.remove(0);
                    }
                    state.history_index = None;
                    state.saved_input.clear();
                    execute_command(
                        &cmd,
                        &mut state,
                        &mut exit,
                        &mut world_state,
                        &mut active_save,
                        &mut commands,
                        &mut game_state,
                        &mut cfg,
                        &mut wireframe_config,
                        &game_assets,
                        &mut game_time,
                        &mut speed_mul,
                    );
                    state.input.clear();
                }
            }
            KeyCode::Backspace => {
                state.input.pop();
                state.generation += 1;
            }
            KeyCode::ArrowUp => {
                if !state.history.is_empty() {
                    let idx = match state.history_index {
                        None => {
                            state.saved_input = state.input.clone();
                            state.history.len() - 1
                        }
                        Some(i) => i.saturating_sub(1),
                    };
                    state.history_index = Some(idx);
                    state.input = state.history[idx].clone();
                    state.generation += 1;
                }
            }
            KeyCode::ArrowDown => {
                if let Some(idx) = state.history_index {
                    if idx + 1 < state.history.len() {
                        let new_idx = idx + 1;
                        state.history_index = Some(new_idx);
                        state.input = state.history[new_idx].clone();
                    } else {
                        state.history_index = None;
                        state.input = state.saved_input.clone();
                    }
                    state.generation += 1;
                }
            }
            KeyCode::F1 => {}
            // Readline-style shortcuts
            k if (keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight)) => {
                let changed = match k {
                    // Ctrl+U: kill line (clear all)
                    KeyCode::KeyU => {
                        state.input.clear();
                        true
                    }
                    // Ctrl+W: kill word (delete last word)
                    KeyCode::KeyW => {
                        let trimmed = state.input.trim_end().len();
                        state.input.truncate(trimmed);
                        if let Some(pos) = state.input.rfind(' ') {
                            state.input.truncate(pos + 1);
                        } else {
                            state.input.clear();
                        }
                        true
                    }
                    // Ctrl+A: move to start (clear — no cursor in this console)
                    KeyCode::KeyA => {
                        state.input.clear();
                        true
                    }
                    // Ctrl+K: kill to end (same as clear since no cursor)
                    KeyCode::KeyK => {
                        state.input.clear();
                        true
                    }
                    _ => false,
                };
                if changed {
                    state.generation += 1;
                }
            }
            _ => {
                if let Some(ref text) = event.text {
                    let s = text.as_str();
                    if !s.is_empty() && s.chars().all(|c| !c.is_control()) {
                        state.input.push_str(s);
                        state.generation += 1;
                    }
                }
            }
        }
    }
}

/// Thin dispatcher: parses the command name and calls the matching handler in
/// `commands`. Each handler takes only the state it actually needs — add a new
/// command by writing a `cmd_foo` function in `commands.rs` and adding an arm
/// here.
#[allow(clippy::too_many_arguments)]
fn execute_command(
    cmd: &str,
    state: &mut ConsoleState,
    exit: &mut MessageWriter<AppExit>,
    world: &mut WorldState,
    active_save: &mut ActiveSave,
    cmds: &mut Commands,
    game_state: &mut NextState<GameState>,
    cfg: &mut GameConfig,
    wireframe_config: &mut WireframeConfig,
    game_assets: &crate::mm6::GameAssets,
    game_time: &mut crate::mm6::game::state::GameTime,
    speed_mul: &mut crate::mm6::game::player::SpeedMultiplier,
) {
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    let Some(&command) = parts.first() else { return };
    let arg = parts.get(1).copied().unwrap_or("");

    state.push_output(format!("> {}", cmd));

    match command {
        // Map loading
        "reload" => commands::cmd_reload(state, world, active_save, cmds, game_state),
        "load" | "map" => commands::cmd_load(state, &parts, world, active_save, cmds, game_state, game_assets),

        // Graphics
        "msaa" | "aa" => commands::cmd_msaa(state, cfg, arg),
        "tonemapping" | "tonemap" => commands::cmd_tonemap(state, cfg, arg),
        "wireframe" | "wf" => commands::cmd_wireframe(state, wireframe_config),
        "shadows" => commands::cmd_shadows(state, cfg, arg),
        "speed" => commands::cmd_speed(state, speed_mul, arg),
        "bloom" => commands::cmd_bloom(state, cfg, arg),
        "ssao" => commands::cmd_ssao(state, cfg, arg),
        "fog" => commands::cmd_fog(state, cfg, &parts),
        "draw_distance" | "dd" => commands::cmd_draw_distance(state, cfg, arg),
        "exposure" => commands::cmd_exposure(state, cfg, arg),
        "dof" | "depth_of_field" => commands::cmd_dof(state, cfg, arg),

        // Inventory / quest bits
        "item" => commands::cmd_item(state, world, &parts),
        "qbit" => commands::cmd_qbit(state, world, &parts),

        // Gameplay
        "fly" => commands::cmd_fly(state, world, arg),
        "turn_speed" => commands::cmd_turn_speed(state, cfg, arg),
        "sensitivity" | "sens" => commands::cmd_sensitivity(state, cfg, arg),
        "pos" => commands::cmd_pos(state, world),

        // Window
        "fullscreen" | "fs" => commands::cmd_fullscreen(state, cfg),
        "borderless" => commands::cmd_borderless(state, cfg),
        "windowed" | "window" => commands::cmd_windowed(state, cfg),
        "aspect" | "aspect_ratio" | "ar" => commands::cmd_aspect(state, cfg, arg),
        "vsync" => commands::cmd_vsync(state, cfg, arg),
        "fps" | "fps_cap" => commands::cmd_fps_cap(state, cfg, arg),
        "render_scale" | "rs" => commands::cmd_render_scale(state, cfg, arg),

        // Audio
        "mute" => commands::cmd_mute(state, cfg),
        "unmute" => commands::cmd_unmute(state, cfg),
        "music" => commands::cmd_music(state, cfg, arg),
        "sfx" => commands::cmd_sfx(state, cfg, arg),
        "volume" | "vol" => commands::cmd_volume(state, cfg, arg),

        // System
        "debug" => commands::cmd_debug(state, world, cfg, arg),
        "debug_wireframes" | "dw" => commands::cmd_debug_wireframes(state, world, arg),
        "lighting" => commands::cmd_lighting(state, cfg, arg),
        "filtering" => commands::cmd_filtering(state, cfg, arg),
        "terrain_filtering" | "tf" => commands::cmd_terrain_filtering(state, cfg, arg),
        "models_filtering" | "mf" => commands::cmd_models_filtering(state, cfg, arg),
        "hud_filtering" | "hf" => commands::cmd_hud_filtering(state, cfg, arg),
        "exit" | "quit" | "q" => commands::cmd_exit(exit),
        "clear" | "cls" => commands::cmd_clear(state),
        "profile" | "weather" | "cycle" | "sun" | "flicker" if parts.len() > 2 => {
            state.push_output(format!("Usage: {command} [value]"))
        }
        "cycle" | "sun" | "flicker" => commands::cmd_sky(state, cfg, command, arg),
        "profile" => commands::cmd_profile(state, cfg, arg),
        "weather" => commands::cmd_weather(state, cfg, game_time, arg),
        "settings" if arg.is_empty() => state.request = Some(panel::Action::Open),
        "settings" if parts.len() == 2 && arg == "save" => commands::cmd_save_cfg(state, cfg),
        "save_cfg" => commands::cmd_save_cfg(state, cfg),
        "time" => commands::cmd_time(state, game_time, &parts),
        "help" | "?" => commands::cmd_help(state),

        _ => commands::cmd_unknown(state, command),
    }
}

// --- Shared helpers (used by command handlers) ---

pub(super) fn set_filtering(state: &mut ConsoleState, field: &mut String, label: &str, arg: &str) {
    if arg.is_empty() {
        state.push_output(format!("{} filtering: {}", label, field));
    } else {
        match arg {
            "nearest" | "linear" => {
                *field = arg.to_string();
                state.push_output(format!("{} filtering: {} {NEEDS_RELOAD}", label, arg));
            }
            _ => state.push_output(format!("Usage: {} [nearest|linear]", label.to_lowercase())),
        }
    }
}

pub(super) fn parse_toggle(arg: &str, current: bool) -> bool {
    match arg {
        "on" | "1" => true,
        "off" | "0" => false,
        _ => !current,
    }
}

pub(super) const HELP_TEXT: &[&str] = &[
    "Map:",
    "  load <map> [x,z] - Load map (e.g. load oute3, load d01 100,200)",
    "  load n/s/e/w     - Adjacent map (keeps position)",
    "  reload           - Reload current map",
    "  pos              - Show current position and map",
    "Graphics:",
    "  aa <mode>        - Set AA (msaa2/4/8|fxaa|smaa|taa|off) *",
    "  tonemap <mode>   - Tonemapping *",
    "  wireframe        - Toggle wireframe",
    "  shadows [on|off] - Toggle shadows",
    "  bloom [on|off|N] - Bloom / intensity",
    "  ssao [on|off|N]  - Ambient occlusion / world radius",
    "  fog <start> <end> - Set fog range",
    "  dd <distance>    - Set draw distance",
    "  lighting <mode>  - classic or enhanced",
    "  filtering <mode> - nearest or linear (all) *",
    "  tf/mf/hf <mode>  - terrain/models/hud filter *",
    "  exposure <N>     - Set exposure (-4 to 4)",
    "  dof [on|off|N]   - Depth of field / focal distance",
    "  (* = run 'reload' to apply)",
    "Gameplay:",
    "  item add <id> [count] - Give item to party (default count 1)",
    "  item rem <id> [count] - Remove item from party (default count 1)",
    "  qbit <n> [on|off]     - Check or set/clear quest bit n",
    "  fly [on|off]     - Toggle fly mode",
    "  speed <N>        - Set turn speed",
    "  sens <N>         - Set mouse sensitivity",
    "  time             - Show current in-game date/time",
    "  settings         - Open Advanced",
    "  profile [classic|modern|custom]",
    "  cycle [on|off]   - Follow game time or hold noon",
    "  flicker [on|off] - Animate torch and flame lights",
    "  sun [on|off]     - Show the sun disc in clear skies",
    "  weather [auto|clear|overcast|fog]",
    "  time set HH:MM   - Change the clock on this date",
    "  time pause        - Pause the game clock",
    "  time resume      - Resume the game clock",
    "  time add <N>     - Skip forward N in-game hours",
    "Audio:",
    "  music <0-100>    - Set music volume",
    "  sfx <0-100>      - Set sound effects volume",
    "  volume <0-100>   - Set all audio volume",
    "  mute             - Mute all audio",
    "  unmute           - Restore audio volume",
    "Window:",
    "  fullscreen       - Fullscreen mode",
    "  borderless       - Borderless fullscreen",
    "  windowed         - Windowed mode",
    "  aspect <auto|4:3|16:9> - Set aspect ratio",
    "  vsync <auto|fast|off> - Set vsync",
    "  fps <N|uncapped> - Cap FPS (0=no limiter, uncapped also disables VSync)",
    "System:",
    "  debug [on|off]   - Toggle debug HUD",
    "  settings save    - Save config to disk",
    "  clear            - Clear console",
    "  quit             - Exit game",
];

pub(super) fn resolve_direction(
    current_map: &MapName,
    player_pos: Vec3,
    dir_fn: fn(&OdmName) -> Option<OdmName>,
    x_offset: f32,
    z_offset: f32,
) -> Result<(MapName, [f32; 3]), String> {
    match current_map {
        MapName::Outdoor(odm) => match dir_fn(odm) {
            Some(next) => Ok((
                MapName::Outdoor(next),
                [player_pos.x + x_offset, player_pos.y, player_pos.z + z_offset],
            )),
            None => Err("No map in that direction.".to_string()),
        },
        MapName::Indoor(_) => Err("Directional navigation only works on outdoor maps.".to_string()),
    }
}

pub(super) fn parse_coords(s: &str) -> Option<[f32; 3]> {
    let mut parts = s.split(',');
    let x: f32 = parts.next()?.trim().parse().ok()?;
    let z: f32 = parts.next()?.trim().parse().ok()?;
    Some([x, 0.0, z])
}

// --- UI update ---

fn update_console_ui(
    advanced: Option<Res<welcome::Advanced>>,
    state: Res<ConsoleState>,
    mut last_gen: Local<u64>,
    mut output_q: Query<&mut Text, (With<ConsoleOutput>, Without<ConsolePrompt>)>,
    mut prompt_q: Query<&mut Text, (With<ConsolePrompt>, Without<ConsoleOutput>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cfg: Res<GameConfig>,
    ui_assets: Res<UiAssets>,
    mut console_q: Query<&mut Node, (With<ConsoleUI>, Without<ConsoleOutput>, Without<ConsolePrompt>)>,
) {
    if !state.open {
        return;
    }

    if let Ok(window) = windows.single() {
        let (left, top, vp_w, vp_h) = viewport_inner_rect(window, &cfg, &ui_assets);
        let console_h = vp_h * CONSOLE_HEIGHT_FRACTION;
        for mut node in console_q.iter_mut() {
            node.display = if advanced.is_some() {
                Display::None
            } else {
                Display::Flex
            };
            node.left = Val::Px(left);
            node.top = Val::Px(top);
            node.width = Val::Px(vp_w);
            node.height = Val::Px(console_h);
        }
    }

    if state.generation == *last_gen {
        return;
    }
    *last_gen = state.generation;

    if let Ok(mut text) = output_q.single_mut() {
        **text = state.output.join("\n");
    }
    if let Ok(mut text) = prompt_q.single_mut() {
        **text = format!("> {}_", state.input);
    }
}

/// Hide debug HUD while console is open. Only runs when console or config state changes.
fn toggle_debug_hud(state: Res<ConsoleState>, cfg: Res<GameConfig>, mut debug_q: Query<&mut Node, With<DebugHud>>) {
    if !state.is_changed() && !cfg.is_changed() {
        return;
    }
    let display = super::hud::hud_display(cfg.debug, state.open);
    for mut node in &mut debug_q {
        if node.display != display {
            node.display = display;
        }
    }
}

/// Update runtime toggles only when their preferences were edited. F3, CapsLock
/// and wireframe commands can temporarily differ from the saved preferences.
pub(in crate::mm6::screens) fn apply_preferences(
    In(previous): In<GameConfig>,
    cfg: Res<GameConfig>,
    mut mode: ResMut<crate::mm6::game::player::MouseLookEnabled>,
    mut world: ResMut<WorldState>,
    mut wireframe: ResMut<WireframeConfig>,
    mut console: ResMut<ConsoleState>,
    layers: Res<crate::mm6::screens::runtime::ScreenLayers>,
) {
    if !cfg.console {
        console.request = Some(panel::Action::Close);
    }
    if cfg.mouse_look != previous.mouse_look {
        mode.0 = cfg.mouse_look;
        if !layers.has_modal() {
            use bevy::window::CursorGrabMode;
            console.previous_cursor = Some(if mode.0 {
                (CursorGrabMode::Confined, false)
            } else {
                (CursorGrabMode::None, true)
            });
        }
    }
    if cfg.always_run != previous.always_run {
        world.player.is_running = cfg.always_run;
    }
    if cfg.wireframe != previous.wireframe {
        wireframe.global = cfg.wireframe;
    }
}

/// Sync GameConfig to live scene components. Only runs when config changes.
fn sync_config_to_scene(
    cfg: Res<GameConfig>,
    mut commands: Commands,
    players: Query<
        (
            Entity,
            Option<&bevy::pbr::ScreenSpaceAmbientOcclusion>,
            Has<bevy::anti_alias::taa::TemporalAntiAliasing>,
            Has<bevy::pbr::ScreenSpaceTransmission>,
        ),
        With<crate::mm6::game::player::PlayerCamera>,
    >,

    mut exposure_q: Query<&mut bevy::camera::Exposure>,
    camera_q: Query<(Entity, Option<&bevy::post_process::dof::DepthOfField>), With<Camera3d>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !cfg.is_changed() {
        return;
    }

    use crate::shared::engine;
    for (entity, ao, taa, transmission) in &players {
        let mut camera = commands.entity(entity);
        camera.insert((engine::camera_msaa(&cfg), engine::camera_tonemapping(&cfg)));
        let next = engine::camera_ssao(&cfg);
        if next.as_ref() != ao {
            if let Some(effect) = next {
                camera.insert(effect);
            } else {
                // Bevy adds these prepasses when enabling SSAO, but leaves them on removal.
                camera.remove::<(
                    bevy::pbr::ScreenSpaceAmbientOcclusion,
                    bevy::core_pipeline::prepass::NormalPrepass,
                )>();
                if !(taa || transmission || cfg.depth_of_field) {
                    camera.remove::<bevy::core_pipeline::prepass::DepthPrepass>();
                }
            }
        }
        if let Some(bloom) = engine::camera_bloom(&cfg) {
            camera.insert(bloom);
        } else {
            camera.remove::<(bevy::post_process::bloom::Bloom, bevy::camera::Hdr)>();
        }
    }

    for mut exp in exposure_q.iter_mut() {
        exp.ev100 = 9.7 + cfg.exposure;
    }

    for (entity, existing_dof) in camera_q.iter() {
        if let Some(dof) = crate::shared::engine::camera_dof(&cfg) {
            commands.entity(entity).insert(dof);
        } else if existing_dof.is_some() {
            commands
                .entity(entity)
                .remove::<bevy::post_process::dof::DepthOfField>();
        }
    }

    if let Ok(mut window) = windows.single_mut() {
        let target_mode = match cfg.window_mode.as_str() {
            "fullscreen" => WindowMode::Fullscreen(
                bevy::window::MonitorSelection::Current,
                bevy::window::VideoModeSelection::Current,
            ),
            "borderless" => WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
        if std::mem::discriminant(&window.mode) != std::mem::discriminant(&target_mode) {
            window.mode = target_mode;
        }

        let present_mode = engine::present_mode(&cfg);
        window.present_mode = present_mode;
    }
}

#[test]
fn console_toggle_leaves_tab_for_party_selection() {
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Tab);
    assert!(!console_toggle_pressed(&keys));
    keys.reset_all();
    keys.press(KeyCode::F1);
    assert!(console_toggle_pressed(&keys));
}

#[test]
fn disabling_bloom_restores_the_original_camera_format() {
    use crate::mm6::game::player::PlayerCamera;
    use bevy::{camera::Hdr, post_process::bloom::Bloom};
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .add_systems(Update, sync_config_to_scene);
    let player = app.world_mut().spawn((Camera3d::default(), PlayerCamera)).id();
    for enabled in [false, true, false] {
        app.world_mut().resource_mut::<GameConfig>().bloom = enabled;
        app.update();
        let camera = app.world().entity(player);
        assert_eq!(camera.contains::<Bloom>(), enabled);
        assert_eq!(camera.contains::<Hdr>(), enabled);
    }
}

#[test]
fn ssao_uses_world_units_and_releases_only_its_own_prepasses() {
    use crate::mm6::game::player::PlayerCamera;
    use bevy::{
        core_pipeline::prepass::{DepthPrepass, NormalPrepass},
        pbr::ScreenSpaceAmbientOcclusion,
    };
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .add_systems(Update, sync_config_to_scene);
    let player = app.world_mut().spawn((Camera3d::default(), PlayerCamera)).id();
    let mut state = ConsoleState::default();
    for water in [false, true] {
        if water {
            app.world_mut()
                .entity_mut(player)
                .insert(bevy::pbr::ScreenSpaceTransmission::default());
        }
        commands::cmd_ssao(&mut state, &mut app.world_mut().resource_mut::<GameConfig>(), "48");
        app.update();
        let camera = app.world().entity(player);
        assert_eq!(camera.get::<ScreenSpaceAmbientOcclusion>().unwrap().radius, 48.);
        assert!(camera.contains::<DepthPrepass>() && camera.contains::<NormalPrepass>());
        assert_eq!(camera.get::<Msaa>(), Some(&Msaa::Off));
        commands::cmd_ssao(&mut state, &mut app.world_mut().resource_mut::<GameConfig>(), "off");
        app.update();
        let camera = app.world().entity(player);
        assert!(!camera.contains::<ScreenSpaceAmbientOcclusion>() && !camera.contains::<NormalPrepass>());
        assert_eq!(camera.contains::<DepthPrepass>(), water);
    }
}

#[test]
fn advanced_preserves_dropdown_input_and_works_without_the_console() {
    use crate::mm6::screens::welcome;
    use bevy::window::{CursorGrabMode, CursorOptions};
    let mut app = App::new();
    app.init_resource::<ConsoleState>()
        .init_resource::<GameConfig>()
        .init_resource::<UiAssets>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, (toggle_console, update_console_ui).chain());
    let window = app
        .world_mut()
        .spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Confined,
                visible: false,
                ..default()
            },
        ))
        .id();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::F1);
    app.update();
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    let dropdown = app
        .world_mut()
        .query_filtered::<Entity, With<ConsoleUI>>()
        .single(app.world())
        .unwrap();
    {
        let mut state = app.world_mut().resource_mut::<ConsoleState>();
        state.input = "weather".into();
        state.request = Some(panel::Action::Open);
    }
    app.update();
    assert!(welcome::is_open(app.world()));
    assert_eq!(app.world().get::<Node>(dropdown).unwrap().display, Display::None);
    assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    // Escape belongs to the panel while it covers the console.
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(app.world().resource::<ConsoleState>().open);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    welcome::close(&mut app.world_mut().commands());
    app.world_mut().flush();
    app.update();
    assert_eq!(app.world().get::<Node>(dropdown).unwrap().display, Display::Flex);
    assert_eq!(app.world().resource::<ConsoleState>().input, "weather");
    app.world_mut().resource_mut::<ConsoleState>().request = Some(panel::Action::Close);
    app.update();
    assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);

    app.world_mut().resource_mut::<GameConfig>().console = false;
    app.world_mut().resource_mut::<ConsoleState>().request = Some(panel::Action::Open);
    app.update();
    assert!(welcome::is_open(app.world()));
    assert!(
        app.world_mut()
            .query_filtered::<Entity, With<ConsoleUI>>()
            .iter(app.world())
            .next()
            .is_none()
    );
    welcome::close(&mut app.world_mut().commands());
    app.world_mut().flush();
    app.update();
    assert!(!app.world().resource::<ConsoleState>().open);
    assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
}

#[test]
fn advanced_applies_changed_controls_and_preserves_temporary_toggles() {
    use crate::mm6::{game::player::MouseLookEnabled, screens::runtime::ScreenLayers};
    use bevy::window::CursorGrabMode;
    let mut world = World::new();
    let mut cfg = GameConfig {
        mouse_look: true,
        always_run: true,
        wireframe: false,
        ..default()
    };
    world.init_resource::<ConsoleState>();
    world.init_resource::<WorldState>();
    world.init_resource::<ScreenLayers>();
    world.insert_resource(MouseLookEnabled(false));
    world.insert_resource(WireframeConfig {
        global: true,
        ..default()
    });
    world.insert_resource(cfg.clone());
    world.run_system_cached_with(apply_preferences, cfg.clone()).unwrap();
    assert!(!world.resource::<MouseLookEnabled>().0);
    assert!(world.resource::<WireframeConfig>().global);
    cfg.mouse_look = false;
    cfg.wireframe = true;
    cfg.always_run = false;
    world.run_system_cached_with(apply_preferences, cfg).unwrap();
    assert!(world.resource::<MouseLookEnabled>().0);
    assert!(world.resource::<WorldState>().player.is_running);
    assert!(!world.resource::<WireframeConfig>().global);
    assert_eq!(
        world.resource::<ConsoleState>().previous_cursor,
        Some((CursorGrabMode::Confined, false))
    );
}
