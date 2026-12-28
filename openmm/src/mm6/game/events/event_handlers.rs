//! EVT handlers that open a screen or transfer the party between maps.

use bevy::prelude::*;

use openmm_data::utils::MapName;

use crate::mm6::GameState;
use crate::mm6::assets::GameAssets;
use crate::mm6::game::actors::npc_dialogue;
use crate::mm6::game::map::coords::{mm6_position_to_bevy, mm6_to_bevy_pitch, mm6_to_bevy_yaw};
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::sound::SoundManager;
use crate::mm6::game::sound::effects::PlayUiSoundEvent;
use crate::mm6::game::state::WorldState;
use crate::mm6::game::ui::{self, HouseProfile, UiMode, UiState};
use crate::mm6::prepare::loading::LoadRequest;

use super::scripting::EventQueue;
use super::scripting::dispatch::{EventFeedback, EventOutput, EventSources, MapEntityParams, TransitionParams};

/// Show the autonote text in the footer when a note is newly acquired.
pub(super) fn show_autonote_text(id: i32, assets: &GameAssets, ui: &mut UiState, time_secs: f64) {
    if let Some(note) = assets.autonotes().and_then(|t| t.get(id as u16))
        && !note.text.is_empty()
    {
        ui.footer.set_status(&note.text, 4.0, time_secs);
    }
}

/// Queue a non-positional UI sound by its `dsounds.bin` name (e.g. `"Quest"`,
/// `"EventSFX01"`). Silent no-op if the sound manager isn't available
/// (headless build) or the name isn't in the table.
///
/// Kept generic so any event handler that needs a named jingle — pickups,
/// quest completions, UI feedback — can reach for one call instead of
/// reimplementing the `dsounds -> sound_id -> PlayUiSoundEvent` chain.
pub(super) fn play_ui_sound_named(
    name: &str,
    sound_manager: Option<&SoundManager>,
    ui_sound: &mut Option<bevy::ecs::message::MessageWriter<PlayUiSoundEvent>>,
) {
    let Some(sm) = sound_manager else {
        return;
    };
    let Some(sound_id) = sm.dsounds.get_by_name(name).map(|s| s.sound_id) else {
        warn!("ui sound '{}' not found in dsounds", name);
        return;
    };
    ui_sound.try_write(PlayUiSoundEvent { sound_id });
}

/// Handle SpeakInHouse: show building description and overlay image.
pub(super) fn handle_speak_in_house(
    save: &mut crate::mm6::game::save::ActiveSave,
    house_id: u32,
    party: &crate::mm6::game::player::party::Party,
    feedback: &mut EventFeedback,
    vars: &mut crate::mm6::game::state::state::GameVariables,
    EventSources {
        game_assets,
        map_events,
    }: &EventSources,
    EventOutput {
        commands,
        ui,
        images,
        cursor_query,
        time,
    }: &mut EventOutput,
) {
    let events = map_events.as_deref();
    let houses = events.and_then(|me| me.houses.as_deref());
    let Some(entry) = houses.and_then(|h| h.houses.get(&house_id)) else {
        warn!("No house record for {house_id}");
        return;
    };
    if feedback
        .game_time
        .as_ref()
        .is_some_and(|clock| !entry.open_at(clock.hour()))
    {
        use super::reactions::{Cue, Reaction};
        feedback.reactions.write(Reaction::house(party.active, Cue::Closed));
        ui.footer.set_status(
            &entry.closed_message(&game_assets.data().text),
            2.,
            time.elapsed_secs_f64(),
        );
        return;
    }
    let (house_id, entry) = if let Some(jail) = houses.and_then(|h| h.houses.get(&167))
        && let Some(clock) = feedback.game_time.as_deref_mut()
        && let Some(minutes) = save.party.sentence(entry.picture_id, vars.reputation)
    {
        clock.advance_rested(minutes);
        save.party.set_ticks(clock.ticks());
        vars.reputation = 0;
        (167, jail)
    } else {
        (house_id, entry)
    };
    ui.footer.dismiss_status();
    let screen_name = super::events::building_screen_for_type(&entry.building_type);
    commands.insert_resource(ui::BuildingScreen(screen_name.to_owned()));
    let movie = houses.and_then(|h| h.movies.get(&entry.picture_id));
    let portrait = u32::try_from(entry.owner_picture)
        .ok()
        .filter(|id| *id != 0)
        .or_else(|| movie.map(|m| m.portrait).filter(|id| *id != 0));
    let mut profile = HouseProfile {
        id: house_id,
        balance: vars.bank_gold,
        movie: movie.map(|m| m.name.clone()),
        panel: movie.and_then(|m| game_assets.load_icon(&format!("EVPAN{:03}", m.panel), images)),
        portrait: portrait.and_then(|id| game_assets.load_icon(&format!("NPC{id:03}"), images)),
        name: entry.name.clone(),
        owner_name: entry.proprietor.clone(),
        proprietor_caption: match (entry.proprietor.trim(), entry.title.trim()) {
            ("", title) => title.into(),
            (name, "") => name.into(),
            (name, title) => game_assets.data().text.npc_title(name, title),
        },
        title: entry.title.clone(),
        ..default()
    };
    profile.refresh_residents(events.and_then(|e| e.npc_table.as_ref()), vars);
    profile.init_services(screen_name, &game_assets.data().text);
    super::houses::add_services(
        &mut profile,
        screen_name,
        game_assets,
        vars,
        party,
        feedback.game_time.as_deref(),
        save,
    );
    if house_id == 167 {
        profile.reply = game_assets.npctext().and_then(|t| t.get(173)).map(|r| r.text.clone());
    }
    commands.insert_resource(profile);
    let image = events.and_then(|me| super::events::resolve_building_image(house_id, me, game_assets, images));
    if let Some(image) = image {
        ui::set_overlay_mode(commands, ui, cursor_query, image, UiMode::Building);
    } else {
        commands.remove_resource::<ui::OverlayImage>();
        ui::set_ui_mode(ui, cursor_query, UiMode::Building);
    }
}

/// A MoveToMap with an entrance or icon pauses here after its EVT conditions.
pub(crate) struct Passage {
    pub confirmed: bool,
    pub map_name: String,
    pub position: [i32; 3],
    pub direction: i32,
}

pub(super) fn show_passage(
    passage: Passage,
    house_id: u8,
    icon: u8,
    assets: &GameAssets,
    current: &MapName,
    output: &mut EventOutput,
) {
    use openmm_data::assets::{global_text::Label, trans::transition_icon};
    let data = assets.data();
    let house = data.houses.as_ref().and_then(|db| db.houses.get(&u32::from(house_id)));
    let movie = house.and_then(|h| data.houses.as_ref()?.movies.get(&h.picture_id));
    let current_name = current.filename();
    let leaving = house_id == 0;
    let map = if leaving || passage.map_name == "0" {
        &current_name
    } else {
        &passage.map_name
    };
    let name = data
        .mapstats
        .get(map)
        .map(|m| m.name.as_str())
        .or_else(|| house.map(|h| h.name.as_str()))
        .unwrap_or(map);
    let notice = if leaving {
        data.text
            .get(Label::LeaveMapQuestion)
            .unwrap_or("%s")
            .replace("%s", name)
    } else {
        data.trans_table
            .as_ref()
            .and_then(|t| t.get(house_id.into()))
            .map(|t| t.description.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| data.text.get(Label::EnterMap).unwrap_or("%s").replace("%s", name))
    };
    let profile = HouseProfile {
        id: house_id.into(),
        movie: movie.map(|m| m.name.clone()),
        panel: movie.and_then(|m| assets.load_icon(&format!("EVPAN{:03}", m.panel), &mut output.images)),
        portrait: transition_icon(icon).and_then(|name| assets.load_icon(name, &mut output.images)),
        name: name.to_owned(),
        notice,
        passage: Some(passage),
        ..default()
    };
    output.commands.insert_resource(profile);
    output.ui.footer.dismiss_status();
    ui::set_ui_mode(&mut output.ui, &mut output.cursor_query, UiMode::Transition);
}

pub(super) struct Destination<'a> {
    pub map_name: &'a str,
    pub position: [i32; 3],
    pub direction: i32,
    pub beacon_pitch: Option<i32>,
    pub departure_party: Option<&'a crate::mm6::game::player::party::Party>,
}

/// Handle MoveToMap: same-map teleport or cross-map transition.
/// Always clears the event queue and terminates the current sequence.
pub(super) fn handle_move_to_map(
    Destination {
        map_name,
        position: [x, y, z],
        direction,
        beacon_pitch,
        departure_party,
    }: Destination,
    event_queue: &mut EventQueue,
    feedback: &mut EventFeedback,
    entities: &mut MapEntityParams,
    transition: &mut TransitionParams,
    world_state: &mut WorldState,
    commands: &mut Commands,
) {
    // A name with no letters (e.g. "0") means same-map teleport — just
    // reposition the player without reloading the map.
    // The original MM6 engine hardcodes playing the teleport sound here
    // (there is no PlaySound step in the EVT data for MoveToMap events).
    if !map_name.chars().any(|c| c.is_ascii_alphabetic()) {
        if let Some(ref sm) = feedback.sound_manager
            && let Some(s) = sm.dsounds.get_by_name("teleport")
        {
            feedback.ui_sound.try_write(PlayUiSoundEvent { sound_id: s.sound_id });
        }
        if let Ok(mut tf) = entities.player.single_mut() {
            let eye = entities.player_settings.eye_height;
            if let Some(pitch) = beacon_pitch {
                tf.translation = Vec3::from(mm6_position_to_bevy(x, y, z)) + Vec3::Y * eye;
                tf.rotation = Quat::from_rotation_y(mm6_to_bevy_yaw(direction));
                if let Ok(mut camera) = entities.camera.single_mut() {
                    camera.rotation = Quat::from_rotation_x(mm6_to_bevy_pitch(pitch));
                }
                transition.active_save.party.look_angle = pitch;
            } else {
                apply_teleport(&mut tf, [x, y, z], direction, eye);
            }
            info!("MoveToMap same-map teleport: pos={:?}", tf.translation);
        }
        event_queue.clear();
        return;
    }
    let Ok(target) = MapName::try_from(map_name) else {
        warn!("MoveToMap: invalid map name '{}'", map_name);
        return;
    };

    if let (Some(party), Some(clock)) = (departure_party, feedback.game_time.as_deref()) {
        crate::mm6::game::save::write::autosave::departing(
            commands,
            &transition.active_save,
            world_state,
            party,
            clock,
            &target,
        );
    }
    let pos = mm6_position_to_bevy(x, y, z);
    let yaw = mm6_to_bevy_yaw(direction);

    debug!(
        "MoveToMap: '{}' mm6=({},{},{}) dir={} -> bevy={:?} yaw={:.1}deg",
        map_name,
        x,
        y,
        z,
        direction,
        pos,
        yaw.to_degrees()
    );

    if let MapName::Outdoor(ref odm) = target {
        world_state.map.map_x = odm.x;
        world_state.map.map_y = odm.y;
    }
    world_state.map.name = target.clone();

    transition.active_save.spawn_position = Vec3::from(pos);
    transition.active_save.spawn_yaw = yaw;
    transition.active_save.pending_beacon_pitch = beacon_pitch;
    if let Some(pitch) = beacon_pitch {
        transition.active_save.party.look_angle = pitch;
    }
    transition.active_save.update_map(&target);

    commands.insert_resource(LoadRequest {
        map_name: target,
        spawn_position: Some(pos),
        spawn_yaw: Some(yaw),
    });
    transition.game_state.set(GameState::Loading);

    event_queue.clear();
}

fn profession_day(monday_first: u32) -> u32 {
    (monday_first + 1) % 7
}

/// Handle SpeakNPC: prepare NPC dialogue portrait and profile, switch to dialogue view.
pub(super) fn handle_speak_npc(
    npc_id: i32,
    EventSources {
        game_assets,
        map_events,
    }: &EventSources,
    EventOutput {
        commands,
        ui,
        images,
        cursor_query,
        ..
    }: &mut EventOutput,
    feedback: &mut EventFeedback,
    world_state: &mut WorldState,
    party: &crate::mm6::game::player::party::Party,
    save: &mut crate::mm6::game::save::ActiveSave,
    random: &mut crate::mm6::game::player::party::creation::SplitMix64,
) {
    // day_of_week: GameTime uses 0=Monday epoch; proftext uses 0=Sunday.
    let dow = feedback
        .game_time
        .as_ref()
        .map(|gt| profession_day(gt.day_of_week()))
        .unwrap_or(0);
    let hour = feedback.game_time.as_ref().map(|gt| gt.hour()).unwrap_or(9);
    if let Some((portrait, mut profile)) = npc_dialogue::prepare_npc_dialogue(
        npc_id,
        map_events,
        game_assets,
        images,
        dow,
        hour,
        &world_state.game_vars.npc_greetings,
        &party.members[party.active],
    ) {
        if let Some(events) = map_events {
            profile.refresh_topics(events, game_assets, &world_state.game_vars);
            if let Some(resident) = events.generated_npcs.get(&npc_id) {
                profile.meet(resident, game_assets, save, world_state, party);
            }
        }
        if profile.tells_news
            && let Some(table) = game_assets.data().news_table.as_ref()
        {
            let map = world_state.map.name.filename();
            // Generated residents lack a fixed npcdata.bin row. Keep their choice
            // stable by identity instead of consuming a new roll on every click.
            let news = if let Some(row) = save.npcs.iter_mut().find(|r| r.id == npc_id) {
                table.conversation(game_assets.assets(), &map, &mut row.news_slot, |n| random.index(n))
            } else {
                table.conversation(game_assets.assets(), &map, &mut 0, |n| {
                    npc_id.unsigned_abs() as usize % n
                })
            };
            profile.news = news.map(|r| (r.topic.clone(), r.text.clone()));
        }
        // VI 0x43C075 skips hired residents and uses reputation after profession modifiers.
        let hired = save.npcs.iter().any(|row| row.id == npc_id && row.hired)
            || world_state
                .game_vars
                .hires
                .iter()
                .flatten()
                .any(|(map, id)| *id == npc_id && (map.is_empty() || map == &world_state.map.name.to_string()));
        if !hired {
            let reputation = save
                .party
                .effective_reputation(&save.npcs, world_state.game_vars.reputation);
            feedback.reactions.write(super::reactions::Reaction::animation(
                party.active,
                if reputation < 0 { 23 } else { 22 },
            ));
        }
        commands.insert_resource(portrait);
        commands.insert_resource(profile);
        ui::set_ui_mode(ui, cursor_query, UiMode::NpcDialogue);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn dialogue_uses_sunday_first_profession_columns() {
        assert_eq!(super::profession_day(0), 1);
        assert_eq!(super::profession_day(6), 0);
    }
}

// MM6 0x43deed..0x43df14 checks each component independently.
pub(crate) fn apply_teleport(transform: &mut Transform, [x, y, z]: [i32; 3], direction: i32, eye_height: f32) {
    let [east, up, south] = mm6_position_to_bevy(x, y, z);
    if x != 0 {
        transform.translation.x = east;
    }
    if y != 0 {
        transform.translation.z = south;
    }
    if z != 0 {
        transform.translation.y = up + eye_height;
    }
    if direction != 0 {
        transform.rotation = Quat::from_rotation_y(mm6_to_bevy_yaw(direction));
    }
}

#[test]
fn partial_teleport_keeps_omitted_coordinates_and_facing() {
    let mut tf = Transform::from_xyz(21., 134., 31.).with_rotation(Quat::from_rotation_y(1.));
    let facing = tf.rotation;
    apply_teleport(&mut tf, [0, 41, 0], 0, 120.);
    assert_eq!(tf.translation, Vec3::new(21., 134., -41.));
    assert_eq!(tf.rotation, facing);
    apply_teleport(&mut tf, [-3, 0, 10], 512, 120.);
    assert_eq!(tf.translation, Vec3::new(-3., 130., -41.));
    assert_eq!(tf.rotation, Quat::IDENTITY);
}
