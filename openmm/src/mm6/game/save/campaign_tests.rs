//! Exercise the real dialogue queue, dispatcher and checkpoint path together.
mod attributes;
mod awards;
mod battle;
mod council;
mod endgame;
mod gear;
mod handoffs;
mod healing;
mod hive;
mod oracle;
mod pickups;
mod promotions;
mod training;

use super::{ActiveSave, load::restore_session, write::write_checkpoint};
use crate::mm6::{
    GameState,
    assets::GameAssets,
    game::{
        actors::npc_dialogue::NpcProfile,
        events::{EventQueue, MapEvents, load_map_events, reactions::Reaction, scripting::dispatch::process_events},
        map::outdoor::ApplyTextureOutdoors,
        player::{PlayerSettings, party::Party},
        state::{GameTime, WorldState},
        ui::{UiMode, UiState},
    },
    screens::fonts::GameFonts,
};
use bevy::prelude::*;

fn visit(app: &mut App, filename: &str) {
    let destination = openmm_data::utils::MapName::try_from(filename).unwrap();
    let world = &mut *app.world_mut().resource_mut::<WorldState>();
    world.game_vars.cross_map(&world.map.name, &destination);
    world.map.name = destination;
    arrive(app, filename);
}

fn arrive(app: &mut App, filename: &str) {
    reload(app);
    app.world_mut().resource_scope(|w, assets: Mut<GameAssets>| {
        load_map_events(&mut w.commands(), &assets, filename.split_once('.').unwrap().0);
    });
    app.world_mut().flush();
}

fn map_event(app: &mut App, id: u16) {
    let mut queue = EventQueue::default();
    queue.push_all(id, app.world().resource::<MapEvents>().evt.as_ref().unwrap());
    app.insert_resource(queue);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
}

fn boot(app: &mut App, save: ActiveSave) {
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut clock = GameTime::default();
    restore_session(
        &save,
        app.world().resource::<GameAssets>(),
        &mut world,
        &mut party,
        &mut clock,
    );
    app.insert_resource(save)
        .insert_resource(world)
        .insert_resource(party)
        .insert_resource(clock);
}
#[derive(Resource, Default)]
struct Checkpoints(Vec<std::path::PathBuf>);
impl Drop for Checkpoints {
    fn drop(&mut self) {
        for path in &self.0 {
            std::fs::remove_file(path).unwrap();
            std::fs::remove_dir(path.parent().unwrap()).unwrap();
        }
    }
}

pub(crate) fn campaign() -> App {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    campaign_from_save(assets, save)
}

fn campaign_from_save(assets: GameAssets, save: ActiveSave) -> App {
    let mut app = App::new();
    let map = save.map_name.filename();
    load_map_events(&mut app.world_mut().commands(), &assets, map.split_once('.').unwrap().0);
    app.world_mut().flush();
    app.init_resource::<Checkpoints>()
        .insert_resource(super::expedition::classic_config())
        .insert_resource(GameFonts::load(&assets))
        .insert_resource(assets)
        .init_resource::<Time>()
        .init_resource::<PlayerSettings>()
        .init_resource::<Assets<Image>>()
        .init_resource::<NextState<GameState>>()
        .init_resource::<EventQueue>()
        .init_resource::<UiState>()
        .add_message::<Reaction>()
        .add_message::<ApplyTextureOutdoors>()
        .add_systems(Update, process_events);
    boot(&mut app, save);
    app
}
pub(crate) fn reload(app: &mut App) {
    reload_at(app, &Transform::default(), 0.);
}

// Two parallel saves can observe the same clock tick. Reserve each directory
// before publishing so cleanup never touches another campaign's files.
fn checkpoint_directory() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("openmm-campaign-{}-{id}", std::process::id()));
        match std::fs::create_dir(&path) {
            Ok(()) => return path,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => panic!("Cannot create {path:?}: {error}"),
        }
    }
}

fn reload_at(app: &mut App, camera: &Transform, eye_height: f32) {
    let w = app.world();
    let dir = checkpoint_directory();
    let file = write_checkpoint(
        &dir,
        w.resource(),
        w.resource(),
        w.resource(),
        w.resource(),
        camera,
        eye_height,
    )
    .unwrap();
    let save = ActiveSave::from_file(file.clone()).unwrap();
    app.world_mut().resource_mut::<Checkpoints>().0.push(file);
    boot(app, save);
}
/// Simulate acquisition outside the dialogue. Reopen the archive so the
/// inventory index is rebuilt from the non-active character's pack.
fn supply(app: &mut App, item: u16) {
    app.world_mut().resource_scope(|w, mut save: Mut<ActiveSave>| {
        assert!(save.party.characters[3].receive_item(w.resource::<GameAssets>().assets(), item));
    });
    reload(app);
    assert_eq!(
        app.world().resource::<WorldState>().game_vars.item_count(item.into()),
        1
    );
}

fn choose(app: &mut App, npc: i32, id: u16, message: u16) {
    let w = app.world_mut();
    let events = w.resource::<MapEvents>();
    let assets = w.resource::<GameAssets>();
    let mut profile = NpcProfile { id: npc, ..default() };
    profile.refresh_topics(events, assets, &w.resource::<WorldState>().game_vars);
    assert!(
        profile.topics.iter().any(|topic| topic.0 == id),
        "NPC {npc} does not offer topic {id}: {:?}",
        profile.topics
    );
    let mut queue = EventQueue::default();
    queue.select_topic(id, events.global.as_ref().unwrap());
    w.insert_resource(profile);
    w.insert_resource(queue);
    w.resource_mut::<UiState>().mode = UiMode::NpcDialogue;
    app.update();
    let w = app.world();
    let profile = w.resource::<NpcProfile>();
    assert_eq!(
        profile.greeting_text.as_deref(),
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

fn topic(app: &mut App, npc: i32, id: u16, message: u16, next: u16) {
    choose(app, npc, id, message);
    assert_eq!(app.world().resource::<NpcProfile>().topics[0].0, next);
}
#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn letter_quest_survives_two_checkpoint_loads() {
    let mut app = campaign();
    topic(&mut app, 1, 1, 1, 2);
    app.world_mut().resource_mut::<GameTime>().advance_hours(8.);
    reload(&mut app);
    let w = app.world();
    let v = &w.resource::<WorldState>().game_vars;
    assert_eq!(
        (
            v.gold,
            v.has_qbit(81),
            v.has_qbit(82),
            v.item_count(505),
            v.npc_topics[&(1, 0)]
        ),
        (1200, false, true, 1, 2)
    );
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    topic(&mut app, 1, 2, 2, 2);
    topic(&mut app, 4, 9, 12, 10);
    reload(&mut app);
    let w = app.world();
    let v = &w.resource::<WorldState>().game_vars;
    assert_eq!(
        (v.gold, v.item_count(505), v.npc_topics[&(4, 0)], v.npc_topics[&(1, 0)]),
        (6200, 0, 10, 2)
    );
    assert!([81, 82, 181].iter().all(|&id| !v.has_qbit(id)));
    assert_eq!(
        w.resource::<Party>().members.each_ref().map(|m| m.experience),
        xp.map(|n| n + 3000)
    );
    assert!(
        w.resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(58))
    );
}
#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn missing_letter_blocks_both_rewards() {
    let mut app = campaign();
    assert!(app.world_mut().resource_mut::<ActiveSave>().party.characters[0].surrender(505));
    reload(&mut app);
    topic(&mut app, 1, 1, 3, 1);
    topic(&mut app, 4, 9, 199, 9);
    let v = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((v.gold, v.has_qbit(81), v.has_qbit(82)), (200, true, false));
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn direct_letter_delivery_searches_every_pack() {
    for slot in 0..4 {
        let mut app = campaign();
        let mut save = app.world_mut().resource_mut::<ActiveSave>();
        save.party.characters.swap(slot, 0);
        reload(&mut app);
        topic(&mut app, 4, 9, 12, 10);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!((vars.gold, vars.item_count(505)), (5200, 0));
    }
}

fn fix_prices(app: &mut App) {
    use crate::mm6::game::{
        events::houses::{HouseAction, handle},
        ui::{HouseProfile, house::Service},
    };
    app.add_message::<HouseAction>()
        .add_systems(Update, handle.after(process_events));
    // Reach each stable via its own outdoor map script, including both Free Haven branches.
    for (house_id, (map, event)) in (48..=56).zip([
        ("oute3.odm", 15),
        ("outd3.odm", 8),
        ("outc2.odm", 14),
        ("outc2.odm", 16),
        ("outc3.odm", 8),
        ("outd1.odm", 10),
        ("outc1.odm", 31),
        ("outb1.odm", 8),
        ("outb2.odm", 10),
    ]) {
        visit(app, map);
        map_event(app, event);
        let house = app.world().resource::<HouseProfile>();
        assert_eq!(house.id, house_id);
        let slot = house
            .services
            .iter()
            .position(|row| matches!(row.action, Service::FixPrices) && row.label == "Price Fixing")
            .unwrap();
        app.world_mut().write_message(HouseAction::Choose(slot));
        app.update();
        let house = app.world().resource::<HouseProfile>();
        assert!(house.services[slot].label.is_empty());
        assert!(house.reply.as_deref().unwrap().contains("Loretta"));
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert!(vars.has_qbit(house_id as i32 + 99));
        assert_eq!(vars.has_qbit(117), house_id == 56);
    }
}

#[test]
#[ignore = "uses the installed GLOBAL.EVT and campaign template"]
fn stable_reward_changes_on_the_31st_midnight() {
    for (hours, reward) in [(30. * 24. + 14., 25000), (30. * 24. + 15., 5000)] {
        let mut app = campaign();
        app.world_mut().resource_mut::<GameTime>().advance_hours(48.);
        topic(&mut app, 14, 79, 94, 80);
        reload(&mut app);
        topic(&mut app, 14, 80, 95, 80);
        fix_prices(&mut app);
        app.world_mut().resource_mut::<GameTime>().advance_hours(hours);
        reload(&mut app);
        topic(&mut app, 14, 80, 96, 81);
        reload(&mut app);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!(vars.gold, 200 + reward);
        assert!(!vars.has_qbit(116));
        assert_eq!(vars.npc_topics[&(14, 0)], 81);
    }
}

#[test]
#[ignore = "uses the installed campaign template"]
fn scripted_conditions_reapply_and_clear_on_the_target_only() {
    use openmm_data::{enums::EvtVariable as V, evt::GameEvent};
    let mut app = campaign();
    let fire = |app: &mut App, event| {
        app.world_mut().resource_mut::<EventQueue>().push_single(event);
        app.update();
    };
    app.world_mut().resource_mut::<Party>().active = 2;
    fire(
        &mut app,
        GameEvent::Set {
            var: V::COND_AFRAID,
            value: 0,
        },
    );
    app.world_mut().resource_mut::<GameTime>().advance_hours(3.);
    fire(
        &mut app,
        GameEvent::Add {
            var: V::COND_AFRAID,
            value: 0,
        },
    );
    fire(
        &mut app,
        GameEvent::Add {
            var: V::COND_CURSED,
            value: 0,
        },
    );
    reload(&mut app);
    let party = app.world().resource::<Party>();
    assert_eq!(party.members.each_ref().map(|m| m.conditions), [0, 0, 9, 0]);
    assert_eq!(party.members[2].get_var(V::COND_MAIN), 3);
    let now = app.world().resource::<GameTime>().ticks();
    let mut saved = app.world().resource::<ActiveSave>().party.characters[2].clone();
    let mut mask = saved.condition_mask();
    saved.cure_at_tick(&mut mask, 8, now, 1);
    assert_eq!(mask, 1);
    fire(
        &mut app,
        GameEvent::Subtract {
            var: V::COND_AFRAID,
            value: 0,
        },
    );
    assert_eq!(app.world().resource::<Party>().members[2].conditions, 1);
    fire(
        &mut app,
        GameEvent::Set {
            var: V::COND_MAIN,
            value: 0,
        },
    );
    reload(&mut app);
    assert_eq!(app.world().resource::<Party>().members[2].get_var(V::COND_MAIN), 17);
}

#[test]
#[ignore = "uses the installed T7.EVT and campaign template"]
fn baa_head_rewards_each_eligible_character_once_across_reloads() {
    let mut app = campaign();
    let evt = openmm_data::EvtFile::parse(app.world().resource::<GameAssets>().assets(), "t7").unwrap();
    let xp = app.world().resource::<Party>().members.each_ref().map(|m| m.experience);
    // T7 event 75 requires local variable 14. Isolate its per-character reward.
    for slot in [2, 2, 1] {
        app.world_mut().resource_mut::<Party>().active = slot;
        app.world_mut().resource_mut::<WorldState>().game_vars.map_vars[14] = 1;
        app.world_mut().resource_mut::<EventQueue>().push_all(75, &evt);
        app.update();
        reload(&mut app);
    }
    let party = app.world().resource::<Party>();
    for (i, c) in app.world().resource::<ActiveSave>().party.characters.iter().enumerate() {
        let rewarded = matches!(i, 1 | 2);
        assert_eq!(c.has_player_bit(41), rewarded);
        assert_eq!(party.members[i].experience, xp[i] + if rewarded { 50000 } else { 0 });
    }
}

#[test]
#[ignore = "uses the installed growth table and campaign template"]
fn event_bonuses_and_full_vitals_follow_the_saved_character() {
    use openmm_data::{
        enums::EvtVariable as V,
        evt::GameEvent::{Add, Set, Subtract},
    };
    let mut app = campaign();
    let fire = |app: &mut App, event| {
        app.world_mut().resource_mut::<EventQueue>().push_single(event);
        app.update();
    };
    app.world_mut().resource_mut::<Party>().active = 3;
    for event in [
        Set {
            var: V::LEVEL_BONUS,
            value: 2,
        },
        Add {
            var: V::AC_BONUS,
            value: 300,
        },
        Subtract {
            var: V::AC_BONUS,
            value: 3,
        },
        Add {
            var: V::AGE_BONUS,
            value: 7,
        },
        Set { var: V::HP, value: 1 },
        Set { var: V::SP, value: 1 },
        Add {
            var: V::HAS_FULL_HP,
            value: 0,
        },
        Set {
            var: V::HAS_FULL_SP,
            value: 0,
        },
    ] {
        fire(&mut app, event);
    }
    reload(&mut app);
    let w = app.world();
    let c = &w.resource::<ActiveSave>().party.characters[3];
    assert_eq!(c.level_bonus(), 2);
    assert_eq!(c.evt_bonus(V::AC_BONUS, 1165), Some(252));
    assert_eq!(c.evt_bonus(V::AGE_BONUS, 1165), Some(1165 - c.birth_year + 7));
    let max = w
        .resource::<GameAssets>()
        .data()
        .growth
        .as_ref()
        .unwrap()
        .maxima(c)
        .unwrap();
    assert_eq!((c.hp, c.sp), (i32::from(max.0), i32::from(max.1)));
    fire(
        &mut app,
        Subtract {
            var: V::SP,
            value: 1000,
        },
    );
    fire(
        &mut app,
        Add {
            var: V::HP,
            value: 1000,
        },
    );
    let member = &app.world().resource::<Party>().members[3];
    assert_eq!((member.hp, member.sp), (max.0, 0));
}

#[test]
#[ignore = "uses the installed NPC records and campaign template"]
fn recruited_npc_remembers_move_and_returns_after_reload() {
    use crate::mm6::game::ui::HouseProfile;
    use openmm_data::{enums::EvtVariable as V, evt::GameEvent};
    let mut app = campaign();
    let fire = |app: &mut App, event| {
        app.world_mut().resource_mut::<EventQueue>().push_single(event);
        app.update();
    };
    app.init_resource::<HouseProfile>();
    app.world_mut().resource_mut::<HouseProfile>().id = 154;
    fire(&mut app, GameEvent::Add { var: V::NPCS, value: 1 });
    fire(&mut app, GameEvent::MoveNPC { npc_id: 1, map_id: 154 });
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.npcs_in_party, vars.npc_locations[&1]), (1, 0));
    fire(&mut app, GameEvent::Subtract { var: V::NPCS, value: 1 });
    assert!(
        app.world()
            .resource::<HouseProfile>()
            .residents
            .iter()
            .any(|r| r.0 == 1)
    );
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.npcs_in_party, vars.npc_locations[&1]), (0, 154));
}

#[test]
#[ignore = "uses installed hireling professions"]
fn profession_removal_preserves_unrelated_paid_slot() {
    use openmm_data::{enums::EvtVariable as V, evt::GameEvent, save::party::hire::Hireling};
    let mut app = campaign();
    app.world_mut().resource_scope(|w, mut save: Mut<ActiveSave>| {
        let mut gold = 10000;
        for (i, profession) in [34, 11].into_iter().enumerate() {
            let table = w.resource::<GameAssets>().data().prof_table.as_ref().unwrap();
            let npc = Hireling {
                name: format!("Hire{i}"),
                portrait: 81,
                profession,
            };
            save.party
                .hire(&npc, table.get(profession).unwrap(), &mut gold)
                .unwrap();
            w.resource_mut::<WorldState>().game_vars.hires[i] = Some(("oute3.odm".into(), 5000 + i as i32));
        }
    });
    app.world_mut()
        .resource_mut::<EventQueue>()
        .push_single(GameEvent::Subtract {
            var: V::HAS_NPC_PROFESSION,
            value: 34,
        });
    app.update();
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(vars.hires[0].is_none());
    assert_eq!(vars.npcs_in_party, 1);
    let save = app.world().resource::<ActiveSave>();
    assert!(!save.party.has_profession(&save.npcs, 34));
    assert!(save.party.has_profession(&save.npcs, 11));
}

#[test]
#[ignore = "uses the installed New Sorpigal tower script, spell and projectile tables"]
fn dragon_tower_requires_live_flight_and_an_intact_tower_after_reload() {
    use crate::mm6::game::{InGame, player::Player};
    use openmm_data::save::buffs::PartyBuff;

    fn fire(app: &mut App) -> usize {
        let w = app.world_mut();
        let mut shots = w.query_filtered::<&Transform, With<InGame>>();
        let before = shots.iter(w).count();
        w.resource_scope(|w, mut queue: Mut<EventQueue>| {
            queue.push_all(230, w.resource::<MapEvents>().evt.as_ref().unwrap());
        });
        app.update();
        shots.iter(app.world()).count() - before
    }

    let mut app = campaign();
    app.world_mut().spawn((Player, Transform::default()));
    let now = app.world().resource::<GameTime>().total_minutes();
    app.world_mut()
        .resource_mut::<ActiveSave>()
        .party
        .grant_buff(PartyBuff::Fly, 1, now + 30, 0);
    assert_eq!(fire(&mut app), 0);
    app.world_mut().resource_mut::<WorldState>().game_vars.flying = true;
    reload(&mut app);
    assert!(app.world().resource::<WorldState>().player.fly_mode);
    assert_eq!(fire(&mut app), 1);
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(156);
    reload(&mut app);
    assert_eq!(fire(&mut app), 0);
    app.world_mut().resource_mut::<WorldState>().game_vars.clear_qbit(156);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(30);
    assert_eq!(fire(&mut app), 0);
    reload(&mut app);
    assert!(!app.world().resource::<WorldState>().game_vars.flying);
}

#[test]
#[ignore = "installed New Sorpigal, Goblinwatch and GLOBAL.EVT"]
fn map_refill_retires_the_ambush_without_resetting_letter_progress() {
    use openmm_data::assets::provider::monster::Ambush;
    let mut app = campaign();
    let map = app.world().resource::<WorldState>().map.name.clone();
    let key = map.filename();
    let days = app
        .world()
        .resource::<GameAssets>()
        .data()
        .mapstats
        .get(&key)
        .unwrap()
        .respawn_days;
    let start = app.world().resource::<GameTime>().total_minutes();
    let mut save = app.world_mut().resource_mut::<ActiveSave>();
    assert!(!save.enter_encounter_map(&map, start, days, true));
    let first = save.spawn_seed(&map);
    save.add_camp(
        key.clone(),
        Ambush {
            pool: 1,
            center: [-13480, -20192, 0],
            seed: 224,
        },
    );
    topic(&mut app, 1, 1, 1, 2);
    visit(&mut app, "d01.blv");
    let save = app.world().resource::<ActiveSave>();
    assert_eq!(save.camps(&key)[0].seed, 224);
    assert_eq!(save.spawn_seed(&map), first);
    app.world_mut()
        .resource_mut::<GameTime>()
        .advance_minutes(u32::from(days) * 1440);
    visit(&mut app, &key);
    let now = app.world().resource::<GameTime>().total_minutes();
    assert!(
        app.world_mut()
            .resource_mut::<ActiveSave>()
            .enter_encounter_map(&map, now, days, true)
    );
    reload(&mut app);
    let save = app.world().resource::<ActiveSave>();
    assert!(save.camps(&key).is_empty());
    assert_ne!(save.spawn_seed(&map), first);
    topic(&mut app, 1, 2, 2, 2);
    topic(&mut app, 4, 9, 12, 10);
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.item_count(505)), (6200, 0));
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|member| member.has_award(58))
    );
}

#[test]
#[ignore = "installed New Sorpigal shops and Audio.snd"]
fn house_audio_dispatch_reaches_nonspatial_players_only_when_open() {
    use crate::mm6::game::{
        events::houses::audio,
        sound::{SoundManager, effects::EffectsPlugin},
    };
    use openmm_data::evt::GameEvent;
    let mut app = campaign();
    let manager = SoundManager::from_game_assets(app.world().resource::<GameAssets>()).unwrap();
    app.insert_resource(manager)
        .insert_resource(State::new(GameState::Game))
        .init_resource::<crate::system::config::GameConfig>()
        .init_resource::<Assets<AudioSource>>()
        .insert_resource(crate::mm6::game::sound::effects::test_hud())
        .init_resource::<audio::Visit>()
        .add_plugins(EffectsPlugin)
        .add_systems(Update, audio::update.after(process_events));
    for (hour, count) in [("02:00", 0), ("10:00", 2)] {
        app.world_mut().resource_mut::<GameTime>().set_clock(hour);
        app.world_mut()
            .resource_mut::<EventQueue>()
            .push_single(GameEvent::SpeakInHouse { house_id: 1 });
        app.update();
        app.update();
        let w = app.world_mut();
        let footer = &w.resource::<UiState>().footer;
        assert_eq!(footer.text().is_empty(), hour == "10:00");
        assert_eq!(footer.color(), if hour == "02:00" { "#ffff9b" } else { "white" });
        let mut players = w.query::<(&AudioPlayer, &PlaybackSettings)>();
        assert_eq!(players.iter(w).count(), count);
        for (player, settings) in players.iter(w) {
            assert!(!settings.spatial && !settings.paused);
            assert!(w.resource::<Assets<AudioSource>>().get(&player.0).is_some());
        }
    }
}

#[test]
#[ignore = "installed Town Hall and New Sorpigal wall events"]
fn janice_and_the_hidden_wall_give_items_to_the_cursor() {
    let mut app = campaign();
    let clock = app.world().resource::<GameTime>();
    assert_eq!(
        (clock.calendar_date(), clock.hour(), clock.minute()),
        ((1165, 1, 1), 9, 0)
    );
    let held = |app: &App| app.world().resource::<ActiveSave>().party.cursor_item();
    assert_eq!(held(&app), None);
    topic(&mut app, 291, 3, 4, 4);
    assert_eq!(held(&app), Some(489));
    topic(&mut app, 291, 4, 5, 4);
    reload(&mut app);
    assert_eq!(held(&app), Some(489));
    map_event(&mut app, 225);
    assert_eq!(held(&app), Some(220));
    map_event(&mut app, 225);
    reload(&mut app);
    assert_eq!(held(&app), Some(220));
    let w = app.world();
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!((vars.item_count(489), vars.item_count(220)), (1, 1));
    assert!(
        w.resource::<ActiveSave>().party.characters[0]
            .item_ids()
            .any(|id| id == 489)
    );
}

#[test]
#[ignore = "installed New Sorpigal event and item data"]
fn sword_failure_only_appears_on_an_unsuccessful_attempt() {
    let mut app = campaign();
    let sword_count = |app: &App| app.world().resource::<WorldState>().game_vars.item_count(6);
    let initial = sword_count(&app);
    let mut party = app.world_mut().resource_mut::<Party>();
    party.active = 0;
    party.members[0].base_attrs[0] = 24;
    party.members[0].attr_bonuses[0] = 0;
    map_event(&mut app, 226);
    assert_eq!(
        app.world().resource::<UiState>().footer.text(),
        "The Sword won't budge!"
    );
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(302));
    assert_eq!(sword_count(&app), initial);
    app.world_mut().resource_mut::<UiState>().footer.dismiss_status();
    app.world_mut().resource_mut::<Party>().members[0].attr_bonuses[0] = 1;
    map_event(&mut app, 226);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(302));
    assert_eq!(sword_count(&app), initial + 1);
    reload(&mut app);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(302));
    app.world_mut().resource_mut::<Party>().members[0].attr_bonuses[0] = 0;
    map_event(&mut app, 226);
    assert_eq!(sword_count(&app), initial + 1);
    assert!(app.world().resource::<UiState>().footer.text().is_empty());
    let evt = app.world().resource::<MapEvents>().evt.as_ref().unwrap();
    let label = crate::mm6::game::interaction::raycast::resolve_event_name_from_evt(226, evt, None);
    let assets = app.world().resource::<GameAssets>().assets();
    let map = openmm_data::odm::Odm::load(assets, "oute3.odm").unwrap();
    let decorations = openmm_data::assets::Decorations::load(assets, &map.billboards).unwrap();
    let stone = decorations.iter().find(|d| d.billboard_index == 339).unwrap();
    let empty = stone.replacement(assets, "swrdstx").unwrap();
    assert_eq!((stone.event_id, empty.event_id), (226, 226));
    assert_eq!(
        label.as_deref().or(stone.display_name.as_deref()),
        Some("a sword in a stone")
    );
    assert_eq!(label.as_deref().or(empty.display_name.as_deref()), Some("rock"));
}

#[test]
#[ignore = "installed MM6 NPC data and Games.lod"]
fn regional_news_survives_a_checkpoint_without_replacing_quest_topics() {
    let mut app = campaign();
    let speak = |app: &mut App| {
        let w = app.world_mut();
        w.resource_mut::<UiState>().mode = UiMode::World;
        w.resource_mut::<EventQueue>()
            .push_single(openmm_data::evt::GameEvent::SpeakNPC { npc_id: 2 });
        app.update();
        let profile = app.world().resource::<NpcProfile>();
        assert!(profile.topics.iter().any(|(id, _)| *id == 8));
        let row = app
            .world()
            .resource::<ActiveSave>()
            .npcs
            .iter()
            .find(|r| r.id == 2)
            .unwrap();
        assert_ne!(row.news_slot, 0);
        (row.news_slot, profile.news.clone().unwrap())
    };
    let before = speak(&mut app);
    reload(&mut app);
    assert_eq!(before, speak(&mut app));
}

#[test]
#[ignore = "installed MM6 map scripts and house names"]
fn event_label_metadata_does_not_run_as_feedback() {
    let mut app = campaign();
    // OUTE3 6 is the non-entering face of house 15. STR 15 is a fountain message.
    map_event(&mut app, 6);
    assert_eq!(app.world().resource::<UiState>().footer.text(), "");
    map_event(&mut app, 2);
    assert_eq!(app.world().resource::<UiState>().footer.text(), "");
}

#[test]
#[ignore = "installed MM6 map scripts and house names"]
fn event_labels_do_not_expose_script_operands() {
    use crate::mm6::game::interaction::raycast::resolve_event_name;
    let mut app = campaign();
    for (map, id, expected) in [
        ("oute3.odm", 6, Some("The Common Defense")),
        ("oute3.odm", 2, Some("Welcome to New Sorpigal")),
        ("cd2.blv", 28, None),
        ("oute3.odm", 104, None),
        ("hive.blv", 60, Some("Exit")),
        ("outc2.odm", 19, Some("Temple Stone")),
        ("outc3.odm", 68, Some("House")),
        ("d02.blv", 12, None),
    ] {
        visit(&mut app, map);
        let events = app.world().resource::<MapEvents>();
        assert!(events.evt.as_ref().unwrap().events.contains_key(&id));
        assert_eq!(
            resolve_event_name(id, Some(events)).as_deref(),
            expected,
            "{map} event {id}"
        );
    }
}

#[test]
#[ignore = "installed MM6 orchard and global script"]
fn event_label_tracks_decoration_redirection_and_visibility() {
    let app = campaign();
    let assets = app.world().resource::<GameAssets>().assets();
    let map = openmm_data::odm::Odm::load(assets, "oute3.odm").unwrap();
    let decorations = openmm_data::assets::Decorations::load(assets, &map.billboards).unwrap();
    let tree = decorations.iter().find(|d| d.event_id == 111).unwrap();
    let mut info = crate::mm6::game::interaction::DecorationInfo::from_entry(tree, Vec3::ZERO, 0., 0., None);
    let events = app.world().resource::<MapEvents>();
    assert_eq!(info.interaction_label(Some(events)).as_deref(), Some("Tree"));
    info.global_event = Some(415);
    assert!(events.global.as_ref().unwrap().events.contains_key(&415));
    assert_ne!(info.display_name.as_deref(), Some("Tree"));
    assert_eq!(info.interaction_label(Some(events)), info.display_name);
    info.hidden = true;
    assert_eq!(info.interaction_label(Some(events)), None);
}

#[test]
#[ignore = "installed New Sorpigal entrance scripts and MM6 movies"]
fn dungeon_transition_waits_for_confirmation() {
    use crate::mm6::prepare::loading::LoadRequest;
    let mut app = campaign();
    let before = app.world().resource::<ActiveSave>().map_name.clone();
    map_event(&mut app, 102);
    assert!(!app.world().contains_resource::<LoadRequest>());
    assert_eq!(app.world().resource::<ActiveSave>().map_name, before);
    assert_eq!(app.world().resource::<WorldState>().map.name, before);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::Transition);
    app.update();
    let mut profile = app.world_mut().resource_mut::<crate::mm6::game::ui::HouseProfile>();
    assert_eq!(profile.name, "Abandoned Temple");
    assert!(profile.notice.contains("Strange squeaking"));
    profile.passage.as_mut().unwrap().confirmed = true;
    app.update();
    let request = app.world().resource::<LoadRequest>();
    assert_eq!(request.map_name.filename().to_ascii_lowercase(), "d02.blv");
    assert_eq!(
        request.spawn_position,
        Some(crate::mm6::game::map::coords::mm6_position_to_bevy(16406, -19669, 865))
    );
    assert_eq!(app.world().resource::<ActiveSave>().map_name, request.map_name);
    assert_eq!(app.world().resource::<WorldState>().map.name, request.map_name);
    assert!(
        app.world()
            .resource::<crate::mm6::game::ui::HouseProfile>()
            .passage
            .is_none()
    );
}

#[test]
#[ignore = "uses the installed key gate, TRANS.TXT and Goblinwatch exit"]
fn dungeon_transition_respects_gate_and_exit() {
    use crate::mm6::{game::ui::HouseProfile, prepare::loading::LoadRequest};
    let mut app = campaign();
    map_event(&mut app, 101);
    assert!(!app.world().contains_resource::<HouseProfile>());
    assert!(!app.world().contains_resource::<LoadRequest>());
    supply(&mut app, 489);
    map_event(&mut app, 101);
    let profile = app.world().resource::<HouseProfile>();
    assert_eq!(profile.id, 171);
    assert_eq!(profile.name, "Goblinwatch");
    assert_eq!(profile.movie.as_deref(), Some("d01"));
    assert!(profile.notice.contains("weathered stones"));
    assert!(profile.panel.is_some() && profile.portrait.is_some());
    assert_eq!(profile.passage.as_ref().unwrap().position, [601, 6871, 177]);
    let bytes = app.world().resource::<GameAssets>().smk_bytes("d01").unwrap();
    assert!(openmm_data::assets::SmkDecoder::new(bytes).is_ok());
    // Cancel by discarding the modal, then revisit the now unlocked door.
    app.world_mut().remove_resource::<HouseProfile>();
    map_event(&mut app, 101);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::Transition);
    app.world_mut().remove_resource::<HouseProfile>();
    visit(&mut app, "d01.blv");
    map_event(&mut app, 51);
    let profile = app.world().resource::<HouseProfile>();
    assert!(profile.movie.is_none());
    assert_eq!(profile.notice, "Do you wish to leave Goblinwatch?");
    assert!(!app.world().contains_resource::<LoadRequest>());
}

#[test]
#[ignore = "uses the installed New Sorpigal direct transfer"]
fn dungeon_transition_does_not_intercept_unmarked_transfers() {
    let mut app = campaign();
    map_event(&mut app, 104);
    assert!(
        app.world()
            .contains_resource::<crate::mm6::prepare::loading::LoadRequest>()
    );
}

#[test]
#[ignore = "uses the New Sorpigal fountain EVT and installed DSFT"]
fn fountain_sparkles_only_on_the_drinker() {
    use crate::mm6::game::{
        events::reactions::{Kind, PortraitEffect},
        sound::effects::PlayUiSoundEvent,
    };
    use openmm_data::assets::portraits::{REWARD_SOUND, Sparkle};
    let mut app = campaign();
    app.add_message::<PortraitEffect>().add_message::<PlayUiSoundEvent>();
    app.world_mut().resource_mut::<Party>().active = 2;
    map_event(&mut app, 150);
    let w = app.world_mut();
    assert_eq!(w.resource::<Party>().members[2].attr_bonuses[0], 10);
    let events = w.resource_mut::<Messages<PortraitEffect>>().drain().collect::<Vec<_>>();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].member, 2);
    assert_eq!(events[0].sparkle, Sparkle::Temporary);
    assert!(
        w.resource_mut::<Messages<Reaction>>()
            .drain()
            .any(|r| r.member == 2 && matches!(r.kind, Kind::Animation(91)))
    );
    assert!(
        w.resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .any(|r| r.sound_id == REWARD_SOUND)
    );
    let a = w.resource::<GameAssets>();
    for group in ["over01", "over02", "over03"] {
        let frames = a.data().dsft.group(group);
        assert_eq!(frames.len(), 6);
        for f in frames {
            let image = a
                .lod()
                .sprite_with_palette(&f.sprite_name().unwrap(), f.palette_id as u16)
                .unwrap();
            assert_eq!((image.width(), image.height()), (69, 90));
        }
    }
    assert_eq!(Sparkle::Temporary.frame(0., 12), Some(0));
    assert_eq!(Sparkle::Temporary.frame(0.75, 12), None);
    assert!(w.resource::<WorldState>().game_vars.has_autonote(3));
    assert_eq!(w.resource::<UiState>().footer.text(), "+10 Might temporary.");
    map_event(&mut app, 150);
    assert_eq!(app.world().resource::<UiState>().footer.text(), "Refreshing!");
    assert!(app.world().resource::<Messages<PortraitEffect>>().is_empty());
}

#[test]
#[ignore = "uses installed MM6 global events"]
fn sleep_dispatches_nicolai_departure_once() {
    let mut app = campaign();
    let w = app.world_mut();
    w.resource_mut::<UiState>().mode = UiMode::World;
    w.resource_mut::<ActiveSave>()
        .npcs
        .iter_mut()
        .find(|npc| npc.id == 13)
        .unwrap()
        .hired = true;
    w.resource_mut::<WorldState>().game_vars.set_qbit(90);
    w.resource_mut::<GameTime>().advance_minutes(5);
    app.update();
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(90));
    app.world_mut().resource_mut::<GameTime>().finish_sleep();
    app.update();
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(!vars.has_qbit(90) && vars.has_qbit(95));
    assert!(
        !app.world()
            .resource::<ActiveSave>()
            .npcs
            .iter()
            .find(|npc| npc.id == 13)
            .unwrap()
            .hired
    );
    app.world_mut().resource_mut::<WorldState>().game_vars.clear_qbit(95);
    app.update();
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(95));
}

#[test]
#[ignore = "uses installed MM6 house records"]
fn throne_entry_serves_a_sentence_at_the_reputation_boundary() {
    use crate::mm6::game::ui::HouseProfile;
    let mut app = campaign();
    let w = app.world_mut();
    let now = w.resource::<GameTime>().total_minutes();
    let hour = w.resource::<GameTime>().hour();
    let id = *w
        .resource::<MapEvents>()
        .houses
        .as_ref()
        .unwrap()
        .houses
        .iter()
        .find(|(_, h)| (18..=23).contains(&h.picture_id) && h.open_at(hour))
        .unwrap()
        .0;
    for (rep, destination) in [(-999, id), (-1000, 167)] {
        let w = app.world_mut();
        w.resource_mut::<UiState>().mode = UiMode::World;
        w.resource_mut::<WorldState>().game_vars.reputation = rep;
        w.resource_mut::<EventQueue>()
            .push_single(openmm_data::evt::GameEvent::SpeakInHouse { house_id: id });
        app.update();
        assert_eq!(app.world().resource::<HouseProfile>().id, destination);
    }
    assert_eq!(app.world().resource::<GameTime>().total_minutes() - now, 336 * 1440);
    assert_eq!(app.world().resource::<WorldState>().game_vars.reputation, 0);
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(83))
    );
}

#[test]
#[ignore = "installed MM6 NPC and map scripts"]
fn greeting_checks_reputation_and_skips_hired_npcs() {
    use crate::mm6::game::events::reactions::Kind;
    let mut app = campaign();
    for (reputation, hired, expected) in [(0, false, Some(22)), (-1, false, Some(23)), (-1, true, None)] {
        let w = app.world_mut();
        w.resource_mut::<Party>().active = 2;
        w.resource_mut::<WorldState>().game_vars.reputation = reputation;
        w.resource_mut::<ActiveSave>()
            .npcs
            .iter_mut()
            .find(|r| r.id == 2)
            .unwrap()
            .hired = hired;
        w.resource_mut::<UiState>().mode = UiMode::World;
        w.resource_mut::<EventQueue>()
            .push_single(openmm_data::evt::GameEvent::SpeakNPC { npc_id: 2 });
        app.update();
        let events = app
            .world_mut()
            .resource_mut::<Messages<Reaction>>()
            .drain()
            .map(|event| {
                assert_eq!(event.member, 2);
                let Kind::Animation(id) = event.kind else { panic!() };
                id
            })
            .collect::<Vec<_>>();
        assert_eq!(events, expected.into_iter().collect::<Vec<_>>());
    }
}
