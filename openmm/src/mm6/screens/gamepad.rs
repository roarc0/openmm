//! Directional focus follows the rendered layout, including dynamically positioned NPC topics.
use super::runtime::{RuntimeElement, ScreenLayers};
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, ui::UiGlobalTransform};

#[derive(Resource, Default)]
pub(crate) struct Focus {
    active: bool,
    pub target: Option<Entity>,
    pub select: bool,
}

pub(super) fn navigate(buttons: &[(Entity, Vec2)], current: Option<Entity>, direction: Vec2) -> Option<Entity> {
    let Some(&(id, origin)) = buttons.iter().find(|(e, _)| Some(*e) == current) else {
        return buttons
            .iter()
            .min_by(|(_, a), (_, b)| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)))
            .map(|b| b.0);
    };
    if direction == Vec2::ZERO {
        return Some(id);
    }
    // Prefer aligned neighbors. At the edge wrap to the opposite end of the same row or column.
    let mut forward = None;
    let mut wrap = None;
    for &(other, pos) in buttons {
        let delta = pos - origin;
        let along = delta.dot(direction);
        let across = delta.perp_dot(direction).abs();
        if along > 0.5 {
            let score = along + 3. * across;
            if forward.is_none_or(|(best, _)| score < best) {
                forward = Some((score, other));
            }
        } else if along < -0.5 {
            let rank = (across, along);
            if wrap.is_none_or(|(best, _)| rank < best) {
                wrap = Some((rank, other));
            }
        }
    }
    forward.map(|(_, e)| e).or_else(|| wrap.map(|(_, e)| e)).or(Some(id))
}

pub(super) fn update(
    mut commands: Commands,
    mut focus: ResMut<Focus>,
    mut marker: Local<Option<Entity>>,
    layers: Res<ScreenLayers>,
    pads: Query<Ref<Gamepad>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    console: Option<Res<super::debug::console::ConsoleState>>,
    creation: Option<Res<crate::mm6::game::ui::party_creation::PartyCreationState>>,
    nodes: Query<(
        Entity,
        &RuntimeElement,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>,
    mut markers: Query<&mut Node, Without<RuntimeElement>>,
) {
    use GamepadButton::*;
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    if pads.is_empty() || motion.delta != Vec2::ZERO || mouse.just_pressed(MouseButton::Left) {
        focus.active = false;
    }
    if pads
        .iter()
        .any(|pad| pad.is_added() || pad.get_just_pressed().next().is_some())
    {
        focus.active = true;
    }
    let menu = match layers.top_modal_id() {
        Some("turnbattle" | "event_prompt") => false,
        Some(_) => true,
        None => layers.input_screen("playing").is_none() && layers.input_screen("ingame").is_none(),
    };
    let enabled =
        menu && focus.active && !console.is_some_and(|c| c.open) && !creation.is_some_and(|c| c.editing_name());
    let mut buttons = Vec::new();
    if enabled {
        for (entity, elem, node, transform, visible) in &nodes {
            let Some(screen) = layers.input_screen(&elem.screen_id) else {
                continue;
            };
            let Some(def) = screen.elements.get(elem.index) else {
                continue;
            };
            // The controls panel uses hidden selection overlays as permanent hit areas.
            let setting = elem.screen_id == "ingame_controls_menu" && def.as_image().is_some_and(|img| img.hidden);
            let travel = match elem.screen_id.as_str() {
                "town_portal" => elem.element_id.starts_with("slot"),
                "beacon_set" | "beacon_recall" => {
                    elem.element_id == "switch" || (visible.get() && elem.element_id.starts_with("slot"))
                }
                _ => false,
            };
            if (travel || setting || (visible.get() && !def.on_click().is_empty())) && node.size.min_element() > 0. {
                buttons.push((entity, transform.translation));
            }
        }
    }
    let direction = [
        (DPadUp, Vec2::NEG_Y),
        (DPadDown, Vec2::Y),
        (DPadLeft, Vec2::NEG_X),
        (DPadRight, Vec2::X),
    ]
    .into_iter()
    .find_map(|(button, dir)| pressed(button).then_some(dir))
    .unwrap_or_default();
    focus.target = navigate(&buttons, focus.target, direction);
    focus.select = focus.target.is_some() && pressed(South) && !pressed(East);
    let Some(target) = focus.target else {
        if let Some(id) = marker.take() {
            commands.entity(id).try_despawn();
        }
        return;
    };
    let (_, _, node, transform, _) = nodes.get(target).unwrap();
    let top_left = (transform.translation - node.size * 0.5) * node.inverse_scale_factor;
    let size = node.size * node.inverse_scale_factor;
    let rect = Node {
        position_type: PositionType::Absolute,
        left: px(top_left.x),
        top: px(top_left.y),
        width: px(size.x),
        height: px(size.y),
        ..default()
    };
    if let Some(id) = *marker
        && let Ok(mut node) = markers.get_mut(id)
    {
        node.set_if_neq(rect);
    } else {
        *marker = Some(
            commands
                .spawn((
                    rect,
                    GlobalZIndex(1000),
                    DespawnOnEnter(crate::mm6::GameState::Welcome),
                    bevy::ui::FocusPolicy::Pass,
                    Outline {
                        width: px(2.),
                        offset: px(0.),
                        color: Color::srgb_u8(255, 215, 65),
                    },
                ))
                .id(),
        );
    }
}
