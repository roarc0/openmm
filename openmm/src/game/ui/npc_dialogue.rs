//! NPC dialogue overlay details — swaps portrait texture on the npc_speak screen.
//!
//! Screen lifecycle (show/hide) is handled by `overlay.rs`. This module
//! only does mode-specific work: swapping the placeholder portrait texture.

pub(crate) mod hire;
use bevy::prelude::*;

use crate::game::actors::npc_dialogue::NpcPortrait;
use crate::screens::runtime::RuntimeElement;

use super::{UiMode, UiState};

const NPC_SPEAK_SCREEN: &str = "npc_speak";
/// Element IDs of dynamic elements in npc_speak.ron.
const PORTRAIT_ELEMENT_ID: &str = "portrait";
// Future: const EVPAN_ELEMENT_ID: &str = "icons/EVPAN019"; — swap per-NPC panel

pub struct NpcDialoguePlugin;

impl Plugin for NpcDialoguePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<hire::HireDay>()
            .add_systems(OnEnter(crate::GameState::Game), hire::on_enter)
            .add_message::<hire::Command>()
            .add_systems(
                Update,
                (hire::reset_daily, hire::handle, hire::portraits)
                    .chain()
                    .run_if(in_state(crate::GameState::Game)),
            );
        app.add_systems(
            Update,
            (swap_npc_portrait, wrap_dialogue)
                .run_if(in_state(crate::GameState::Game))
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

fn wrap_dialogue(
    profile: Option<ResMut<crate::game::actors::npc_dialogue::NpcProfile>>,
    fonts: Res<crate::screens::fonts::GameFonts>,
    mut last: Local<Option<(i32, String)>>,
) {
    let Some(mut profile) = profile else {
        *last = None;
        return;
    };
    if !profile.is_changed() && !fonts.is_changed() {
        return;
    }
    let text = profile.greeting_text.as_deref().unwrap_or_default();
    if !profile.is_added() && !fonts.is_changed() && last.as_ref().is_some_and(|(id, s)| *id == profile.id && s == text)
    {
        return;
    }
    let mut lines = Vec::new();
    const WIDTH: i32 = 434;
    super::journal::wrap(text, |s| fonts.measure(s, "smallnum") <= WIDTH, &mut lines);
    *last = Some((profile.id, text.into()));
    profile.lines = lines;
    profile.page = 0;
}
