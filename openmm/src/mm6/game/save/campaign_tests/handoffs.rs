//! Exercise the installed hand-in scripts after placing the quest item in
//! a non-active backpack. Acquisition from the dungeon is a separate step.
use super::*;

fn visible(app: &App, id: i32) -> Vec<u16> {
    let w = app.world();
    let mut profile = NpcProfile { id, ..default() };
    profile.refresh_topics(w.resource(), w.resource(), &w.resource::<WorldState>().game_vars);
    profile.topics.into_iter().map(|(topic, _)| topic).collect()
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn candelabra_removal_survives_reload_without_replacing_the_letter_topic() {
    let mut app = campaign();
    choose(&mut app, 1, 296, 305);
    reload(&mut app);
    assert_eq!(visible(&app, 1), [1, 297]);
    choose(&mut app, 1, 297, 306);
    let w = app.world();
    let vars = &w.resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(126));
    assert_eq!((vars.gold, vars.reputation), (200, 0));
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);

    supply(&mut app, 449);
    choose(&mut app, 1, 297, 307);
    assert_eq!(visible(&app, 1), [1]);
    reload(&mut app);
    assert_eq!(visible(&app, 1), [1]);
    let w = app.world();
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!(vars.npc_topics[&(1, 1)], 0);
    assert!(!vars.has_qbit(126));
    assert_eq!((vars.item_count(449), vars.gold, vars.reputation), (0, 1200, -200));
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(39));
        assert_eq!(c.experience, xp[i] + 2000);
    }

    topic(&mut app, 1, 1, 1, 2);
    reload(&mut app);
    assert_eq!(visible(&app, 1), [2]);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 2200);
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn harp_delivery_leaves_the_flute_and_unrelated_topic_in_place() {
    let mut app = campaign();
    topic(&mut app, 77, 303, 314, 304);
    topic(&mut app, 77, 304, 315, 304);
    supply(&mut app, 478);
    topic(&mut app, 77, 304, 317, 304);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(128));
    assert_eq!(vars.gold, 200);

    supply(&mut app, 479);
    choose(&mut app, 77, 304, 316);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.item_count(478), vars.item_count(479)), (1, 0));
    assert_eq!((vars.gold, vars.reputation), (5200, 50));
    assert!(!vars.has_qbit(128));
    assert_eq!(visible(&app, 77), [388]);
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(40))
    );
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn silver_helm_redirects_another_resident_after_payment() {
    let mut app = campaign();
    topic(&mut app, 37, 292, 300, 293);
    topic(&mut app, 37, 293, 301, 293);
    topic(&mut app, 46, 294, 303, 294);
    supply(&mut app, 503);
    choose(&mut app, 37, 293, 302);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.reputation, vars.item_count(503)), (3200, 50, 0));
    assert!(!vars.has_qbit(125));
    assert!(visible(&app, 37).is_empty());
    topic(&mut app, 46, 295, 304, 295);
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn snergle_axe_is_retained_and_the_unlock_bit_persists() {
    let mut app = campaign();
    topic(&mut app, 32, 290, 297, 291);
    topic(&mut app, 32, 291, 298, 291);
    supply(&mut app, 498);
    choose(&mut app, 32, 291, 299);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.item_count(498), vars.reputation), (1, 100));
    assert!(!vars.has_qbit(124));
    assert!(vars.has_qbit(27));
    assert_eq!(vars.npc_topics[&(32, 0)], 207);
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(37))
    );
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn ethric_and_spider_queen_handins_clear_only_their_own_topics() {
    let mut app = campaign();
    topic(&mut app, 171, 305, 318, 306);
    topic(&mut app, 207, 308, 321, 309);
    topic(&mut app, 171, 306, 319, 306);
    topic(&mut app, 207, 309, 322, 309);
    let xp = app.world().resource::<Party>().members.each_ref().map(|m| m.experience);

    supply(&mut app, 464);
    choose(&mut app, 171, 306, 320);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.item_count(464)), (7700, 0));
    assert!(!vars.has_qbit(129));
    assert!(vars.has_qbit(130));
    assert_eq!(vars.npc_locations[&171], 0);
    assert!(visible(&app, 171).is_empty());

    supply(&mut app, 481);
    choose(&mut app, 207, 309, 323);
    reload(&mut app);
    let w = app.world();
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.item_count(481)), (8700, 0));
    assert!(!vars.has_qbit(130));
    assert_eq!(visible(&app, 207), [381]);
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(41) && c.has_award(42));
        assert_eq!(c.experience, xp[i] + 18000);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn kilburn_shield_can_complete_council_admission_only_after_exposure() {
    for exposed in [false, true] {
        let mut app = campaign();
        topic(&mut app, 4, 9, 12, 10);
        topic(&mut app, 4, 10, 13, 11);
        topic(&mut app, 4, 11, 14, 11);
        let w = app.world_mut();
        let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
        assert!(w.resource::<WorldState>().game_vars.has_qbit(86));
        w.resource_mut::<WorldState>().game_vars.set_qbit(182);
        // Place the five other council awards and vary the exposure prerequisite.
        let mut save = w.resource_mut::<ActiveSave>();
        for award in 3..=7 {
            save.party.characters[usize::from(award % 4)].update_award(award, true);
        }
        if exposed {
            save.party.characters[0].update_award(32, true);
        }
        supply(&mut app, 499);
        topic(&mut app, 4, 11, 16, 12);
        reload(&mut app);
        let w = app.world();
        let vars = &w.resource::<WorldState>().game_vars;
        assert_eq!((vars.item_count(499), vars.gold, vars.reputation), (0, 10200, 200));
        assert!(!vars.has_qbit(86) && !vars.has_qbit(182));
        assert_eq!(vars.has_qbit(167), exposed);
        for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
            assert!(c.has_award(2));
            assert_eq!(c.experience, xp[i] + 40000);
        }
        topic(&mut app, 4, 12, if exposed { 18 } else { 17 }, 12);
        assert_eq!(visible(&app, 4), [12, 13]);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn ankh_delivery_pays_once_whether_stone_or_fleise_receives_it() {
    for direct_to_stone in [false, true] {
        let mut app = campaign();
        choose(&mut app, 294, 300, 311);
        reload(&mut app);
        choose(&mut app, 14, 362, 402);
        choose(&mut app, 16, 363, 403);
        let xp = app.world().resource::<Party>().members.each_ref().map(|m| m.experience);

        supply(&mut app, 448);
        if direct_to_stone {
            choose(&mut app, 16, 363, 390);
        } else {
            choose(&mut app, 14, 362, 389);
            reload(&mut app);
            assert_eq!(visible(&app, 14), [79, 82]);
            assert_eq!(visible(&app, 16), [32, 35, 364]);
            let vars = &app.world().resource::<WorldState>().game_vars;
            assert_eq!((vars.item_count(448), vars.gold), (0, 200));
            choose(&mut app, 16, 364, 391);
        }
        reload(&mut app);
        assert_eq!(visible(&app, 14), [79, 82]);
        assert_eq!(visible(&app, 16), [32, 35]);
        let w = app.world();
        let vars = &w.resource::<WorldState>().game_vars;
        assert_eq!((vars.item_count(448), vars.gold), (0, 5200));
        assert_eq!(
            w.resource::<Party>().members.each_ref().map(|m| m.experience),
            xp.map(|n| n + 10000)
        );
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and native party archive"]
fn buford_accepts_native_cursor_proof_once_across_reload() {
    let mut app = campaign();
    topic(&mut app, 207, 308, 321, 309);
    // Model an imported MM6 archive with proof held outside the backpacks.
    let mut bytes = app.world().resource::<ActiveSave>().party.to_bytes();
    bytes[0x5bac..0x5bc8].fill(0x55);
    bytes[0x5bac..0x5bb0].copy_from_slice(&481u32.to_le_bytes());
    app.world_mut().resource_mut::<ActiveSave>().party = openmm_data::save::SaveParty::parse(&bytes);
    reload(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(481), 1);
    let gold = app.world().resource::<WorldState>().game_vars.gold;
    choose(&mut app, 207, 309, 323);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!(vars.item_count(481), 0);
    assert_eq!(vars.gold, gold + 1000);
    assert!(!vars.has_qbit(130));
    assert_eq!(visible(&app, 207), [381]);
    let saved = app.world().resource::<ActiveSave>().party.to_bytes();
    assert_eq!(&saved[0x5bac..0x5bc5], &[0; 25]);
    assert_eq!(&saved[0x5bc5..0x5bc8], &[0x55; 3]);
}
