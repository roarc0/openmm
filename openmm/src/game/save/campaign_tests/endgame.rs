//! Keep one party from Quick Start through victory. Later map visits and
//! carrier deaths are scripted. The party fights both bosses at close range.
use super::super::{
    actors::{LiveActors, Origin},
    goblinwatch::take_from_chest,
};
use super::*;
use crate::game::{
    actors::{KillActorEvent, combat::monster_die_system, loot::Corpses},
    events::chest,
    map::indoor::{IndoorLight, monster_params},
    spawn::{SpawnCtx, actor::spawn_actor},
    ui::Ending,
};
use crate::screens::runtime::ScreenLayers;
use bevy::ecs::system::RunSystemOnce;
use openmm_data::{assets::Actors, blv::Blv, dlv::Dlv};

/// Spawn the installed DLV actors before and after the checkpoint, retaining
/// their original indices so the death and corpse-removal records match.
fn spawn_carriers(w: &mut World, roster: &Actors) -> Vec<Entity> {
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let mut commands = Commands::new(&mut queue, w);
    let mut ctx = SpawnCtx {
        actors: w
            .resource::<ActiveSave>()
            .actors_on(&w.resource::<WorldState>().map.name),
        game_assets: w.resource(),
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let bodies = roster
        .get_actors()
        .iter()
        .filter_map(|actor| {
            let params = monster_params(actor, Origin::Placed(actor.source_index));
            spawn_actor(&mut commands, &mut ctx, &params, None)
        })
        .collect();
    queue.apply(w);
    bodies
}

/// Dispatch lethal hits, reload the unsearched corpses, then search them
/// through the same inventory and map-removal path as world clicks.
pub(super) fn recover_loot(app: &mut App, carriers: &[(usize, u16)]) {
    let w = app.world_mut();
    let game = w.resource::<GameAssets>();
    let map = w.resource::<WorldState>().map.name.filename();
    let blv = Blv::load(game.assets(), &map).unwrap();
    let dlv = Dlv::new(game.assets(), &map, blv.door_count, blv.doors_data_size).unwrap();
    assert_eq!(dlv.actors.len(), carriers.len());
    for &(slot, item) in carriers {
        assert_eq!(dlv.actors[slot].carried_item, item);
        assert_eq!(w.resource::<WorldState>().game_vars.item_count(item.into()), 0);
    }
    let roster = Actors::from_raw_actors(game.assets(), &map, &dlv.actors, None, game.data()).unwrap();
    let targets = spawn_carriers(w, &roster);
    assert_eq!(targets.len(), carriers.len());
    w.init_resource::<Messages<KillActorEvent>>();
    for &target in &targets {
        w.write_message(KillActorEvent(target));
    }
    w.run_system_once(monster_die_system).unwrap();
    w.run_system_once(
        |mut save: ResMut<ActiveSave>, world: Res<WorldState>, actors: LiveActors| {
            save.session.actors.record(&world.map.name, &actors);
        },
    )
    .unwrap();
    for target in targets {
        w.despawn(target);
    }
    reload(app);
    let w = app.world_mut();
    let bodies = spawn_carriers(w, &roster);
    assert_eq!(bodies.len(), carriers.len());
    w.run_system_once(
        move |mut corpses: Corpses,
              mut commands: Commands,
              assets: Res<GameAssets>,
              mut save: ResMut<ActiveSave>,
              mut world: ResMut<WorldState>,
              party: Res<Party>| {
            for &body in &bodies {
                corpses
                    .search(body, &mut commands, &assets, &mut save, &mut world, &party)
                    .unwrap();
            }
        },
    )
    .unwrap();
    reload(app);
    assert!(spawn_carriers(app.world_mut(), &roster).is_empty());
    for &(_, item) in carriers {
        assert_eq!(
            app.world().resource::<WorldState>().game_vars.item_count(item.into()),
            1
        );
    }
}

fn recover_evidence(app: &mut App) {
    visit(app, "outc2.odm");
    topic(app, 304, 380, 133, 380);
    topic(app, 4, 101, 177, 102);
    visit(app, "t7.blv");
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(485), 1);
    // With no keys the seal summons defenders only on the first attempt.
    app.world_mut().remove_resource::<chest::Open>();
    for _ in 0..2 {
        map_event(app, 40);
        assert!(!app.world().contains_resource::<chest::Open>());
        let vars = &app.world().resource::<WorldState>().game_vars;
        let summons = &vars.summons["t7.blv"];
        assert_eq!(summons.len(), 2);
        assert!(summons.iter().all(|group| group.count == 2));
        assert!(!vars.has_qbit(190));
    }
    // A second use after a trap skips T7 step 1's party selector.
    // Keep both keys together on the active member.
    app.world_mut().resource_mut::<Party>().active = 3;
    recover_loot(app, &[(0, 567), (1, 492)]);
    take_from_chest(app.world_mut(), 40, 7, 502);
    visit(app, "outd3.odm");
    let v = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((v.item_count(567), v.item_count(492), v.item_count(502)), (0, 0, 1));
    assert!(v.has_qbit(190));
    topic(app, 4, 102, 178, 102);
    visit(app, "outc2.odm");
    council::check_exposure(app, true);
}

fn restore_oracle(app: &mut App) {
    visit(app, "oracle.blv");
    choose(app, 8, 73, 88);
    choose(app, 8, 74, 89);
    let initial = app.world().resource::<Party>().members.each_ref().map(|m| m.experience);
    for (i, (map, id)) in [("t6.blv", 32), ("cd1.blv", 59), ("cd2.blv", 57), ("cd3.blv", 62)]
        .into_iter()
        .enumerate()
    {
        visit(app, map);
        map_event(app, id);
        reload(app);
        map_event(app, id);
        let v = &app.world().resource::<WorldState>().game_vars;
        assert!(v.has_qbit(191 + i as i32), "{map}");
        assert_eq!(v.item_count(550 + i as i32), 1, "{map}");
    }
    visit(app, "oracle.blv");
    for slot in 52..=66 {
        app.world_mut()
            .spawn((IndoorLight { slot, intensity: 1. }, PointLight::default()));
    }
    map_event(app, 14);
    for socket in [5, 15, 16, 17] {
        map_event(app, socket);
        reload(app);
    }
    let v = &app.world().resource::<WorldState>().game_vars;
    for i in 0..4 {
        assert!(v.has_qbit(100 + i) && v.has_qbit(280 + i));
        assert!(!v.has_qbit(191 + i));
        assert_eq!(v.item_count(550 + i), 0);
    }
    topic(app, 8, 76, 90, 76);

    visit(app, "pyramid.blv");
    map_event(app, 41);
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(195));
    // The pyramid's first two chests each hold the key to the next.
    for (event, chest, item) in [(45, 5, 576), (43, 3, 577), (41, 1, 456)] {
        take_from_chest(app.world_mut(), event, chest, item);
        reload(app);
    }
    let v = &app.world().resource::<WorldState>().game_vars;
    assert!(v.has_qbit(195));
    assert_eq!((v.item_count(576), v.item_count(577), v.item_count(456)), (0, 0, 1));
    visit(app, "oracle.blv");
    topic(app, 8, 76, 91, 77);
    topic(app, 8, 77, 92, 77);
    reload(app);
    let v = &app.world().resource::<WorldState>().game_vars;
    assert!(!v.has_qbit(195) && v.has_qbit(235));
    assert_eq!(v.item_count(456), 0);
    assert_eq!(
        app.world().resource::<Party>().members.each_ref().map(|m| m.experience),
        initial.map(|xp| xp + 900_000)
    );
}

fn obtain_ritual(app: &mut App) {
    visit(app, "outd3.odm");
    map_event(app, 231);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(446), 0);
    choose(app, 13, 26, 34);
    choose(app, 13, 27, 35);
    map_event(app, 231);
    reload(app);
    map_event(app, 231);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(446), 1);
    choose(app, 13, 27, 36);
    reload(app);
    let v = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((v.item_count(446), v.item_count(461)), (0, 1));
    assert!(v.has_qbit(197));
    choose(app, 12, 30, 39);
    reload(app);
    let v = &app.world().resource::<WorldState>().game_vars;
    assert!(v.has_qbit(177) && v.has_qbit(198) && !v.has_qbit(197) && !v.has_qbit(235));
    assert_eq!(v.item_count(544), 1);
}

#[test]
#[ignore = "uses the installed MM6 campaign data, dungeon archives and NPC scripts"]
fn quick_start_to_victory() {
    super::super::goblinwatch::with_returned_party(|save| {
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let app = start_in_new_sorpigal(assets, save);
        assert_eq!(app.world().resource::<WorldState>().map.name.filename(), "oute3.odm");
        finish_campaign(app);
    });
}

fn finish_campaign(mut app: App) {
    app.init_resource::<ScreenLayers>().add_message::<chest::Take>();
    for c in &app.world().resource::<ActiveSave>().party.characters {
        assert!((2..=7).all(|award| !c.has_award(award)));
    }
    topic(&mut app, 1, 1, 1, 2);
    reload(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(505), 1);
    visit(&mut app, "outd3.odm");
    topic(&mut app, 4, 9, 12, 10);
    reload(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(505), 0);
    awards::earn(&mut app);
    recover_evidence(&mut app);
    restore_oracle(&mut app);
    ancient_weapons(&mut app);
    obtain_ritual(&mut app);
    let mut app = hive::battle(app);
    map_event(&mut app, 60);
    assert_eq!(
        app.world().resource::<UiState>().mode,
        UiMode::Ending(Ending::start(true))
    );
    reload(&mut app);
    let v = &app.world().resource::<WorldState>().game_vars;
    assert!([167, 168, 177, 180, 202, 237].into_iter().all(|bit| v.has_qbit(bit)));
    assert_eq!(v.item_count(544), 0);
    assert!(!v.has_qbit(198));
    for c in &app.world().resource::<ActiveSave>().party.characters {
        assert!(
            [2, 3, 4, 5, 6, 7, 32, 33, 34, 36, 54, 58]
                .into_iter()
                .all(|award| c.has_award(award))
        );
    }

    verify_result(&mut app);
    println!(
        "Victory after {} checkpoint reloads",
        app.world().resource::<Checkpoints>().0.len()
    );
}

fn ancient_weapons(app: &mut App) {
    use crate::game::events::{casting, gear};
    use crate::screens::runtime::ScreenActions;
    use crate::{
        game::{
            events::houses::{self, HouseAction},
            ui::HouseProfile,
        },
        prepare::loading::LoadRequest,
    };
    use openmm_data::save::inventory::equipment::{Location, Slot};
    let source = app.world().resource::<WorldState>().map.name.clone();
    assert_eq!(source.filename(), "oracle.blv");
    app.world_mut().remove_resource::<NpcProfile>();
    map_event(app, 3);
    assert_eq!(app.world().resource::<HouseProfile>().id, 170);
    app.add_message::<HouseAction>();
    let w = app.world_mut();
    w.write_message(HouseAction::Choose(0));
    w.run_system_once(houses::handle).unwrap();
    w.run_system_once(process_events).unwrap();
    let destination = w.remove_resource::<LoadRequest>().expect("Oracle exit").map_name;
    assert_eq!(destination.filename(), "sci-fi.blv");
    assert_eq!(
        w.resource::<ActiveSave>().spawn_position,
        Vec3::new(-9280., 196., -4160.)
    );
    w.resource_mut::<WorldState>()
        .game_vars
        .cross_map(&source, &destination);
    arrive(app, &destination.filename());
    map_event(app, 61);
    reload(app);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(276));
    app.add_message::<gear::Command>()
        .add_message::<casting::Command>()
        .add_message::<ScreenActions>();
    let w = app.world_mut();
    let member = 3;
    w.resource_mut::<Party>().active = member;
    take_from_chest(w, 31, 2, 64);
    let character = &w.resource::<ActiveSave>().party.characters[member];
    assert!(character.skills[7] > 0);
    let cell = (0..openmm_data::save::character::SaveCharacter::PACK_CELLS)
        .find(|&cell| character.pack_item(cell).is_some_and(|item| item.id == 64))
        .unwrap();
    w.write_message(gear::Command {
        member,
        from: Location::Pack(cell),
        id: 64,
        destination: gear::Destination::Use(Some(Slot::MainHand)),
    });
    w.run_system_once(gear::handle).unwrap();
    reload(app);
    assert_eq!(
        app.world().resource::<ActiveSave>().party.characters[member].equipped(Slot::MainHand),
        Some(64)
    );
}

/// Complete each movie at the UI boundary and exercise the real result bindings.
fn verify_result(app: &mut App) {
    use crate::{
        game::ui::overlay::OverlayPlugin,
        screens::{PropertyRegistry, runtime::ScreenActions},
    };
    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<GameState>()
        .init_resource::<PropertyRegistry>()
        .add_message::<ScreenActions>()
        .add_plugins(OverlayPlugin);
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Game);
    for expected in [
        Ending::start(true),
        Ending::Dome,
        Ending::FinalSequence,
        Ending::Victory,
    ] {
        app.update();
        assert_eq!(app.world().resource::<UiState>().mode, UiMode::Ending(expected));
        let shown = format!(r#"ShowScreen("{}")"#, expected.screen());
        assert!(
            app.world_mut()
                .resource_mut::<Messages<ScreenActions>>()
                .drain()
                .any(|batch| batch.actions.contains(&shown)),
            "{shown}"
        );
        if let Some(next) = expected.next() {
            app.world_mut().resource_mut::<UiState>().mode = UiMode::Ending(next);
        }
    }
    let registry = app.world().resource::<PropertyRegistry>();
    for (i, member) in app.world().resource::<Party>().members.iter().enumerate() {
        assert!(
            registry
                .resolve(&format!("ending.member_{i}"))
                .unwrap()
                .contains(&member.name)
        );
    }
    for field in ["ending.title", "ending.story_0", "ending.elapsed", "ending.score"] {
        assert!(!registry.resolve(field).unwrap().is_empty(), "{field}");
    }
}
