//! Game UI overlay lifecycle — manages screen layers that open/close on top of ingame.
//!
//! Each `UiMode` variant maps to a screen .ron file. When the mode changes,
//! the previous overlay is hidden and the new one shown. `UiMode::World`
//! means no overlay — just the ingame HUD.
//!
//! This is the single bridge between game state (UiMode) and the screen
//! system (ShowScreen/HideScreen). Individual overlay modules (npc_dialogue,
//! building, inventory, etc.) handle mode-specific logic like portrait
//! swapping or dynamic text, but this module owns the screen lifecycle.

use bevy::prelude::*;

use crate::game::optional::OptionalWrite;
use crate::screens::runtime::ScreenActions;

use super::{UiMode, UiState};

/// Maps a UiMode to its overlay screen .ron id.
///
/// The base `ingame` screen is always visible (borders, frame).
/// This returns the *middle layer* screen that swaps on top of it:
/// - World → "playing" (buttons, food/gold labels, gameplay HUD)
/// - NpcDialogue → "npc_speak" (panel, portrait, dialogue text)
/// - Other modes → their respective screen .ron
pub(crate) fn screen_for_mode(mode: UiMode) -> &'static str {
    match mode {
        UiMode::World => "playing",
        UiMode::NpcDialogue => "npc_speak",
        UiMode::Building => "building",
        UiMode::EventPrompt => "event_prompt",
        UiMode::Chest => "chest",
        UiMode::Inventory | UiMode::Stats => "chdetails",
        UiMode::Rest => "ingame_menu_rest",
        UiMode::Map => "ingame_menu_map",
        UiMode::TurnBattle => "turnbattle",
        UiMode::Defeat => "party_defeat",
    }
}

/// Tracks which overlay screen is currently shown.
/// Starts empty — first sync will show "playing".
#[derive(Resource, Default)]
pub struct ActiveOverlay(Option<(String, UiMode)>);

pub struct OverlayPlugin;

impl Plugin for OverlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveOverlay>()
            // Screen teardown also removes the HUD. Recreate it after map changes.
            .add_systems(
                OnExit(crate::GameState::Game),
                |mut commands: Commands, mut overlay: ResMut<ActiveOverlay>, mut ui: ResMut<UiState>| {
                    overlay.0 = None;
                    ui.mode = UiMode::World;
                    commands.remove_resource::<super::HouseProfile>();
                    commands.remove_resource::<super::BuildingScreen>();
                    commands.remove_resource::<super::OverlayImage>();
                    commands.remove_resource::<crate::game::actors::npc_dialogue::NpcProfile>();
                    commands.remove_resource::<crate::game::actors::npc_dialogue::NpcPortrait>();
                },
            )
            .add_systems(Update, sync_overlay.run_if(in_state(crate::GameState::Game)));
    }
}

/// Sync the active overlay screen with the current UiMode.
/// Hides the old screen and shows the new one when the mode changes.
fn sync_overlay(
    mut commands: Commands,
    ui: Res<UiState>,
    mut overlay: ResMut<ActiveOverlay>,
    mut actions: Option<bevy::ecs::message::MessageWriter<ScreenActions>>,
    building_screen: Option<Res<super::BuildingScreen>>,
    profile: Option<ResMut<super::HouseProfile>>,
    mut queue: ResMut<crate::game::events::EventQueue>,
) {
    if ui.mode == UiMode::Building
        && let Some(mut house) = profile
        && house.is_added()
        && let Some(id) = house.sole_resident()
    {
        house.direct_dialogue = true;
        queue.speak_to(id);
    }
    let desired: String = if ui.mode == UiMode::Building {
        building_screen
            .as_ref()
            .map(|bs| bs.0.clone())
            .unwrap_or_else(|| "building".to_string())
    } else {
        screen_for_mode(ui.mode).to_string()
    };

    // Keep the house movie playing behind a resident's dialogue.
    let mut batch = Vec::new();
    let entering = overlay
        .0
        .as_ref()
        .is_some_and(|(_, mode)| *mode == UiMode::Building && ui.mode == UiMode::NpcDialogue);
    let returning = overlay.0.as_ref().is_some_and(|(_, mode)| {
        *mode == UiMode::NpcDialogue && ui.mode == UiMode::Building && building_screen.is_some()
    });
    if let Some((old, mode)) = &overlay.0 {
        if old == &desired && *mode == ui.mode {
            return;
        }
        if old == &desired
            && let Some(tab) = character_tab(*mode)
        {
            // Changing tabs must not close the parent and queue its on_close.
            batch.push(format!(r#"HideScreen("{}")"#, tab));
        } else if !entering {
            batch.push(format!(r#"HideScreen("{old}")"#));
        }
    }
    if ui.mode == UiMode::World
        && overlay.0.as_ref().is_some_and(|(_, mode)| *mode == UiMode::NpcDialogue)
        && let Some(screen) = building_screen
    {
        batch.push(format!(r#"HideScreen("{}")"#, screen.0));
    }
    if ui.mode == UiMode::World {
        commands.remove_resource::<super::BuildingScreen>();
    }
    if !returning && overlay.0.as_ref().is_none_or(|(old, _)| old != &desired) {
        batch.push(format!(r#"ShowScreen("{desired}")"#));
    }
    if let Some(tab) = character_tab(ui.mode) {
        batch.push(format!(r#"ShowScreen("{tab}")"#));
    }
    actions.try_write(ScreenActions { actions: batch });
    overlay.0 = Some((desired, ui.mode));
}

fn character_tab(mode: UiMode) -> Option<&'static str> {
    match mode {
        UiMode::Stats => Some("chdetails_stats"),
        UiMode::Inventory => Some("chdetails_inventory"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GameState;

    #[test]
    fn hud_returns_when_reentering_game_and_tabs_share_one_parent() {
        let mut app = App::new();
        app.add_plugins(bevy::state::app::StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<UiState>()
            .init_resource::<crate::game::events::EventQueue>()
            .add_message::<ScreenActions>()
            .add_plugins(OverlayPlugin);

        let transition = |app: &mut App, state| {
            app.world_mut().resource_mut::<NextState<GameState>>().set(state);
            app.update();
        };
        let drain = |app: &mut App| {
            app.world_mut()
                .resource_mut::<Messages<ScreenActions>>()
                .drain()
                .flat_map(|batch| batch.actions)
                .collect::<Vec<_>>()
        };
        transition(&mut app, GameState::Game);
        assert_eq!(drain(&mut app), [r#"ShowScreen("playing")"#]);
        transition(&mut app, GameState::Loading);
        transition(&mut app, GameState::Game);
        assert_eq!(drain(&mut app), [r#"ShowScreen("playing")"#]);
        app.world_mut().resource_mut::<UiState>().mode = UiMode::Inventory;
        app.update();
        assert_eq!(
            drain(&mut app),
            [
                r#"HideScreen("playing")"#,
                r#"ShowScreen("chdetails")"#,
                r#"ShowScreen("chdetails_inventory")"#
            ]
        );
        app.world_mut().resource_mut::<UiState>().mode = UiMode::Stats;
        app.update();
        assert_eq!(
            drain(&mut app),
            [
                r#"HideScreen("chdetails_inventory")"#,
                r#"ShowScreen("chdetails_stats")"#
            ]
        );
    }
}
