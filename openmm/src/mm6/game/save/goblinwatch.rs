mod baa;
mod buford;
mod custom;
mod fight;
mod inside;
mod ironfist;
mod population;
mod queen;
mod sorpigal;
mod temple;
mod walk;
// Exercise the real event dispatcher, map archives, chest handler and checkpoint
// codec without a window. All campaign-specific IDs are test expectations.
use super::{ActiveSave, actors, load, write};
use crate::mm6::{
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
        let faces: Vec<_> = match map.filename().as_str() {
            "d01.blv" => (19..=34).chain(41..=51).collect(),
            "t1.blv" => vec![31, 50],
            "d02.blv" => vec![50],
            _ => panic!("unexpected dungeon {map}"),
        };
        for id in faces {
            assert!(
                blv.faces.iter().any(|f| f.event_id == id && f.is_clickable()),
                "missing clickable face for {id}"
            );
        }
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
    if map.is_indoor() {
        w.run_system_once(crate::mm6::game::events::scripting::dispatch::dispatch_on_map_reload)
            .unwrap();
        w.run_system_once(process_events).unwrap();
    }
    w.insert_resource(CurrentMap(map));
    w.resource_mut::<UiState>().mode = UiMode::World;
}

fn start(save: ActiveSave, assets: GameAssets) -> World {
    let mut app = App::new();
    app.add_plugins((
        crate::mm6::game::actors::combat::ActorCombatPlugin,
        crate::mm6::game::actors::physics::ActorPhysicsPlugin,
        crate::mm6::game::actors::ai::MonsterAiPlugin,
    ));
    let mut w = std::mem::take(app.world_mut());
    w.insert_resource(State::new(GameState::Game));
    w.init_resource::<Messages<crate::mm6::game::player::party::turns::Command>>();
    w.insert_resource(super::expedition::classic_config());
    w.init_resource::<Assets<crate::mm6::game::sprites::material::SpriteMaterial>>();
    let mut state = WorldState::default();
    let mut party = Party::default();
    let mut time = GameTime::default();
    load::restore_session(&save, &assets, &mut state, &mut party, &mut time);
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
    speak_at(w, 28)
}

fn speak_at(w: &mut World, door: u16) -> u16 {
    let hall = &w.resource::<MapEvents>().houses.as_ref().unwrap().houses[&89];
    let hour = w.resource::<GameTime>().hour();
    let wait = (0..24).find(|h| hall.open_at((hour + h) % 24)).unwrap();
    if wait > 0 {
        local(w, door);
        assert!(matches!(w.resource::<UiState>().mode, UiMode::World));
        w.resource_mut::<GameTime>().advance_hours(wait as f32);
    }
    local(w, door);
    assert!(matches!(w.resource::<UiState>().mode, UiMode::Building));
    let house = w.resource::<crate::mm6::game::ui::HouseProfile>();
    assert_eq!(house.id, 89);
    let id = house.residents.iter().find(|(_, name)| name == "Janice").unwrap().0;
    assert_eq!(id, 291);
    w.resource_mut::<EventQueue>().speak_to(id);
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
    use crate::mm6::game::ui::HouseProfile;
    assert_eq!(w.resource::<UiState>().mode, UiMode::Transition);
    assert!(!w.contains_resource::<LoadRequest>());
    w.resource_mut::<HouseProfile>().passage.as_mut().unwrap().confirmed = true;
    w.run_system_once(process_events).unwrap();
    finish_crossing(w, filename);
}

fn finish_crossing(w: &mut World, filename: &str) {
    use crate::mm6::game::ui::HouseProfile;
    // Mirror overlay teardown before dispatching the destination reload event.
    w.remove_resource::<HouseProfile>();
    w.resource_mut::<UiState>().mode = UiMode::World;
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
fn checkpoint(w: &mut World, dir: &std::path::Path) -> std::path::PathBuf {
    w.run_system_once(
        |mut save: ResMut<ActiveSave>, map: Res<CurrentMap>, live: actors::LiveActors| {
            save.session.actors.record(&map.0, &live);
        },
    )
    .unwrap();
    if let Some(doors) = w.remove_resource::<BlvDoors>() {
        let map = w.resource::<CurrentMap>().0.clone();
        w.resource_mut::<ActiveSave>().record_doors(&map, &doors);
    }
    let save = w.resource::<ActiveSave>();
    let transform =
        Transform::from_translation(save.spawn_position).with_rotation(Quat::from_rotation_y(save.spawn_yaw));
    write::write_checkpoint(dir, save, w.resource(), w.resource(), w.resource(), &transform, 0.).unwrap()
}

/// Only the opt-in paired route exports files. Use the actual archive writer
/// without removing the live dungeon doors or running another game tick.
fn export(w: &World, name: &str) {
    let Some(root) = std::env::var_os("OPENMM_ROUTE_EXPORT") else {
        return;
    };
    let dir = std::path::PathBuf::from(root);
    let mut save = w.resource::<ActiveSave>().clone();
    if let Some(doors) = w.get_resource::<BlvDoors>() {
        save.record_doors(&w.resource::<CurrentMap>().0, doors);
    }
    let feet = Transform::from_translation(save.spawn_position).with_rotation(Quat::from_rotation_y(save.spawn_yaw));
    let path = write::write_checkpoint(&dir, &save, w.resource(), w.resource(), w.resource(), &feet, 0.).unwrap();
    population::export(w, &save, &path, &dir.join(format!("{name}.mm6"))).unwrap();
    std::fs::remove_file(path).unwrap();
}

fn reload(mut w: World, copies: &mut Copies) -> World {
    let dir = std::env::temp_dir().join(format!(
        "openmm-goblinwatch-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let path = checkpoint(&mut w, &dir);
    let restored = ActiveSave::from_file(path.clone()).unwrap();
    copies.0.push(path);
    start(restored, w.remove_resource().unwrap())
}

fn owns(w: &World, id: u16) -> bool {
    let party = &w.resource::<ActiveSave>().party;
    party.cursor_item() == Some(id) || party.characters.iter().any(|c| c.item_ids().any(|item| item == id))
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
#[ignore = "requires installed MM6"]
fn goblinwatch_denies_entry_without_janices_key() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    local(&mut w, 101);
    assert!(!w.contains_resource::<LoadRequest>());
    assert_ne!(w.resource::<UiState>().mode, UiMode::Transition);
    assert!(!w.resource::<WorldState>().game_vars.has_qbit(300));
}

const STAGE: &str = "OPENMM_GOBLINWATCH_STAGE";
const CHECKPOINT: &str = "OPENMM_GOBLINWATCH_CHECKPOINT";

#[test]
#[ignore = "uses the installed MM6 NPC, EVT, map, save and item archives"]
fn goblinwatch_round_trip() {
    use std::{env, fs};
    // Only the archive crosses process boundaries. Each worker reconstructs
    // the game resources, original map data and event dispatcher independently.
    if let Ok(stage) = env::var(STAGE) {
        let path = std::path::PathBuf::from(env::var_os(CHECKPOINT).unwrap());
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let save = ActiveSave::from_file(path.clone()).unwrap();
        let mut world = start(save, assets);
        let mut copies = Copies::default();
        let output = match stage.as_str() {
            "puzzle" => {
                world = solve(world, &mut copies);
                "looted.mm6"
            }
            "return" => {
                world = turn_in(world, &mut copies);
                "janice.mm6"
            }
            "temple" => {
                world = buford::complete(world, &mut copies);
                "buford.mm6"
            }
            "revisit" => return buford::revisit(world, &mut copies),
            "chime" => {
                world = chime(world, &mut copies);
                "rewarded.mm6"
            }
            _ => panic!("unknown Goblinwatch stage {stage}"),
        };
        let next = checkpoint(&mut world, path.parent().unwrap());
        fs::hard_link(&next, path.with_file_name(output)).unwrap();
        copies.0.push(next);
        return;
    }
    // Keep the six paired original checkpoints on their existing itinerary.
    run_route(Route::Ironfist, |_| {});
}

enum Route {
    Ironfist,
    ViaAbandonedTemple,
}

#[test]
#[ignore = "uses the installed MM6 Quick Start, D01, D02 and T1 archives"]
fn goblinwatch_through_abandoned_temple() {
    with_returned_party(|save| {
        assert!(save.party.characters.iter().all(|c| c.has_award(42)));
    });
}

/// Keep all checkpoint archives alive until the downstream campaign has
/// finished reading map deltas from the returned party's backing file.
pub(super) fn with_returned_party(continue_with: impl FnOnce(ActiveSave)) {
    run_route(Route::ViaAbandonedTemple, continue_with);
}

fn run_route(route: Route, continue_with: impl FnOnce(ActiveSave)) {
    use std::{env, fs, process::Command};
    let mut copies = Copies::default();
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    // Keep the installed dungeon encounter roll stable across process restarts.
    save.session.spawn_seed = Some(1234);
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    assert!(!owns(&w, 489));
    export(&w, "new-sorpigal");
    let hall = walk::to_town(&mut w);
    assert_eq!(speak_at(&mut w, hall), 3);
    topic(&mut w, 3, 4);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(83));
    assert_eq!(w.resource::<ActiveSave>().party.cursor_item(), Some(489));
    w.resource_scope(|w, mut save: Mut<ActiveSave>| {
        assert!(save.party.store_cursor_item(w.resource::<GameAssets>().assets(), 2));
    });
    assert!(owns(&w, 489));
    export(&w, "janice-key");
    topic(&mut w, 4, 5);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(83));
    assert_eq!(w.resource::<NpcProfile>().topics[0].0, 4);
    w = reload(w, &mut copies);
    assert_eq!(speak(&mut w), 4);
    w.resource_mut::<Party>().active = 1;
    let gate = walk::to_fort(&mut w);
    local(&mut w, gate);
    assert!(!owns(&w, 489));
    assert!(w.resource::<WorldState>().game_vars.has_qbit(300));
    cross(&mut w, "d01.blv");
    export(&w, "goblinwatch");
    inside::enter(&mut w);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 1);
    assert_eq!(pose(&w, 55), DoorState::Closing);
    let dir = env::temp_dir().join(format!(
        "openmm-restart-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    fs::create_dir(&dir).unwrap();
    let first = checkpoint(&mut w, &dir);
    let restored = ActiveSave::from_file(first.clone()).unwrap();
    assert_eq!(restored.party.gold, w.resource::<WorldState>().game_vars.gold);
    for (saved, live) in restored.party.characters.iter().zip(&w.resource::<Party>().members) {
        assert_eq!(saved.hp, i32::from(live.hp));
    }
    drop(restored);
    drop(w);
    let looted = dir.join("looted.mm6");
    let janice = dir.join("janice.mm6");
    let rewarded = dir.join("rewarded.mm6");
    copies
        .0
        .extend([first.clone(), looted.clone(), janice.clone(), rewarded.clone()]);
    let test = concat!(module_path!(), "::goblinwatch_round_trip")
        .split_once("::")
        .unwrap()
        .1;
    let mut stages = vec![("puzzle", first), ("return", looted)];
    let chime_start = match route {
        Route::Ironfist => janice,
        Route::ViaAbandonedTemple => {
            stages.push(("temple", janice));
            let buford = dir.join("buford.mm6");
            stages.push(("revisit", buford.clone()));
            copies.0.push(buford.clone());
            buford
        }
    };
    stages.push(("chime", chime_start));
    for (stage, path) in stages {
        assert!(path.is_file(), "missing checkpoint before {stage}");
        let result = Command::new(env::current_exe().unwrap())
            .args(["--exact", test, "--ignored", "--nocapture"])
            .env(STAGE, stage)
            .env(CHECKPOINT, path)
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&result.stdout);
        assert!(
            result.status.success() && out.contains("1 passed"),
            "Goblinwatch {stage} failed: {out}\n{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let save = ActiveSave::from_file(rewarded).unwrap();
    assert!(save.party.characters.iter().all(|c| c.has_award(54)));
    continue_with(save);
}

fn solve(mut w: World, copies: &mut Copies) -> World {
    assert_eq!(pose(&w, 1), DoorState::Closed);
    assert_eq!(pose(&w, 55), DoorState::Closing);
    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(60));
    w.run_system_once(indoor::door_animation_system).unwrap();
    assert_eq!(pose(&w, 55), DoorState::Closed);
    inside::exit(&mut w, true);
    cross(&mut w, "oute3.odm");
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 0);
    w = reload(w, copies);
    let gate = walk::reenter(&mut w);
    local(&mut w, gate);
    cross(&mut w, "d01.blv");
    assert_eq!(pose(&w, 55), DoorState::Closed);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[0], 1);
    let keypad = inside::panel(&mut w);
    inside::button(&mut w, keypad, 34);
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
        inside::button(&mut w, keypad, id);
    }
    w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(60));
    w.run_system_once(indoor::door_animation_system).unwrap();
    for id in [40, 51, 52, 36, 47, 48, 38, 44, 55, 56, 57, 58, 59, 60] {
        assert_eq!(pose(&w, id), DoorState::Closed, "door {id}");
    }
    inside::loot_and_return(&mut w, keypad);
    export(&w, "vault-code");
    assert!(owns(&w, 543));
    assert!(
        w.resource::<ActiveSave>().party.characters[1]
            .item_ids()
            .any(|id| id == 543)
    );
    w
}

pub(super) fn take_from_chest(w: &mut World, event: u16, chest_id: u8, expected: u16) {
    w.remove_resource::<chest::Open>();
    local(w, event);
    if !w.contains_resource::<chest::Open>() {
        local(w, event);
    }
    take_open_item(w, chest_id, expected);
}

pub(super) fn take_open_item(w: &mut World, chest_id: u8, expected: u16) {
    let open = w.resource::<chest::Open>();
    assert_eq!(open.id, chest_id);
    let (cell, item) = w
        .resource::<ActiveSave>()
        .loaded_chest(&open.map, open.id)
        .unwrap()
        .items()
        .find(|&(_, i)| i == expected)
        .unwrap();
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.screens.insert(
        "chest".into(),
        ron::from_str(include_str!("../../../../assets/mm6/screens/chest.ron")).unwrap(),
    );
    layers.order.retain(|name| name != "chest");
    layers.order.push("chest".into());
    w.write_message(chest::Take {
        chest: chest_id,
        cell,
        item,
    });
    w.run_system_once(chest::handle).unwrap();
    assert!(
        owns(w, expected),
        "failed to take {expected} from chest {chest_id} on {} ({:?})",
        w.resource::<WorldState>().map.name.filename(),
        w.resource::<UiState>().mode
    );
}

fn coach(w: &mut World, event: u16, destination: &str) -> i32 {
    use crate::mm6::game::{
        events::houses::{self, HouseAction},
        ui::{HouseProfile, house::Service},
    };
    w.init_resource::<Messages<HouseAction>>();
    // Both routes run on Mondays, Wednesdays and Fridays. Advance the clock
    // to the next open departure without changing the saved weekday directly.
    for _ in 0..=7 * 24 {
        let clock = w.resource::<GameTime>();
        if [0, 2, 4].contains(&clock.day_of_week()) && clock.hour() == 10 {
            break;
        }
        w.resource_mut::<GameTime>().advance_minutes(60);
    }
    local(w, event);
    assert_eq!(w.resource::<UiState>().mode, UiMode::Building);
    let house = w.resource::<HouseProfile>();
    let routes = w
        .resource::<GameAssets>()
        .data()
        .houses
        .as_ref()
        .unwrap()
        .services
        .routes(house.id);
    let (slot, price) = house
        .services
        .iter()
        .enumerate()
        .find_map(|(i, row)| match row.action {
            Service::Travel { route, price } if routes[route].map == destination => Some((i, price)),
            _ => None,
        })
        .expect("available coach");
    let gold = w.resource::<WorldState>().game_vars.gold;
    let minutes = w.resource::<GameTime>().total_minutes();
    w.write_message(HouseAction::Choose(slot));
    w.run_system_once(houses::handle).unwrap();
    assert_eq!(w.resource::<WorldState>().game_vars.gold, gold - price);
    assert_eq!(w.resource::<GameTime>().total_minutes(), minutes + 2 * 1440);
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(1500));
    w.run_system_once(houses::handle).unwrap();
    w.run_system_once(process_events).unwrap();
    // The coach ride was already confirmed at the stable.
    finish_crossing(w, destination);
    price
}

fn turn_in(mut w: World, copies: &mut Copies) -> World {
    assert!(owns(&w, 543));
    assert_eq!(w.resource::<Party>().active, 1);
    assert!(
        !w.resource::<ActiveSave>()
            .loaded_chest(&w.resource::<CurrentMap>().0, 1)
            .unwrap()
            .items()
            .any(|(_, id)| id == 543)
    );
    inside::exit(&mut w, false);
    cross(&mut w, "oute3.odm");
    w.resource_mut::<Party>().active = 0;
    let hall = walk::return_to_hall(&mut w);
    assert_eq!(speak_at(&mut w, hall), 4);
    let before = w.resource::<WorldState>().game_vars.clone();
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    topic(&mut w, 4, 6);
    w = reload(w, copies);
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!(vars.gold, before.gold + 2000);
    assert_eq!(vars.reputation, before.reputation + 50);
    assert!(
        w.resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.recovery_delay == 0),
        "recovery from the dungeon fight persisted through the walk home"
    );
    export(&w, "janice-reward");
    assert_eq!(vars.npc_locations[&296], 0);
    assert_eq!(vars.npc_locations[&43], 486);
    assert!(!vars.has_qbit(83));
    assert!(owns(&w, 543));
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(53));
        assert_eq!(c.experience, xp[i] + 2000);
    }
    w
}

fn chime(mut w: World, copies: &mut Copies) -> World {
    let before = w.resource::<WorldState>().game_vars.clone();
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    assert_eq!(speak(&mut w), 5);
    topic(&mut w, 5, 7);
    let vars = &w.resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(84));
    assert_eq!(vars.gold, before.gold);
    assert_eq!(w.resource::<NpcProfile>().topics[0].0, 6);

    // Refuse the premature hand-in, then follow the coach links and the
    // Temple of Baa chest script. The last member carries the Chime home.
    w = reload(w, copies);
    assert_eq!(speak(&mut w), 6);
    topic(&mut w, 6, 8);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(84));
    let stable = ironfist::outbound(&mut w);
    let outward = coach(&mut w, stable, "outd3.odm");
    export(&w, "castle-ironfist");
    let temple = ironfist::to_temple(&mut w);
    local(&mut w, temple);
    cross(&mut w, "t1.blv");
    w.resource_mut::<Party>().active = 3;
    baa::retrieve_chime(&mut w);
    w = reload(w, copies);
    assert!(
        w.resource::<ActiveSave>().party.characters[3]
            .item_ids()
            .any(|id| id == 475)
    );
    assert!(
        !w.resource::<ActiveSave>()
            .loaded_chest(&w.resource::<CurrentMap>().0, 5)
            .unwrap()
            .items()
            .any(|(_, id)| id == 475)
    );
    baa::leave(&mut w);
    cross(&mut w, "outd3.odm");
    w.resource_mut::<Party>().active = 0;
    let stable = ironfist::to_coach(&mut w);
    let home = coach(&mut w, stable, "oute3.odm");
    w = reload(w, copies);
    assert!(owns(&w, 475));
    let hall = ironfist::home(&mut w);
    assert_eq!(speak_at(&mut w, hall), 6);
    topic(&mut w, 6, 9);
    w = reload(w, copies);
    assert_eq!(speak(&mut w), 7);
    topic(&mut w, 7, 10);
    assert!(!owns(&w, 475));
    let vars = &w.resource::<WorldState>().game_vars;
    assert!(!vars.has_qbit(84));
    assert_eq!(vars.gold, before.gold + 5000 - outward - home);
    assert_eq!(vars.reputation, before.reputation + 50);
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(54));
        assert_eq!(c.experience, xp[i] + 10000);
    }
    w
}

#[test]
#[ignore = "uses the installed D01 chest, enemy sprites, combat and party data"]
fn goblinwatch_ambush_survives_combat_and_checkpoint() {
    use crate::mm6::game::{
        actors::{Actor, combat::ActorDead},
        events::scripting::spawn_pending_groups,
        player::Player,
    };
    let mut copies = Copies::default();
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    save.update_map(&MapName::try_from("d01.blv").unwrap());
    let mut w = start(save, assets);
    local(&mut w, 47);
    if !w.contains_resource::<chest::Open>() {
        local(&mut w, 47);
    }
    assert_eq!(w.resource::<chest::Open>().id, 7);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[19], 1);
    spawn_pending_groups(&mut w);
    local(&mut w, 47);
    spawn_pending_groups(&mut w);
    assert_eq!(w.query::<&Actor>().iter(&w).count(), 3);
    let (target, pos) = w
        .query::<(Entity, &actors::Origin, &Actor, &Transform)>()
        .iter(&w)
        .find(|(_, id, a, _)| **id == actors::Origin::Summoned(0, 0) && a.hostile)
        .map(|(e, _, _, tf)| (e, tf.translation))
        .unwrap();
    w.resource_mut::<UiState>().mode = UiMode::World;
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let feet = pos.y - w.get::<Actor>(target).unwrap().sprite_half_height;
    w.spawn((Player, Transform::from_xyz(pos.x, feet + eye, pos.z + 10.)));
    w.entity_mut(target).insert(GlobalTransform::from_translation(pos));
    fight::defeat_target(&mut w, target);
    let after = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    assert!(after.iter().zip(xp).any(|(new, old)| *new > old));
    w = reload(w, &mut copies);
    local(&mut w, 47);
    spawn_pending_groups(&mut w);
    assert_eq!(w.query::<&Actor>().iter(&w).count(), 3);
    let mut dead = w.query_filtered::<&actors::Origin, With<ActorDead>>();
    assert_eq!(dead.iter(&w).count(), 1);
    assert!(dead.iter(&w).any(|origin| *origin == actors::Origin::Summoned(0, 0)));
    assert_eq!(w.resource::<Party>().members.each_ref().map(|m| m.experience), after);
    // Search the restored body via the same system parameter as world clicks.
    let corpse = w.query_filtered::<Entity, With<ActorDead>>().single(&w).unwrap();
    fight::search(&mut w, corpse);
    let gold = w.resource::<WorldState>().game_vars.gold;
    let remaining = w.query::<&Actor>().iter(&w).count();
    w = reload(w, &mut copies);
    spawn_pending_groups(&mut w);
    assert_eq!(w.query::<&Actor>().iter(&w).count(), remaining);
    assert_eq!(w.resource::<WorldState>().game_vars.gold, gold);
    assert_eq!(w.resource::<Party>().members.each_ref().map(|m| m.experience), after);
}

#[test]
#[ignore = "uses the installed D01 teleport and trap timer"]
fn goblinwatch_teleport_and_trap_reset() {
    use crate::mm6::game::{events::scripting::trap_timer, player::Player};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    save.update_map(&MapName::try_from("d01.blv").unwrap());
    let mut w = start(save, assets);
    let player = w.spawn((Player, Transform::default())).id();
    local(&mut w, 31);
    assert!(!w.contains_resource::<LoadRequest>());
    let eye = w.resource::<PlayerSettings>().eye_height;
    assert_eq!(
        w.get::<Transform>(player).unwrap().translation,
        Vec3::new(9000., eye - 767., -1916.)
    );
    local(&mut w, 19);
    local(&mut w, 64);
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[13], 1);
    trap_timer(&mut w);
    w.run_system_once(process_events).unwrap();
    assert_eq!(w.resource::<WorldState>().game_vars.map_vars[13], 0);
}

#[test]
#[ignore = "uses the installed New Sorpigal map, EVT and campaign template"]
fn orchard_each_tree_rewards_once_across_reload() {
    let mut copies = Copies::default();
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    let initial = w.resource::<WorldState>().game_vars.food;
    local(&mut w, 111);
    local(&mut w, 111);
    assert_eq!(w.resource::<WorldState>().game_vars.food, initial + 1);
    w = reload(w, &mut copies);
    local(&mut w, 111);
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!(vars.food, initial + 1);
    assert_eq!(vars.map_vars[9], 1);
    local(&mut w, 112);
    assert_eq!(w.resource::<WorldState>().game_vars.food, initial + 2);
}

#[test]
#[ignore = "uses the installed D01 geometry"]
fn goblinwatch_wall_blocks_attacks_from_the_bend() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    save.update_map(&MapName::try_from("d01.blv").unwrap());
    let mut w = start(save, assets);
    inside::prepare(&mut w);
    let mut walls = w.resource_mut::<indoor::OccluderFaces>();
    let eye = Vec3::new(-1213., -352., -5726.);
    for bat in [
        Vec3::new(-900., -252., -5762.),
        Vec3::new(-869., -397., -5631.),
        Vec3::new(-863., -445., -5634.),
    ] {
        assert!(walls.blocked(eye, bat));
        assert!(walls.blocked(bat, eye));
    }
    let hall = eye - Vec3::X * 100.;
    assert!(!walls.blocked(hall, eye));
    assert!(!walls.blocked(eye, hall));
}
