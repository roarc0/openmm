//! Developer commands and the in-game Advanced panel lifecycle.

use bevy::pbr::wireframe::WireframeConfig;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

use crate::mm6::GameState;
use crate::mm6::game::map::outdoor::OdmName;
use crate::mm6::game::save::ActiveSave;
use crate::mm6::game::state::WorldState;
use crate::mm6::screens::debug::hud::DebugHud;
use crate::mm6::screens::welcome;
use crate::system::config::GameConfig;
use openmm_data::utils::MapName;

mod commands;
mod panel;

const MAX_OUTPUT_LINES: usize = 200;
pub(super) const NEEDS_RELOAD: &str = "(run 'reload' to apply)";

/// Console state resource.
#[derive(Resource, Default)]
pub struct ConsoleState {
    pub open: bool,
    options_requested: bool,
    previous_cursor: Option<(bevy::window::CursorGrabMode, bool)>,
    pub input: String,
    history: Vec<String>,
    history_index: Option<usize>,
    saved_input: String,
    pub(in crate::mm6::screens) output: Vec<String>,
    pending: Option<String>,
}

impl ConsoleState {
    fn push_output(&mut self, line: String) {
        self.output.push(line);
        if self.output.len() > MAX_OUTPUT_LINES {
            self.output.remove(0);
        }
    }

    pub(in crate::mm6::screens) fn submit(&mut self) {
        let cmd = self.input.trim();
        if cmd.is_empty() || self.pending.is_some() {
            return;
        }
        self.history.push(cmd.to_owned());
        if self.history.len() > 100 {
            self.history.remove(0);
        }
        self.pending = self.history.last().cloned();
        self.input.clear();
        self.history_index = None;
        self.saved_input.clear();
    }

    pub(in crate::mm6::screens) fn recall(&mut self, older: bool) {
        if self.history.is_empty() {
            return;
        }
        let i = self.history_index.unwrap_or(self.history.len());
        if i == self.history.len() {
            if !older {
                return;
            }
            self.saved_input.clone_from(&self.input);
        }
        let next = if older { i.saturating_sub(1) } else { i + 1 };
        self.history_index = (next < self.history.len()).then_some(next);
        self.input
            .clone_from(self.history.get(next).unwrap_or(&self.saved_input));
    }
}

pub struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleState>()
            .add_systems(OnExit(GameState::Game), |mut state: ResMut<ConsoleState>| {
                state.open = false;
                state.previous_cursor = None;
                state.options_requested = false;
                state.pending = None;
            })
            .add_systems(
                Update,
                (
                    panel::interact.run_if(not(welcome::is_open)),
                    toggle_console,
                    panel::shortcut,
                    console_input,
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

/// Keep the cursor free and block world input for the entire in-game sheet.
fn toggle_console(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<ConsoleState>,
    mut commands: Commands,
    advanced: Option<ResMut<welcome::Advanced>>,
    mut cursors: Query<&mut bevy::window::CursorOptions, With<PrimaryWindow>>,
    cfg: Res<GameConfig>,
) {
    let f1 = cfg.console && console_toggle_pressed(&keys);
    if let Some(mut sheet) = advanced {
        if f1 && sheet.capture.is_none() {
            if sheet.console_selected() {
                welcome::close(&mut commands);
            } else {
                sheet.select_console();
            }
        }
        return;
    }
    if state.open {
        state.open = false;
        if let Some((grab, visible)) = state.previous_cursor.take()
            && let Ok(mut cursor) = cursors.single_mut()
        {
            cursor.grab_mode = grab;
            cursor.visible = visible;
        }
    } else if f1 || state.options_requested {
        state.options_requested = false;
        state.open = true;
        if let Ok(mut cursor) = cursors.single_mut() {
            state.previous_cursor = Some((cursor.grab_mode, cursor.visible));
            cursor.grab_mode = bevy::window::CursorGrabMode::None;
            cursor.visible = true;
        }
        let mut sheet = welcome::Advanced::new(&cfg);
        if f1 {
            sheet.select_console();
        }
        commands.insert_resource(sheet);
    }
}

/// Run each submitted line once, outside egui's potentially repeated layout passes.
fn console_input(
    advanced: Option<ResMut<welcome::Advanced>>,
    mut state: ResMut<ConsoleState>,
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
    if state.pending.is_none() {
        return;
    }
    let Some(cmd) = state.pending.take() else { return };
    let Some(mut sheet) = advanced else { return };
    let before = cfg.clone();
    execute_command(
        &cmd,
        &mut sheet,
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

    sheet.sync_command(&before, &cfg);
}

/// Thin dispatcher: parses the command name and calls the matching handler in
/// `commands`. Each handler takes only the state it actually needs — add a new
/// command by writing a `cmd_foo` function in `commands.rs` and adding an arm
/// here.
#[allow(clippy::too_many_arguments)]
fn execute_command(
    cmd: &str,
    sheet: &mut welcome::Advanced,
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
        "contact_shadows"
        | "torch_shadows"
        | "dungeon_shafts"
        | "light_shafts"
        | "scorch_marks"
        | "auto_exposure"
        | "occlusion_culling"
        | "sharpening"
        | "vignette"
        | "chromatic_aberration" => commands::cmd_effect(state, cfg, parts[0], arg),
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
        "profile" | "set_weather" | "cycle" | "sun" | "flicker" if parts.len() > 2 => {
            state.push_output(format!("Usage: {command} [value]"))
        }
        "cycle" | "sun" | "flicker" => commands::cmd_sky(state, cfg, command, arg),
        "profile" => commands::cmd_profile(state, cfg, arg),
        "weather" if parts.len() == 1 => {
            commands::cmd_weather(state, cfg, &world.map.name, active_save, game_assets, game_time)
        }
        "weather" => state.push_output("Use weather to inspect or set_weather to override.".into()),
        "set_weather" => commands::cmd_set_weather(state, cfg, arg),
        "settings" if arg.is_empty() => sheet.select_settings(),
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
    "  torch_shadows|dungeon_shafts [on|off]",
    "  contact_shadows|light_shafts|scorch_marks [on|off]",
    "  auto_exposure|occlusion_culling [on|off]",
    "  sharpening|vignette|chromatic_aberration [0-1] - 0 = off",
    "  fog <start> <end> - Set fog range",
    "  dd <distance>    - Set draw distance",
    "  lighting <mode>  - basic, classic or modern",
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
    "  weather          - Show style and current outdoor forecast",
    "  set_weather clear|overcast|fog|auto",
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
                if !(taa || transmission || engine::needs_depth_prepass(&cfg)) {
                    camera.remove::<bevy::core_pipeline::prepass::DepthPrepass>();
                }
            }
        }
        if let Some(bloom) = engine::camera_bloom(&cfg) {
            camera.insert(bloom);
        } else {
            camera.remove::<bevy::post_process::bloom::Bloom>();
            if !cfg.auto_exposure {
                camera.remove::<bevy::camera::Hdr>();
            }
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
fn f1_opens_console_tab_and_options_works_without_the_console() {
    use crate::mm6::screens::welcome;
    use bevy::window::{CursorGrabMode, CursorOptions};
    let mut app = App::new();
    app.init_resource::<ConsoleState>()
        .init_resource::<GameConfig>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, toggle_console);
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
    assert!(welcome::is_open(app.world()), "F1 must open the shared panel");
    assert!(app.world().resource::<welcome::Advanced>().console_selected());
    assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    app.world_mut().resource_mut::<ConsoleState>().input = "weather".into();
    app.world_mut().resource_mut::<welcome::Advanced>().select_settings();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::F1);
    app.update();
    assert!(app.world().resource::<welcome::Advanced>().console_selected());
    assert_eq!(app.world().resource::<ConsoleState>().input, "weather");
    app.update();
    assert!(!welcome::is_open(app.world()));
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    app.update();
    assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
    app.world_mut().resource_mut::<GameConfig>().console = false;
    app.world_mut().resource_mut::<ConsoleState>().options_requested = true;
    app.update();
    assert!(!app.world().resource::<welcome::Advanced>().console_selected());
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

#[test]
fn command_history_restores_unfinished_input_and_queues_once() {
    let mut state = ConsoleState::default();
    state.input = " help ".into();
    state.submit();
    state.submit();
    assert_eq!(state.pending.take().as_deref(), Some("help"));
    assert_eq!(state.history, ["help"]);
    state.input = "weather".into();
    state.recall(true);
    assert_eq!(state.input, "help");
    state.recall(false);
    assert_eq!(state.input, "weather");
    commands::cmd_help(&mut state);
    assert_eq!(state.output.len(), HELP_TEXT.len());
}
