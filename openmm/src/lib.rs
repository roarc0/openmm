use bevy::prelude::{
    App, AppExtStates, ChildOf, ClearColor, Color, Commands, Component, Entity, Plugin, Query, States, With,
};
use game::rendering::engine::EngineConfigPlugin;

use assets::GameAssets;
use game::InGamePlugin;
use game::save::{ActiveSave, slots};
use prepare::loading::LoadingPlugin;
use system::config::GameConfig;

pub(crate) mod assets;
#[cfg(feature = "editor")]
pub(crate) mod editor;
pub(crate) mod game;
pub(crate) mod prepare;
mod preview;
pub(crate) mod screens;
pub(crate) mod system;

const APP_NAME: &str = "openmm";

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub(crate) enum GameState {
    #[default]
    Menu,
    Welcome,
    Loading,
    Game,
    #[cfg(feature = "editor")]
    Editor,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let cfg = GameConfig::load();
        if cfg.game != openmm_data::games::Game::Mm6 {
            app.insert_resource(cfg)
                .add_plugins((EngineConfigPlugin, preview::PreviewPlugin));
            return;
        }
        if std::env::var_os(openmm_data::ENV_OPENMM_PATH_MM6).is_none()
            && (cfg.path_mm6 != "./mm6" || std::path::Path::new("./mm6").is_dir())
        {
            unsafe {
                std::env::set_var(openmm_data::ENV_OPENMM_PATH_MM6, &cfg.path_mm6);
            }
        }
        let data = openmm_data::get_data_path();
        let game_assets = GameAssets::new(data.clone().into()).unwrap_or_else(|error| {
            panic!("Could not load Might and Magic VI data from {data} ({error}). Set path_mm6 in {} to the game installation folder containing data/.", cfg.config_path.display())
        });
        let game_fonts = screens::fonts::GameFonts::load(&game_assets);
        let active_save = if let Some(ref save_name) = cfg.save {
            let path = slots::slot_path(save_name);
            ActiveSave::from_file(path.clone())
                .unwrap_or_else(|e| panic!("failed to load save '{}': {e}", path.display()))
        } else {
            match ActiveSave::from_file(slots::slot_path("autosave")) {
                Ok(save) => save,
                Err(_) => ActiveSave::from_file(slots::new_game_template()).expect("failed to load new game template"),
            }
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
        app.add_plugins((LoadingPlugin, InGamePlugin, screens::runtime::ScreenRuntimePlugin));
    }
}

#[test]
fn map_cleanup_targets_only_the_highest_marked_ancestor() {
    use bevy::prelude::*;
    #[derive(Component)]
    struct Marked;
    let mut world = World::new();
    let outer = world.spawn_empty().id();
    let root = world.spawn((ChildOf(outer), Marked)).id();
    let branch = world.spawn(ChildOf(root)).id();
    world.spawn((ChildOf(branch), Marked));
    world.spawn((ChildOf(root), Marked));
    let mut query = world.query_filtered::<Entity, With<Marked>>();
    let mut parents = world.query::<&ChildOf>();
    let roots: Vec<_> = cleanup_roots(&query.query(&world), &parents.query(&world)).collect();
    assert_eq!(roots, [root]);
}

/// Despawning a parent recursively removes all its children, including
/// decorations carrying the same lifecycle marker as their map root.
fn cleanup_roots<'a, T: Component>(
    marked: &'a Query<Entity, With<T>>,
    parents: &'a Query<&ChildOf>,
) -> impl Iterator<Item = Entity> + 'a {
    marked.iter().filter(|&entity| {
        !parents
            .iter_ancestors::<ChildOf>(entity)
            .any(|ancestor| marked.contains(ancestor))
    })
}

pub fn despawn_all<T: Component>(to_despawn: Query<Entity, With<T>>, parents: Query<&ChildOf>, mut commands: Commands) {
    for entity in cleanup_roots(&to_despawn, &parents) {
        commands.entity(entity).despawn();
    }
}
