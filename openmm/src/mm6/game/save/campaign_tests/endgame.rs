//! Keep one party from Quick Start through victory. Later map visits are
//! scripted. The party fights the Hive bosses with earned gear and training.
use super::pickups::{recover_loot, search_chest, search_crystal};
use super::*;
use crate::mm6::game::{events::chest, map::indoor::IndoorLight, ui::Ending};
use crate::mm6::screens::runtime::ScreenLayers;
use bevy::ecs::system::RunSystemOnce;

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
    search_chest(app.world_mut(), 40, 7, 502);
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
        let item = 550 + i as i32;
        search_crystal(app, id, item);
        reload(app);
        assert_eq!(
            app.world().resource::<WorldState>().game_vars.item_count(item),
            1,
            "{map} after reload"
        );
        // Repeat the script directly to check the one-time award guard.
        map_event(app, id);
        let v = &app.world().resource::<WorldState>().game_vars;
        assert!(v.has_qbit(191 + i as i32), "{map}");
        assert_eq!(v.item_count(item), 1, "{map}");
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
        search_chest(app.world_mut(), event, chest, item);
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
        let app = campaign_from_save(assets, save);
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
    super::training::train(&mut app);
    invest(&mut app);
    super::healing::prepare(&mut app);
    // Keep the ritual in hand through the Reactor check and consume it only on exit.
    assert_eq!(app.world().resource::<ActiveSave>().party.cursor_item(), Some(544));
    let mut app = hive::battle(app);
    assert_eq!(app.world().resource::<ActiveSave>().party.cursor_item(), Some(544));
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
    use crate::mm6::game::events::{casting, gear};
    use crate::mm6::screens::runtime::ScreenActions;
    use crate::mm6::{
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
    let mut house = app.world_mut().resource_mut::<HouseProfile>();
    assert_eq!(house.id, 170);
    assert_eq!(house.select_person(0), None);
    assert!(house.serving);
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
    use openmm_data::save::character::SaveCharacter;
    // Fixed SCI-FI cache records (local event, chest, item). Try rifles first.
    let mut caches = vec![
        (31, 2, 65),
        (37, 8, 65),
        (65, 9, 65),
        (68, 12, 65),
        (30, 1, 64),
        (33, 4, 64),
        (36, 7, 64),
        (69, 13, 64),
    ];
    let original = w.resource::<Party>().active;
    let mut weapons = [0; 4];
    for (member, weapon) in weapons.iter_mut().enumerate() {
        w.resource_mut::<Party>().active = member;
        let act = |w: &mut World, action| {
            w.write_message(gear::Command { member, action });
            w.run_system_once(gear::handle).unwrap();
            w.resource_mut::<Messages<gear::Command>>().clear();
        };
        if w.resource::<ActiveSave>().party.characters[member]
            .equipped(Slot::OffHand)
            .is_some()
        {
            act(w, gear::Action::PickUp(Location::Worn(Slot::OffHand)));
            act(w, gear::Action::Give(member));
            assert_eq!(w.resource::<ActiveSave>().party.cursor_item(), None);
        }
        let character = &w.resource::<ActiveSave>().party.characters[member];
        assert!(character.skills[7] > 0);
        let packed = |c: &SaveCharacter, id| {
            (0..SaveCharacter::PACK_CELLS).find_map(|cell| c.pack_item(cell).filter(|item| item.id == id))
        };
        // A randomized chest layout can leave a rifle in overflow. Check the
        // visible cells and simulate the pickup and swap on copies only.
        let index = w
            .resource_scope(|w, mut save: Mut<ActiveSave>| {
                let assets = w.resource::<GameAssets>();
                let map = &w.resource::<WorldState>().map.name;
                caches.iter().position(|&(_, chest_id, id)| {
                    let (chest, party) = save.chest(assets.assets(), map, chest_id).unwrap();
                    let Some((cell, _)) = chest.items().find(|&(_, item)| item == id) else {
                        return false;
                    };
                    let mut preview = party.characters[member].clone();
                    if chest.clone().take(assets.assets(), cell, &mut preview).is_none() {
                        return false;
                    }
                    let item = packed(&preview, id).unwrap();
                    let mut trial = party.clone();
                    trial.characters[member] = preview;
                    trial.pick_up(member, Location::Pack(item.cell)).unwrap();
                    let items = assets.data().items_table.as_ref().unwrap();
                    trial.wear_held(member, items, Some(Slot::MainHand)).is_ok()
                        // The old weapon has to go back into the same pack.
                        && (trial.cursor_item().is_none() || trial.store_cursor_item(assets.assets(), member))
                })
            })
            .unwrap_or_else(|| panic!("no available blaster fits member {member}"));
        let (event, chest_id, id) = caches.remove(index);
        w.resource_mut::<Messages<chest::Take>>().clear();
        search_chest(w, event, chest_id, id);
        let item = packed(&w.resource::<ActiveSave>().party.characters[member], id)
            .unwrap_or_else(|| panic!("member {member} failed to take {id} from chest {chest_id}"));
        act(w, gear::Action::PickUp(Location::Pack(item.cell)));
        act(w, gear::Action::Use(Some(Slot::MainHand)));
        act(w, gear::Action::Give(member));
        assert_eq!(w.resource::<ActiveSave>().party.cursor_item(), None);
        *weapon = id;
    }
    w.resource_mut::<Party>().active = original;
    reload(app);
    for (member, id) in weapons.into_iter().enumerate() {
        assert_eq!(
            app.world().resource::<ActiveSave>().party.characters[member].equipped(Slot::MainHand),
            Some(id)
        );
    }
    println!("Control Center weapons {weapons:?}");
}

/// Spend earned points through the same visible rows as the skill sheet.
pub(super) fn invest(app: &mut App) {
    use crate::mm6::game::events::skills;
    use openmm_data::assets::progression::advance_skill;
    let mut layers = ScreenLayers::default();
    let id = "chdetails_skills";
    layers.order.push(id.into());
    layers.screens.insert(
        id.into(),
        ron::from_str(include_str!("../../../../../assets/mm6/screens/chdetails_skills.ron")).unwrap(),
    );
    app.add_message::<skills::Command>();
    let w = app.world_mut();
    let previous = w.remove_resource::<ScreenLayers>().unwrap();
    w.insert_resource(layers);
    let original = w.resource::<Party>().active;
    let mut expected = Vec::new();
    for i in 0..4 {
        w.resource_mut::<Party>().active = i;
        let member = &w.resource::<Party>().members[i];
        let row = w
            .resource::<GameAssets>()
            .data()
            .text
            .learned_skills(&member.skills)
            .position(|(slot, _, _)| slot == 7)
            .expect("Blaster training");
        let mut state = (member.skills[7], member.skill_points);
        while let Ok(next) = advance_skill(state.0, state.1) {
            w.write_message(skills::Command::Raise(row));
            state = next;
        }
        w.run_system_once(skills::handle).unwrap();
        w.resource_mut::<Messages<skills::Command>>().clear();
        expected.push(state);
    }
    w.resource_mut::<Party>().active = original;
    w.insert_resource(previous);
    reload(app);
    for (i, state) in expected.iter().enumerate() {
        let c = &app.world().resource::<ActiveSave>().party.characters[i];
        assert_eq!((c.skills[7], c.skill_points), *state);
    }
    println!("Blaster ranks and unspent points {expected:?}");
}

/// Complete each movie at the UI boundary and exercise the real result bindings.
fn verify_result(app: &mut App) {
    use crate::mm6::screens::{PropertyRegistry, ending_tests::play_victory_movies};
    play_victory_movies(app);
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
