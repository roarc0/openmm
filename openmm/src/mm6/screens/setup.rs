//! Screen lifecycle: setup, teardown, show/hide/load, and preloading.

use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};

use super::runtime::{ScreenActions, ScreenLayer, ScreenLayers};
use super::ui_assets::UiAssets;
use super::{Screen, ScreenElement, ScreenKind, load_screen};
use crate::mm6::assets::GameAssets;
use crate::mm6::game::actors::DefeatPhase;
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::ui;
use crate::system::config::GameConfig;

use super::elements::{spawn_runtime_element, spawn_screen_crosshair, spawn_screen_music};

#[derive(Resource)]
pub(super) struct ReturnToMenu(pub &'static str);

pub(super) fn startup_screen(skip_logo: bool, skip_intro: bool) -> &'static str {
    match (skip_logo, skip_intro) {
        (false, _) => "3dologo",
        (true, false) => "mm6Intro",
        (true, true) => "menu",
    }
}

/// 457B93 reads "Ran once" into bit 0x4000, checked by 430249.
/// 4534DF sets it after startup. Reaching the menu unlocks interruption
/// on subsequent launches, including after an explicit skip.
fn apply_startup_history(screen: &mut Screen, marker: &std::path::Path) {
    match screen.id.as_str() {
        "menu" => {
            if let Err(e) = std::fs::File::create_new(marker)
                && e.kind() != std::io::ErrorKind::AlreadyExists
            {
                warn!("Could not record completed startup at {}: {e}", marker.display());
            }
        }
        "3dologo" | "jvc" | "mm6Intro" if !marker.is_file() => {
            for element in &mut screen.elements {
                if let ScreenElement::Video(video) = element {
                    video.skippable = false;
                }
            }
        }
        _ => {}
    }
}

#[test]
fn only_reaching_menu_unlocks_startup_skips() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    let load = |id| super::loader::load_screen_in(&dir, id).unwrap();
    let path = std::env::temp_dir().join(format!(
        "openmm-{}-{}.ran-once",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    for seen in [false, true] {
        for id in ["3dologo", "jvc", "mm6Intro", "ending_dome"] {
            let mut screen = load(id);
            apply_startup_history(&mut screen, &path);
            assert_eq!(
                screen.elements[0].as_video().unwrap().skippable,
                seen || id == "ending_dome"
            );
        }
        assert_eq!(path.exists(), seen);
        apply_startup_history(&mut load("menu"), &path);
    }
    std::fs::remove_file(path).unwrap();
}

/// Menu state: spawn Camera2d + load "menu" screen.
pub(super) fn menu_screen_setup(
    destination: Option<Res<ReturnToMenu>>,
    mut commands: Commands,
    cfg: Res<GameConfig>,
    game_assets: Res<GameAssets>,
    mut ui_assets: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut layers: ResMut<ScreenLayers>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    commands.spawn((
        Camera2d,
        bevy_egui::PrimaryEguiContext,
        ScreenLayer("__camera__".into()),
    ));

    let start = destination.map_or_else(|| startup_screen(cfg.skip_logo, cfg.skip_intro), |screen| screen.0);
    commands.remove_resource::<ReturnToMenu>();
    show_screen(
        start,
        &mut commands,
        &mut layers,
        &mut ui_assets,
        &game_assets,
        &mut images,
        &mut audio_sources,
        &cfg,
        &mut cursor_query,
        &mut actions,
    );
}

/// Only carry pixels from the HUD and passage film across a map change.
/// The new scene must not inherit clickable buttons or live video playback.
#[derive(Resource)]
pub(super) struct MapOverlay(Vec<(Node, ImageNode, ZIndex)>);

// Cropped map pixels live under a clip node. Never capture just their floating arrow.
type OverlayRoots = (Without<ChildOf>, Without<super::bindings::ArrowBinding>);

pub(super) fn capture_map_overlay(
    mut commands: Commands,
    request: Option<Res<crate::mm6::prepare::loading::LoadRequest>>,
    phase: Option<Res<DefeatPhase>>,
    nodes: Query<(&ScreenLayer, &Node, &ImageNode, &ZIndex, &Visibility), OverlayRoots>,
) {
    // MM6 0x453FA4 selects the full loading screen on defeat, even though
    // the respawn destination is an explicit map request.
    if request.is_none() || phase.as_deref() == Some(&DefeatPhase::Returning) {
        return;
    }
    let frame = nodes
        .iter()
        .filter(|(layer, node, _, _, vis)| {
            matches!(layer.0.as_str(), "ingame" | "transition")
                && node.display != Display::None
                && **vis != Visibility::Hidden
        })
        .map(|(_, node, image, z, _)| (node.clone(), image.clone(), *z))
        .collect();
    commands.insert_resource(MapOverlay(frame));
}

/// Session starts and defeat use the full animation. Travel has its own progress bar.
pub(super) fn loading_screen_setup(
    overlay: Option<ResMut<MapOverlay>>,
    mut commands: Commands,
    cfg: Res<GameConfig>,
    game_assets: Res<GameAssets>,
    mut ui_assets: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut layers: ResMut<ScreenLayers>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    commands.spawn((Camera2d, ScreenLayer("__camera__".into())));

    let screen = if let Some(mut overlay) = overlay {
        for (node, image, z) in overlay.0.drain(..) {
            commands.spawn((node, image, z, ScreenLayer("map_loading".into())));
        }
        commands.remove_resource::<MapOverlay>();
        "map_loading"
    } else {
        "loading"
    };
    show_screen(
        screen,
        &mut commands,
        &mut layers,
        &mut ui_assets,
        &game_assets,
        &mut images,
        &mut audio_sources,
        &cfg,
        &mut cursor_query,
        &mut actions,
    );
    if let Some(last) = layers
        .screens
        .get(screen)
        .into_iter()
        .flat_map(|screen| &screen.elements)
        .filter_map(|e| e.as_image()?.progress.map(|track| track.last))
        .max()
    {
        commands.insert_resource(crate::mm6::prepare::loading::LoadingTimeline::new(last));
    }
}

/// Game state: spawn UI camera + load "ingame" screen as HUD overlay.
pub(super) fn game_screen_setup(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    game_assets: Res<GameAssets>,
    mut ui_assets: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut layers: ResMut<ScreenLayers>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    ui_assets.modern_hud = cfg.use_modern_hud();
    // UI camera renders on top of the 3D scene (order=1, no clear).
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        bevy_egui::PrimaryEguiContext,
        bevy::ui::IsDefaultUiCamera,
        ScreenLayer("__camera__".into()),
    ));

    show_screen(
        "ingame",
        &mut commands,
        &mut layers,
        &mut ui_assets,
        &game_assets,
        &mut images,
        &mut audio_sources,
        &cfg,
        &mut cursor_query,
        &mut actions,
    );
}

pub(super) fn screen_teardown(
    mut commands: Commands,
    entities: Query<Entity, With<ScreenLayer>>,
    mut layers: ResMut<ScreenLayers>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    layers.screens.clear();
    layers.order.clear();
}

// ── Show / Hide / Load ──────────────────────────────────────────────────────

pub(super) fn show_screen(
    screen_id: &str,
    commands: &mut Commands,
    layers: &mut ScreenLayers,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    audio_sources: &mut Assets<AudioSource>,
    cfg: &GameConfig,
    cursor_query: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    actions: &mut Option<MessageWriter<ScreenActions>>,
) {
    if layers.screens.contains_key(screen_id) {
        warn!("ShowScreen: '{}' already visible", screen_id);
        return;
    }

    let mut screen = match load_screen(screen_id) {
        Ok(s) => s,
        Err(e) => {
            error!("ShowScreen: failed to load '{}': {}", screen_id, e);
            return;
        }
    };

    if ui_assets.modern_hud {
        super::modern_hud::arrange(&mut screen);
    }
    if let Some(marker) = &cfg.startup_marker {
        apply_startup_history(&mut screen, marker);
    }

    info!("ShowScreen: '{}' ({} elements)", screen.id, screen.elements.len());

    if !screen.sound.is_empty() {
        spawn_screen_music(commands, audio_sources, &screen.sound, screen_id, cfg, game_assets);
    }

    spawn_layer(&screen, commands, ui_assets, game_assets, images, audio_sources, cfg);

    // Queue on_load actions if present.
    if !screen.on_load.is_empty() {
        actions.try_write(ScreenActions {
            actions: screen.on_load.clone(),
        });
    }

    // Preload assets for screens reachable from this one.
    preload_next_screens(&screen, game_assets);

    let is_modal = screen.kind == ScreenKind::Modal;
    layers.screens.insert(screen_id.to_string(), screen);
    layers.order.push(screen_id.to_string());

    // Any modal overlay should free the cursor while it is visible.
    if is_modal {
        ui::grab_cursor(cursor_query, false);
    }
}

/// Spawn just the visual tree. Replacing a HUD layout must not replay
/// activation actions, change cursor capture or move it above a modal.
pub(super) fn spawn_layer(
    screen: &Screen,
    commands: &mut Commands,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    audio_sources: &mut Assets<AudioSource>,
    cfg: &GameConfig,
) {
    let screen_id = screen.id.as_str();
    let layer_tag = ScreenLayer(screen_id.to_string());
    // A standalone cinematic covers the HUD, including its letterbox area.
    if screen.kind == ScreenKind::Modal
        && let [ScreenElement::Video(video)] = screen.elements.as_slice()
    {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(Color::BLACK),
            ZIndex(video.z.saturating_sub(1)),
            layer_tag.clone(),
        ));
    }
    for (i, elem) in screen.elements.iter().enumerate() {
        spawn_runtime_element(
            commands,
            ui_assets,
            game_assets,
            images,
            cfg,
            elem,
            i,
            screen_id,
            &layer_tag,
            audio_sources,
        );
    }

    // Spawn crosshair for the ingame screen.
    if screen_id == "ingame" {
        spawn_screen_crosshair(commands, &layer_tag);
        commands.spawn((
            super::inventory::RewardCursor::default(),
            ImageNode::default(),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            Visibility::Hidden,
            bevy::ui::FocusPolicy::Pass,
            GlobalZIndex(1200),
            layer_tag.clone(),
        ));
        super::hud_effects::spawn(commands, &layer_tag, ui_assets, game_assets, images, cfg);
    }
}

pub(super) fn hide_screen(
    screen_id: &str,
    commands: &mut Commands,
    layers: &mut ScreenLayers,
    entities: &Query<(Entity, &ScreenLayer, Has<crate::mm6::game::sound::music::MusicVolume>)>,
    cursor_query: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    ui_mode: Option<ui::UiMode>,
    actions: &mut Option<MessageWriter<ScreenActions>>,
) {
    let Some(screen) = layers.screens.remove(screen_id) else {
        warn!("HideScreen: '{}' not visible", screen_id);
        return;
    };
    layers.order.retain(|id| id != screen_id);

    if !screen.on_close.is_empty()
        && let Some(writer) = actions
    {
        writer.write(ScreenActions {
            actions: screen.on_close,
        });
    }

    info!("HideScreen: '{}'", screen_id);
    for (entity, layer, _) in entities.iter() {
        if layer.0 == screen_id {
            commands.entity(entity).despawn();
        }
    }

    // Restore gameplay cursor capture only when returning to World mode and
    // closing the last modal in-game.
    let in_game_hud_visible = layers.screens.contains_key("ingame");
    let any_modal_visible = layers.screens.values().any(|s| s.kind == ScreenKind::Modal);
    if in_game_hud_visible && !any_modal_visible && ui_mode == Some(ui::UiMode::World) {
        ui::grab_cursor(cursor_query, true);
    }
}

pub(super) fn load_screen_replace_all(
    screen_id: &str,
    commands: &mut Commands,
    layers: &mut ScreenLayers,
    entities: &Query<(Entity, &ScreenLayer, Has<crate::mm6::game::sound::music::MusicVolume>)>,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    audio_sources: &mut Assets<AudioSource>,
    cfg: &GameConfig,
    cursor_query: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    actions: &mut Option<MessageWriter<ScreenActions>>,
) {
    // The story music continues through character creation. The voice belongs
    // to the scroll itself and stops when the scroll is removed.
    for (entity, layer, music) in entities.iter() {
        if music && layer.0 == "segue" && screen_id == "makeme" {
            commands.entity(entity).insert(ScreenLayer(screen_id.to_owned()));
        } else if layer.0 != "__camera__" {
            commands.entity(entity).despawn();
        }
    }
    layers.screens.clear();
    layers.order.clear();

    show_screen(
        screen_id,
        commands,
        layers,
        ui_assets,
        game_assets,
        images,
        audio_sources,
        cfg,
        cursor_query,
        actions,
    );
}

// ── Preloading ──────────────────────────────────────────────────────────────

/// Scan a screen's actions for `LoadScreen("x")` references and eagerly cache
/// the target screen's decoded audio and music in the `MediaCache`.
///
/// Raw video bytes are served by `GameAssets` (VID archives loaded at startup).
/// Only loads assets not already present in the cache; safe to call repeatedly.
pub(super) fn preload_next_screens(screen: &Screen, game_assets: &GameAssets) {
    let mut next_ids: Vec<String> = Vec::new();

    // Collect LoadScreen targets from all action lists in this screen.
    let mut collect = |actions: &[String]| {
        for a in actions {
            if let Some(id) = super::scripting::parse_string_arg(a.trim(), "LoadScreen") {
                next_ids.push(id.to_string());
            }
        }
    };

    // on_load actions.
    collect(&screen.on_load);

    // Element-level actions.
    for elem in &screen.elements {
        match elem {
            ScreenElement::Video(vid) => collect(&vid.on_end),
            ScreenElement::Image(img) => {
                collect(&img.on_click);
                collect(&img.on_hover);
            }
            ScreenElement::Text(_) => {}
        }
    }

    // Keyboard shortcut actions.
    for actions in screen.keys.values() {
        collect(actions);
    }

    // Deduplicate.
    next_ids.sort();
    next_ids.dedup();

    // Preload each target screen's assets.
    for next_id in &next_ids {
        // Parse the screen RON (fast).
        if let Ok(next_screen) = load_screen(next_id) {
            // Pre-decode audio for upcoming videos.
            for elem in &next_screen.elements {
                if let ScreenElement::Video(vid) = elem {
                    game_assets.preload_smk_audio(&vid.video);
                }
            }

            // Preload upcoming music.
            if !next_screen.sound.is_empty() {
                game_assets.preload_music(next_screen.sound.id());
            }
        }
    }
}

#[test]
fn map_loading_captures_only_the_visible_panel_when_leaving_game() {
    use crate::mm6::GameState;
    let mut app = App::new();
    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<GameState>()
        .init_resource::<ScreenLayers>()
        .add_systems(
            OnExit(GameState::Game),
            (
                capture_map_overlay.run_if(in_state(GameState::Loading)),
                screen_teardown,
            )
                .chain(),
        );
    let switch = |app: &mut App, state| {
        app.world_mut().resource_mut::<NextState<GameState>>().set(state);
        app.update();
    };
    switch(&mut app, GameState::Loading);
    assert!(!app.world().contains_resource::<MapOverlay>());
    switch(&mut app, GameState::Game);
    switch(&mut app, GameState::Loading);
    assert!(!app.world().contains_resource::<MapOverlay>());
    switch(&mut app, GameState::Game);
    app.insert_resource(crate::mm6::prepare::loading::LoadRequest {
        map_name: openmm_data::utils::MapName::try_from("d02.blv").unwrap(),
        spawn_position: None,
        spawn_yaw: None,
    });
    for (layer, vis) in [
        ("transition", Visibility::Inherited),
        ("playing", Visibility::Inherited),
        ("ingame", Visibility::Hidden),
    ] {
        app.world_mut().spawn((
            ScreenLayer(layer.into()),
            Node::default(),
            ImageNode::default(),
            ZIndex(30),
            vis,
        ));
    }
    switch(&mut app, GameState::Loading);
    assert_eq!(app.world().resource::<MapOverlay>().0.len(), 1);

    app.world_mut().remove_resource::<MapOverlay>();
    switch(&mut app, GameState::Game);
    app.insert_resource(DefeatPhase::Returning);
    switch(&mut app, GameState::Loading);
    assert!(
        !app.world().contains_resource::<MapOverlay>(),
        "defeat needs full loading artwork"
    );
}
