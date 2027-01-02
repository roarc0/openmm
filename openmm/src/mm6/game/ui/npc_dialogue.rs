//! NPC dialogue actions and hireling portraits.

pub(crate) mod hire;
use super::{UiMode, UiState};
use crate::mm6::{game::actors::npc_dialogue::NpcPortrait, screens::runtime::RuntimeElement};
use bevy::prelude::*;

pub struct NpcDialoguePlugin;

impl Plugin for NpcDialoguePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<hire::HireDay>()
            .add_systems(OnEnter(crate::mm6::GameState::Game), hire::on_enter)
            .add_message::<hire::Command>()
            .add_systems(
                Update,
                (hire::reset_daily, hire::handle)
                    .chain()
                    .run_if(in_state(crate::mm6::GameState::Game)),
            );
        // Screen actions open and close modals during Update.
        app.add_systems(
            PostUpdate,
            hire::portraits
                .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
                .run_if(in_state(crate::mm6::GameState::Game)),
        );
    }
}
