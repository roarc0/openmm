use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};

use openmm_data::enums::{ActorAttributes, EvtVariable};
use openmm_data::evt::{EvtStep, GameEvent};

use crate::mm6::GameState;
use crate::mm6::assets::GameAssets;
use crate::mm6::game::actors::Actor;
use crate::mm6::game::events::reactions::{Kind, PortraitEffect, Reaction};
use crate::mm6::game::interaction::DecorationInfo;
use crate::mm6::game::map::outdoor::ApplyTextureOutdoors;
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::player::party::Party;
use crate::mm6::game::sound::SoundManager;
use crate::mm6::game::sound::effects::PlayUiSoundEvent;
use crate::mm6::game::state::variables;
use crate::mm6::game::ui::UiState;

use super::control_flow::{execute_conditional_jump, log_tail_unreachable};
use super::{progress, queue::EventQueue};
use crate::mm6::game::events::event_handlers;
use crate::mm6::game::events::events::MapEvents;

/// Assets and map programs used by EVT and dialogue handlers.
#[derive(SystemParam)]
pub(crate) struct EventSources<'w> {
    pub game_assets: Res<'w, GameAssets>,
    pub map_events: Option<Res<'w, MapEvents>>,
}

/// Deferred world changes, screen state and the real-time clock for UI messages.
#[derive(SystemParam)]
pub(crate) struct EventOutput<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub ui: ResMut<'w, UiState>,
    pub images: ResMut<'w, Assets<Image>>,
    pub cursor_query: Query<'w, 's, &'static mut CursorOptions, With<PrimaryWindow>>,
    pub time: Res<'w, Time>,
}

#[derive(SystemParam)]
pub(crate) struct Campaign<'w> {
    world_state: ResMut<'w, crate::mm6::game::state::WorldState>,
    party: ResMut<'w, Party>,
    transition: TransitionParams<'w>,
}

#[derive(SystemParam)]
pub(crate) struct TransitionParams<'w> {
    pub active_save: ResMut<'w, crate::mm6::game::save::ActiveSave>,
    pub game_state: ResMut<'w, NextState<GameState>>,
}

/// Bundles map entity queries to stay within Bevy's 16-param system limit.
/// Wraps the decoration sprite-swap query and actor visibility/flag query.
#[derive(SystemParam)]
pub(crate) struct MapEntityParams<'w, 's> {
    pub doors: Option<ResMut<'w, crate::mm6::game::map::indoor::BlvDoors>>,
    pub lights: Query<
        'w,
        's,
        (
            &'static crate::mm6::game::map::indoor::IndoorLight,
            &'static mut PointLight,
        ),
    >,
    pub decorations: Query<'w, 's, (Entity, &'static DecorationInfo)>,
    pub actors: Query<'w, 's, (&'static mut Actor, &'static mut Visibility)>,
    pub player: Query<'w, 's, &'static mut Transform, With<crate::mm6::game::player::Player>>,
    pub camera: Query<
        'w,
        's,
        &'static mut Transform,
        (
            With<crate::mm6::game::player::PlayerCamera>,
            Without<crate::mm6::game::player::Player>,
        ),
    >,
    pub player_settings: Res<'w, crate::mm6::game::player::PlayerSettings>,
}

/// Dialogue profiles, game clock and feedback channels used by event scripts.
#[derive(SystemParam)]
pub(crate) struct EventFeedback<'w> {
    effects: Option<MessageWriter<'w, PortraitEffect>>,
    pub reactions: MessageWriter<'w, Reaction>,
    pub spatial_sound: Option<MessageWriter<'w, crate::mm6::game::sound::effects::PlayOnceSoundEvent>>,
    pub ui_sound: Option<bevy::ecs::message::MessageWriter<'w, PlayUiSoundEvent>>,
    pub texture_outdoors: bevy::ecs::message::MessageWriter<'w, ApplyTextureOutdoors>,
    pub sound_manager: Option<Res<'w, SoundManager>>,
    pub game_time: Option<ResMut<'w, crate::mm6::game::state::GameTime>>,
    pub house: Option<ResMut<'w, crate::mm6::game::ui::HouseProfile>>,
    pub npc: Option<ResMut<'w, crate::mm6::game::actors::npc_dialogue::NpcProfile>>,
    pub registry: Option<Res<'w, crate::mm6::screens::PropertyRegistry>>,
    pub fonts: Res<'w, crate::mm6::screens::fonts::GameFonts>,
}

impl EventFeedback<'_> {
    // MM6 0x43F985 passes the cast origin to the same horizontal mixer as PlaySoundAt.
    fn sound_at(&mut self, listener: Vec3, sound_id: u32, x: i32, y: i32) {
        use crate::mm6::game::sound::effects::{PlayOnceSoundEvent, SoundSource};
        self.spatial_sound.try_write(PlayOnceSoundEvent {
            source: SoundSource::Event,
            sound_id,
            position: event_sound_position(listener, x, y),
        });
    }

    fn minutes(&self, save: &crate::mm6::game::save::ActiveSave) -> u64 {
        self.game_time.as_ref().map_or_else(
            || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
            |clock| clock.total_minutes(),
        )
    }
}

/// Macro for concise stub logging in event arms.
macro_rules! stub_event {
    ($name:literal, $fmt:literal) => {
        warn!("STUB {}: {}", $name, format_args!($fmt))
    };
    ($name:literal, $fmt:literal, $($arg:tt)*) => {
        warn!("STUB {}: {}", $name, format_args!($fmt, $($arg)*))
    };
}

/// Apply a single ActorAttributes flag change to a live actor entity.
/// Handles VISIBLE -> Bevy Visibility and HOSTILE -> actor.hostile. Other bits
/// in the MM6 `ActorAttributes` bitflag are not yet modelled in the runtime.
fn apply_actor_flags(actor: &mut Actor, vis: &mut Visibility, flag: u32, on: bool) {
    let flags = ActorAttributes::from_bits_truncate(flag);
    if flags.contains(ActorAttributes::VISIBLE) {
        *vis = if on { Visibility::Visible } else { Visibility::Hidden };
    }
    if flags.contains(ActorAttributes::HOSTILE) {
        actor.set_hostile(on);
    }
}

/// On every map entry, dispatch all events that contain an `OnMapReload` step.
/// Executes from the step immediately after `OnMapReload` — the marker can appear anywhere
/// in the script (not just as the first step), e.g. the apple tree event embeds its reload
/// handler mid-script after the interactive click path.
pub(crate) fn dispatch_on_map_reload(map_events: Option<Res<MapEvents>>, mut event_queue: ResMut<EventQueue>) {
    let Some(me) = map_events else { return };
    let Some(evt) = me.evt.as_ref() else { return };

    let mut ids: Vec<u16> = evt
        .events
        .iter()
        .filter(|(_, steps)| steps.iter().any(|s| matches!(s.event, GameEvent::OnMapReload)))
        .map(|(id, _)| *id)
        .collect();
    ids.sort();

    for id in ids {
        if let Some(steps) = evt.events.get(&id) {
            let Some(reload_idx) = steps.iter().position(|s| matches!(s.event, GameEvent::OnMapReload)) else {
                continue;
            };
            let remaining = steps.len() - reload_idx - 1;
            info!("OnMapReload: event {} ({} steps after marker)", id, remaining);
            // Skip the OnMapReload marker itself, run everything after it.
            event_queue.push_from(id, evt, reload_idx + 1);
        }
    }
}

/// Process one event sequence per frame from the EventQueue.
/// Each sequence is executed as a script with control flow (Compare/Jmp/RandomGoTo).
pub(crate) fn process_events(
    mut random: Local<Option<crate::mm6::game::player::party::creation::SplitMix64>>,
    mut event_queue: ResMut<EventQueue>,
    sources: EventSources,
    mut output: EventOutput,
    Campaign {
        mut world_state,
        mut party,
        mut transition,
    }: Campaign,
    mut feedback: EventFeedback,
    mut entities: MapEntityParams,
) {
    let EventSources {
        game_assets,
        map_events,
    } = &sources;
    if output.ui.mode == crate::mm6::game::ui::UiMode::EventPrompt {
        return;
    }
    if output.ui.mode == crate::mm6::game::ui::UiMode::Transition {
        if let Some(house) = feedback.house.as_mut()
            && house.passage.as_ref().is_some_and(|p| p.confirmed)
            && let Some(passage) = house.passage.take()
        {
            event_handlers::handle_move_to_map(
                event_handlers::Destination {
                    map_name: &passage.map_name,
                    position: passage.position,
                    direction: passage.direction,
                    beacon_pitch: None,
                    departure_party: Some(&party),
                },
                &mut event_queue,
                &mut feedback,
                &mut entities,
                &mut transition,
                &mut world_state,
                &mut output.commands,
            );
            // Same-map portals do not run the map teardown.
            if !matches!(*transition.game_state, NextState::Pending(GameState::Loading)) {
                output.commands.remove_resource::<crate::mm6::game::ui::HouseProfile>();
                crate::mm6::game::ui::set_ui_mode(
                    &mut output.ui,
                    &mut output.cursor_query,
                    crate::mm6::game::ui::UiMode::World,
                );
            }
        }
        return;
    }
    let resumed = event_queue.resumed.take();
    let mut target = openmm_data::enums::EvtTargetCharacter::Active;
    let mut message = String::new();
    let sequence = if let Some(cont) = resumed {
        target = cont.target;
        message = cont.message;
        Some(cont.sequence)
    } else {
        let dialogue = event_queue.take_dialogue();
        if output.ui.mode == crate::mm6::game::ui::UiMode::World {
            // 0x410808. Run installed G20 once, only on returning to the world.
            if let Some(clock) = feedback.game_time.as_deref_mut()
                && clock.take_sleep()
                && world_state.game_vars.has_qbit(90)
                && transition.active_save.npcs.iter().any(|npc| npc.id == 13 && npc.hired)
                && let Some(global) = map_events.as_ref().and_then(|m| m.global.as_ref())
            {
                event_queue.push_all(20, global);
            }
            event_queue.pop()
        } else {
            dialogue
                .filter(|_| {
                    matches!(
                        output.ui.mode,
                        crate::mm6::game::ui::UiMode::Building | crate::mm6::game::ui::UiMode::NpcDialogue
                    )
                })
                .or_else(|| event_queue.pop_feedback())
        }
    };
    let Some(sequence) = sequence else {
        return;
    };

    let random = random.get_or_insert_with(crate::mm6::game::player::party::creation::SplitMix64::seeded);
    let steps = &sequence.steps;
    let id_str = sequence
        .event_id
        .map(|id| format!(" event_id={}", id))
        .unwrap_or_default();
    info!("── Event{} ({} steps) ──", id_str, steps.len());
    let qb = game_assets.quests();
    party.active_target = target;
    let mut reward_sound = false;
    let mut scripted_status = false;
    let mut pending_actors = 0;
    let mut pc = sequence.entry;
    let mut iterations = 0u32;
    const MAX_ITERATIONS: u32 = 500;

    while pc < steps.len() {
        iterations += 1;
        if iterations > MAX_ITERATIONS {
            warn!(
                "Event script exceeded {} iterations, aborting (infinite loop?)",
                MAX_ITERATIONS
            );
            break;
        }

        let EvtStep { step, ref event } = steps[pc];
        pc += 1; // advance past current instruction

        info!("  ▶ [step {}] {}", step, qb.annotate(&event.to_string()));

        // The script has already tested eligibility and resolved ForPartyMember.
        // Set can renew a fountain bonus even when the numeric value is unchanged.
        if let GameEvent::Add { var, .. } | GameEvent::Set { var, .. } = event
            && let Some(sparkle) = openmm_data::assets::portraits::Sparkle::for_variable(*var)
        {
            for member in party.target_indices(party.active_target) {
                feedback.effects.try_write(PortraitEffect { member, sparkle });
                if let Some(id) = sparkle.reaction() {
                    feedback.reactions.write(Reaction {
                        member,
                        kind: Kind::Animation(id),
                    });
                }
            }
            if !reward_sound {
                feedback.ui_sound.try_write(PlayUiSoundEvent {
                    sound_id: openmm_data::assets::portraits::REWARD_SOUND,
                });
                reward_sound = true;
            }
        }

        let reward = match *event {
            GameEvent::Add {
                var: EvtVariable::INVENTORY,
                value,
            }
            | GameEvent::Set {
                var: EvtVariable::INVENTORY,
                value,
            } => Some((u16::try_from(value), None)),
            GameEvent::GiveItem {
                strength,
                item_type,
                item_id,
            } => Some((u16::try_from(item_id), Some((strength, item_type)))),
            _ => None,
        };
        if let Some((id, treasure)) = reward {
            let Ok(id) = id else { continue };
            let eye = world_state.player.position;
            let forward = Quat::from_rotation_y(world_state.player.yaw) * Vec3::NEG_Z;
            match transition.active_save.party.give_reward(
                game_assets.assets(),
                party.active,
                id,
                treasure,
                |n| random.index(n),
                |old| {
                    crate::mm6::game::actors::projectile::ground::throw_item(
                        &mut output.commands,
                        game_assets,
                        &mut world_state.game_vars,
                        old,
                        eye,
                        forward,
                    )
                },
            ) {
                Ok(id) => {
                    world_state.game_vars.give_item(id.into(), 1);
                    if !reward_sound {
                        feedback.ui_sound.try_write(PlayUiSoundEvent {
                            sound_id: openmm_data::assets::portraits::REWARD_SOUND,
                        });
                        reward_sound = true;
                    }
                }
                Err(openmm_data::save::inventory::equipment::Failure::Occupied) => {
                    feedback.reactions.write(Reaction::house(
                        party.active,
                        crate::mm6::game::events::reactions::Cue::CantCarry,
                    ));
                    return;
                }
                Err(_) => warn!("Missing scripted reward {id} {treasure:?}"),
            }
            continue;
        }

        if let GameEvent::Add { var, .. } | GameEvent::Set { var, .. } | GameEvent::Subtract { var, .. } = event
            && let Some(changed) = progress::change(
                &mut world_state.game_vars,
                &mut party,
                &mut transition.active_save,
                game_assets,
                event,
                feedback.game_time.as_deref(),
            )
        {
            use openmm_data::assets::portraits::{AWARD_REACTION, QUEST_REACTION, REWARD_SOUND};
            if matches!(*var, EvtVariable::NPCS | EvtVariable::HAS_NPC_PROFESSION)
                && let Some(house) = feedback.house.as_mut()
            {
                house.refresh_residents(
                    map_events.as_deref().and_then(|e| e.npc_table.as_ref()),
                    &world_state.game_vars,
                );
            }
            if changed && !reward_sound {
                feedback.ui_sound.try_write(PlayUiSoundEvent { sound_id: REWARD_SOUND });
                reward_sound = true;
            }
            if changed
                && matches!(event, GameEvent::Add { .. })
                && matches!(*var, EvtVariable::QBITS | EvtVariable::AWARDS)
            {
                let cue = if *var == EvtVariable::QBITS {
                    QUEST_REACTION
                } else {
                    AWARD_REACTION
                };
                for member in party.target_indices(party.active_target) {
                    feedback.reactions.write(Reaction {
                        member,
                        kind: Kind::Animation(cue),
                    });
                }
            }
            continue;
        }
        openmm_data::assets::provider::archive::usage::record(|| {
            event.resource_key().map(|key| format!("dispatch\t{key}"))
        });
        match event {
            // ── UI / feedback ────────────────────────────────────────
            // Map hints describe the target. Only synthesized screen hints
            // are feedback. A house hint can even alias an unrelated STR row.
            GameEvent::Hint { .. } if sequence.event_id.is_some() => {}
            GameEvent::Hint { str_id, text } => {
                debug!("Hint(id={}): {}", str_id, text);
                let mut resolved = if let Some(ref reg) = feedback.registry {
                    crate::mm6::screens::interpolate(text, reg).into_owned()
                } else {
                    text.clone()
                };
                // Fallback for $ placeholders
                if let Some(ref gt) = feedback.game_time {
                    resolved = resolved.replace("$currentTime", &gt.format_full());
                    resolved = resolved.replace("$current_date", &gt.format_datetime());
                }
                output.ui.footer.set(&resolved);
            }
            GameEvent::StatusText { str_id, text } => {
                debug!("StatusText(id={}): {}", str_id, text);
                scripted_status = true;
                output.ui.footer.set_status(text, 2.0, output.time.elapsed_secs_f64());
            }
            GameEvent::LocationName { .. } => {}
            GameEvent::ShowMessage { str_id, text } => {
                debug!("ShowMessage(id={}): {}", str_id, text);
                message.clone_from(text);
                if output.ui.mode == crate::mm6::game::ui::UiMode::NpcDialogue
                    && let Some(profile) = feedback.npc.as_mut()
                {
                    profile.greeting_text = Some(text.clone());
                } else {
                    if !steps[pc..].iter().any(|s| matches!(s.event, GameEvent::PressAnyKey)) {
                        output.ui.footer.set_status(text, 4.0, output.time.elapsed_secs_f64());
                    }
                }
            }
            GameEvent::ShowFace { player, expression } => {
                if let Some(target) = openmm_data::enums::EvtTargetCharacter::from_u8(*player)
                    && let Ok(id) = u8::try_from(*expression)
                {
                    for member in party.target_indices(target) {
                        feedback.reactions.write(Reaction {
                            member,
                            kind: Kind::Expression(id),
                        });
                    }
                }
            }
            GameEvent::CharacterAnimation { player, anim_id } => {
                if let Some(target) = openmm_data::enums::EvtTargetCharacter::from_u8(*player) {
                    for member in party.target_indices(target) {
                        feedback.reactions.write(Reaction {
                            member,
                            kind: Kind::Animation(*anim_id),
                        });
                    }
                }
            }
            GameEvent::PlayVideo { name, skippable: _ } => {
                // TODO: wire PlayVideo through the screen system (InlineVideo).
                warn!("PlayVideo('{}') — not yet wired to screen runtime", name);
            }
            GameEvent::PressAnyKey => {
                if !message.is_empty() && output.ui.mode == crate::mm6::game::ui::UiMode::World {
                    let mut cont = super::prompt::Continuation {
                        sequence,
                        target: party.active_target,
                        message,
                    };
                    cont.sequence.entry = pc;
                    cont.display(&mut output.ui, &feedback.fonts);
                    event_queue.waiting = Some(cont);
                    return;
                }
            }

            // ── Sound ────────────────────────────────────────────────
            GameEvent::PlaySoundAt { sound_id, x, y } if (*x, *y) != (0, 0) => {
                if let Ok(player) = entities.player.single() {
                    feedback.sound_at(player.translation, *sound_id, *x, *y);
                }
            }
            GameEvent::PlaySound { sound_id } | GameEvent::PlaySoundAt { sound_id, .. } => {
                feedback.ui_sound.try_write(PlayUiSoundEvent { sound_id: *sound_id });
            }

            // ── Navigation / doors / houses ──────────────────────────
            GameEvent::SpeakInHouse {
                house_id: id @ 600..=602,
            } => {
                use crate::mm6::game::ui::{Ending, UiMode, set_ui_mode};
                let ending = if *id == 602 {
                    Ending::immediate_loss()
                } else {
                    Ending::start(*id == 600)
                };
                event_queue.clear();
                set_ui_mode(&mut output.ui, &mut output.cursor_query, UiMode::Ending(ending));
                return;
            }
            GameEvent::SpeakInHouse { house_id } => {
                event_handlers::handle_speak_in_house(
                    &mut transition.active_save,
                    *house_id,
                    &party,
                    &mut feedback,
                    &mut world_state.game_vars,
                    &sources,
                    &mut output,
                );
            }
            GameEvent::OpenChest { id } => {
                let eye = entities.player.single().map(|tf| tf.translation).unwrap_or_default();
                if !crate::mm6::game::events::chest::open(
                    *id,
                    &world_state.map.name,
                    &mut transition.active_save,
                    &mut party,
                    game_assets,
                    (eye, sequence.origin.unwrap_or(eye)),
                    random,
                    &mut feedback.reactions,
                    &mut feedback.ui_sound,
                    &mut output.commands,
                ) {
                    return;
                }
                crate::mm6::game::ui::set_ui_mode(
                    &mut output.ui,
                    &mut output.cursor_query,
                    crate::mm6::game::ui::UiMode::Chest,
                );
            }
            GameEvent::MoveToMap {
                x,
                y,
                z,
                direction,
                pitch,
                map_name,
                house_id,
                icon,
                ..
            } => {
                // MM6 0x43DE11 tests both bytes, including exits without a house.
                if *house_id != 0 || *icon != 0 {
                    event_handlers::show_passage(
                        event_handlers::Passage {
                            confirmed: false,
                            map_name: map_name.clone(),
                            position: [*x, *y, *z],
                            direction: *direction,
                        },
                        *house_id,
                        *icon,
                        game_assets,
                        &world_state.map.name,
                        &mut output,
                    );
                    return;
                }
                event_handlers::handle_move_to_map(
                    event_handlers::Destination {
                        map_name,
                        position: [*x, *y, *z],
                        direction: *direction,
                        beacon_pitch: sequence.beacon.then_some(*pitch),
                        departure_party: (!sequence.skip_autosave).then_some(&party),
                    },
                    &mut event_queue,
                    &mut feedback,
                    &mut entities,
                    &mut transition,
                    &mut world_state,
                    &mut output.commands,
                );
                return; // MoveToMap always terminates the sequence
            }
            GameEvent::ChangeDoorState { door_id, action } => {
                debug!("ChangeDoorState door_id={} action={}", door_id, action);
                if let Some(ref mut doors) = entities.doors {
                    crate::mm6::game::map::indoor::trigger_door(doors, *door_id as u32, action.as_u8());
                }
            }
            GameEvent::Exit => {
                log_tail_unreachable(steps, pc);
                // Only end this invocation. Other map triggers and UI feedback are independent.
                return;
            }

            // ── Control flow ─────────────────────────────────────────
            GameEvent::Compare { var, value, jump_step } => {
                if progress::compare(
                    &world_state.game_vars,
                    &party,
                    &transition.active_save,
                    feedback.game_time.as_deref(),
                    *var,
                    *value,
                ) && !execute_conditional_jump(steps, &mut pc, *jump_step, "Compare true")
                {
                    return;
                }
            }
            GameEvent::Jmp { target_step } => {
                if !execute_conditional_jump(steps, &mut pc, *target_step, "Jmp") {
                    return;
                }
            }
            GameEvent::RandomGoTo { steps: goto_steps } => {
                if !goto_steps.is_empty() {
                    let idx = random.index(goto_steps.len());
                    let target_step = goto_steps[idx];
                    debug!("  RandomGoTo -> picked step {} from {:?}", target_step, goto_steps);
                    if !execute_conditional_jump(steps, &mut pc, target_step, "RandomGoTo") {
                        return;
                    }
                }
            }
            GameEvent::ForPartyMember { player } => {
                if let Some(target) = openmm_data::enums::EvtTargetCharacter::from_u8(*player) {
                    info!("  ForPartyMember: target = {:?}", target);
                    party.active_target = if target == openmm_data::enums::EvtTargetCharacter::Random {
                        openmm_data::enums::EvtTargetCharacter::from_u8(random.index(party.members.len()) as u8)
                            .unwrap()
                    } else {
                        target
                    };
                } else {
                    warn!("  ForPartyMember: unknown player byte {}", player);
                }
            }
            GameEvent::SpecialJump { jump_value } => {
                if !execute_conditional_jump(steps, &mut pc, *jump_value as u8, "SpecialJump") {
                    return;
                }
            }

            // ── Variable operations ──────────────────────────────────
            GameEvent::Add { var, value } => {
                let (var, value) = match *var {
                    EvtVariable::GOLD_ADD_RANDOM | EvtVariable::FOOD_ADD_RANDOM if *value > 0 => {
                        let actual = if *var == EvtVariable::GOLD_ADD_RANDOM {
                            EvtVariable::GOLD
                        } else {
                            EvtVariable::FOOD
                        };
                        (actual, 1 + random.index(*value as usize) as i32)
                    }
                    _ => (*var, *value),
                };
                let (var, value) = (&var, &value);
                let show_note =
                    *var == EvtVariable::AUTONOTES_BITS && *value != 0 && !world_state.game_vars.has_autonote(*value);
                let is_pickup = *value > 0 && matches!(*var, EvtVariable::GOLD | EvtVariable::FOOD);
                let credit = if *var == EvtVariable::GOLD
                    && *value > 0
                    && let Some(table) = game_assets.data().prof_table.as_ref()
                {
                    use openmm_data::assets::global_text::Label;
                    let (total, fee) = transition.active_save.party.found_gold(*value, table);
                    let label = if fee > 0 {
                        Label::FoundGoldShared
                    } else {
                        Label::FoundGold
                    };
                    if let Some(text) = game_assets.data().text.get(label) {
                        let text = text
                            .replacen("%lu", &total.to_string(), 1)
                            .replacen("%lu", &fee.to_string(), 1);
                        output.ui.footer.set_status(&text, 2.0, output.time.elapsed_secs_f64());
                    }
                    total - fee
                } else {
                    *value
                };
                variables::add_variable(&mut world_state.game_vars, &mut party, *var, credit);
                if is_pickup && !reward_sound {
                    reward_sound = true;
                    event_handlers::play_ui_sound_named(
                        "Quest",
                        feedback.sound_manager.as_deref(),
                        &mut feedback.ui_sound,
                    );
                }
                if show_note && !scripted_status {
                    event_handlers::show_autonote_text(
                        *value,
                        game_assets,
                        &mut output.ui,
                        output.time.elapsed_secs_f64(),
                    );
                }
            }
            GameEvent::Subtract { var, value } => {
                variables::subtract_variable(&mut world_state.game_vars, &mut party, *var, *value);
            }
            GameEvent::Set { var, value } => {
                let show_note =
                    *var == EvtVariable::AUTONOTES_BITS && *value != 0 && !world_state.game_vars.has_autonote(*value);
                variables::set_variable(&mut world_state.game_vars, &mut party, *var, *value);
                if show_note && !scripted_status {
                    event_handlers::show_autonote_text(
                        *value,
                        game_assets,
                        &mut output.ui,
                        output.time.elapsed_secs_f64(),
                    );
                }
            }

            // ── Actor / group operations ─────────────────────────────
            GameEvent::SetFacetBitOutdoors { .. } | GameEvent::SetFacesBit { .. } | GameEvent::SetTexture { .. } => {
                let map = world_state.map.name.to_string();
                world_state.game_vars.map_effects.entry(map).or_default().record(event);
                output
                    .commands
                    .insert_resource(crate::mm6::game::map::indoor::effects::Refresh);
            }
            GameEvent::ToggleActorGroupFlag { group_id, flag, on } => {
                let flag = *flag as u32;
                let on = *on != 0;
                info!("ToggleActorGroupFlag: group={} flag=0x{:x} on={}", group_id, flag, on);
                for (mut actor, mut vis) in entities.actors.iter_mut() {
                    if world_state.game_vars.actor_groups.get(&actor.ddm_id) == Some(group_id) {
                        apply_actor_flags(&mut actor, &mut vis, flag, on);
                    }
                }
            }
            GameEvent::SetActorGroup { actor_id, group_id } => {
                info!("SetActorGroup: actor={} group={}", actor_id, group_id);
                world_state.game_vars.actor_groups.insert(*actor_id, *group_id);
            }
            GameEvent::ChangeGroup { old_group, new_group } => {
                info!("ChangeGroup: {} -> {}", old_group, new_group);
                for g in world_state.game_vars.actor_groups.values_mut() {
                    if *g == *old_group {
                        *g = *new_group;
                    }
                }
            }
            GameEvent::ChangeGroupAlly { group_id, ally_group } => {
                info!("ChangeGroupAlly: group={} ally={}", group_id, ally_group);
                world_state.game_vars.actor_ally_groups.insert(*group_id, *ally_group);
            }

            // ── World / decoration operations ────────────────────────
            GameEvent::SetSnow { effect, on } => {
                crate::mm6::game::rendering::snow::Snow::set(&mut output.commands, *effect, *on)
            }
            GameEvent::SetSprite {
                decoration_id,
                visibility,
                sprite_name,
            } => {
                if let Ok(index) = usize::try_from(*decoration_id) {
                    super::decorations::update(
                        &mut world_state,
                        &entities.decorations,
                        &mut output.commands,
                        index,
                        |change| change.swap(*visibility, sprite_name),
                    );
                }
            }
            GameEvent::SetTextureOutdoors {
                model,
                facet,
                texture_name,
            } => {
                info!(
                    "SetTextureOutdoors: model={} facet={} tex='{}'",
                    model, facet, texture_name
                );
                feedback.texture_outdoors.write(ApplyTextureOutdoors {
                    model: *model,
                    facet: *facet,
                    texture_name: texture_name.clone(),
                });
            }
            GameEvent::ToggleIndoorLight { light_id, on } => {
                if let Ok(slot) = usize::try_from(*light_id)
                    && let Some((source, mut light)) = entities.lights.iter_mut().find(|(s, _)| s.slot == slot)
                {
                    let enabled = *on != 0;
                    light.intensity = if enabled { source.intensity } else { 0. };
                    let map = world_state.map.name.to_string();
                    world_state
                        .game_vars
                        .indoor_lights
                        .entry(map)
                        .or_default()
                        .insert(slot, enabled);
                }
            }
            GameEvent::ToggleChestFlag { chest_id, flag, on } => {
                crate::mm6::game::events::chest::toggle(
                    *chest_id,
                    *flag,
                    *on,
                    &world_state.map.name,
                    &mut transition.active_save,
                    game_assets,
                );
            }
            GameEvent::StopAnimation { decoration_id } => {
                stub_event!("StopAnimation", "deco={}", decoration_id);
            }

            // ── NPC operations ───────────────────────────────────────
            GameEvent::SpeakNPC { npc_id } => {
                event_handlers::handle_speak_npc(
                    *npc_id,
                    &sources,
                    &mut output,
                    &mut feedback,
                    &mut world_state,
                    &party,
                    &mut transition.active_save,
                    random,
                );
            }
            GameEvent::SetNPCTopic {
                npc_id,
                topic_index,
                event_id,
            } => {
                world_state
                    .game_vars
                    .npc_topics
                    .insert((*npc_id, *topic_index), *event_id);
                if let Some(profile) = feedback.npc.as_mut()
                    && profile.id == *npc_id
                    && let Some(events) = map_events
                {
                    profile.refresh_topics(events, game_assets, &world_state.game_vars);
                }
            }
            GameEvent::MoveNPC { npc_id, map_id } => {
                let mut visible_location = *map_id;
                if let Some(npc) = transition.active_save.npcs.iter_mut().find(|npc| npc.id == *npc_id) {
                    npc.location = *map_id;
                    if npc.hired {
                        visible_location = 0;
                    }
                }
                world_state.game_vars.npc_locations.insert(*npc_id, visible_location);
                if let Some(house) = feedback.house.as_mut() {
                    house.refresh_residents(
                        map_events.as_deref().and_then(|e| e.npc_table.as_ref()),
                        &world_state.game_vars,
                    );
                }
            }
            GameEvent::SetNPCGreeting { npc_id, greeting_id } => {
                info!("SetNPCGreeting: npc={} greeting={}", npc_id, greeting_id);
                world_state.game_vars.npc_greetings.insert(*npc_id, *greeting_id);
            }
            GameEvent::SetNPCGroupNews { npc_group, news_id } => {
                stub_event!("SetNPCGroupNews", "group={} news={}", npc_group, news_id);
            }
            GameEvent::NPCSetItem { npc_id, item_id, on } => {
                stub_event!("NPCSetItem", "npc={} item={} on={}", npc_id, item_id, on);
            }

            // ── Combat / items ───────────────────────────────────────
            GameEvent::SummonMonsters {
                pool,
                tier,
                count,
                x,
                y,
                z,
            } => {
                let key = world_state.map.name.to_string();
                // Multiple summons can run before the queued actors materialize.
                let occupied = entities.actors.iter().len() + pending_actors;
                if !openmm_data::provider::monster::pack_fits(occupied, usize::from(*count)) {
                    continue;
                }
                pending_actors += usize::from(*count);
                world_state.game_vars.summons.entry(key).or_default().push(
                    openmm_data::assets::provider::monster::Summon {
                        pool: *pool,
                        tier: *tier,
                        count: *count,
                        position: [*x, *y, *z],
                    },
                );
            }
            GameEvent::CastSpell { from_x, from_y, .. } => {
                let now = feedback.minutes(&transition.active_save);
                if let Ok(player) = entities.player.single()
                    && let Some(sound_id) = crate::mm6::game::actors::trap::fire(
                        &mut output.commands,
                        event,
                        game_assets.data(),
                        player.translation,
                        &mut party,
                        &mut transition.active_save,
                        now,
                    )
                {
                    feedback.sound_at(player.translation, sound_id, *from_x, *from_y);
                }
            }
            GameEvent::ReceiveDamage {
                player,
                damage_type,
                amount,
            } => {
                let Some(target) = openmm_data::enums::EvtTargetCharacter::from_u8(*player) else {
                    continue;
                };
                let now = feedback.minutes(&transition.active_save);
                for i in party.target_indices(target) {
                    let damage = transition.active_save.party.resist_spell(
                        &transition.active_save.npcs,
                        i,
                        now,
                        game_assets.data().growth.as_ref(),
                        openmm_data::evt::damage_school(*damage_type),
                        (*amount).clamp(0, i16::MAX as i32) as i16,
                        || random.next_u64(),
                    );
                    if damage > 0 {
                        let ticks = feedback
                            .game_time
                            .as_ref()
                            .map_or_else(|| transition.active_save.party.ticks(), |clock| clock.ticks());
                        let reaction = crate::mm6::game::actors::damage::wound(
                            &mut party,
                            &mut transition.active_save,
                            i,
                            damage,
                            ticks,
                        );
                        feedback.reactions.write(reaction);
                    }
                }
            }
            GameEvent::GiveItem { .. } => unreachable!(),
            GameEvent::SummonObject { .. } => {
                crate::mm6::game::actors::projectile::summon(&mut output.commands, event, game_assets.data(), |n| {
                    random.index(n)
                })
            }
            GameEvent::RemoveItems { item_id, count } => {
                info!("RemoveItems: id={} cnt={}", item_id, count);
                for _ in 0..*count {
                    if !progress::take(
                        &mut transition.active_save,
                        &mut world_state.game_vars,
                        &party,
                        *item_id,
                    ) {
                        break;
                    }
                }
            }
            GameEvent::CheckItemsCount {
                item_id,
                count,
                jump_step,
            } => {
                let current = world_state.game_vars.item_count(*item_id);
                if current >= *count && !execute_conditional_jump(steps, &mut pc, *jump_step, "CheckItemsCount jump") {
                    return;
                }
            }
            GameEvent::SetActorItem { actor_id, item_id, on } => {
                stub_event!("SetActorItem", "actor={} item={} on={}", actor_id, item_id, on);
            }

            // ── Conditional checks ───────────────────────────────────
            GameEvent::IsActorKilled {
                actor_group,
                count,
                jump_step,
            } => {
                let killed = world_state
                    .game_vars
                    .killed_groups
                    .get(actor_group)
                    .copied()
                    .unwrap_or(0);
                if killed >= *count as u32
                    && !execute_conditional_jump(steps, &mut pc, *jump_step, "IsActorKilled jump")
                {
                    return;
                }
            }
            GameEvent::CheckSkill {
                skill_id,
                mastery,
                skill_level,
                jump_step,
            } => {
                let var = EvtVariable(EvtVariable::SKILL_STAFF.0.saturating_add(*skill_id));
                if var.is_skill()
                    && openmm_data::evt::check_skill(
                        party.get_member_var(party.active_target, var) as u8,
                        *mastery,
                        *skill_level,
                    )
                    && !execute_conditional_jump(steps, &mut pc, *jump_step, "CheckSkill jump")
                {
                    return;
                }
            }
            GameEvent::CheckSeason { season, jump_step } => {
                let current = (feedback.game_time.as_ref().map(|gt| gt.calendar_date().1).unwrap_or(1) - 1) / 3;
                if current as i32 == *season
                    && !execute_conditional_jump(steps, &mut pc, *jump_step, "CheckSeason jump")
                {
                    return;
                }
            }
            GameEvent::IsNPCInParty { npc_id, jump_step } => {
                let present =
                    transition
                        .active_save
                        .npcs
                        .iter()
                        .any(|npc| npc.id == *npc_id && npc.hired)
                        || world_state.game_vars.hires.iter().flatten().any(|(map, id)| {
                            id == npc_id && (map.is_empty() || *map == world_state.map.name.to_string())
                        });
                if !present && !execute_conditional_jump(steps, &mut pc, *jump_step, "IsNPCInParty fail") {
                    return;
                }
            }
            GameEvent::IsTotalBountyHuntingAwardInRange { min, max, jump_step } => {
                stub_event!(
                    "IsTotalBountyHuntingAwardInRange",
                    "min={} max={} (assuming fail)",
                    min,
                    max
                );
                if !execute_conditional_jump(steps, &mut pc, *jump_step, "BountyHuntingRange fail") {
                    return;
                }
            }

            // ── Timer / lifecycle markers ────────────────────────────
            GameEvent::OnMapReload => {
                debug!("Marker: OnMapReload");
            }
            GameEvent::OnMapLeave => {
                debug!("Marker: OnMapLeave");
            }
            GameEvent::OnTimer(_) => debug!("Marker: OnTimer"),
            GameEvent::OnLongTimer(_) => debug!("Marker: OnRefillTimer"),
            GameEvent::OnDateTimer { timer_data } => {
                stub_event!("OnDateTimer", "data={:02x?}", timer_data);
            }
            GameEvent::EnableDateTimer { timer_id, on } => {
                stub_event!("EnableDateTimer", "id={} on={}", timer_id, on);
            }

            // ── Dialogue markers ─────────────────────────────────────
            GameEvent::OnCanShowDialogItemCmp { var, value } => {
                debug!("Marker: OnCanShowDialogItemCmp({:?} == {})", var, value);
            }
            GameEvent::EndCanShowDialogItem => {
                debug!("Marker: EndCanShowDialogItem");
            }
            GameEvent::SetCanShowDialogItem { on } => {
                debug!("Marker: SetCanShowDialogItem({})", on);
            }
            GameEvent::CanShowTopicIsActorKilled { actor_group, count } => {
                debug!(
                    "Marker: CanShowTopicIsActorKilled(group={} count={})",
                    actor_group, count
                );
            }

            // ── Misc ─────────────────────────────────────────────────
            GameEvent::ChangeEvent { new_event_id } => {
                if let Some(index) = sequence.decoration {
                    super::decorations::update(
                        &mut world_state,
                        &entities.decorations,
                        &mut output.commands,
                        index,
                        |change| change.redirect(*new_event_id),
                    );
                }
            }
            GameEvent::InputString { .. } => {
                let mut cont = super::prompt::Continuation {
                    sequence,
                    target: party.active_target,
                    message,
                };
                cont.sequence.entry = pc;
                cont.display(&mut output.ui, &feedback.fonts);
                event_queue.waiting = Some(cont);
                return;
            }
            GameEvent::Cmd14 { .. } | GameEvent::Cmd1B { .. } | GameEvent::Cmd1C { .. } => {}
            GameEvent::Unhandled {
                opcode,
                opcode_name,
                params,
            } => {
                warn!(
                    "Unhandled opcode: 0x{:02x} ({}) params={:02x?}",
                    opcode, opcode_name, params
                );
            }
        }
    }
}

// MM6 0x48f40f fills each omitted horizontal coordinate independently.
fn event_sound_position(listener: Vec3, x: i32, y: i32) -> Vec3 {
    Vec3::new(
        if x == 0 { listener.x } else { x as f32 },
        listener.y,
        if y == 0 { listener.z } else { -(y as f32) },
    )
}

#[test]
fn outdoor_event_audio_keeps_signed_axes_and_listener_height() {
    let listener = Vec3::new(1., 2., 3.);
    assert_eq!(
        event_sound_position(listener, -14600, 13500),
        Vec3::new(-14600., 2., -13500.)
    );
    assert_eq!(event_sound_position(listener, 0, 45), Vec3::new(1., 2., -45.));
    assert_eq!(event_sound_position(listener, 50, 0), Vec3::new(50., 2., 3.));
}
