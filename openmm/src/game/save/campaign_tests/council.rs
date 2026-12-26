//! Exercise the Council with actual GLOBAL.EVT choices and fresh checkpoint loads.
use super::*;

fn supply_evidence(app: &mut App) {
    // The party found the evidence in T7. Keep it outside the active pack.
    app.world_mut().resource_scope(|w, mut save: Mut<ActiveSave>| {
        assert!(save.party.characters[3].receive_item(w.resource::<GameAssets>().assets(), 502));
    });
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(190);
    reload(app);
}

fn check_exposure(app: &mut App, admitted: bool) {
    let before = app.world().resource::<WorldState>().game_vars.reputation;
    topic(app, 304, 380, 134, 380);
    reload(app);
    let w = app.world();
    let vars = &w.resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(168));
    assert_eq!(vars.has_qbit(167), admitted);
    assert!([190, 200, 201].iter().all(|&id| !vars.has_qbit(id)));
    assert_eq!(vars.item_count(502), 0);
    assert_eq!(vars.reputation, before + 200);
    assert_eq!(vars.npc_locations[&304], 0);
    assert_eq!(vars.npc_topics[&(4, 0)], 103);
    assert!(
        w.resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(32))
    );
    topic(app, 4, 103, 18, 103);
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn silvertongue_investigation_recovers_one_cloak_and_persists_exposure() {
    let mut app = campaign();
    topic(&mut app, 304, 380, 132, 380);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!(vars.npc_topics[&(4, 0)], 9);
    assert_eq!(vars.npc_locations[&304], 165);
    assert!(!vars.has_qbit(168));

    // Only one member has the initial council award.
    app.world_mut().resource_mut::<ActiveSave>().party.characters[2].update_award(2, true);
    topic(&mut app, 304, 380, 133, 380);
    reload(&mut app);
    topic(&mut app, 4, 101, 177, 102);
    reload(&mut app);
    topic(&mut app, 4, 102, 179, 102);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(200));
    assert_eq!(vars.item_count(485), 1);

    let mut save = app.world_mut().resource_mut::<ActiveSave>();
    assert!(save.party.characters.iter_mut().any(|c| c.surrender(485)));
    reload(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(485), 0);
    topic(&mut app, 4, 102, 179, 102);
    supply_evidence(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(485), 1);
    topic(&mut app, 4, 102, 178, 102);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!(vars.item_count(502), 1);
    assert!(!vars.has_qbit(200));
    assert!(vars.has_qbit(201));
    check_exposure(&mut app, false);
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn council_admission_requires_each_of_the_six_awards_after_exposure() {
    for missing in (2..=7).map(Some).chain([None]) {
        let mut app = campaign();
        // MM6.exe 0x43D083–0x43D0BE scans the party anew for each comparison.
        // 0x440118–0x44013C tests the individual award bit at character +0x7F.
        let mut save = app.world_mut().resource_mut::<ActiveSave>();
        for award in 2..=7 {
            if Some(award) != missing {
                save.party.characters[usize::from(award % 4)].update_award(award, true);
            }
        }
        // Go directly to the council without presenting the proof to Humphrey.
        app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(200);
        supply_evidence(&mut app);
        check_exposure(&mut app, missing.is_none());
    }
}

fn advice(app: &mut App, message: u16, note: i32) {
    choose(app, 9, 46, message);
    reload(app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    for id in 108..=116 {
        assert_eq!(vars.has_autonote(id), id >= note, "G46 message {message}, note {id}");
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn seer_advice_tracks_letter_council_and_oracle_across_reloads() {
    let mut app = campaign();
    advice(&mut app, 435, 116);
    topic(&mut app, 1, 1, 1, 2);
    advice(&mut app, 427, 115);
    topic(&mut app, 4, 9, 12, 10);

    // G46 step 11 tests the base level (+0x32 at 0x4400FB) of any member.
    app.world_mut().resource_mut::<Party>().members[3].level = 24;
    advice(&mut app, 428, 114);
    app.world_mut().resource_mut::<Party>().members[3].level = 25;
    reload(&mut app);
    advice(&mut app, 430, 113);
    for award in 2..=7 {
        app.world_mut().resource_mut::<ActiveSave>().party.characters[1].update_award(award, true);
    }
    advice(&mut app, 432, 112);
    supply_evidence(&mut app);
    check_exposure(&mut app, true);
    advice(&mut app, 433, 111);

    app.world_mut().resource_mut::<ActiveSave>().party.characters[2].update_award(33, true);
    // Without weapon 64 the script exits at step 48 without adding a note.
    let mut queue = EventQueue::default();
    queue.select_topic(46, app.world().resource::<MapEvents>().global.as_ref().unwrap());
    app.insert_resource(queue);
    app.update();
    reload(&mut app);
    assert!(!app.world().resource::<WorldState>().game_vars.has_autonote(110));

    for (slot, item, message, note) in [(1, 64, 434, 110), (2, 65, 437, 109), (3, 544, 438, 108)] {
        app.world_mut().resource_scope(|w, mut save: Mut<ActiveSave>| {
            assert!(save.party.characters[slot].receive_item(w.resource::<GameAssets>().assets(), item));
        });
        advice(&mut app, message, note);
    }
    app.world_mut().resource_mut::<ActiveSave>().party.characters[1].update_award(36, true);
    choose(&mut app, 9, 46, 439);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!((108..=116).all(|id| vars.has_autonote(id)));
}
