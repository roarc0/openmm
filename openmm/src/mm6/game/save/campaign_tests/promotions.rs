//! Exercise promotion objectives with the installed scripts. Spawn-only
//! proof items are supplied separately from map and dialogue event checks.
use super::*;
use crate::mm6::game::{player::party::class::Class, ui::npc_dialogue::hire};
use openmm_data::evt::GameEvent;

fn hire_builder(app: &mut App, id: i32) {
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.world_mut()
        .resource_mut::<EventQueue>()
        .push_single(GameEvent::SpeakNPC { npc_id: id });
    app.update();
    for _ in 0..2 {
        app.world_mut().write_message(hire::Command::Join);
        app.update();
    }
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .npcs
            .iter()
            .any(|n| n.id == id && n.hired)
    );
}

struct Lineup {
    eligible: [bool; 4],
    other: Class,
}

impl Lineup {
    fn verify(&self, app: &mut App, class: u8, award: u16, xp: i64, open_quest: i32) {
        let maxima = app
            .world()
            .resource::<Party>()
            .members
            .each_ref()
            .map(|m| (m.max_hp, m.max_sp));
        reload(app);
        let party = app.world().resource::<Party>();
        let save = app.world().resource::<ActiveSave>();
        assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(open_quest));
        for (i, c) in save.party.characters.iter().enumerate() {
            let eligible = self.eligible[i];
            let expected = if eligible { class } else { self.other.id() };
            assert_eq!(c.class, expected, "class {class} slot {i}");
            assert_eq!(party.members[i].class.id(), expected);
            assert_eq!(c.has_award(award), eligible, "award {award} slot {i}");
            assert_eq!(c.has_award(award + 1), !eligible);
            assert_eq!(c.experience, xp);
            assert_eq!(party.members[i].experience, xp);
            assert_eq!(maxima[i], (party.members[i].max_hp, party.members[i].max_sp));
        }
    }
}

fn parties(base: Class) -> impl Iterator<Item = (Lineup, App)> {
    let other = if base == Class::Knight(0) {
        Class::Cleric(0)
    } else {
        Class::Knight(0)
    };
    // Mixed parties put both candidates outside the active slot.
    [[false, true, false, true], [true; 4], [false; 4]]
        .into_iter()
        .map(move |eligible| {
            let mut app = campaign();
            for (i, member) in app.world_mut().resource_mut::<Party>().members.iter_mut().enumerate() {
                member.class = if eligible[i] { base } else { other };
                member.experience = 0;
            }
            reload(&mut app);
            (Lineup { eligible, other }, app)
        })
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn knight_promotions_follow_the_second_npc_and_consume_proof() {
    for (lineup, mut app) in parties(Class::Knight(0)) {
        choose(&mut app, 6, 65, if lineup.eligible.contains(&true) { 79 } else { 80 });
        reload(&mut app);
        choose(&mut app, 6, 68, 83);
        choose(&mut app, 7, 66, 81);
        reload(&mut app);
        choose(&mut app, 6, 69, 84);
        lineup.verify(&mut app, 1, 16, 15000, 114);
        choose(&mut app, 6, 70, 85);
        choose(&mut app, 6, 71, 86);
        supply(&mut app, 508);
        choose(&mut app, 6, 71, 87);
        lineup.verify(&mut app, 2, 18, 55000, 115);
        assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(508), 0);
        choose(&mut app, 6, 72, 120);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn cleric_promotions_distinguish_relic_from_restored_temple() {
    for (lineup, mut app) in parties(Class::Cleric(0)) {
        choose(&mut app, 16, 35, 46);
        choose(&mut app, 16, 36, 47);
        app.add_message::<hire::Command>()
            .add_systems(Update, hire::handle.after(process_events));
        visit(&mut app, "outc2.odm");
        hire_builder(&mut app, 274); // Ral, Carpenter
        map_event(&mut app, 19);
        assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(106));
        hire_builder(&mut app, 284); // George Almond, Stone Cutter
        reload(&mut app);
        map_event(&mut app, 19);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert!(vars.has_qbit(106));
        assert_eq!(vars.npcs_in_party, 0);
        let save = app.world().resource::<ActiveSave>();
        for profession in [63, 64] {
            assert!(!save.party.has_profession(&save.npcs, profession));
        }
        choose(&mut app, 16, 36, 48);
        lineup.verify(&mut app, 4, 20, 15000, 105);
        choose(&mut app, 16, 37, 49);
        choose(&mut app, 16, 38, 50);
        visit(&mut app, "t4.blv");
        map_event(&mut app, 13);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!(vars.item_count(434), 1);
        assert!(vars.has_qbit(51) && vars.has_qbit(188));
        choose(&mut app, 16, 38, 51);
        visit(&mut app, "outc2.odm");
        map_event(&mut app, 19);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!(vars.item_count(434), 0);
        assert!(!vars.has_qbit(188) && vars.has_qbit(108));
        choose(&mut app, 16, 38, 52);
        lineup.verify(&mut app, 5, 22, 45000, 107);
    }
}

#[test]
#[ignore = "uses installed GLOBAL.EVT, OUTD2.EVT and the campaign template"]
fn sorcerer_promotions_require_the_fountain_and_crystal() {
    for (lineup, mut app) in parties(Class::Sorcerer(0)) {
        choose(&mut app, 5, 55, if lineup.eligible.contains(&true) { 67 } else { 68 });
        choose(&mut app, 5, 56, 69);
        let evt = openmm_data::EvtFile::parse(app.world().resource::<GameAssets>().assets(), "outd2").unwrap();
        app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
        app.world_mut().resource_mut::<EventQueue>().push_all(220, &evt);
        app.update();
        reload(&mut app);
        choose(&mut app, 5, 58, 70);
        lineup.verify(&mut app, 7, 12, 15000, 111);
        choose(&mut app, 5, 59, 71);
        choose(&mut app, 5, 60, 72);
        supply(&mut app, 457);
        choose(&mut app, 5, 60, 73);
        lineup.verify(&mut app, 8, 14, 45000, 112);
        assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(457), 0);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn paladin_promotions_return_the_escort_and_consume_proof() {
    for (lineup, mut app) in parties(Class::Paladin(0)) {
        choose(&mut app, 4, 13, 19);
        choose(&mut app, 4, 14, 20);
        visit(&mut app, "d07.blv");
        map_event(&mut app, 56);
        reload(&mut app);
        assert!(app.world().resource::<WorldState>().game_vars.has_qbit(171));
        assert!(
            app.world()
                .resource::<ActiveSave>()
                .npcs
                .iter()
                .any(|n| n.id == 11 && n.hired)
        );
        choose(&mut app, 4, 14, 21);
        lineup.verify(&mut app, 10, 8, 15000, 88);
        assert!(
            !app.world()
                .resource::<ActiveSave>()
                .npcs
                .iter()
                .find(|npc| npc.id == 11)
                .unwrap()
                .hired
        );
        choose(&mut app, 4, 15, 22);
        choose(&mut app, 4, 16, 23);
        supply(&mut app, 455);
        choose(&mut app, 4, 16, 24);
        lineup.verify(&mut app, 11, 10, 45000, 89);
        assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(455), 0);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn archer_promotions_require_all_six_towers() {
    for (lineup, mut app) in parties(Class::Archer(0)) {
        choose(&mut app, 15, 91, 109);
        choose(&mut app, 15, 92, 110);
        supply(&mut app, 486);
        choose(&mut app, 15, 92, 111);
        lineup.verify(&mut app, 13, 28, 15000, 121);
        choose(&mut app, 15, 93, 112);
        for (map, event, tower) in [
            ("oute3.odm", 231, 156),
            ("oute2.odm", 211, 157),
            ("outd1.odm", 210, 158),
            ("outc2.odm", 210, 159),
            ("outb2.odm", 211, 160),
            ("outc1.odm", 210, 161),
        ] {
            choose(&mut app, 15, 100, 113);
            visit(&mut app, map);
            map_event(&mut app, event);
            let vars = &app.world().resource::<WorldState>().game_vars;
            assert!(vars.has_qbit(tower), "{map} event {event}");
            assert_eq!(vars.item_count(486), 1);
        }
        reload(&mut app);
        choose(&mut app, 15, 100, 115);
        lineup.verify(&mut app, 14, 30, 55000, 122);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn druid_promotions_retire_each_altar_topic() {
    for (lineup, mut app) in parties(Class::Druid(0)) {
        choose(&mut app, 14, 82, 98);
        choose(&mut app, 305, 365, 100);
        lineup.verify(&mut app, 16, 24, 15000, 118);
        choose(&mut app, 14, 84, 101);
        choose(&mut app, 306, 366, 102);
        lineup.verify(&mut app, 17, 26, 55000, 119);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert!(vars.has_qbit(173) && vars.has_qbit(174));
        assert_eq!((vars.npc_topics[&(305, 0)], vars.npc_topics[&(306, 0)]), (0, 0));
        choose(&mut app, 14, 86, 104);
    }
}

#[test]
#[ignore = "uses the installed Longfang roster and promotion scripts"]
fn longfang_proof_marks_the_quest_until_humphrey_receives_it() {
    let mut app = campaign();
    choose(&mut app, 4, 13, 19);
    choose(&mut app, 4, 14, 20);
    visit(&mut app, "d07.blv");
    map_event(&mut app, 56);
    reload(&mut app);
    choose(&mut app, 4, 14, 21);
    choose(&mut app, 4, 15, 22);
    choose(&mut app, 4, 16, 23);
    visit(&mut app, "zddb01.blv");
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(185));
    endgame::recover_loot(&mut app, &[(0, 455)]);
    visit(&mut app, "outd3.odm");
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(185) && vars.has_qbit(89));
    assert!(!vars.has_qbit(184));
    choose(&mut app, 4, 16, 24);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(!vars.has_qbit(185) && !vars.has_qbit(89));
    assert_eq!(vars.item_count(455), 0);
}
