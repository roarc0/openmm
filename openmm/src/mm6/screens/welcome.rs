//! Advanced shares the active title or HUD camera. Only first launch needs a title backdrop.
use super::{fonts::GameFonts, ui_assets::UiAssets};
use crate::mm6::game::controls::Action;
use crate::mm6::{
    GameState,
    assets::GameAssets,
    system::config::{GameConfig, Profile},
};
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext, egui};
mod art;
mod panel;
mod settings;
pub(super) use art::menu_button;

/// Quiet period before an edit is written to the configuration file, so dragging
/// a value or typing a path does not rewrite the file every frame.
const PERSIST_DELAY: f64 = 0.75;
const SAVE_ERROR: &str = "Could not save. Check the configuration file.";

#[derive(Resource)]
pub(super) struct Advanced {
    draft: GameConfig,
    /// Preferences as last written. Only differences from it reach the file.
    saved: GameConfig,
    /// Real time of the last unsaved edit.
    changed_at: Option<f64>,
    section: usize,
    search: String,
    focus: Option<usize>,
    textures: Option<panel::Textures>,
    error: Option<String>,
    pad: bool,
    focus_prompt: bool,
    /// A preset or Reset waiting for confirmation.
    confirming: Option<Choice>,
    pub(super) capture: Option<Action>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Choice {
    Preset(Profile),
    Reset,
}

impl Advanced {
    pub(super) fn new(cfg: &GameConfig) -> Self {
        Self {
            draft: cfg.clone(),
            saved: cfg.clone(),
            changed_at: None,
            section: 1,
            search: String::new(),
            focus: None,
            textures: None,
            error: None,
            pad: false,
            focus_prompt: false,
            confirming: None,
            capture: None,
        }
    }
    pub(super) fn console_selected(&self) -> bool {
        self.section == settings::SECTIONS.len()
    }

    pub(super) fn select_console(&mut self) {
        self.section = settings::SECTIONS.len();
        self.focus_prompt = true;
        self.focus = None;
        self.search.clear();
    }

    pub(super) fn select_settings(&mut self) {
        self.section = 1;
        self.focus = None;
        self.search.clear();
    }

    pub(super) fn sync_command(&mut self, before: &GameConfig, live: &GameConfig) {
        settings::sync_command(&mut self.draft, before, live);
        settings::sync_command(&mut self.saved, before, live);
    }

    /// Copy a valid draft into the live configuration. Returns the previous
    /// configuration when something changed so runtime toggles can follow.
    fn apply(&mut self, live: &mut GameConfig, now: f64) -> Option<GameConfig> {
        if settings::same(&self.draft, live) {
            // Reverting an invalid entry clears its message. A failed write stays visible.
            if self.error.as_deref() != Some(SAVE_ERROR) {
                self.error = None;
            }
            return None;
        }
        let aspect = self.draft.aspect_ratio.trim();
        if !aspect.is_empty()
            && !crate::mm6::game::rendering::viewport::parse_aspect_ratio(aspect)
                .is_some_and(|ratio| ratio.is_finite() && ratio > 0.)
        {
            self.error = Some("Enter a valid aspect ratio, e.g. 16:9.".into());
            return None;
        }
        if self.draft.path_mm6.trim().is_empty() {
            self.error = Some("The MM6 folder cannot be empty.".into());
            return None;
        }
        self.error = None;
        self.changed_at = Some(now);
        Some(std::mem::replace(live, self.draft.clone()))
    }

    /// Write applied edits once they have settled, or right away with `force`.
    fn persist(&mut self, live: &mut GameConfig, now: f64, force: bool) {
        let Some(at) = self.changed_at else { return };
        if !force && now - at < PERSIST_DELAY {
            return;
        }
        self.changed_at = None;
        // Applied edits only. An invalid draft waits until it validates.
        let mut applied = live.clone();
        match self.saved.save_choices(&mut applied) {
            Ok(()) => {
                live.custom_profile = applied.custom_profile.clone();
                self.draft.custom_profile = applied.custom_profile.clone();
                self.saved = applied;
            }
            Err(e) => {
                warn!("Could not save Advanced preferences: {e}");
                self.error = Some(SAVE_ERROR.into());
            }
        }
    }

    /// Restore defaults for the options on this sheet. The next apply writes them.
    fn reset(&mut self) {
        settings::reset(&mut self.draft);
    }

    /// Custom keeps every value, so only the presets and Reset ask first.
    fn choose(&mut self, choice: Choice) {
        if choice == Choice::Preset(Profile::Custom) {
            self.commit(choice);
        } else {
            self.confirming = Some(choice);
        }
    }

    fn commit(&mut self, choice: Choice) {
        self.confirming = None;
        match choice {
            Choice::Preset(profile) => self.preset(profile),
            Choice::Reset => self.reset(),
        }
    }

    fn preset(&mut self, profile: Profile) {
        let c = &mut self.draft;
        if profile == Profile::Custom {
            if c.profile != Profile::Custom {
                c.select_custom();
            }
        } else {
            c.apply_profile(profile);
            c.mouse_look = profile == Profile::Modern;
            c.always_run = true;
            c.crosshair = c.mouse_look;
            c.always_strafe = false;
        }
    }
}

pub(super) fn is_open(world: &World) -> bool {
    world.contains_resource::<Advanced>()
}

pub(super) fn register(app: &mut App) {
    if !app.is_plugin_added::<EguiPlugin>() {
        app.add_plugins(EguiPlugin::default());
    }
    // Explicit contexts keep egui off the player camera, including with the inspector enabled.
    app.world_mut()
        .resource_mut::<EguiGlobalSettings>()
        .auto_create_primary_context = false;
    app.add_systems(OnExit(GameState::Game), |mut commands: Commands| close(&mut commands))
        .add_systems(OnEnter(GameState::Welcome), first_launch)
        .add_systems(EguiPrimaryContextPass, show.run_if(is_open));
}

/// Write any applied edit still waiting for its quiet period, then close.
pub(super) fn close(commands: &mut Commands) {
    commands.run_system_cached(
        |mut commands: Commands, advanced: Option<ResMut<Advanced>>, cfg: Option<ResMut<GameConfig>>| {
            if let (Some(mut advanced), Some(mut cfg)) = (advanced, cfg) {
                advanced.persist(&mut cfg, 0., true);
            }
            commands.remove_resource::<Advanced>();
        },
    );
}

pub(super) fn open(commands: &mut Commands) {
    commands.run_system_cached(|mut commands: Commands, cfg: Res<GameConfig>| {
        commands.insert_resource(Advanced::new(&cfg));
    });
}

fn first_launch(
    mut commands: Commands,
    mut cfg: ResMut<GameConfig>,
    assets: Res<GameAssets>,
    mut ui: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
) {
    let suggested = cfg.welcome.take().unwrap_or(cfg.profile);
    let mut advanced = Advanced::new(&cfg);
    if suggested != cfg.profile {
        advanced.preset(suggested);
    }
    commands.insert_resource(advanced);
    commands.spawn((Camera2d, PrimaryEguiContext, DespawnOnExit(GameState::Welcome)));
    if let Some(title) = ui.get_or_load("Title.pcx", &assets, &mut images, &cfg) {
        commands.spawn((
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            super::elements::screen_image(Some(title)),
            DespawnOnExit(GameState::Welcome),
        ));
    }
}

fn show(
    mut contexts: EguiContexts,
    mut advanced: ResMut<Advanced>,
    mut cfg: ResMut<GameConfig>,
    mut commands: Commands,
    (state, mut next): (Res<State<GameState>>, ResMut<NextState<GameState>>),
    keys: Res<ButtonInput<KeyCode>>,
    (pads, time): (Query<&Gamepad>, Res<Time<Real>>),
    (mut console, diagnostics): (
        ResMut<super::debug::console::ConsoleState>,
        Res<bevy::diagnostic::DiagnosticsStore>,
    ),
    (assets, fonts): (Res<GameAssets>, Res<GameFonts>),
) {
    let Ok(ctx) = contexts.ctx_mut() else { return };
    advanced
        .textures
        .get_or_insert_with(|| panel::Textures::new(ctx, &assets, &fonts));
    let pads = if ctx.current_pass_index() == 0 && !advanced.is_added() {
        pads.iter().collect::<Vec<_>>()
    } else {
        vec![]
    };
    let terminal = (*state.get() == GameState::Game && cfg.console).then(|| (&mut *console, &*diagnostics));
    let outcome = if let Some(action) = advanced.capture {
        panel::capture(ctx, &mut advanced, action, &keys, &pads);
        panel::Outcome::Continue
    } else {
        panel::draw(ctx, &mut advanced, &pads, terminal)
    };
    // Apply every edit at once. Only a real change marks the configuration as
    // changed, so scene sync does not rerun on idle frames.
    let now = time.elapsed_secs_f64();
    if let Some(previous) = advanced.apply(cfg.bypass_change_detection(), now) {
        cfg.set_changed();
        if *state.get() == GameState::Game {
            commands.run_system_cached_with(super::debug::console::apply_preferences, previous);
        }
    }
    advanced.persist(cfg.bypass_change_detection(), now, false);
    if matches!(outcome, panel::Outcome::Continue) {
        return;
    }
    close(&mut commands);
    if *state.get() == GameState::Welcome {
        next.set(GameState::Menu);
    }
}

#[test]
fn advanced_keeps_the_existing_menu_camera() {
    let mut app = App::new();
    app.init_resource::<NextState<GameState>>()
        .init_resource::<GameConfig>();
    let camera = app.world_mut().spawn(Camera2d).id();
    open(&mut app.world_mut().commands());
    app.world_mut().flush();
    assert!(matches!(
        app.world().resource::<NextState<GameState>>(),
        NextState::Unchanged
    ));
    assert!(is_open(app.world()));
    let w = app.world_mut();
    assert_eq!(w.query_filtered::<Entity, With<Camera2d>>().single(w).unwrap(), camera);
}

#[test]
fn presets_and_reset_wait_for_confirmation() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    let mut editor = Advanced::new(&cfg);
    for choice in [Choice::Preset(Profile::Classic), Choice::Reset] {
        editor.choose(choice);
        assert_eq!(
            (editor.confirming, editor.draft.profile),
            (Some(choice), Profile::Modern)
        );
        editor.confirming = None;
    }
    editor.choose(Choice::Reset);
    editor.commit(Choice::Reset);
    assert_eq!((editor.confirming, editor.draft.profile), (None, Profile::Modern));
    // Custom keeps every value, so it applies at once.
    editor.choose(Choice::Preset(Profile::Custom));
    assert_eq!((editor.confirming, editor.draft.profile), (None, Profile::Custom));
}

#[test]
fn presets_leave_independent_settings_and_draft_leaves_original() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Classic);
    cfg.mouse_look = false;
    let mut editor = Advanced::new(&cfg);
    editor.draft.debug = true;
    editor.draft.always_run = false;
    editor.preset(Profile::Classic);
    assert_eq!(editor.draft.input.profile, Profile::Classic);
    assert!(!editor.draft.mouse_look && editor.draft.always_run && !editor.draft.crosshair);
    editor.preset(Profile::Modern);
    assert_eq!(editor.draft.input.profile, Profile::Modern);
    assert!(editor.draft.mouse_look && editor.draft.always_run);
    editor.preset(Profile::Custom);
    assert!(editor.draft.mouse_look && editor.draft.shadows);
    assert!(!cfg.mouse_look && !cfg.shadows);
    assert!(editor.draft.debug && !cfg.debug);
}

#[cfg(test)]
fn temp_config(name: &str, input: &str) -> GameConfig {
    let path = std::env::temp_dir().join(format!("openmm-{name}-{}.toml", std::process::id()));
    std::fs::write(&path, input).unwrap();
    GameConfig {
        config_path: path,
        ..default()
    }
}

#[test]
fn edits_apply_at_once_and_persist_after_a_quiet_period() {
    let mut live = temp_config("autosave", "fps_cap = 60\n");
    let path = live.config_path.clone();
    let mut sheet = Advanced::new(&live);
    // Negative control: nothing changed, nothing applied or written.
    assert!(sheet.apply(&mut live, 0.).is_none());
    sheet.persist(&mut live, 10., false);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "fps_cap = 60\n");

    sheet.draft.fps_cap = 144;
    let previous = sheet.apply(&mut live, 1.).expect("edit applies without a Save step");
    assert_eq!((previous.fps_cap, live.fps_cap), (60, 144));
    sheet.persist(&mut live, 1.2, false);
    assert!(!std::fs::read_to_string(&path).unwrap().contains("144"), "debounced");
    sheet.persist(&mut live, 1. + PERSIST_DELAY, false);
    assert!(std::fs::read_to_string(&path).unwrap().contains("fps_cap = 144"));

    // An invalid draft stays out of the live config and the file.
    sheet.draft.aspect_ratio = "16:".into();
    assert!(sheet.apply(&mut live, 2.).is_none());
    assert!(sheet.error.is_some() && live.aspect_ratio.is_empty());
    sheet.draft.aspect_ratio = "16:9".into();
    sheet.draft.crosshair = !live.crosshair;
    assert!(sheet.apply(&mut live, 3.).is_some() && sheet.error.is_none());
    assert_eq!(live.aspect_ratio, "16:9");
    // Closing writes an edit that is still inside its quiet period.
    sheet.persist(&mut live, 3., true);
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(file.contains("aspect_ratio = \"16:9\"") && file.contains("crosshair"));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn reset_applies_and_persists_defaults_but_keeps_the_game_folder() {
    let mut live = temp_config(
        "reset",
        "fps_cap = 144\nactor_shadows = true\npath_mm6 = '/games/mm6'\n",
    );
    let path = live.config_path.clone();
    live.fps_cap = 144;
    live.actor_shadows = true;
    live.path_mm6 = "/games/mm6".into();
    let mut sheet = Advanced::new(&live);
    sheet.reset();
    assert!(sheet.apply(&mut live, 0.).is_some());
    let defaults = GameConfig::default();
    assert_eq!(live.fps_cap, defaults.fps_cap);
    assert_eq!(live.actor_shadows, defaults.actor_shadows);
    assert_eq!(live.path_mm6, "/games/mm6");
    sheet.persist(&mut live, PERSIST_DELAY, false);
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(file.contains(&format!("fps_cap = {}", defaults.fps_cap)), "{file}");
    assert!(
        file.contains("actor_shadows = false") && file.contains("/games/mm6"),
        "{file}"
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn sheet_offers_reset_and_done_but_no_save() {
    fn texts(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| texts(s, out)),
            _ => {}
        }
    }
    let ctx = egui::Context::default();
    let mut sheet = Advanced::new(&GameConfig::default());
    sheet.textures = Some(panel::Textures::empty());
    for size in [egui::vec2(640., 480.), egui::vec2(1920., 1080.)] {
        let mut labels = vec![];
        // The first passes size the area before it paints.
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..default()
            };
            let mut output = ctx.run_ui(input, |_| {
                panel::draw(&ctx, &mut sheet, &[], None);
            });
            output.textures_delta.clear();
            labels.clear();
            for clipped in &output.shapes {
                texts(&clipped.shape, &mut labels);
            }
        }
        assert!(
            labels.iter().any(|t| t == "Reset") && labels.iter().any(|t| t == "Done"),
            "{labels:?}"
        );
        assert!(labels.iter().any(|t| t == "Input profile"), "{labels:?}");
        assert!(labels.iter().any(|t| t == "Mouse look"), "{labels:?}");
        assert!(!labels.iter().any(|t| t == "Save" || t == "Cancel"), "{labels:?}");
    }
}

#[test]
fn capture_moves_a_button_and_escape_keeps_the_current_key() {
    let mut sheet = Advanced::new(&GameConfig::default());
    sheet.draft.input.select(Profile::Modern);
    sheet.draft.input.select(Profile::Custom);
    let ctx = egui::Context::default();
    let mut pad = Gamepad::default();
    pad.digital_mut().press(GamepadButton::West);
    sheet.capture = Some(Action::Attack);
    panel::capture(&ctx, &mut sheet, Action::Attack, &default(), &[&pad]);
    assert!(sheet.capture.is_none());
    assert_eq!(sheet.draft.input.buttons(Action::Attack), &[GamepadButton::West]);
    assert!(sheet.draft.input.buttons(Action::Search).is_empty());
    assert_eq!(sheet.draft.input.keys(Action::Attack), &[KeyCode::KeyQ]);

    let mut keys = ButtonInput::default();
    keys.press(KeyCode::Escape);
    sheet.capture = Some(Action::Attack);
    panel::capture(&ctx, &mut sheet, Action::Attack, &keys, &[]);
    assert_eq!(sheet.draft.input.keys(Action::Attack), &[KeyCode::KeyQ]);
    assert!(sheet.capture.is_none());
}
