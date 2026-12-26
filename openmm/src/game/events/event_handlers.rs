//! Side-effect event handlers — each handles a specific `GameEvent` variant
//! that produces heavy side effects (Commands, image loading, map transitions).
//
// Each function handles a specific GameEvent variant that produces heavy
// side effects (Commands, image loading, map transitions, view switching).

use bevy::prelude::*;
use bevy::window::{CursorOptions, PrimaryWindow};

use openmm_data::utils::MapName;

use crate::GameState;
use crate::assets::GameAssets;
use crate::game::actors::npc_dialogue;
use crate::game::map::coords::{mm6_position_to_bevy, mm6_to_bevy_yaw};
use crate::game::optional::OptionalWrite;
use crate::game::sound::SoundManager;
use crate::game::sound::effects::PlayUiSoundEvent;
use crate::game::sprites::material::SpriteMaterial;
use crate::game::state::WorldState;
use crate::game::ui::{self, HouseProfile, UiMode, UiState};
use crate::prepare::loading::LoadRequest;

use super::events::MapEvents;
use super::scripting::EventQueue;
use super::scripting::dispatch::{AudioParams, MapEntityParams, TransitionParams};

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
    save: &crate::game::save::ActiveSave,
    house_id: u32,
    party: &crate::game::player::party::Party,
    audio: &mut AudioParams,
    vars: &crate::game::state::state::GameVariables,
    game_assets: &GameAssets,
    map_events: &Option<Res<MapEvents>>,
    images: &mut Assets<Image>,
    commands: &mut Commands,
    ui: &mut UiState,
    cursor_query: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    time: &Time,
) {
    let events = map_events.as_deref();
    let houses = events.and_then(|me| me.houses.as_deref());
    let Some(entry) = houses.and_then(|h| h.houses.get(&house_id)) else {
        warn!("No house record for {house_id}");
        return;
    };
    if audio
        .game_time
        .as_ref()
        .is_some_and(|clock| !entry.open_at(clock.hour()))
    {
        use super::reactions::{Cue, Reaction};
        audio.reactions.write(Reaction::house(party.active, Cue::Closed));
        ui.footer.set_status(
            &entry.closed_message(&game_assets.data().text),
            2.,
            time.elapsed_secs_f64(),
        );
        return;
    }
    ui.footer.dismiss_status();
    let screen_name = super::events::building_screen_for_type(&entry.building_type);
    commands.insert_resource(ui::BuildingScreen(screen_name.to_owned()));
    let movie = houses.and_then(|h| h.movies.get(&entry.picture_id));
    if let Some(sound_id) = movie.and_then(|m| m.enter_sound())
        && audio
            .sound_manager
            .as_ref()
            .is_some_and(|sm| sm.dsounds.get_by_id(sound_id).is_some())
    {
        audio.ui_sound.try_write(PlayUiSoundEvent { sound_id });
    }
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
        audio.game_time.as_deref(),
        save,
    );
    commands.insert_resource(profile);
    let image = events.and_then(|me| super::events::resolve_building_image(house_id, me, game_assets, images));
    if let Some(image) = image {
        ui::set_overlay_mode(commands, ui, cursor_query, image, UiMode::Building);
    } else {
        commands.remove_resource::<ui::OverlayImage>();
        ui::set_ui_mode(ui, cursor_query, UiMode::Building);
    }
}

/// Handle MoveToMap: same-map teleport or cross-map transition.
/// Always clears the event queue and terminates the current sequence.
pub(super) fn handle_move_to_map(
    map_name: &str,
    x: i32,
    y: i32,
    z: i32,
    direction: i32,
    event_queue: &mut EventQueue,
    audio: &mut AudioParams,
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
        if let Some(ref sm) = audio.sound_manager
            && let Some(s) = sm.dsounds.get_by_name("teleport")
        {
            audio.ui_sound.try_write(PlayUiSoundEvent { sound_id: s.sound_id });
        }
        if let Ok(mut tf) = entities.player.single_mut() {
            apply_teleport(&mut tf, [x, y, z], direction, entities.player_settings.eye_height);
            info!("MoveToMap same-map teleport: pos={:?}", tf.translation);
        }
        event_queue.clear();
        return;
    }
    let Ok(target) = MapName::try_from(map_name) else {
        warn!("MoveToMap: invalid map name '{}'", map_name);
        return;
    };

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
    transition.active_save.update_map(&target);

    commands.insert_resource(LoadRequest {
        map_name: target,
        spawn_position: Some(pos),
        spawn_yaw: Some(yaw),
    });
    transition.game_state.set(GameState::Loading);

    // Reset map vars on map transition
    world_state.game_vars.map_vars = [0; 100];
    event_queue.clear();
}

/// Handle SetSprite: replace a decoration's sprite mesh and material.
pub(super) fn handle_set_sprite(
    decoration_id: i32,
    sprite_name: &str,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    sprite_materials: Option<&mut Assets<SpriteMaterial>>,
    meshes: &mut Assets<Mesh>,
    entities: &mut MapEntityParams,
) {
    info!("SetSprite: deco={} sprite='{}'", decoration_id, sprite_name);
    let target_idx = decoration_id as usize;
    // Find the target entity first to get declist_id and ground_y.
    let target = entities
        .decorations
        .iter()
        .find(|(d, ..)| d.billboard_index == target_idx)
        .map(|(d, ..)| (d.declist_id, d.ground_y));
    let Some((declist_id, ground_y)) = target else {
        debug!("SetSprite: decoration {} not found", target_idx);
        return;
    };
    let _declist_id = declist_id; // needed for future directional sprite swap
    let Some(sprite_materials) = sprite_materials else {
        return;
    };
    // New materials reference the shared tint storage buffer, so
    // they pick up the current day/night tint automatically without
    // any per-material write here. Default to regular; selflit sprite
    // swaps aren't handled by the current SetSprite opcode.
    let Some((new_mat, new_mesh, _new_w, new_h)) = crate::game::sprites::loading::load_static_decoration_sprite(
        sprite_name,
        game_assets.assets(),
        images,
        sprite_materials,
        meshes,
        false,
    ) else {
        warn!("SetSprite: sprite '{}' not found in LOD", sprite_name);
        return;
    };
    for (deco_info, mut mat_handle, mut mesh_handle, mut transform) in entities.decorations.iter_mut() {
        if deco_info.billboard_index == target_idx {
            transform.translation.y = ground_y + new_h / 2.0;
            mesh_handle.0 = new_mesh.clone();
            mat_handle.0 = new_mat.clone();
            break;
        }
    }
}

fn profession_day(monday_first: u32) -> u32 {
    (monday_first + 1) % 7
}

/// Handle SpeakNPC: prepare NPC dialogue portrait and profile, switch to dialogue view.
pub(super) fn handle_speak_npc(
    npc_id: i32,
    game_assets: &GameAssets,
    map_events: &Option<Res<MapEvents>>,
    images: &mut Assets<Image>,
    commands: &mut Commands,
    ui: &mut UiState,
    cursor_query: &mut Query<&mut CursorOptions, With<PrimaryWindow>>,
    audio: &AudioParams,
    world_state: &WorldState,
    speaker: &crate::game::player::party::member::PartyMember,
) {
    // day_of_week: GameTime uses 0=Monday epoch; proftext uses 0=Sunday.
    let dow = audio
        .game_time
        .as_ref()
        .map(|gt| profession_day(gt.day_of_week()))
        .unwrap_or(0);
    let hour = audio.game_time.as_ref().map(|gt| gt.hour()).unwrap_or(9);
    if let Some((portrait, mut profile)) = npc_dialogue::prepare_npc_dialogue(
        npc_id,
        map_events,
        game_assets,
        images,
        dow,
        hour,
        &world_state.game_vars.npc_greetings,
        speaker,
    ) {
        if let Some(events) = map_events {
            profile.refresh_topics(events, game_assets, &world_state.game_vars);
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
fn apply_teleport(transform: &mut Transform, [x, y, z]: [i32; 3], direction: i32, eye_height: f32) {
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
