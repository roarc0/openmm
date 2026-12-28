//! World interaction — decoration, NPC, and monster click/hover detection.
use std::sync::Arc;

use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::actors::projectile::DropItem;
use crate::mm6::game::sprites::loading::AlphaMask;
use crate::mm6::game::ui::{UiMode, UiState};
use crate::mm6::screens::runtime::ScreenActions;

pub mod clickable;
mod hint;
pub mod raycast;
pub(super) mod world_interact;

use hint::hover_hint_system;
use world_interact::{decoration_proximity_system, world_interact_system};

/// Max ray distance for all outdoor interaction (billboards, decorations, BSP faces).
/// One tile = 512 units — arm's reach, consistent with MM6 feel.
const MAX_INTERACT_RANGE: f32 = 512.0;

/// Hover and held inspection use the direct pickup ray, without Space's wider search.
pub(crate) fn nearest_drop(
    drops: &Query<(&DropItem, &GlobalTransform)>,
    origin: Vec3,
    dir: Vec3,
    limit: f32,
) -> Option<u16> {
    let mut limit = limit.min(MAX_INTERACT_RANGE);
    let mut nearest = None;
    for (drop, tf) in drops {
        if let Some(t) = drop.hit_distance(origin, dir, tf.translation(), limit) {
            limit = t;
            nearest = Some(drop.item.id());
        }
    }
    nearest
}

// --- Components & Resources ---

/// Component on billboard/decoration entities that have EVT events.
#[derive(Component)]
pub struct DecorationInfo {
    pub global_event: Option<u16>,
    pub hidden: bool,
    pub event_id: u16,
    pub position: Vec3,
    /// Index into the map's billboard array (for SetSprite targeting).
    pub billboard_index: usize,
    /// Declist ID used to resolve sprite name and scale.
    pub declist_id: u16,
    /// World-space half-extents for static (non-SpriteSheet) decorations. Zero for directional.
    pub half_w: f32,
    pub half_h: f32,
    /// Alpha mask for pixel-accurate hit testing of static decorations. None for directional.
    pub mask: Option<Arc<AlphaMask>>,
    /// Human-readable name (e.g. "fountain").
    pub display_name: Option<String>,
}

impl DecorationInfo {
    /// Build from a decoration entry's common fields.
    pub fn from_entry(
        dec: &openmm_data::provider::decorations::DecorationEntry,
        position: Vec3,
        half_w: f32,
        half_h: f32,
        mask: Option<Arc<AlphaMask>>,
    ) -> Self {
        Self {
            global_event: None,
            hidden: dec.hidden,
            event_id: dec.event_id as u16,
            position,
            billboard_index: dec.billboard_index,
            declist_id: dec.declist_id,
            half_w,
            half_h,
            mask,
            display_name: dec.display_name.clone(),
        }
    }
}

/// Component on decoration entities that fire an EVT event when the player enters their radius.
/// Tracks whether the player was already in range to avoid re-firing every frame.
#[derive(Component, Clone, Copy)]
pub struct DecorationTrigger {
    pub event_id: u16,
    pub trigger_radius: f32,
    was_in_range: bool,
}

impl DecorationTrigger {
    pub fn new(event_id: u16, trigger_radius: f32) -> Self {
        Self {
            event_id,
            trigger_radius,
            was_in_range: false,
        }
    }
}

/// Component on NPC actor entities for hover/click interaction.
#[derive(Component)]
pub struct NpcInteractable {
    pub name: String,
    /// Quest NPC: index into npcdata.txt (1-based). Generated street NPC: GENERATED_NPC_ID_BASE + spawn index. Zero means no dialogue.
    pub npc_id: i16,
}

/// Component on monster entities for hover name display.
/// Interacting requests a targeted attack from the active party member.
#[derive(Component)]
pub struct MonsterInteractable {
    pub name: String,
}

// --- Plugin ---

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                hover_hint_system.run_if(crate::mm6::game::ui::game_input_active),
                world_interact_system
                    .before(crate::mm6::game::player::party::turns::update)
                    .run_if(crate::mm6::game::ui::game_input_active.or_else(crate::mm6::game::ui::battle_view)),
            )
                .chain()
                .after(crate::mm6::game::map::spatial_index::SpatialIndexSet)
                .run_if(in_state(GameState::Game)),
        )
        .add_systems(
            Update,
            decoration_proximity_system
                .run_if(in_state(GameState::Game))
                .run_if(crate::mm6::game::ui::is_world_mode),
        )
        .add_systems(
            Update,
            interaction_input
                .run_if(in_state(GameState::Game))
                .run_if(|ui: Res<UiState>| matches!(ui.mode, UiMode::Building | UiMode::NpcDialogue | UiMode::Chest))
                .after(crate::mm6::game::player::PlayerInputSet),
        );
    }
}

/// World clicks and hover share the same ray as hold-to-inspect. A key
/// or gamepad interaction always aims straight ahead, even with a free pointer.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Pointer<'w, 's> {
    hud: crate::mm6::screens::modern_hud::HudPointer<'w, 's>,
    windows: Query<'w, 's, (&'static Window, &'static bevy::window::CursorOptions), With<bevy::window::PrimaryWindow>>,
    ui: Option<Res<'w, crate::mm6::screens::ui_assets::UiAssets>>,
}

impl Pointer<'_, '_> {
    fn direction(
        &self,
        camera: &Camera,
        tf: &GlobalTransform,
        cfg: &crate::system::config::GameConfig,
    ) -> Option<Vec3> {
        let Ok((window, cursor)) = self.windows.single() else {
            return Some(*tf.forward());
        };
        if cursor.grab_mode != bevy::window::CursorGrabMode::None {
            return Some(*tf.forward());
        }
        let ui = self.ui.as_deref()?;
        if ui.modern_hud && self.hud.contains(window) {
            return None;
        }
        let (x, y, w, h) = super::rendering::viewport::viewport_rect(window, cfg, ui);
        let viewport = Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + h));
        super::rendering::viewport::pointer_direction(camera, tf, viewport, window.cursor_position()?)
    }
}

// --- Helpers ---

pub(crate) fn gamepad_interact(pad: &Gamepad) -> bool {
    pad.any_just_pressed([GamepadButton::West, GamepadButton::East])
}

fn search_pressed(keys: Res<ButtonInput<KeyCode>>, gamepads: Query<&Gamepad>) -> bool {
    keys.just_pressed(KeyCode::Space) || gamepads.iter().any(|pad| pad.just_pressed(GamepadButton::West))
}

pub(crate) fn check_interact_input(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    gamepads: &Query<&Gamepad>,
) -> (bool, bool, bool) {
    let key = keys.any_just_pressed([KeyCode::Space, KeyCode::KeyE]);
    let click = mouse.just_pressed(MouseButton::Left);
    let gamepad = gamepads.iter().any(gamepad_interact);
    (key, click, gamepad)
}

/// Compute the Y-axis rotation that makes a billboard at `center` face `cam_origin`.
/// Matches the logic in `billboard_face_camera` for non-SpriteSheet entities.
pub(crate) fn facing_rotation(cam_origin: Vec3, cam_forward: Vec3, center: Vec3) -> Quat {
    crate::mm6::game::sprites::billboard_face_rotation(cam_origin, cam_forward, center)
}

// --- Systems ---

/// Escape is owned by the active screen. Route alternate controls through
/// the same close action so they respect nested modals and pending events.
fn interaction_input(
    layers: Res<crate::mm6::screens::runtime::ScreenLayers>,
    keys: Res<ButtonInput<KeyCode>>,
    console: Option<Res<crate::mm6::screens::debug::console::ConsoleState>>,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    if !console.is_some_and(|c| c.open)
        && !keys.just_pressed(KeyCode::Escape)
        && !keys.get_just_pressed().any(|key| layers.binds_key(*key))
        && keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter])
        && let Some(ref mut actions) = actions
    {
        actions.write(ScreenActions {
            actions: vec!["CloseWindow()".into()],
        });
    }
}

#[test]
fn gamepad_interaction_reaches_the_world_picker_once_per_press() {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    world.init_resource::<ButtonInput<KeyCode>>();
    let id = world.spawn(Gamepad::default()).id();
    let interact = |pads: Query<&Gamepad>| check_interact_input(&default(), &default(), &pads).2;
    for button in [
        GamepadButton::South,
        GamepadButton::West,
        GamepadButton::East,
        GamepadButton::RightThumb,
        GamepadButton::RightTrigger,
    ] {
        let mut pad = world.get_mut::<Gamepad>(id).unwrap();
        pad.digital_mut().reset_all();
        pad.digital_mut().press(button);
        assert_eq!(
            world.run_system_once(interact).unwrap(),
            matches!(button, GamepadButton::West | GamepadButton::East)
        );
        assert_eq!(
            world.run_system_once(search_pressed).unwrap(),
            button == GamepadButton::West
        );
        world.get_mut::<Gamepad>(id).unwrap().digital_mut().clear();
        assert!(!world.run_system_once(search_pressed).unwrap());
        assert!(!world.run_system_once(interact).unwrap());
    }
}
