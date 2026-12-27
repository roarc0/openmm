//! Keep one party across the late campaign. Map travel and boss defeat are
//! injected at the event boundary. The installed scripts own quest progress.
use super::super::goblinwatch::take_from_chest;
use super::*;
use crate::game::{
    events::{chest, hive::Boss},
    map::indoor::IndoorLight,
    ui::Ending,
};
use crate::screens::runtime::ScreenLayers;

fn recover_evidence(app: &mut App) {
    // Start after the six council quests, with both Superior Temple keys.
    for award in 2..=7 {
        app.world_mut().resource_mut::<ActiveSave>().party.characters[0].update_award(award, true);
    }
    supply(app, 567);
    supply(app, 492);
    topic(app, 304, 380, 133, 380);
    topic(app, 4, 101, 177, 102);
    visit(app, "t7.blv");
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(485), 1);
    // Reopening after a trap skips the party selector at T7 step 1.
    app.world_mut().resource_mut::<Party>().active = 3;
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
fn council_to_hive_keeps_one_party_across_dungeon_and_story_events() {
    let mut app = campaign();
    app.init_resource::<ScreenLayers>().add_message::<chest::Take>();
    recover_evidence(&mut app);
    restore_oracle(&mut app);
    obtain_ritual(&mut app);
    let mut app = hive::enter(app);
    for boss in [Boss::Reactor, Boss::Queen] {
        hive::kill(&mut app, boss);
        reload(&mut app);
    }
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
        assert!([32, 33, 34, 36].into_iter().all(|award| c.has_award(award)));
    }
}
