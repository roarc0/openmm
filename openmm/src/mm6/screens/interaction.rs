//! User interaction: hover, click, keyboard, pulse animation, and action processing.

use super::ScreenButton;
use bevy::ecs::message::{MessageReader, MessageWriter};
use bevy::prelude::*;
use bevy::ui::DeprecatedInteraction as Interaction;
use bevy::window::{CursorOptions, PrimaryWindow};

use super::runtime::{
    ClickFlash, ClickedAnimation, ClickedTexture, HoverAnimation, HoverOverlay, HoverTexture, RuntimeElement,
    ScreenActions, ScreenLayer, ScreenLayers, ScreenUiHovered,
};
use super::setup::{hide_screen, load_screen_replace_all, show_screen};
use super::ui_assets::UiAssets;
use crate::mm6::assets::GameAssets;
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::ui::UiMode;
use crate::system::config::GameConfig;
use bevy::ecs::system::SystemParam;

#[derive(Debug, PartialEq, Eq)]
enum CloseWindowTarget {
    NextEnding(crate::mm6::game::ui::Ending),
    Menu,
    UiModeWorld,
    TopModal(String),
    None,
}

fn resolve_close_window_target(top_modal_id: Option<&str>, ui_mode: Option<UiMode>) -> CloseWindowTarget {
    if let Some(mode) = ui_mode
        && mode != UiMode::World
    {
        if top_modal_id == Some("ingame_menu_options") {
            return CloseWindowTarget::TopModal("ingame_menu_options".to_string());
        }

        let active_modal = match mode {
            UiMode::World => None,
            // Building overlays use variant screen ids (armor_shop, temple, etc.).
            // Any non-options modal while in Building mode should close back to World.
            UiMode::Building => top_modal_id,
            other => Some(crate::mm6::game::ui::overlay::screen_for_mode(other)),
        };

        if active_modal == top_modal_id || top_modal_id.is_none() {
            if let UiMode::Ending(stage) = mode {
                if let Some(next) = stage.next() {
                    return CloseWindowTarget::NextEnding(next);
                }
                if stage != crate::mm6::game::ui::Ending::Victory {
                    return CloseWindowTarget::Menu;
                }
            }
            return CloseWindowTarget::UiModeWorld;
        }

        if let Some(id) = top_modal_id {
            return CloseWindowTarget::TopModal(id.to_string());
        }
    }

    if let Some(id) = top_modal_id {
        return CloseWindowTarget::TopModal(id.to_string());
    }

    CloseWindowTarget::None
}

pub(super) fn screen_hover(
    mut query: Query<
        (
            &ButtonState,
            Option<&Children>,
            Option<&mut ImageNode>,
            Option<&HoverTexture>,
            Option<&mut HoverAnimation>,
            Option<&super::runtime::FrameAnimation>,
        ),
        (Changed<ButtonState>, With<RuntimeElement>),
    >,
    mut hover_overlay_query: Query<&mut Visibility, With<HoverOverlay>>,
    mut child_image_query: Query<
        (
            &mut ImageNode,
            Option<&HoverTexture>,
            Option<&mut HoverAnimation>,
            Option<&super::runtime::FrameAnimation>,
        ),
        Without<RuntimeElement>,
    >,
) {
    for (ButtonState(interaction), children, mut image_node, hover_tex, mut hover_anim, base_anim) in &mut query {
        let hovering = matches!(interaction, Interaction::Hovered | Interaction::Pressed);

        // Handle HoverOverlay (child entity toggle)
        if let Some(children) = children {
            for child in children.iter() {
                if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                    *vis = if hovering {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
        }

        // Handle HoverTexture swap (main texture replace)
        if let (Some(node), Some(ht)) = (image_node.as_mut(), hover_tex) {
            if hovering {
                if hover_anim.is_none() {
                    node.image = ht.hover.clone();
                }
            } else if *interaction == Interaction::None
                && let Some(def) = &ht.default
            {
                node.image = def.clone();
            }
        }

        // Handle HoverAnimation reset
        if let Some(anim) = hover_anim.as_mut() {
            if hovering {
                if let Some(node) = image_node.as_mut() {
                    node.image = anim.handles[anim.current_frame].clone();
                }
            } else if *interaction == Interaction::None
                && let Some(node) = image_node.as_mut()
            {
                if let Some(fa) = base_anim {
                    node.image = fa.handles[fa.current_frame].clone();
                } else if let Some(def) = &anim.default {
                    node.image = def.clone();
                }
                anim.elapsed = 0.0;
                anim.current_frame = 0;
            }
        } else if !hovering && *interaction == Interaction::None {
            // No hover animation, but maybe a hover texture needs clearing back to base animation.
            if let (Some(node), Some(fa)) = (image_node.as_mut(), base_anim) {
                node.image = fa.handles[fa.current_frame].clone();
            }
        }

        if let Some(children) = children {
            // Check children for native_size/cropped texture swaps
            for child in children.iter() {
                if let Ok((mut node, ht, ha, ba)) = child_image_query.get_mut(child) {
                    if hovering {
                        if let Some(ha) = ha {
                            node.image = ha.handles[ha.current_frame].clone();
                        } else if let Some(ht) = ht {
                            node.image = ht.hover.clone();
                        }
                    } else if *interaction == Interaction::None {
                        if let Some(mut ha) = ha {
                            if let Some(fa) = ba {
                                node.image = fa.handles[fa.current_frame].clone();
                            } else if let Some(def) = &ha.default {
                                node.image = def.clone();
                            }
                            ha.elapsed = 0.0;
                            ha.current_frame = 0;
                        } else if let Some(ht) = ht {
                            if let Some(fa) = ba {
                                node.image = fa.handles[fa.current_frame].clone();
                            } else if let Some(def) = &ht.default {
                                node.image = def.clone();
                            }
                        } else if let Some(fa) = ba {
                            node.image = fa.handles[fa.current_frame].clone();
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn text_hover(mut query: Query<(&ButtonState, &mut super::runtime::RuntimeText), Changed<ButtonState>>) {
    for (button, mut rt) in &mut query {
        if button.hovered() {
            if let Some(hover_color) = rt.hover_color {
                rt.color = hover_color;
            }
        } else {
            rt.color = rt.base_color;
        }
    }
}

pub(super) fn dialogue_hint(
    mut ui: ResMut<crate::mm6::game::ui::UiState>,
    layers: Res<ScreenLayers>,
    assets: Res<GameAssets>,
    house: Option<Res<crate::mm6::game::ui::HouseProfile>>,
    npc: Option<Res<crate::mm6::game::actors::npc_dialogue::NpcProfile>>,
    buttons: Query<(
        &ButtonState,
        &RuntimeElement,
        Option<&super::bindings::HouseArt>,
        &Visibility,
    )>,
    mut last: Local<Option<u64>>,
) {
    use super::PropertySource;
    use openmm_data::assets::global_text::Label;
    if !matches!(ui.mode, UiMode::Building | UiMode::NpcDialogue) && last.is_none() {
        return;
    }
    let top = layers.top_modal_id();
    let hint = buttons
        .iter()
        .find_map(|(ButtonState(state), element, art, visibility)| {
            if *state == Interaction::None || *visibility == Visibility::Hidden || top != Some(&element.screen_id) {
                return None;
            }
            if let Some(super::bindings::HouseArt::Resident(slot)) = art {
                let person = house.as_ref()?.person(*slot)?;
                return Some(
                    assets
                        .data()
                        .text
                        .get(Label::ConverseWith)?
                        .replacen("%s", person.name, 1),
                );
            }
            let text = layers
                .screens
                .get(&element.screen_id)?
                .elements
                .get(element.index)?
                .as_text()?;
            npc.as_ref()?.resolve(text.source.strip_prefix("npc.")?)
        });
    if let Some(hint) = hint {
        ui.footer.set(&hint);
        *last = Some(ui.footer.generation);
    } else if last.take() == Some(ui.footer.generation) {
        ui.footer.clear();
    }
}

/// Dispatch on_hover actions via PendingActions on hover start.
/// Only active when the cursor is free (not grabbed by gameplay crosshair).
/// Maintains ScreenUiHovered flag every frame (not just on change)
/// so the world interaction system doesn't clear the footer while hovering.
pub(super) fn hover_actions(
    changed_query: Query<(&ButtonState, &RuntimeElement), Changed<ButtonState>>,
    all_query: Query<(&ButtonState, &RuntimeElement)>,
    layers: Res<ScreenLayers>,
    mut ui_hovered: ResMut<ScreenUiHovered>,
    mut actions: Option<MessageWriter<ScreenActions>>,
    cursor_query: Query<&bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
) {
    // Skip screen hover when cursor is grabbed (crosshair mode).
    let cursor_free = cursor_query
        .single()
        .is_ok_and(|c| matches!(c.grab_mode, bevy::window::CursorGrabMode::None));
    if !cursor_free {
        ui_hovered.0 = false;
        return;
    }

    // Check ALL hovered elements (not just changed) to keep the flag stable.
    let any_hovered = all_query.iter().any(|(button, rt_elem)| {
        button.hovered()
            && layers
                .input_screen(&rt_elem.screen_id)
                .is_some_and(|screen| !screen.elements[rt_elem.index].on_hover().is_empty())
    });
    ui_hovered.0 = any_hovered;

    // Dispatch actions only on hover start (Changed<ButtonState>).
    for (ButtonState(interaction), rt_elem) in &changed_query {
        if *interaction != Interaction::Hovered {
            continue;
        }
        let Some(screen) = layers.input_screen(&rt_elem.screen_id) else {
            continue;
        };
        let hover_actions: Vec<String> = screen.elements[rt_elem.index].on_hover().to_vec();
        if !hover_actions.is_empty() {
            actions.try_write(ScreenActions { actions: hover_actions });
        }
    }
}

/// Animate hover animations for elements currently being hovered.
pub(super) fn hover_animate_tick(
    time: Res<Time>,
    // Animation is triggered by Interaction on elements with RuntimeElement
    mut query: Query<
        (Entity, &ButtonState, Option<&Children>),
        (With<RuntimeElement>, Or<(With<HoverAnimation>, With<Children>)>),
    >,
    mut anim_query: Query<(&mut HoverAnimation, &mut ImageNode)>,
) {
    let delta = time.delta().as_secs_f32();
    for (entity, ButtonState(interaction), children) in &mut query {
        if !matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            continue;
        }

        // 1. Check main element
        if let Ok((mut anim, mut node)) = anim_query.get_mut(entity) {
            tick_anim(&mut anim, &mut node, delta);
        }

        // 2. Check children
        if let Some(children) = children {
            for child in children.iter() {
                if let Ok((mut anim, mut node)) = anim_query.get_mut(child) {
                    tick_anim(&mut anim, &mut node, delta);
                }
            }
        }
    }
}

fn tick_anim(anim: &mut HoverAnimation, node: &mut ImageNode, delta: f32) {
    anim.elapsed += delta;
    let n = anim.handles.len();
    if n == 0 {
        return;
    }

    let frame_idx_total = (anim.elapsed * anim.fps) as usize;

    let frame = if anim.ping_pong && n > 1 {
        let cycle_len = 2 * (n - 1);
        let idx_in_cycle = frame_idx_total % cycle_len;
        if idx_in_cycle < n {
            idx_in_cycle
        } else {
            cycle_len - idx_in_cycle
        }
    } else {
        frame_idx_total % n
    };

    if frame != anim.current_frame {
        anim.current_frame = frame;
        node.image = anim.handles[frame].clone();
    }
}

/// On click: swap to "clicked" texture (or hide if none), then fire actions after 200ms.
pub(super) fn screen_click(
    (mut save, assets, building): (
        Option<ResMut<crate::mm6::game::save::ActiveSave>>,
        Option<Res<GameAssets>>,
        Option<Res<crate::mm6::game::ui::BuildingScreen>>,
    ),
    mut commands: Commands,
    mut query: Query<
        (
            Entity,
            &ButtonState,
            &RuntimeElement,
            Option<&mut ImageNode>,
            Option<&ClickedTexture>,
            Option<&mut ClickedAnimation>,
        ),
        (Changed<ButtonState>, With<ScreenButton>),
    >,
    layers: Res<ScreenLayers>,
    mut ui_sound: Option<bevy::ecs::message::MessageWriter<crate::mm6::game::sound::effects::PlayUiSoundEvent>>,
    sound_manager: Option<Res<crate::mm6::game::sound::SoundManager>>,
    mut actions: Option<bevy::ecs::message::MessageWriter<ScreenActions>>,
) {
    for (entity, ButtonState(interaction), rt_elem, mut image_node, clicked_tex, mut clicked_anim) in &mut query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(screen) = layers.input_screen(&rt_elem.screen_id).or_else(|| {
            // Portraits remain accessible when a modal supports changing members.
            if rt_elem.screen_id == "ingame"
                && layers.top_modal_id().is_some_and(|id| {
                    matches!(id, "spellbook" | "chdetails" | "turnbattle" | "npc_speak" | "chest")
                        || building.as_ref().is_some_and(|b| b.0 == id)
                })
            {
                let s = layers.screens.get("ingame")?;
                let image = s.elements.get(rt_elem.index)?.as_image()?;
                if image.bindings.get("source")?.as_str() == "party.portrait" {
                    return Some(s);
                }
            }
            None
        }) else {
            continue;
        };
        let elem = &screen.elements[rt_elem.index];
        if elem.on_click().is_empty() && clicked_tex.is_none() {
            continue;
        }

        // A held reward takes the portrait click before house or party selection.
        if let Some(save) = save.as_mut()
            && save.party.cursor_item().is_some()
            && let Some(assets) = &assets
            && let Some(image) = elem.as_image()
            && image.bindings.get("source").is_some_and(|s| s == "party.portrait")
            && let Some(member) = image.bindings.get("member").and_then(|s| s.parse().ok())
        {
            if !save.party.store_cursor_item(assets.assets(), member)
                && let Some(sound_id) = resolve_click_sound_id("error", sound_manager.as_deref())
            {
                ui_sound.try_write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
            }
            continue;
        }

        info!("screen click [{}/{}]", rt_elem.screen_id, elem.id());

        if let Some(img) = elem.as_image()
            && let Some(sound_id) = resolve_click_sound_id(&img.click_sound, sound_manager.as_deref())
            && let Some(ref mut sound) = ui_sound
        {
            sound.write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
        }

        // Swap to "clicked" texture if available.
        let has_click_visual = clicked_tex.is_some() || clicked_anim.is_some();
        if has_click_visual && let Some(ref mut node) = image_node {
            if let Some(ref mut ca) = clicked_anim {
                ca.elapsed = 0.0;
                ca.current_frame = 0;
                node.image = ca.handles[0].clone();
            } else if let Some(ct) = clicked_tex {
                node.image = ct.clicked.clone();
            }
        }

        let mut click_actions = elem.on_click().to_vec();
        // New Game dispatches on mouse-down even when the button has pressed art.
        if (!has_click_visual || matches!(rt_elem.screen_id.as_str(), "segue" | "makeme"))
            && !click_actions.is_empty()
            && let Some(ref mut act) = actions
        {
            act.write(ScreenActions {
                actions: std::mem::take(&mut click_actions),
            });
        }
        if has_click_visual {
            commands.entity(entity).insert(ClickFlash {
                timer: Timer::from_seconds(0.2, TimerMode::Once),
                pending_actions: click_actions,
            });
        }
    }
}

fn resolve_click_sound_id(
    click_sound: &str,
    sound_manager: Option<&crate::mm6::game::sound::SoundManager>,
) -> Option<u32> {
    let sound = click_sound.trim();
    if sound.is_empty() {
        return None;
    }

    if let Some(raw_id) = sound.strip_prefix('#') {
        return raw_id.trim().parse::<u32>().ok();
    }

    sound_manager.and_then(|sm| {
        let info = sm.dsounds.get_by_name(sound);
        if info.is_none() {
            warn!("click sound '{}' not found in dsounds", sound);
        }
        info.map(|s| s.sound_id)
    })
}

use crate::mm6::game::controls::{Action, Controls};

/// Check keyboard shortcuts first, then controller actions on the active gameplay screen.
pub(super) fn screen_keys(
    mut keyboard: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut repeat: Local<Option<(KeyCode, KeyCode)>>,
    inspecting: Option<Res<super::inspection::Inspecting>>,
    creation: Option<Res<crate::mm6::game::ui::party_creation::PartyCreationState>>,
    keys: Res<ButtonInput<KeyCode>>,
    input: Controls,
    ui: Res<crate::mm6::game::ui::UiState>,
    world: Option<Res<crate::mm6::game::state::WorldState>>,
    layers: Res<ScreenLayers>,
    mut actions: Option<MessageWriter<ScreenActions>>,
    console_state: Option<Res<super::debug::console::ConsoleState>>,
) {
    // Arm only on a fresh gameplay press. A menu, inspection or console cancels
    // the hold so typing in another screen cannot attack on return.
    let held = repeat.take();
    // MM6.exe 0x42ae5a tests presses for A/S. Consume even blocked events
    // and coalesce a slow frame's keyboard repeats into at most one attempt.
    let mut repeated = false;
    for event in keyboard.read() {
        repeated |= event.repeat && event.state.is_pressed() && held.is_some_and(|(key, _)| key == event.key_code);
    }
    if creation.is_some_and(|cs| cs.editing_name()) {
        return;
    }
    // If console is open, block all screen key bindings.
    if let Some(state) = console_state
        && state.open
    {
        return;
    }

    if inspecting.is_some_and(|s| s.held) {
        return;
    }
    let back = input.pads.iter().any(|pad| pad.just_pressed(GamepadButton::East))
        && (layers.top_modal_id() != Some("turnbattle")
            || input.layout().buttons(Action::Interact).contains(&GamepadButton::East));
    let cycle = matches!(ui.mode, UiMode::Building | UiMode::NpcDialogue)
        && input.pads.iter().any(|pad| pad.just_pressed(GamepadButton::North));
    for screen in layers.keyboard_targets() {
        for (key_name, action_strings) in &screen.keys {
            let Some(code) = crate::mm6::game::controls::parse_key_code(key_name) else {
                continue;
            };
            let hud = matches!(screen.id.as_str(), "playing" | "turnbattle")
                .then(|| Action::hud(key_name))
                .flatten();
            let physical = match hud {
                Some(action) => input.key(action),
                None => {
                    (keys.just_pressed(code) || (back && code == KeyCode::Escape) || (cycle && code == KeyCode::Tab))
                        .then_some(code)
                }
            };
            if let Some(key) = physical {
                if screen.id == "playing"
                    && ui.mode == UiMode::World
                    && !layers.has_modal()
                    && matches!(hud, Some(Action::Attack | Action::Cast))
                {
                    *repeat = Some((key, code));
                }
                info!("screen key [{}]: {}", screen.id, key_name);
                actions.try_write(ScreenActions {
                    actions: action_strings.clone(),
                });
                return; // one key per frame
            }
        }
    }

    let (screen, battle) = match (ui.mode, layers.top_modal_id()) {
        (UiMode::World, None) => ("playing", false),
        (UiMode::TurnBattle, Some("turnbattle")) => ("turnbattle", true),
        _ => return,
    };
    // A targeted interaction can itself issue an attack. Never add a second, untargeted one.
    if !battle && (input.just(Action::Search) || input.just(Action::Interact)) {
        return;
    }
    if !battle && layers.input_screen("playing").is_some() && input.pad(Action::Options) {
        actions.try_write(ScreenActions {
            actions: vec![r#"ShowScreen("ingame_menu_options")"#.into()],
        });
        return;
    }
    if !battle
        && let Some((key, code)) = held
        && keys.pressed(key)
        && let Some(bindings) = layers
            .input_screen(screen)
            .and_then(|s| s.keys.get(crate::mm6::game::controls::get_key_name(code)?))
    {
        *repeat = held;
        if repeated {
            actions.try_write(ScreenActions {
                actions: bindings.clone(),
            });
            return;
        }
    }
    let flying = world.is_some_and(|w| w.player.fly_mode);
    let Some(layer) = layers.input_screen(screen) else {
        return;
    };
    for (name, bindings) in &layer.keys {
        let Some(action) = Action::hud(name) else { continue };
        // The analog triggers double as climb and descend during flight.
        let pressed = match action {
            Action::Attack if flying => input.pad_except(action, Action::FlyUp),
            Action::Cast if flying => input.pad_except(action, Action::FlyDown),
            _ => input.pad(action),
        };
        if pressed {
            actions.try_write(ScreenActions {
                actions: bindings.clone(),
            });
            return;
        }
    }
}

/// Tick flash timers — restore default texture/visibility and fire pending actions.
pub(super) fn click_flash_tick(
    mut commands: Commands,
    time: Res<Time>,
    layers: Res<ScreenLayers>,
    mut query: Query<
        (
            Entity,
            &RuntimeElement,
            &mut ClickFlash,
            &mut Visibility,
            &ButtonState,
            Option<&mut ImageNode>,
            Option<&ClickedTexture>,
            Option<&mut ClickedAnimation>,
            Option<&HoverTexture>,
            Option<&mut HoverAnimation>,
            Option<&super::runtime::FrameAnimation>,
            Option<&Children>,
        ),
        With<RuntimeElement>,
    >,
    mut child_image_query: Query<
        (
            &mut ImageNode,
            Option<&ClickedTexture>,
            Option<&mut ClickedAnimation>,
            Option<&HoverTexture>,
            Option<&mut HoverAnimation>,
            Option<&super::runtime::FrameAnimation>,
        ),
        Without<RuntimeElement>,
    >,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    for (
        entity,
        element,
        mut flash,
        mut vis,
        ButtonState(interaction),
        mut image_node,
        clicked_tex,
        mut clicked_anim,
        hover_tex,
        hover_anim,
        base_anim,
        children,
    ) in &mut query
    {
        if let Some(ref mut ca) = clicked_anim {
            tick_clicked_anim(ca, image_node.as_deref_mut(), time.delta_secs());
        }

        flash.timer.tick(time.delta());
        if !flash.timer.just_finished() {
            continue;
        }

        // Restore default texture or visibility.
        if let Some(node) = image_node.as_mut() {
            let default_tex = clicked_tex
                .and_then(|ct| ct.default.clone())
                .or_else(|| clicked_anim.as_ref().and_then(|ca| ca.default.clone()))
                .or_else(|| base_anim.as_ref().map(|ba| ba.handles[ba.current_frame].clone()));

            if let Some(default) = default_tex {
                let hovering = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
                if hovering {
                    if let Some(ht) = hover_tex {
                        node.image = ht.hover.clone();
                    } else if let Some(ha) = &hover_anim {
                        node.image = ha.handles[ha.current_frame].clone();
                    } else {
                        node.image = default;
                    }
                } else {
                    node.image = default;
                }
            } else if clicked_tex.is_some() || clicked_anim.is_some() {
                **node = super::elements::screen_image(None);
            }
        }
        if let Some(children) = children {
            let mut restored = false;
            for child in children.iter() {
                if let Ok((mut node, ct, mut ca, ht, ha, ba)) = child_image_query.get_mut(child) {
                    if let Some(ref mut ca) = ca {
                        tick_clicked_anim(ca, Some(&mut node), time.delta_secs());
                    }
                    if flash.timer.just_finished() {
                        // Restore default
                        let default_tex = ct
                            .and_then(|ct| ct.default.clone())
                            .or_else(|| ca.as_ref().and_then(|ca| ca.default.clone()))
                            .or_else(|| ba.as_ref().map(|ba| ba.handles[ba.current_frame].clone()));

                        if let Some(default) = default_tex {
                            let hovering = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
                            if hovering {
                                if let Some(ht) = ht {
                                    node.image = ht.hover.clone();
                                } else if let Some(ha) = ha {
                                    node.image = ha.handles[ha.current_frame].clone();
                                } else {
                                    node.image = default;
                                }
                            } else {
                                node.image = default;
                            }
                            restored = true;
                        } else if ct.is_some() || ca.is_some() {
                            *node = super::elements::screen_image(None);
                            restored = true;
                        }
                    }
                }
            }
            if !restored && flash.timer.just_finished() {
                *vis = Visibility::Inherited;
            }
        } else if flash.timer.just_finished() {
            *vis = Visibility::Inherited;
        }

        if flash.timer.just_finished() {
            let p_actions: Vec<String> = std::mem::take(&mut flash.pending_actions);
            commands.entity(entity).remove::<ClickFlash>();

            if !p_actions.is_empty() && layers.input_screen(&element.screen_id).is_some() {
                actions.try_write(ScreenActions { actions: p_actions });
            }
        }
    }
}

fn tick_clicked_anim(anim: &mut ClickedAnimation, node: Option<&mut ImageNode>, delta: f32) {
    anim.elapsed += delta;
    let frame = (anim.elapsed * anim.fps) as usize % anim.handles.len();
    if frame != anim.current_frame {
        anim.current_frame = frame;
        if let Some(node) = node {
            node.image = anim.handles[frame].clone();
        }
    }
}

#[derive(SystemParam)]
pub(super) struct ScreenActionParams<'w, 's> {
    pub layers: ResMut<'w, ScreenLayers>,
    pub layer_entities: Query<
        'w,
        's,
        (
            Entity,
            &'static ScreenLayer,
            Has<crate::mm6::game::sound::music::MusicVolume>,
        ),
    >,
    pub sprite_query: Query<'w, 's, (&'static RuntimeElement, &'static mut Visibility)>,
    pub cfg: ResMut<'w, GameConfig>,
    pub game_assets: Res<'w, GameAssets>,
    pub ui_assets: ResMut<'w, UiAssets>,
    pub images: ResMut<'w, Assets<Image>>,
    pub audio_sources: ResMut<'w, Assets<AudioSource>>,
    pub exit_writer: bevy::ecs::message::MessageWriter<'w, bevy::app::AppExit>,
    pub world_state: Option<Res<'w, crate::mm6::game::state::WorldState>>,
    pub event_queue: Option<ResMut<'w, crate::mm6::game::events::scripting::EventQueue>>,
    pub sound_manager: Option<Res<'w, crate::mm6::game::sound::SoundManager>>,
    pub cursor_query: Query<'w, 's, &'static mut CursorOptions, With<PrimaryWindow>>,
    pub npc: Option<ResMut<'w, crate::mm6::game::actors::npc_dialogue::NpcProfile>>,
    pub map_events: Option<Res<'w, crate::mm6::game::events::MapEvents>>,
    pub rest: MessageWriter<'w, crate::mm6::game::events::rest::Command>,
    pub skills: MessageWriter<'w, crate::mm6::game::events::skills::Command>,
    pub turns: MessageWriter<'w, crate::mm6::game::player::party::turns::Command>,
    pub spells: MessageWriter<'w, super::spellbook::Command>,
    pub hire_commands: MessageWriter<'w, crate::mm6::game::ui::npc_dialogue::hire::Command>,
    pub house_commands: MessageWriter<'w, crate::mm6::game::events::houses::HouseAction>,
    pub house: Option<ResMut<'w, crate::mm6::game::ui::HouseProfile>>,
    pub journal: ResMut<'w, crate::mm6::game::ui::journal::Journal>,
    pub clock: Res<'w, Time<Real>>,
    pub save_manager: ResMut<'w, crate::mm6::game::save::slots::SaveManager>,
}

/// The input node can differ from the image. Keep the resolved state on the
/// element so hover, animation and click systems all observe the same changes.
#[derive(Component, Default, PartialEq)]
pub(super) struct ButtonState(Interaction);

impl ButtonState {
    pub(super) fn hovered(&self) -> bool {
        matches!(self.0, Interaction::Hovered | Interaction::Pressed)
    }
}

#[derive(Component)]
pub(super) struct InputNode(pub Entity);

pub(super) fn resolve_buttons(
    focus: Res<super::gamepad::Focus>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut world_press: Local<bool>,
    cursors: Query<&CursorOptions, With<PrimaryWindow>>,
    mut buttons: Query<(Entity, Option<&InputNode>, &mut ButtonState)>,
    interactions: Query<&Interaction>,
) {
    // Bevy still reports hits at the hidden pointer while mouse look owns the cursor.
    let grabbed = cursors
        .single()
        .is_ok_and(|c| c.grab_mode != bevy::window::CursorGrabMode::None);
    // A world click can free the cursor while the button is still down. Bevy keeps
    // reporting that press, so ignore it until release or a new click.
    let held = mouse.is_some_and(|m| m.pressed(MouseButton::Left) && !m.just_pressed(MouseButton::Left));
    *world_press = grabbed || *world_press && held;
    for (entity, input, mut state) in &mut buttons {
        let target = input.map_or(entity, |node| node.0);
        let interaction = match focus.target {
            Some(id) if id == entity && focus.select => Interaction::Pressed,
            Some(id) if id == entity => Interaction::Hovered,
            Some(_) => Interaction::None,
            None if *world_press => Interaction::None,
            None => interactions.get(target).copied().unwrap_or_default(),
        };
        state.set_if_neq(ButtonState(interaction));
    }
}

/// Process queued actions with full system access (commands, layers, entities, exit).
/// Uses the scripting executor for Compare/Else/End control flow.
pub(super) fn process_pending_actions(
    mut confirm: Local<Option<(bool, f64)>>,
    state: Res<State<crate::mm6::GameState>>,
    time: Res<Time>,
    mut commands: Commands,
    mut actions_set: ParamSet<(MessageReader<ScreenActions>, Option<MessageWriter<ScreenActions>>)>,
    mut params: ScreenActionParams,
    mut ui_action_set: ParamSet<(
        Option<ResMut<crate::mm6::game::ui::UiState>>,
        MessageWriter<crate::mm6::game::ui::party_creation::CreationAction>,
    )>,
) {
    use super::scripting::Action;

    let actions_to_process: Vec<ScreenActions> = actions_set.p0().read().cloned().collect();
    if params.house.as_ref().is_some_and(|h| h.departure.is_some()) {
        return;
    }
    let mut actions = actions_set.p1();

    for event in actions_to_process {
        let action_strings = event.actions.clone();

        // Build script context from available resources.
        let default_vars = crate::mm6::game::state::state::GameVariables::default();
        let vars = params
            .world_state
            .as_ref()
            .map(|ws| &ws.game_vars)
            .unwrap_or(&default_vars);
        let config_flags = build_config_flags(&params.cfg);
        let ctx = super::scripting::ScriptContext {
            vars,
            config_flags: &config_flags,
        };

        let actions_list = super::scripting::execute_actions(&action_strings, &ctx);

        for action in actions_list {
            let in_game = *state.get() == crate::mm6::GameState::Game;
            let action = match action {
                Action::CancelLoad if in_game => Action::CloseWindow,
                Action::CancelLoad => Action::LoadScreen("menu".into()),
                other => other,
            };
            let pending = confirm.take();
            match action {
                Action::CancelLoad => unreachable!(),
                Action::SaveGame => {
                    if in_game
                        && params.layers.top_modal_id() == Some("menu_save")
                        && let Some(destination) = params.save_manager.confirm()
                    {
                        let mode = ui_action_set.p0().as_ref().map(|ui| ui.mode);
                        for id in ["menu_save", "ingame_menu_options"] {
                            hide_screen(
                                id,
                                &mut commands,
                                &mut params.layers,
                                &params.layer_entities,
                                &mut params.cursor_query,
                                mode,
                                &mut actions,
                            );
                        }
                        params.ui_assets.invalidate_save_preview(&destination.stem());
                        commands.run_system_cached_with(crate::mm6::game::save::write::checkpoint, destination);
                    }
                }
                Action::ConfirmNewGame | Action::ConfirmQuit => {
                    use openmm_data::assets::global_text::Label;
                    if !in_game || params.layers.top_modal_id() != Some("ingame_menu_options") {
                        continue;
                    }
                    let new_game = matches!(action, Action::ConfirmNewGame);
                    let now = time.elapsed_secs_f64();
                    if pending.is_some_and(|(new, until)| new == new_game && now < until) {
                        commands.insert_resource(super::setup::ReturnToMenu(if new_game { "segue" } else { "menu" }));
                        commands.set_state(crate::mm6::GameState::Menu);
                        if let Some(mut ui) = ui_action_set.p0() {
                            ui.footer.dismiss_status();
                        }
                    } else {
                        *confirm = Some((new_game, now + 3.));
                        let key = if new_game {
                            Label::ConfirmNewGame
                        } else {
                            Label::ConfirmQuit
                        };
                        if let Some(mut ui) = ui_action_set.p0()
                            && let Some(prompt) = params.game_assets.data().text.get(key)
                        {
                            ui.footer.set_status(prompt, 3., now);
                        }
                    }
                }
                Action::Advanced => {
                    if *state.get() == crate::mm6::GameState::Menu {
                        super::welcome::open(&mut commands);
                    }
                }
                Action::Quit => {
                    info!("action: Quit");
                    params.exit_writer.write(bevy::app::AppExit::Success);
                }
                Action::NewGame(cfg) => {
                    info!("action: NewGame({cfg:?})");
                    match crate::mm6::game::save::ActiveSave::new_campaign(&params.game_assets) {
                        Ok(mut save) => {
                            if let Err(reason) = save.finish_creation(&params.game_assets, true) {
                                error!("Cannot equip default party: {reason}");
                                continue;
                            }
                            save.start_campaign(&mut commands);
                        }
                        Err(e) => error!("Could not start campaign: {e}"),
                    }
                }
                Action::LoadGame(name) => {
                    info!("action: LoadGame(\"{}\")", name);
                    let path = crate::mm6::game::save::slots::slot_path(&name);
                    crate::mm6::game::save::try_load_save(&mut commands, path);
                }
                Action::LoadSelectedGame => {
                    if let Some(path) = params.save_manager.selected_path() {
                        crate::mm6::game::save::try_load_save(&mut commands, path);
                    }
                }
                Action::SelectSave(idx) => {
                    if params.save_manager.select(idx, params.clock.elapsed_secs_f64())
                        && let Some(path) = params.save_manager.selected_path()
                    {
                        crate::mm6::game::save::try_load_save(&mut commands, path);
                    }
                }
                Action::MoveSaveSelection(delta) => params.save_manager.move_selection(delta),
                Action::SaveScrollUp => {
                    params.save_manager.scroll_up();
                }
                Action::SaveScrollDown => {
                    params.save_manager.scroll_down();
                }
                Action::LoadScreen(id) => {
                    info!("action: LoadScreen(\"{}\")", id);
                    if id == "menu_load" {
                        params.save_manager.refresh();
                    }
                    load_screen_replace_all(
                        &id,
                        &mut commands,
                        &mut params.layers,
                        &params.layer_entities,
                        &mut params.ui_assets,
                        &params.game_assets,
                        &mut params.images,
                        &mut params.audio_sources,
                        &params.cfg,
                        &mut params.cursor_query,
                        &mut actions,
                    );
                }
                Action::NpcTopic(_) | Action::DayTopic | Action::NewsTopic => {
                    if !ui_action_set.p0().is_some_and(|ui| ui.mode == UiMode::NpcDialogue) {
                        continue;
                    }
                    let Some(npc) = params.npc.as_mut() else {
                        continue;
                    };
                    use crate::mm6::game::events::houses::HouseAction;
                    if npc.refused() {
                        if let Action::NpcTopic(index) = action {
                            params
                                .hire_commands
                                .write(crate::mm6::game::ui::npc_dialogue::hire::Command::Persuade(index));
                        }
                        continue;
                    }
                    if npc.follower.is_some() && matches!(action, Action::NpcTopic(0)) {
                        params
                            .hire_commands
                            .write(crate::mm6::game::ui::npc_dialogue::hire::Command::UseAbility);
                        continue;
                    }
                    if npc.recruiting {
                        if matches!(action, Action::NpcTopic(0)) {
                            params
                                .hire_commands
                                .write(crate::mm6::game::ui::npc_dialogue::hire::Command::Info);
                        }
                        continue;
                    }
                    if npc.offer.is_some() {
                        if matches!(action, Action::NpcTopic(0)) && npc.invitation.is_some() {
                            params.house_commands.write(HouseAction::Accept);
                        }
                        continue;
                    }
                    // The arena uses the normal advice row as its fourth difficulty.
                    let action = if matches!(action, Action::DayTopic) && npc.arena_choices() {
                        Action::NpcTopic(3)
                    } else {
                        action
                    };
                    match action {
                        Action::NpcTopic(index) => {
                            if let Some((id, _)) = npc.topics.get(index)
                                && (npc.native_topic(*id)
                                    || params
                                        .game_assets
                                        .data()
                                        .houses
                                        .as_ref()
                                        .is_some_and(|db| db.services.offer(*id).is_some()))
                            {
                                params.house_commands.write(HouseAction::Offer(*id));
                                continue;
                            }
                            if let Some((id, _)) = npc.topics.get(index)
                                && let Some(global) = params.map_events.as_ref().and_then(|me| me.global.as_ref())
                                && let Some(queue) = params.event_queue.as_mut()
                            {
                                queue.select_topic(*id, global);
                            }
                        }
                        Action::NewsTopic => {
                            if let Some((_, reply)) = &npc.news {
                                npc.greeting_text = Some(reply.clone());
                            }
                        }
                        Action::DayTopic => npc.greeting_text = npc.day_text.clone(),
                        _ => unreachable!(),
                    }
                }
                Action::Hire(command) => {
                    params.hire_commands.write(command);
                }
                Action::Rest(command) => {
                    params.rest.write(command);
                }
                Action::Skill(command) => {
                    params.skills.write(command);
                }
                Action::Party(command) => {
                    if ui_action_set
                        .p0()
                        .is_some_and(|ui| matches!(ui.mode, UiMode::Building | UiMode::NpcDialogue))
                    {
                        use crate::mm6::game::{events::houses::HouseAction, player::party::turns::Command};
                        let target = match command {
                            Command::Select(i) | Command::Portrait(i) => Some(i),
                            Command::Next => None,
                            _ => continue,
                        };
                        params.house_commands.write(HouseAction::Select(target));
                    } else {
                        params.turns.write(command);
                    }
                }
                Action::MapBook(command) => commands.trigger(command),
                Action::Spell(command) => {
                    params.spells.write(command);
                }
                Action::ConfirmTransition => {
                    if params.layers.top_modal_id() == Some("transition")
                        && ui_action_set.p0().is_some_and(|ui| ui.mode == UiMode::Transition)
                        && let Some(house) = params.house.as_mut()
                    {
                        if let Some(trip) = &mut house.journey {
                            trip.confirmed = true;
                        } else if let Some(passage) = &mut house.passage {
                            passage.confirmed = true;
                        }
                    }
                }
                Action::House(command) => {
                    params.house_commands.write(command);
                }
                Action::Resident(index) => {
                    if ui_action_set.p0().is_some_and(|ui| ui.mode == UiMode::Building)
                        && let Some(house) = params.house.as_mut()
                        && let Some(id) = house.select_person(index)
                        && let Some(queue) = params.event_queue.as_mut()
                    {
                        queue.speak_to(id);
                    }
                }
                Action::ScrollAwards(delta) => {
                    if params.layers.input_screen("chdetails_awards").is_some() {
                        commands.write_message(super::inventory::details::ScrollAwards(delta));
                    }
                }
                Action::TurnPage(delta) => params.journal.turn(delta),
                Action::Journal(section) => params.journal.select(section),
                Action::ShowScreen(id) => {
                    if id == "menu_save" {
                        if !in_game || params.layers.top_modal_id() != Some("ingame_menu_options") {
                            continue;
                        }
                        params.save_manager.begin_save(&params.game_assets.data().text);
                    } else if id == "menu_load" {
                        params.save_manager.refresh();
                    }
                    if matches!(id.as_str(), "ingame_menu_map" | "spellbook")
                        && let Some(mut ui) = ui_action_set.p0()
                    {
                        ui.footer.dismiss_status();
                    }
                    info!("action: ShowScreen(\"{}\")", id);
                    show_screen(
                        &id,
                        &mut commands,
                        &mut params.layers,
                        &mut params.ui_assets,
                        &params.game_assets,
                        &mut params.images,
                        &mut params.audio_sources,
                        &params.cfg,
                        &mut params.cursor_query,
                        &mut actions,
                    );
                }
                Action::HideScreen(id) => {
                    info!("action: HideScreen(\"{}\")", id);
                    let ui_mode = ui_action_set.p0().as_ref().map(|ui| ui.mode);
                    hide_screen(
                        &id,
                        &mut commands,
                        &mut params.layers,
                        &params.layer_entities,
                        &mut params.cursor_query,
                        ui_mode,
                        &mut actions,
                    );
                }
                Action::ShowSprite(id) => {
                    for (marker, mut vis) in &mut params.sprite_query {
                        if marker.matches_target(&id) {
                            *vis = Visibility::Inherited;
                        }
                    }
                }
                Action::HideSprite(id) => {
                    for (marker, mut vis) in &mut params.sprite_query {
                        if marker.matches_target(&id) {
                            *vis = Visibility::Hidden;
                        }
                    }
                }
                Action::EvtProxy(raw) => {
                    if let Some(ref mut q) = params.event_queue {
                        info!("action: EvtProxy(\"{}\")", raw);
                        proxy_evt_action(&raw, q);
                    }
                }
                Action::SaveConfig(key, value) => {
                    info!("action: SaveConfig(\"{}\", \"{}\")", key, value);
                    match key.as_str() {
                        "skipIntro" | "skip_intro" => {
                            params.cfg.skip_intro = value == "true";
                        }
                        "skipLogo" | "skip_logo" => {
                            params.cfg.skip_logo = value == "true";
                        }
                        "debug" => {
                            params.cfg.debug = value == "true";
                        }
                        _ => {
                            warn!("SaveConfig: unknown key '{}'", key);
                        }
                    }
                    if let Err(e) = params.cfg.save() {
                        error!("SaveConfig: failed to save: {}", e);
                    }
                }
                Action::CloseWindow => {
                    info!("action: CloseWindow");
                    let top_modal_id = params.layers.top_modal_id().map(str::to_string);
                    let ui_mode = ui_action_set.p0().as_ref().map(|ui| ui.mode);
                    let target = resolve_close_window_target(top_modal_id.as_deref(), ui_mode);
                    match target {
                        CloseWindowTarget::NextEnding(stage) => {
                            if let Some(mut ui) = ui_action_set.p0() {
                                ui.mode = UiMode::Ending(stage);
                            }
                        }
                        CloseWindowTarget::Menu => {
                            commands.insert_resource(super::setup::ReturnToMenu("menu"));
                            commands.set_state(crate::mm6::GameState::Menu);
                        }
                        CloseWindowTarget::UiModeWorld => {
                            if ui_mode == Some(UiMode::Building)
                                && let Some(mut ui) = ui_action_set.p0()
                            {
                                ui.footer.dismiss_status();
                            }
                            if ui_mode == Some(UiMode::Building) && params.house.as_mut().is_some_and(|h| h.back()) {
                                continue;
                            }
                            if let Some(queue) = params.event_queue.as_mut() {
                                queue.take_dialogue();
                            }
                            if ui_mode == Some(UiMode::NpcDialogue)
                                && let Some(npc) = params.npc.as_mut()
                                && npc.offer.take().is_some()
                            {
                                npc.invitation = None;
                                npc.greeting_text = None;
                                continue;
                            }
                            if ui_mode == Some(UiMode::NpcDialogue)
                                && params.house.as_ref().is_some_and(|h| !h.direct_dialogue)
                                && let Some(mut ui) = ui_action_set.p0()
                            {
                                commands.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcPortrait>();
                                commands.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcProfile>();
                                crate::mm6::game::ui::set_ui_mode(&mut ui, &mut params.cursor_query, UiMode::Building);
                                continue;
                            }
                            let destination = if ui_mode == Some(UiMode::NpcDialogue) {
                                params.npc.as_ref().map_or(UiMode::World, |npc| npc.return_mode)
                            } else {
                                UiMode::World
                            };
                            if let Some(ref mut ui) = ui_action_set.p0() {
                                crate::mm6::game::ui::set_ui_mode(ui, &mut params.cursor_query, destination);
                            }
                            if let Some(ref modal_id) = top_modal_id {
                                hide_screen(
                                    modal_id,
                                    &mut commands,
                                    &mut params.layers,
                                    &params.layer_entities,
                                    &mut params.cursor_query,
                                    Some(destination),
                                    &mut actions,
                                );
                            }
                            commands.remove_resource::<crate::mm6::game::ui::OverlayImage>();
                            commands.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcPortrait>();
                            commands.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcProfile>();
                            commands.remove_resource::<crate::mm6::game::ui::HouseProfile>();
                        }
                        CloseWindowTarget::TopModal(top_modal_id) => {
                            hide_screen(
                                &top_modal_id,
                                &mut commands,
                                &mut params.layers,
                                &params.layer_entities,
                                &mut params.cursor_query,
                                ui_mode,
                                &mut actions,
                            );
                        }
                        CloseWindowTarget::None => {}
                    }
                }
                Action::PlaySoundNamed(ref name) => {
                    push_sound_by_name(name, params.sound_manager.as_deref(), &mut params.event_queue);
                }
                Action::EnterTurnBattle => {
                    info!("action: EnterTurnBattle");
                    if let Some(ref mut ui) = ui_action_set.p0() {
                        crate::mm6::game::ui::set_ui_mode(
                            ui,
                            &mut params.cursor_query,
                            crate::mm6::game::ui::UiMode::TurnBattle,
                        );
                    }
                }
                Action::Creation(action) => {
                    ui_action_set.p1().write(action);
                }
                Action::Unknown(s) => warn!("Unknown screen action: {s}"),
                Action::Compare(_) | Action::Else | Action::End => {} // consumed by execute_actions
            }
        }
    }
}

/// Build config flags set from GameConfig for condition evaluation.
/// Resolve a dsounds name to a sound ID and push it to the event queue.
fn push_sound_by_name(
    name: &str,
    sound_manager: Option<&crate::mm6::game::sound::SoundManager>,
    event_queue: &mut Option<ResMut<crate::mm6::game::events::scripting::EventQueue>>,
) {
    if let Some(sm) = sound_manager
        && let Some(info) = sm.dsounds.get_by_name(name)
        && let Some(eq) = event_queue
    {
        eq.push_single(openmm_data::evt::GameEvent::PlaySound {
            sound_id: info.sound_id,
        });
    } else if sound_manager.is_some() {
        warn!("PlaySoundNamed: '{}' not found in dsounds", name);
    }
}

fn build_config_flags(cfg: &GameConfig) -> std::collections::HashSet<String> {
    let mut flags = std::collections::HashSet::new();
    if cfg.skip_intro {
        flags.insert("skip_intro".into());
    }
    if cfg.skip_logo {
        flags.insert("skip_logo".into());
    }
    if cfg.debug {
        flags.insert("debug".into());
    }
    if cfg.console {
        flags.insert("console".into());
    }
    flags
}

/// Proxy an `evt:` action string to the EVT EventQueue.
fn proxy_evt_action(evt_str: &str, event_queue: &mut crate::mm6::game::events::scripting::EventQueue) {
    use openmm_data::evt::GameEvent;

    let s = evt_str.trim();

    for name in ["CharacterAnimation", "ShowFace"] {
        if let Some((target, id)) = s
            .strip_prefix(name)
            .and_then(|v| v.strip_prefix('('))
            .and_then(|v| v.strip_suffix(')'))
            .and_then(|v| v.split_once(','))
        {
            use openmm_data::enums::EvtTargetCharacter;
            let player = match target.trim() {
                "active" => Some(EvtTargetCharacter::Active),
                "party" => Some(EvtTargetCharacter::Party),
                other => other.parse().ok().and_then(EvtTargetCharacter::from_u8),
            };
            if let (Some(target), Ok(id)) = (player, id.trim().parse::<u8>()) {
                let player = target as u8;
                event_queue.push_single(if name == "ShowFace" {
                    GameEvent::ShowFace {
                        player,
                        expression: id.into(),
                    }
                } else {
                    GameEvent::CharacterAnimation { player, anim_id: id }
                });
                return;
            }
        }
    }

    // PlaySound(id)
    if let Some(rest) = s.strip_prefix("PlaySound(").and_then(|r| r.strip_suffix(')'))
        && let Ok(id) = rest.trim().parse::<u32>()
    {
        event_queue.push_single(GameEvent::PlaySound { sound_id: id });
        return;
    }

    // Hint("text")
    if let Some(text) = super::scripting::parse_string_arg(s, "Hint") {
        event_queue.push_single(GameEvent::Hint {
            str_id: 0,
            text: text.to_string(),
        });
        return;
    }

    // StatusText("text")
    if let Some(text) = super::scripting::parse_string_arg(s, "StatusText") {
        event_queue.push_single(GameEvent::StatusText {
            str_id: 0,
            text: text.to_string(),
        });
        return;
    }

    warn!("evt: unknown proxy action: '{}'", s);
}

#[cfg(test)]
mod tests {
    use super::{CloseWindowTarget, resolve_close_window_target};
    use crate::mm6::game::ui::UiMode;

    #[test]
    fn grabbed_cursor_blocks_pointer_but_keeps_gamepad_selection() {
        use super::{ButtonState, Interaction, ScreenButton, resolve_buttons};
        use crate::mm6::screens::gamepad::Focus;
        use bevy::prelude::*;
        use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

        let mut app = App::new();
        app.init_resource::<Focus>().add_systems(Update, resolve_buttons);
        let window = app.world_mut().spawn((PrimaryWindow, CursorOptions::default())).id();
        let button = app.world_mut().spawn((ScreenButton, Interaction::Pressed)).id();
        for (mode, expected) in [
            (CursorGrabMode::None, Interaction::Pressed),
            (CursorGrabMode::Confined, Interaction::None),
            (CursorGrabMode::Locked, Interaction::None),
        ] {
            app.world_mut().get_mut::<CursorOptions>(window).unwrap().grab_mode = mode;
            app.update();
            assert_eq!(app.world().get::<ButtonState>(button).unwrap().0, expected);
        }

        app.world_mut().entity_mut(button).insert(Interaction::None);
        let mut focus = app.world_mut().resource_mut::<Focus>();
        focus.target = Some(button);
        focus.select = true;
        app.update();
        assert_eq!(app.world().get::<ButtonState>(button).unwrap().0, Interaction::Pressed);
    }

    #[test]
    fn press_begun_while_grabbed_stays_ignored_until_release() {
        use super::{ButtonState, Interaction, ScreenButton, resolve_buttons};
        use crate::mm6::screens::gamepad::Focus;
        use bevy::prelude::*;
        use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

        let mut app = App::new();
        app.init_resource::<Focus>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, resolve_buttons);
        let grabbed = CursorOptions {
            grab_mode: CursorGrabMode::Confined,
            ..default()
        };
        let window = app.world_mut().spawn((PrimaryWindow, grabbed)).id();
        let button = app.world_mut().spawn((ScreenButton, Interaction::Pressed)).id();
        let state = |app: &App| app.world().get::<ButtonState>(button).unwrap().0;
        let clear = |app: &mut App| app.world_mut().resource_mut::<ButtonInput<MouseButton>>().clear();

        // The world click that takes an item also presses the button under the hidden pointer.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert_eq!(state(&app), Interaction::None);

        // The reward frees the cursor while the mouse button is still down.
        clear(&mut app);
        app.world_mut().get_mut::<CursorOptions>(window).unwrap().grab_mode = CursorGrabMode::None;
        for _ in 0..2 {
            app.update();
            assert_eq!(state(&app), Interaction::None);
        }

        // Bevy drops its press on release, then a new click works.
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        app.world_mut().entity_mut(button).insert(Interaction::Hovered);
        app.update();
        assert_eq!(state(&app), Interaction::Hovered);
        clear(&mut app);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.world_mut().entity_mut(button).insert(Interaction::Pressed);
        app.update();
        assert_eq!(state(&app), Interaction::Pressed);
    }

    #[test]
    fn screen_buttons_track_interaction_and_preserve_explicit_focus_policy() {
        use super::{Interaction, ScreenButton};
        use bevy::ui::FocusPolicy;

        let mut world = bevy::prelude::World::new();
        let button = world.spawn(ScreenButton);
        assert_eq!(button.get::<Interaction>(), Some(&Interaction::None));
        assert_eq!(button.get::<FocusPolicy>(), Some(&FocusPolicy::Block));

        let mut transparent = world.spawn(FocusPolicy::Pass);
        transparent.insert(ScreenButton);
        assert_eq!(transparent.get::<FocusPolicy>(), Some(&FocusPolicy::Pass));
    }

    #[test]
    fn ending_close_advances_one_movie_and_routes_the_result() {
        use crate::mm6::game::ui::Ending;
        for (mut stage, path, destination) in [
            (
                Ending::start(true),
                &[Ending::Dome, Ending::FinalSequence, Ending::Victory][..],
                CloseWindowTarget::UiModeWorld,
            ),
            (
                Ending::immediate_loss(),
                &[Ending::ImmediateExplosion][..],
                CloseWindowTarget::Menu,
            ),
            (
                Ending::start(false),
                &[Ending::Explosion, Ending::Loss][..],
                CloseWindowTarget::Menu,
            ),
        ] {
            let close = |stage: Ending| resolve_close_window_target(Some(stage.screen()), Some(UiMode::Ending(stage)));
            for &next in path {
                assert_eq!(close(stage), CloseWindowTarget::NextEnding(next));
                stage = next;
            }
            assert_eq!(close(stage), destination);
        }
    }

    #[test]
    fn close_window_prefers_ui_mode_when_not_world() {
        let target = resolve_close_window_target(Some("npc_speak"), Some(UiMode::NpcDialogue));
        assert_eq!(target, CloseWindowTarget::UiModeWorld);

        let target = resolve_close_window_target(Some("turnbattle"), Some(UiMode::TurnBattle));
        assert_eq!(target, CloseWindowTarget::UiModeWorld);
    }

    #[test]
    fn close_window_in_non_world_closes_top_modal_if_not_active_overlay() {
        let target = resolve_close_window_target(Some("ingame_menu_options"), Some(UiMode::NpcDialogue));
        assert_eq!(target, CloseWindowTarget::TopModal("ingame_menu_options".to_string()));
    }

    #[test]
    fn close_window_hides_top_modal_in_world_mode() {
        let target = resolve_close_window_target(Some("ingame_menu_options"), Some(UiMode::World));
        assert_eq!(target, CloseWindowTarget::TopModal("ingame_menu_options".to_string()));
    }

    #[test]
    fn close_window_prefers_ui_mode_for_building_variant_screen() {
        let target = resolve_close_window_target(Some("armor_shop"), Some(UiMode::Building));
        assert_eq!(target, CloseWindowTarget::UiModeWorld);
    }

    #[test]
    fn close_window_noop_without_ui_or_modal() {
        let target = resolve_close_window_target(None, Some(UiMode::World));
        assert_eq!(target, CloseWindowTarget::None);

        let target = resolve_close_window_target(None, None);
        assert_eq!(target, CloseWindowTarget::None);
    }
}

/// Dynamically updates the FocusPolicy of UI elements with alpha masks.
/// If the cursor is over a transparent pixel, the policy is set to Pass,
/// allowing interactions to "fall through" to elements below.
pub(crate) fn pixel_perfect_focus(
    window_query: Query<&Window, With<PrimaryWindow>>,
    mut query: Query<(
        &ComputedNode,
        &GlobalTransform,
        &super::runtime::ElementAlphaMask,
        &mut bevy::ui::FocusPolicy,
    )>,
) {
    let Ok(window) = window_query.single() else {
        return;
    };
    let cursor_pos = window.cursor_position();

    for (computed_node, transform, mask, mut focus_policy) in &mut query {
        let mut hit = false;
        if let Some(cursor_pos) = cursor_pos {
            let size = computed_node.size;
            let pos = transform.translation().xy();
            let rect = Rect::from_center_size(pos, size);

            if rect.contains(cursor_pos) {
                let local_pos = cursor_pos - rect.min;
                let u = local_pos.x / size.x;
                let v = local_pos.y / size.y;
                if mask.0.test(u, v) {
                    hit = true;
                }
            }
        }

        *focus_policy = if hit {
            bevy::ui::FocusPolicy::Block
        } else {
            bevy::ui::FocusPolicy::Pass
        };
    }
}

#[test]
fn scripted_reactions_survive_a_modal_without_resuming_map_events() {
    use crate::mm6::game::events::EventQueue;
    use openmm_data::evt::GameEvent;
    let mut q = EventQueue::default();
    q.push_single(GameEvent::SpeakNPC { npc_id: 5 });
    proxy_evt_action("CharacterAnimation(active, 21)", &mut q);
    proxy_evt_action("ShowFace(2, 25)", &mut q);
    proxy_evt_action("ShowFace(27, 999)", &mut q);
    assert!(matches!(
        q.pop_feedback().unwrap().steps[0].event,
        GameEvent::CharacterAnimation { player: 4, anim_id: 21 }
    ));
    assert!(matches!(
        q.pop_feedback().unwrap().steps[0].event,
        GameEvent::ShowFace {
            player: 2,
            expression: 25
        }
    ));
    assert!(q.pop_feedback().is_none());
    assert!(matches!(
        q.pop().unwrap().steps[0].event,
        GameEvent::SpeakNPC { npc_id: 5 }
    ));
    assert!(q.pop().is_none());
}
