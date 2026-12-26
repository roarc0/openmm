// Exercise the real event dispatcher, map archives, chest handler and checkpoint
// codec without a window. All campaign-specific IDs are test expectations.
use super::{ActiveSave, actors, load, write};
use crate::{
    GameState,
    assets::GameAssets,
    game::{
        actors::npc_dialogue::NpcProfile,
        events::{
            EventQueue, MapEvents, chest, load_map_events, reactions::Reaction, scripting::dispatch::process_events,
        },
        map::{
            CurrentMap,
            indoor::{self, BlvDoors},
            outdoor::ApplyTextureOutdoors,
        },
        player::{PlayerSettings, party::Party},
        sound::effects::PlayUiSoundEvent,
        state::{GameTime, WorldState},
        ui::{UiMode, UiState},
    },
    prepare::loading::LoadRequest,
    screens::{fonts::GameFonts, runtime::ScreenLayers},
};
use bevy::ecs::world::CommandQueue;
use bevy::{ecs::system::RunSystemOnce, prelude::*};
use openmm_data::{
    blv::{Blv, DoorState},
    dlv::Dlv,
    utils::MapName,
};

fn scene(w: &mut World) {
    let map = w.resource::<WorldState>().map.name.clone();
    let mut commands = CommandQueue::default();
    let assets = w.resource::<GameAssets>();
    load_map_events(
        &mut Commands::new(&mut commands, w),
        assets,
        map.filename().split_once('.').unwrap().0,
    );
    if map.is_indoor() {
        let blv = Blv::load(assets.assets(), &map.filename()).unwrap();
        let mut doors = Dlv::new(assets.assets(), &map.to_string(), blv.door_count, blv.doors_data_size)
            .unwrap()
            .doors;
        blv.initialize_doors(&mut doors);
        let mut doors = indoor::build_blv_doors(&doors);
        w.resource::<ActiveSave>().restore_doors(&map, &mut doors);
        w.insert_resource(doors);
    } else {
        w.remove_resource::<BlvDoors>();
    }
    commands.apply(w);
    w.insert_resource(CurrentMap(map));
    w.resource_mut::<UiState>().mode = UiMode::World;
}

fn start(save: ActiveSave, assets: GameAssets) -> World {
    let mut w = World::new();
    let mut state = WorldState::default();
    let mut party = Party::default();
    let mut time = GameTime::default();
    load::populate_state_from_save(&save, &mut state, &mut party, &mut time);
    w.insert_resource(GameFonts::load(&assets));
    w.insert_resource(assets);
    w.insert_resource(save);
    w.insert_resource(state);
    w.insert_resource(party);
    w.insert_resource(time);
    w.init_resource::<Time>();
    w.init_resource::<NextState<GameState>>();
    w.init_resource::<EventQueue>();
    w.init_resource::<UiState>();
    w.init_resource::<PlayerSettings>();
    w.init_resource::<Assets<Image>>();
    w.init_resource::<Assets<Mesh>>();
    w.init_resource::<Messages<Reaction>>();
    w.init_resource::<Messages<ApplyTextureOutdoors>>();
    w.init_resource::<Messages<PlayUiSoundEvent>>();
    w.init_resource::<Messages<chest::Take>>();
    w.init_resource::<ScreenLayers>();
    scene(&mut w);
    w
}

fn local(w: &mut World, id: u16) {
    w.resource_mut::<UiState>().mode = UiMode::World;
    w.resource_scope(|w, mut queue: Mut<EventQueue>| {
        queue.push_all(id, w.resource::<MapEvents>().evt.as_ref().unwrap())
    });
    w.run_system_once(process_events).unwrap();
}

fn speak(w: &mut World) -> u16 {
    w.resource_mut::<UiState>().mode = UiMode::Building;
    w.resource_mut::<EventQueue>().speak_to(291);
    w.run_system_once(process_events).unwrap();
    let npc = w.resource::<NpcProfile>();
    assert_eq!(npc.name, "Janice");
    npc.topics[0].0
}

fn topic(w: &mut World, id: u16, message: u16) {
    assert_eq!(w.resource::<NpcProfile>().topics[0].0, id);
    w.resource_scope(|w, mut queue: Mut<EventQueue>| {
        queue.select_topic(id, w.resource::<MapEvents>().global.as_ref().unwrap())
    });
    w.run_system_once(process_events).unwrap();
    assert_eq!(
        w.resource::<NpcProfile>().greeting_text.as_deref(),
        Some(
            w.resource::<GameAssets>()
                .npctext()
                .unwrap()
                .get(message)
                .unwrap()
                .text
                .as_str()
        )
    );
}

fn cross(w: &mut World, filename: &str) {
    let destination = MapName::try_from(filename).unwrap();
    assert_eq!(w.resource::<LoadRequest>().map_name, destination);
    w.run_system_once(actors::snapshot_outgoing).unwrap();
    let source = w.resource::<CurrentMap>().0.clone();
    w.resource_mut::<WorldState>()
        .game_vars
        .cross_map(&source, &destination);
    w.remove_resource::<LoadRequest>();
    scene(w);
}

#[derive(Default)]
struct Copies(Vec<std::path::PathBuf>);
impl Drop for Copies {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = std::fs::remove_file(path);
            let _ = std::fs::remove_dir(path.parent().unwrap());
        }
    }
}
fn reload(mut w: World, copies: &mut Copies) -> World {
    if let Some(doors) = w.remove_resource::<BlvDoors>() {
        let map = w.resource::<CurrentMap>().0.clone();
        w.resource_mut::<ActiveSave>().record_doors(&map, &doors);
    }
    let dir = std::env::temp_dir().join(format!(
        "openmm-goblinwatch-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let save = w.resource::<ActiveSave>();
    let transform = Transform::from_translation(save.spawn_position);
    let path = write::write_checkpoint(&dir, save, w.resource(), w.resource(), w.resource(), &transform, 0.).unwrap();
    let restored = ActiveSave::from_file(path.clone()).unwrap();
    copies.0.push(path);
    start(restored, w.remove_resource().unwrap())
}

fn owns(w: &World, id: u16) -> bool {
    w.resource::<ActiveSave>()
        .party
        .characters
        .iter()
        .any(|c| c.item_ids().any(|item| item == id))
}

fn pose(w: &World, id: u32) -> DoorState {
    w.resource::<BlvDoors>()
        .doors
        .iter()
        .find(|d| d.door_id == id)
        .unwrap()
        .state
}

#[test]
#[ignore = "uses the installed MM6 NPC, EVT, map, save and item archives"]
fn goblinwatch_round_trip() {
    let mut copies = Copies::default();
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    assert!(!owns(&w, 489));
    local(&mut w, 101);
    assert!(!w.contains_resource::<LoadRequest>());
    assert_eq!(speak(&mut w), 3);
    topic(&mut w, 3, 4);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(83));
    assert!(owns(&w, 489));
    topic(&mut w, 4, 5);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(83));
    assert_eq!(w.resource::<NpcProfile>().topics[0].0, 4);
    w = reload(w, &mut copies);
    assert_eq!(speak(&mut w), 4);
    w.resource_mut::<Party>().active = 1;
    local(&mut w, 101);
    assert!(!owns(&w, 489));
    assert!(w.resource::<WorldState>().game_vars.has_qbit(300));
    cross(&mut w, "d01.blv");
    local(&mut w, 20);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 1);
    assert_eq!(pose(&w, 55), DoorState::Closing);
    w = reload(w, &mut copies);
    assert_eq!(pose(&w, 55), DoorState::Closing);
    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(60));
    w.run_system_once(indoor::door_animation_system).unwrap();
    assert_eq!(pose(&w, 55), DoorState::Closed);
    local(&mut w, 51);
    cross(&mut w, "oute3.odm");
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 0);
    w = reload(w, &mut copies);
    local(&mut w, 101);
    cross(&mut w, "d01.blv");
    assert_eq!(pose(&w, 55), DoorState::Closed);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 1);
    local(&mut w, 34);
    assert_eq!(pose(&w, 55), DoorState::Opening);
    assert_eq!(&w.resource::<WorldState>().game_vars.map_vars[..13], &[0; 13]);
    // The six groups are displaced (native state 2) after N I L B O G.
    // Infer the event labels from the same hints the player sees.
    for key in ["N", "I", "L", "B", "O", "G"] {
        let id = w
            .resource::<MapEvents>()
            .evt
            .as_ref()
            .unwrap()
            .events
            .iter()
            .find(|(_, steps)| {
                steps
                    .iter()
                    .any(|s| matches!(&s.event,openmm_data::evt::GameEvent::Hint{text,..} if text==key))
            })
            .map(|(id, _)| *id)
            .unwrap();
        local(&mut w, id);
    }
    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(60));
    w.run_system_once(indoor::door_animation_system).unwrap();
    for id in [40, 51, 52, 36, 47, 48, 38, 44, 55, 56, 57, 58, 59, 60] {
        assert_eq!(pose(&w, id), DoorState::Closed, "door {id}");
    }
    local(&mut w, 41);
    if !w.contains_resource::<chest::Open>() {
        local(&mut w, 41);
    }
    let open = w.resource::<chest::Open>();
    assert_eq!(open.id, 1);
    let (cell, item) = w
        .resource::<ActiveSave>()
        .loaded_chest(&open.map, open.id)
        .unwrap()
        .items()
        .find(|&(_, i)| i == 543)
        .unwrap();
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.screens.insert(
        "chest".into(),
        ron::from_str(include_str!("../../../assets/screens/chest.ron")).unwrap(),
    );
    layers.order.push("chest".into());
    w.write_message(chest::Take { chest: 1, cell, item });
    w.run_system_once(chest::handle).unwrap();
    assert!(owns(&w, 543));
    w = reload(w, &mut copies);
    local(&mut w, 51);
    cross(&mut w, "oute3.odm");
    w.resource_mut::<Party>().active = 0;
    assert_eq!(speak(&mut w), 4);
    let before = w.resource::<WorldState>().game_vars.clone();
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    topic(&mut w, 4, 6);
    w = reload(w, &mut copies);
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!(vars.gold, before.gold + 2000);
    assert_eq!(vars.reputation, before.reputation + 50);
    assert_eq!(vars.npc_locations[&296], 0);
    assert_eq!(vars.npc_locations[&43], 486);
    assert!(!vars.has_qbit(83));
    assert!(owns(&w, 543));
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(53));
        assert_eq!(c.experience, xp[i] + 2000);
    }
    assert_eq!(speak(&mut w), 5);
}
