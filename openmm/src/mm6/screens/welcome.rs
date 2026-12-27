//! Advanced shares the active title or HUD camera. Only first launch needs a title backdrop.
use super::{fonts::GameFonts, ui_assets::UiAssets};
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

#[derive(Resource)]
pub(super) struct Advanced {
    draft: GameConfig,
    section: usize,
    search: String,
    focus: Option<usize>,
    textures: Option<panel::Textures>,
    error: Option<String>,
    pad: bool,
    focus_prompt: bool,
}

impl Advanced {
    pub(super) fn new(cfg: &GameConfig) -> Self {
        Self {
            draft: cfg.clone(),
            section: 1,
            search: String::new(),
            focus: None,
            textures: None,
            error: None,
            pad: false,
            focus_prompt: false,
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
    }

    fn preset(&mut self, profile: Profile, original: &GameConfig) {
        let c = &mut self.draft;
        if profile == Profile::Custom {
            // Restore the pre-preset appearance and controls. Leave independent changes alone.
            c.profile = profile;
            c.lighting = original.lighting.clone();
            c.weather = original.weather;
            c.shadows = original.shadows;
            c.visible_sun = original.visible_sun;
            c.fixed_sun = original.fixed_sun;
            c.bloom = original.bloom;
            c.flicker = original.flicker;
            c.mouse_look = original.mouse_look;
            c.always_run = original.always_run;
            c.crosshair = original.crosshair;
            c.always_strafe = original.always_strafe;
        } else {
            c.apply_profile(profile);
            c.mouse_look = profile == Profile::Modern;
            c.always_run = c.mouse_look;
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

pub(super) fn close(commands: &mut Commands) {
    commands.remove_resource::<Advanced>();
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
        advanced.preset(suggested, &cfg);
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
    pads: Query<&Gamepad>,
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
    match panel::draw(ctx, &mut advanced, &cfg, &pads, terminal) {
        panel::Outcome::Continue => return,
        panel::Outcome::Cancel => {}
        panel::Outcome::Save => {
            let aspect = advanced.draft.aspect_ratio.trim();
            if !aspect.is_empty()
                && !crate::mm6::game::rendering::viewport::parse_aspect_ratio(aspect)
                    .is_some_and(|ratio| ratio.is_finite() && ratio > 0.)
            {
                advanced.error = Some("Enter a valid aspect ratio, e.g. 16:9.".into());
                return;
            }
            if advanced.draft.path_mm6.trim().is_empty() {
                advanced.error = Some("The MM6 folder cannot be empty.".into());
                return;
            }
            if let Err(e) = cfg.save_choices(&advanced.draft) {
                warn!("Could not save Advanced preferences: {e}");
                advanced.error = Some("Could not save. Check the configuration file.".into());
                return;
            }
            let previous = std::mem::replace(&mut *cfg, advanced.draft.clone());
            if *state.get() == GameState::Game {
                commands.run_system_cached_with(super::debug::console::apply_preferences, previous);
            }
        }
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
fn presets_leave_independent_settings_and_cancel_leaves_original() {
    let cfg = GameConfig::default();
    let mut editor = Advanced::new(&cfg);
    editor.draft.debug = true;
    editor.preset(Profile::Classic, &cfg);
    assert!(!editor.draft.mouse_look && !editor.draft.always_run && !editor.draft.crosshair);
    editor.preset(Profile::Modern, &cfg);
    assert!(editor.draft.mouse_look && editor.draft.always_run);
    editor.preset(Profile::Custom, &cfg);
    assert_eq!(editor.draft.mouse_look, cfg.mouse_look);
    assert!(editor.draft.debug && !cfg.debug);
}
