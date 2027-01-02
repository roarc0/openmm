//! Screen runtime: renders .ron screen definitions as composable Bevy UI layers.
//!
//! Multiple screens can be visible simultaneously (e.g. HUD + building UI).
//! - `LoadScreen("x")` — replaces ALL screens with a single new one
//! - `ShowScreen("x")` — adds a screen layer on top of existing ones
//! - `HideScreen("x")` — removes a specific screen layer

use std::collections::HashMap;

use crate::mm6::game::ui::party_creation::CreationAction;
use bevy::ecs::message::Message;
use bevy::prelude::*;
use openmm_data::assets::SmkDecoder;

use super::Screen;
use crate::mm6::GameState;

pub struct ScreenRuntimePlugin;

impl Plugin for ScreenRuntimePlugin {
    fn build(&self, app: &mut App) {
        use super::elements::{dynamic_texture_update, text_update, update_screen_crosshair};
        let dropdown_closed =
            |console: Option<Res<super::debug::console::ConsoleState>>| !console.is_some_and(|state| state.open);
        use super::interaction::{
            click_flash_tick, hover_actions, hover_animate_tick, pixel_perfect_focus, process_pending_actions,
            screen_click, screen_hover, screen_keys, text_hover,
        };
        use super::setup::{game_screen_setup, loading_screen_setup, menu_screen_setup, screen_teardown};
        use super::video::video_tick;

        let screen_states = in_state(GameState::Menu)
            .or_else(in_state(GameState::Game))
            .or_else(in_state(GameState::Loading))
            .and_then(not(super::welcome::is_open));

        super::welcome::register(app);
        super::reveal::register(app);
        super::inspection::register(app);
        app.init_resource::<super::gamepad::Focus>()
            .add_systems(
                PostUpdate,
                super::inventory::reward_cursor
                    .before(bevy::ui::UiSystems::Layout)
                    .run_if(in_state(GameState::Game)),
            )
            .add_plugins(super::bindings::BindingsPlugin)
            .add_message::<ScreenActions>()
            .add_message::<super::inventory::details::ScrollAwards>()
            .add_message::<super::inspection::Inspect>()
            .add_systems(
                Update,
                super::inspection::inspect_actor.run_if(in_state(GameState::Game)),
            )
            .add_systems(
                PostUpdate,
                super::inspection::display.before(bevy::ui::UiSystems::Layout),
            )
            .add_message::<crate::mm6::game::events::chest::Take>()
            .add_systems(
                Update,
                (super::chest::update, crate::mm6::game::events::chest::handle)
                    .chain()
                    .after(crate::mm6::game::player::party::turns::update)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                super::reference::update
                    .after(crate::mm6::game::player::party::turns::update)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                super::inventory::details::update
                    .after(crate::mm6::game::player::party::turns::update)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                super::inventory::update
                    .after(crate::mm6::game::player::party::turns::update)
                    .before(crate::mm6::game::events::gear::handle)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                (
                    super::portrait_status::update,
                    super::portrait_status::turn_indicator,
                    super::hud_effects::update.after(crate::mm6::game::player::update_water_walking),
                )
                    .after(crate::mm6::game::player::party::turns::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<crate::mm6::game::events::rest::Command>()
            .add_systems(
                Update,
                crate::mm6::game::events::rest::handle
                    .after(process_pending_actions)
                    .before(crate::mm6::game::events::reactions::update)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<crate::mm6::game::events::skills::Command>()
            .add_systems(
                Update,
                crate::mm6::game::events::skills::handle
                    .after(process_pending_actions)
                    .before(crate::mm6::game::player::party::turns::update)
                    .before(crate::mm6::game::events::reactions::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<CreationAction>()
            .init_resource::<crate::mm6::game::player::party::turns::Round>()
            .add_systems(
                FixedUpdate,
                crate::mm6::game::player::party::turns::fixed_step
                    .before(crate::mm6::game::state::tick::GameTickSet)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<crate::mm6::game::player::party::turns::Command>()
            .add_systems(
                Update,
                crate::mm6::game::player::party::turns::update
                    .after(process_pending_actions)
                    .before(super::spellbook::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<crate::mm6::game::events::casting::Command>()
            .init_resource::<crate::mm6::game::events::travel::Picker>()
            .init_resource::<crate::mm6::game::events::item_magic::Selection>()
            .add_systems(
                OnEnter(GameState::Game),
                crate::mm6::game::events::travel::remember_town,
            )
            .add_systems(
                Update,
                crate::mm6::game::events::travel::select
                    .after(process_pending_actions)
                    .before(crate::mm6::game::events::casting::handle)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                crate::mm6::game::events::casting::handle
                    .after(crate::mm6::game::events::gear::handle)
                    .after(super::spellbook::update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_message::<super::spellbook::Command>()
            .add_systems(
                Update,
                super::spellbook::update
                    .after(process_pending_actions)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .init_resource::<ScreenLayers>()
            .init_resource::<crate::mm6::game::controls::ControlSettings>()
            .add_systems(
                Update,
                super::options::update
                    .run_if(in_state(GameState::Game))
                    .run_if(dropdown_closed),
            )
            .init_resource::<crate::mm6::game::ui::journal::Journal>()
            .add_systems(
                Update,
                crate::mm6::game::ui::journal::update
                    .after(process_pending_actions)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .init_resource::<ScreenUiHovered>()
            .init_resource::<crate::mm6::game::save::slots::SaveManager>()
            .init_resource::<crate::mm6::screens::PropertyRegistry>()
            // Menu state: load "menu" screen.
            .add_systems(
                OnEnter(GameState::Menu),
                (crate::despawn_all::<crate::mm6::game::InGame>, menu_screen_setup).chain(),
            )
            .add_systems(OnExit(GameState::Menu), screen_teardown)
            // Loading state: load "loading" screen.
            .add_systems(OnEnter(GameState::Loading), loading_screen_setup)
            .add_systems(
                OnExit(GameState::Loading),
                (
                    super::reveal::hold.run_if(in_state(GameState::Game)),
                    screen_teardown.run_if(not(in_state(GameState::Game))),
                ),
            )
            // Game state: load "ingame" screen as HUD overlay (no extra camera).
            .add_systems(OnEnter(GameState::Game), game_screen_setup)
            .add_systems(
                PreUpdate,
                super::modern_hud::refresh
                    .before(bevy::ui::UiSystems::Focus)
                    .run_if(in_state(GameState::Game))
                    .run_if(resource_changed::<crate::system::config::GameConfig>),
            )
            .add_systems(
                OnExit(GameState::Game),
                (
                    super::setup::capture_map_overlay.run_if(in_state(GameState::Loading)),
                    screen_teardown,
                )
                    .chain(),
            )
            // Interaction and text systems run in Menu, Loading, and Game states.
            .add_systems(
                PreUpdate,
                (super::gamepad::update, super::interaction::resolve_buttons)
                    .chain()
                    .after(bevy::input::InputSystems)
                    .after(bevy::ui::UiSystems::Focus)
                    .run_if(screen_states.clone()),
            )
            .add_systems(Update, pixel_perfect_focus.run_if(screen_states.clone()))
            .add_systems(Update, screen_hover.run_if(screen_states.clone()))
            .add_systems(Update, hover_actions.run_if(screen_states.clone()))
            .add_systems(Update, hover_animate_tick.run_if(screen_states.clone()))
            .add_systems(
                Update,
                screen_click
                    .after(screen_hover)
                    .run_if(screen_states.clone())
                    .run_if(dropdown_closed),
            )
            .add_systems(
                Update,
                (super::prologue::narrate, super::prologue::scroll).run_if(screen_states.clone()),
            )
            .add_systems(Update, screen_keys.run_if(screen_states.clone()))
            // Flush a finished movie before its on_end action tears down the layer.
            .add_systems(
                Update,
                video_tick.before(process_pending_actions).run_if(screen_states.clone()),
            )
            .add_systems(
                Update,
                crate::mm6::game::ui::party_creation::update_party_creation_registry
                    .after(crate::mm6::game::events::reactions::update)
                    .before(dynamic_texture_update)
                    .run_if(screen_states.clone()),
            )
            .add_systems(
                Update,
                crate::mm6::game::ui::party_creation::sync_creation_arrows.run_if(screen_states.clone()),
            )
            .add_systems(
                Update,
                super::dialogue::update
                    .after(text_hover)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                super::interaction::dialogue_hint
                    .after(super::dialogue::update)
                    .before(text_update)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(Update, text_update.run_if(screen_states.clone()))
            .add_systems(Update, dynamic_texture_update.run_if(screen_states.clone()))
            .add_systems(
                Update,
                crate::mm6::game::save::slots::edit_name
                    .before(process_pending_actions)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(
                Update,
                crate::mm6::game::save::slots::update_save_registry
                    .after(process_pending_actions)
                    .before(text_update)
                    .before(dynamic_texture_update)
                    .run_if(screen_states.clone()),
            )
            .add_systems(Update, click_flash_tick.run_if(screen_states.clone()))
            .add_systems(
                Update,
                process_pending_actions.after(screen_keys).run_if(screen_states.clone()),
            )
            .add_systems(
                Update,
                crate::mm6::game::ui::party_creation::handle_creation_actions
                    .after(process_pending_actions)
                    .after(screen_keys)
                    .run_if(screen_states.clone())
                    .run_if(resource_exists::<crate::mm6::game::ui::party_creation::PartyCreationState>),
            )
            .add_systems(Update, update_screen_crosshair.run_if(screen_states.clone()))
            .add_systems(Update, text_hover.run_if(screen_states));
    }
}
// ── Components & resources ──────────────────────────────────────────────────

/// Marks the screen-system crosshair entity.
#[derive(Component)]
pub(super) struct ScreenCrosshair;

/// Tags an entity as belonging to a specific screen layer.
#[derive(Component, Clone)]
pub(crate) struct ScreenLayer(pub(crate) String);

/// Maps a Bevy entity to a screen element index within its layer.
#[derive(Component)]
pub(crate) struct RuntimeElement {
    pub(crate) screen_id: String,
    pub(crate) index: usize,
    /// The RON element `id` field — for ShowSprite/HideSprite lookup.
    pub(crate) element_id: String,
}

impl RuntimeElement {
    pub(super) fn matches_target(&self, target: &str) -> bool {
        match target.split_once('#') {
            Some((screen, id)) => self.screen_id == screen && self.element_id == id,
            None => self.element_id == target,
        }
    }
}

#[derive(Component)]
pub(super) struct HoverOverlay;

/// CPU-side alpha mask for pixel-perfect hit testing on a UI image.
#[derive(Component)]
pub(crate) struct ElementAlphaMask(pub(crate) std::sync::Arc<crate::mm6::game::sprites::loading::AlphaMask>);

#[derive(Component)]
pub(crate) struct ClickFlash {
    pub(crate) timer: Timer,
    pub(crate) pending_actions: Vec<String>,
}

/// Pre-loaded "clicked" state texture + the default texture handle for restoration.
#[derive(Component)]
pub(crate) struct ClickedTexture {
    pub(crate) clicked: Handle<Image>,
    /// None when element has no default texture (restore to hidden).
    pub(crate) default: Option<Handle<Image>>,
}

#[derive(Component)]
pub(crate) struct HoverTexture {
    pub(crate) hover: Handle<Image>,
    pub(crate) default: Option<Handle<Image>>,
}

/// Pre-loaded "hover" state animation.
#[derive(Component)]
pub(crate) struct HoverAnimation {
    pub(crate) handles: Vec<Handle<Image>>,
    pub(crate) default: Option<Handle<Image>>,
    pub(crate) fps: f32,
    pub(crate) elapsed: f32,
    pub(crate) current_frame: usize,
    pub(crate) ping_pong: bool,
}

/// Pre-loaded "clicked" state animation.
#[derive(Component)]
pub(crate) struct ClickedAnimation {
    pub(crate) handles: Vec<Handle<Image>>,
    pub(crate) default: Option<Handle<Image>>,
    pub(crate) fps: f32,
    pub(crate) elapsed: f32,
    pub(crate) current_frame: usize,
}

/// Frame animation — cycles through numbered textures at a given FPS.
#[derive(Component)]
pub(crate) struct FrameAnimation {
    pub(crate) handles: Vec<Handle<Image>>,
    pub(crate) fps: f32,
    pub(crate) elapsed: f32,
    pub(crate) current_frame: usize,
}

/// Marks a text element with its data source binding.
#[derive(Component)]
pub(crate) struct RuntimeText {
    pub(super) fit_width: bool,
    pub(super) source: String,
    pub(super) value: String,
    pub(super) color_expr: String,
    pub(super) font: String,
    pub(super) font_size: f32,
    pub(super) color: [u8; 4],
    pub(super) base_color: [u8; 4],
    pub(super) hover_color: Option<[u8; 4]>,
    pub(super) align: String,
    /// Bounding box in reference pixels: (x, y, w, h).
    pub(super) bounds: (f32, f32, f32, f32),
    /// Last rendered text — skip re-render if unchanged.
    pub(super) last_text: String,
    /// Last rendered color — skip re-render if unchanged.
    pub(super) last_color: [u8; 4],
    /// Cached text width in font pixels — avoids per-frame `measure()` calls.
    pub(super) cached_measure_px: f32,
}

impl RuntimeText {
    /// Set the top of the reference box used by the text layout pass.
    pub(crate) fn set_top(&mut self, top: f32) {
        self.bounds.1 = top;
    }
}

/// Element starts hidden (from `hidden: true` in RON). Restored to Hidden on unhover.
#[derive(Component)]
pub(super) struct HiddenByDefault;

/// Runtime state for an inline SMK video.
#[derive(Component)]
pub(super) struct InlineVideo {
    pub(super) decoder: SmkDecoder,
    pub(super) frames_shown: u32,
    pub(super) image_handle: Handle<Image>,
    pub(super) frame_timer: f32,
    pub(super) spf: f32,
    pub(super) looping: bool,
    pub(super) skippable: bool,
    pub(super) on_skip: Vec<String>,
    pub(super) on_end: Vec<String>,
    pub(super) finished: bool,
    pub(super) life_timer: f32,
}

/// All active screen layers, keyed by screen id.
#[derive(Resource, Default)]
pub struct ScreenLayers {
    pub screens: HashMap<String, Screen>,
    /// Insertion order of visible screens; last item is topmost.
    pub order: Vec<String>,
}

impl ScreenLayers {
    pub fn has_modal(&self) -> bool {
        self.screens.values().any(|s| s.kind == super::ScreenKind::Modal)
    }

    /// The top modal and any child layers above it own pointer and keyboard input.
    fn input_order(&self) -> &[String] {
        let start = self
            .order
            .iter()
            .rposition(|id| self.screens.get(id).is_some_and(|s| s.kind == super::ScreenKind::Modal))
            .unwrap_or(0);
        &self.order[start..]
    }

    pub(crate) fn input_screen(&self, id: &str) -> Option<&Screen> {
        self.screens
            .get(id)
            .filter(|_| self.input_order().iter().any(|key| key == id))
    }

    pub(super) fn keyboard_targets(&self) -> impl Iterator<Item = &Screen> {
        self.input_order().iter().rev().filter_map(|id| self.screens.get(id))
    }

    /// Return the topmost visible modal screen id.
    pub(crate) fn binds_key(&self, code: KeyCode) -> bool {
        self.keyboard_targets().any(|s| {
            s.keys
                .keys()
                .any(|key| crate::mm6::game::controls::parse_key_code(key) == Some(code))
        })
    }

    pub fn top_modal_id(&self) -> Option<&str> {
        self.order.iter().rev().find_map(|id| {
            self.screens
                .get(id)
                .and_then(|screen| (screen.kind == super::ScreenKind::Modal).then_some(id.as_str()))
        })
    }
}

/// Queued actions from click handlers, processed next frame.
#[derive(Message, Clone)]
pub(crate) struct ScreenActions {
    pub(crate) actions: Vec<String>,
}

/// Tracks whether a screen UI element is currently hovered.
/// When true, the world interaction system skips footer clearing.
#[derive(Resource, Default)]
pub struct ScreenUiHovered(pub bool);
