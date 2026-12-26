//! Oracle socket scripts, dialogue and Control Cube hand-in across native checkpoints.
use super::*;
use crate::game::map::indoor::IndoorLight;
use openmm_data::{blv::Blv, utils::MapName};

fn visit(app: &mut App, filename: &str) {
    let destination = MapName::try_from(filename).unwrap();
    let world = &mut *app.world_mut().resource_mut::<WorldState>();
    world.game_vars.cross_map(&world.map.name, &destination);
    world.map.name = destination;
    reload(app);
    app.world_mut().resource_scope(|w, assets: Mut<GameAssets>| {
        load_map_events(&mut w.commands(), &assets, filename.split_once('.').unwrap().0);
    });
    app.world_mut().flush();
}

fn use_panel(app: &mut App, id: u16) {
    let mut queue = EventQueue::default();
    queue.push_all(id, app.world().resource::<MapEvents>().evt.as_ref().unwrap());
    app.insert_resource(queue);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
}

#[test]
#[ignore = "uses the installed Oracle BLV, EVT, NPC and inventory data"]
fn oracle_crystals_and_cube_reward_survive_reordering_and_reload() {
    // Socket order and crystal order are independent. Events 5, 15, 16 and
    // 17 test the same four item IDs and set distinct placement bits.
    let sockets = [5, 15, 16, 17];
    for (order, crystals) in [([0, 1, 2, 3], [1, 2, 3, 0]), ([3, 0, 2, 1], [0, 3, 1, 2])] {
        let mut app = campaign();
        visit(&mut app, "oracle.blv");
        let map = Blv::load(app.world().resource::<GameAssets>().assets(), "oracle.blv").unwrap();
        for slot in 52..=66 {
            assert!(slot < map.lights.len());
            app.world_mut()
                .spawn((IndoorLight { slot, intensity: 1. }, PointLight::default()));
        }
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!(vars.npc_locations[&8], 170);
        let key = app.world().resource::<WorldState>().map.name.to_string();
        let initial = app.world().resource::<Party>().members.each_ref().map(|m| m.experience);
        choose(&mut app, 8, 73, 88);
        choose(&mut app, 8, 74, 89);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert!((162..=165).all(|id| vars.has_qbit(id)));
        for (i, socket) in order.into_iter().enumerate() {
            let crystal = crystals[i];
            let item = 550 + crystal as u16;
            app.world_mut()
                .resource_mut::<WorldState>()
                .game_vars
                .set_qbit(191 + crystal);
            supply(&mut app, item);
            if i == 0 {
                use_panel(&mut app, sockets[socket]);
                assert_eq!(
                    app.world().resource::<WorldState>().game_vars.item_count(item.into()),
                    1
                );
                use_panel(&mut app, 14);
            } else {
                // A filled panel must not consume the next crystal.
                use_panel(&mut app, sockets[order[i - 1]]);
                assert_eq!(
                    app.world().resource::<WorldState>().game_vars.item_count(item.into()),
                    1
                );
            }
            use_panel(&mut app, sockets[socket]);
            if i == 1 {
                visit(&mut app, "outc2.odm");
                visit(&mut app, "oracle.blv");
            } else {
                reload(&mut app);
            }
            let w = app.world();
            let vars = &w.resource::<WorldState>().game_vars;
            assert_eq!(vars.map_vars[6], 1);
            assert_eq!(vars.item_count(item.into()), 0);
            assert!(vars.has_qbit(100 + crystal));
            assert!(!vars.has_qbit(191 + crystal));
            assert!((52..=62).all(|id| vars.indoor_lights[&key][&id]));
            for &placed in &order[..=i] {
                assert!(vars.has_qbit(280 + placed as i32));
                assert!(vars.indoor_lights[&key][&(63 + placed)]);
                assert!(vars.decorations[&key].contains_key(&(4 - placed)));
            }
            assert_eq!(
                w.resource::<Party>().members.each_ref().map(|m| m.experience),
                initial.map(|xp| xp + 100_000 * (i as i64 + 1))
            );
            let topics = (vars.npc_topics[&(8, 0)], vars.npc_topics[&(8, 1)]);
            assert_eq!(topics, if i == 3 { (76, 0) } else { (73, 74) });
        }
        topic(&mut app, 8, 76, 90, 76);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert!((162..=165).all(|id| !vars.has_qbit(id)));
        assert!(vars.has_qbit(166));
        topic(&mut app, 8, 76, 90, 76);
        app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(195);
        supply(&mut app, 456);
        topic(&mut app, 8, 76, 91, 77);
        reload(&mut app);
        topic(&mut app, 8, 77, 92, 77);
        reload(&mut app);
        choose(&mut app, 8, 78, 93);
        let w = app.world();
        let vars = &w.resource::<WorldState>().game_vars;
        assert!(!vars.has_qbit(166) && !vars.has_qbit(195));
        assert_eq!(vars.item_count(456), 0);
        assert!(vars.has_qbit(235) && vars.has_qbit(169));
        assert_eq!(vars.npc_topics[&(13, 1)], 26);
        assert!(w.resource::<NpcProfile>().topics.iter().all(|(id, _)| *id != 76));
        for (c, xp) in w.resource::<ActiveSave>().party.characters.iter().zip(initial) {
            assert!(c.has_award(33) && c.has_award(34));
            assert_eq!(c.experience, xp + 900_000);
        }
    }
}
