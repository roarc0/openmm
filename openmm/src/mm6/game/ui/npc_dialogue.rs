//! NPC dialogue overlay details — swaps portrait texture on the npc_speak screen.
//!
//! Screen lifecycle (show/hide) is handled by `overlay.rs`. This module
//! only does mode-specific work: swapping the placeholder portrait texture.

pub(crate) mod hire;
use bevy::prelude::*;

use crate::mm6::game::actors::npc_dialogue::NpcPortrait;
use crate::mm6::screens::runtime::RuntimeElement;

use super::{UiMode, UiState};

const NPC_SPEAK_SCREEN: &str = "npc_speak";
/// Element IDs of dynamic elements in npc_speak.ron.
const PORTRAIT_ELEMENT_ID: &str = "portrait";
// Future: const EVPAN_ELEMENT_ID: &str = "icons/EVPAN019"; — swap per-NPC panel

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
        app.add_systems(
            Update,
            swap_npc_portrait
                .run_if(in_state(crate::mm6::GameState::Game))
                .run_if(|ui: Res<UiState>| ui.mode == UiMode::NpcDialogue),
        );
    }
}

/// Swap the placeholder portrait texture with the actual NPC portrait.
fn swap_npc_portrait(portrait_res: Option<Res<NpcPortrait>>, mut query: Query<(&RuntimeElement, &mut ImageNode)>) {
    let Some(portrait) = portrait_res else {
        return;
    };

    for (elem, mut image_node) in query.iter_mut() {
        if elem.screen_id != NPC_SPEAK_SCREEN || elem.element_id != PORTRAIT_ELEMENT_ID {
            continue;
        }
        if image_node.image != portrait.image {
            image_node.image = portrait.image.clone();
            info!("NPC dialogue: swapped portrait texture");
        }
    }
}
