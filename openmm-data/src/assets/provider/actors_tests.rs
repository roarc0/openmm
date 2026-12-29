use super::*;
use crate::assets::GameData;
use crate::{Assets, test_lod};

fn game_data(assets: &Assets) -> GameData {
    GameData::load(assets).expect("GameData::new failed")
}

#[test]
fn actors_loads_oute3() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    assert!(!actors.get_actors().is_empty(), "oute3 should have actors");
}

#[test]
fn get_npcs_all_have_sprites() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    for npc in actors.get_npcs() {
        assert!(npc.is_npc());
        assert!(
            !npc.standing_sprite.is_empty(),
            "NPC '{}' should have a standing sprite",
            npc.name
        );
    }
}

#[test]
fn get_npcs_returns_only_npcs() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    for npc in actors.get_npcs() {
        assert!(npc.is_npc(), "get_npcs() should not return monsters");
    }
    for monster in actors.get_monsters() {
        assert!(monster.is_monster(), "get_monsters() should not return NPCs");
    }
}

#[test]
fn npc_portrait_name_format() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    for npc in actors.get_npcs() {
        if let Some(portrait) = &npc.portrait_name {
            assert!(
                portrait.starts_with("NPC"),
                "portrait '{}' should start with NPC",
                portrait
            );
            assert_eq!(portrait.len(), 6, "portrait '{}' should be 6 chars", portrait);
        }
    }
}

#[test]
fn state_snapshot_empty_filters_nothing() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors_all = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    let all_count = actors_all.get_actors().len();
    let snapshot = MapStateSnapshot { dead_actor_ids: vec![] };
    let actors_with_state = Actors::new(&assets, "oute3.odm", Some(&snapshot), &gd).unwrap();
    assert_eq!(
        actors_with_state.get_actors().len(),
        all_count,
        "empty snapshot should not filter anything"
    );
}

/// Regression: outdoor DDM files (oute3.odm) place only NPCs — zero monster actors (npc_id=0).
/// Outdoor encounter monsters come exclusively from ODM spawn points via Monsters::load().
/// This test guards against accidentally re-filtering out DDM actors by hp==0.
#[test]
fn outdoor_ddm_has_only_npcs_no_ddm_monsters() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    // oute3.ddm contains NPCs only — DDM monster actors (npc_id=0) are absent in outdoor maps.
    assert_eq!(
        actors.get_monsters().count(),
        0,
        "oute3 DDM should have no monster actors (npc_id=0); outdoor monsters spawn from ODM spawn points"
    );
    assert!(actors.get_npcs().count() > 0, "oute3 DDM should have NPC actors");
}

#[test]
fn variant_is_precomputed() {
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let actors = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    // Every actor should have variant 1, 2, or 3 — never 0 (unless there is truly only one palette).
    // The assertion checks that ALL actors have variant >= 1.
    // Actors with a unique standing_sprite will always be variant 1.
    let all_variants_nonzero = actors.get_actors().iter().all(|a| a.variant >= 1);
    assert!(
        all_variants_nonzero,
        "all actors should have variant >= 1 after pre-computation"
    );
}

#[test]
fn peasant_identity_follows_the_sprite_and_survives_roster_filtering() {
    let Some(assets) = test_lod() else { return };
    let gd = game_data(&assets);
    let all = Actors::new(&assets, "oute3.odm", None, &gd).unwrap();
    let first = &all.get_actors()[0];
    assert!(first.is_peasant && first.is_female);
    assert_eq!(first.npc_id(), 1);
    assert_ne!(first.name, gd.street_npcs.as_ref().unwrap().get(1).unwrap().name);
    let filtered = Actors::new(
        &assets,
        "oute3.odm",
        Some(&MapStateSnapshot {
            dead_actor_ids: vec![0],
        }),
        &gd,
    )
    .unwrap();
    for (actor, other) in all.get_actors()[1..].iter().zip(filtered.get_actors()) {
        assert_eq!(actor.source_index, other.source_index);
        assert_ne!(other.source_index, 0);
        assert_eq!(actor.name, other.name);
        assert_eq!(actor.portrait_name, other.portrait_name);
        assert_eq!(actor.profession_id, other.profession_id);
    }
}

#[test]
fn map_flags_do_not_override_sprite_or_create_hostile_peasants() {
    let Some(assets) = test_lod() else { return };
    let mixed = Actors::new(&assets, "outc2.odm", None, assets.data()).unwrap();
    let npc = &mixed.get_actors()[11];
    assert_eq!(npc.npc_id(), 2);
    assert!(npc.is_female && npc.is_peasant);
    assert!(assets.data().name_pool.as_ref().unwrap().female.contains(&npc.name));
    let quiet = Actors::new(&assets, "oute2.odm", None, assets.data()).unwrap();
    let npc = &quiet.get_actors()[3];
    assert_eq!(npc.npc_id(), 0);
    assert!(npc.is_peasant && !npc.is_monster());
    assert!(npc.generated_npc.is_none());
}

#[test]
fn saved_actor_preserves_full_hp_and_omits_removed_slots() {
    use crate::assets::{AIState, ddm::Ddm};
    let Some(assets) = test_lod() else {
        return;
    };
    let gd = game_data(&assets);
    let mut ddm = Ddm::load(&assets, "oute3.odm").unwrap();
    ddm.actors[0].ai_state = AIState::Removed as u16;
    ddm.actors[1].ai_state = AIState::Fleeing as u16;
    ddm.actors[1].hp = 4;
    ddm.actors[1].common_props.hostile_type = 4;
    ddm.actors[1].common_props.full_hp = 57;
    ddm.actors[1].spell_buffs[6].expire_time = 1000;
    ddm.actors[2].ai_state = AIState::Dying as u16;
    let actors = Actors::from_raw_actors(&assets, "oute3.odm", &ddm.actors, None, &gd).unwrap();
    let first = &actors.get_actors()[0];
    assert!(first.combat.hostile && first.fleeing);
    assert_eq!(first.aggro_range, crate::assets::monsters::behavior::PURSUIT);
    assert_eq!((first.source_index, first.hp, first.max_hp), (1, 4, 57));
    assert_eq!(first.spell_buffs[6].expire_time, 1000);
    assert_eq!(actors.get_actors()[1].hp, 0);
}

#[test]
#[ignore = "requires installed MM6 maps and actor tables"]
fn placed_actor_factions() {
    use crate::assets::{ddm::Ddm, dlv::Dlv};
    let Some(assets) = test_lod() else { return };
    let mut count = 0;
    let mut hostile_npcs = 0;
    for file in assets.files_in("games").unwrap() {
        let raw = if file.to_lowercase().ends_with(".ddm") {
            Ddm::load(&assets, &file).unwrap().actors
        } else if file.to_lowercase().ends_with(".dlv") {
            Dlv::try_from(assets.get_bytes(format!("games/{file}")).unwrap().as_slice())
                .unwrap()
                .actors
        } else {
            continue;
        };
        let roster = Actors::from_raw_actors(&assets, &file, &raw, None, assets.data()).unwrap();
        for a in roster.get_actors() {
            let row = &raw[a.source_index];
            // The installed MM6 maps reserve eight schedule records but
            // provide no timetable to replay. Flag editions with real data.
            for s in &a.schedules {
                assert_eq!(
                    (s.x, s.y, s.z, s.bits, s.action, s.hour, s.day, s.month),
                    (0, 0, 0, 0, 0, 0, 0, 0),
                    "{file} slot {}",
                    a.source_index
                );
            }
            let h = row.common_props.hostile_type;
            assert!(a.combat.faction.is_some(), "{file} slot {}", a.source_index);
            assert_eq!(a.combat.hostile, h != 0);
            assert_eq!(a.aggro_range > 0., h != 0);
            count += 1;
            if a.is_npc() && h != 0 {
                hostile_npcs += 1;
            }
        }
    }
    assert_eq!((count, hostile_npcs), (342, 5));
}

#[test]
#[ignore = "uses the installed MM6 actor roster"]
fn actor_defenses_follow_the_source_slot_before_and_after_native_resume() {
    use crate::assets::{AIState, ddm::Ddm, monsters::resist::Damage};
    let assets = test_lod().expect("MM6 required");
    let mut rows = Ddm::load(&assets, "oute3.odm").unwrap().actors;
    rows[0].ai_state = AIState::Removed as u16;
    rows[1].hp = 20;
    let props = &mut rows[1].common_props;
    props.level = 5;
    props.full_hp = 20;
    props.armor_class = 40;
    props.phys_resistance = 200;
    props.fire_resistance = 0;
    let mut roster = Actors::from_raw_actors(&assets, "oute3.odm", &rows, None, assets.data()).unwrap();
    let check = |roster: &Actors| {
        let actor = &roster.get_actors()[0];
        assert_eq!(actor.source_index, 1);
        assert_eq!(actor.combat.armor(), 40);
        assert!(!actor.combat.hit(10, 0, 0, 54));
        assert!(actor.combat.hit(10, 0, 0, 55));
        assert_eq!(actor.combat.resist(Damage::Physical, 12, || 0), 0);
        assert_eq!(actor.combat.resist(Damage::Fire, 12, || 0), 12);
    };
    check(&roster);
    roster.load_actions(&rows);
    check(&roster);
}
