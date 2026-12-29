//! Might and Magic VI gameplay, UI, editor and persistence.
use crate::{shared::engine::EngineConfigPlugin, system, system::config::GameConfig};
use assets::GameAssets;
use bevy::prelude::*;
use game::InGamePlugin;
use game::save::{ActiveSave, slots};
use prepare::loading::LoadingPlugin;

mod assets;
#[cfg(feature = "editor")]
mod editor;
mod game;
mod prepare;
mod screens;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
enum GameState {
    #[default]
    Menu,
    Welcome,
    Loading,
    Game,
    #[cfg(feature = "editor")]
    Editor,
}

pub(super) fn install(app: &mut App, cfg: GameConfig) {
    if std::env::var_os(openmm_data::ENV_OPENMM_PATH_MM6).is_none()
        && (cfg.path_mm6 != "./mm6" || std::path::Path::new("./mm6").is_dir())
    {
        unsafe {
            std::env::set_var(openmm_data::ENV_OPENMM_PATH_MM6, &cfg.path_mm6);
        }
    }
    let data = openmm_data::get_data_path();
    let startup_error = |app: &mut App, reason: &str| {
        eprintln!(
            "Could not load Might and Magic VI from {data} ({reason}).\n\
             Copy your installation into mm6 next to the executable (mm6/data/new.lod), \
             or set OPENMM_PATH_MM6 or path_mm6 in {} to the folder containing data/.",
            cfg.config_path.display()
        );
        app.set_runner(|_| AppExit::error());
    };
    let folder = std::path::Path::new(&data);
    for name in ["games.lod", "new.lod", "icons.lod", "bitmaps.lod", "sprites.lod"] {
        if !openmm_data::find_path_case_insensitive(folder, name).is_some_and(|path| path.is_file()) {
            return startup_error(app, &format!("missing {name}"));
        }
    }
    let game_assets = match GameAssets::new(data.clone().into()) {
        Ok(assets) => assets,
        Err(error) => return startup_error(app, &error.to_string()),
    };
    let game_fonts = screens::fonts::GameFonts::load(&game_assets);
    let active_save = if let Some(ref save_name) = cfg.save {
        let path = slots::slot_path(save_name);
        ActiveSave::from_file(path.clone()).map_err(|error| format!("cannot load {} ({error})", path.display()))
    } else {
        ActiveSave::from_file(slots::slot_path("autosave"))
            .or_else(|_| ActiveSave::from_file(slots::new_game_template()))
            .map_err(|error| format!("cannot load new.lod ({error})"))
    };
    let active_save = match active_save {
        Ok(save) => save,
        Err(error) => return startup_error(app, &error),
    };

    let editor_mode = cfg.editor;
    let initial_state = if editor_mode {
        #[cfg(feature = "editor")]
        {
            bevy::log::info!("starting dedicated editor mode (--editor)");
            GameState::Editor
        }
        #[cfg(not(feature = "editor"))]
        {
            bevy::log::warn!("--editor requires the 'editor' feature; starting normally");
            GameState::Menu
        }
    } else if cfg.map.is_some() || cfg.save.is_some() {
        #[cfg(feature = "editor")]
        bevy::log::info!("starting game mode (editor is isolated; use --editor for screen editor)");
        GameState::Loading
    } else if cfg.welcome.is_some() {
        GameState::Welcome
    } else {
        #[cfg(feature = "editor")]
        bevy::log::info!("starting game mode (editor is isolated; use --editor for screen editor)");
        GameState::Menu
    };

    app.insert_resource(ClearColor(Color::BLACK))
        .insert_resource(cfg)
        .insert_resource(game_assets)
        .insert_resource(game_fonts)
        .insert_resource(active_save)
        .init_resource::<screens::ui_assets::UiAssets>()
        .add_plugins(EngineConfigPlugin);

    // Insert state only after EngineConfigPlugin, which installs
    // DefaultPlugins (including the state transition schedule).
    // This must still happen before EditorPlugin is added so egui's first
    // pass sees a valid GameState when starting directly in editor mode.
    app.insert_state(initial_state);

    // Editor mode is fully isolated from gameplay runtime: only editor
    // systems/plugins are loaded when explicitly started with --editor.
    #[cfg(feature = "editor")]
    if editor_mode {
        app.add_plugins(editor::EditorPlugin);
        return;
    }

    // Game-only plugins — never loaded in dedicated editor mode.
    app.insert_resource(game::save::write::autosave::Autosaves(slots::local_saves_dir()));
    app.add_plugins((LoadingPlugin, InGamePlugin, screens::runtime::ScreenRuntimePlugin));
}
