use super::*;
use crate::mm6::game::sound::effects::{PlaySpeechEvent, PlayUiSoundEvent, Speaker, Speech, test_hud};

fn service_app() -> App {
    let data = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let mut app = App::new();
    app.insert_resource(test_hud())
        .insert_resource(data)
        .insert_resource(save)
        .insert_resource(Time::<()>::default())
        .init_resource::<WorldState>()
        .init_resource::<Party>()
        .init_resource::<EventQueue>()
        .init_resource::<Assets<Image>>()
        .init_resource::<GameTime>()
        .init_resource::<UiState>()
        .add_message::<HouseAction>()
        .add_message::<Reaction>()
        .add_message::<PlaySpeechEvent>()
        .add_systems(Update, handle);
    app
}
fn enter(app: &mut App, id: u32, screen: &str) {
    let world = app.world_mut();
    world.resource_mut::<UiState>().mode = UiMode::Building;
    let data = world.resource::<GameAssets>();
    let mut profile = HouseProfile { id, ..default() };
    profile.init_services(screen, &data.data().text);
    add_services(
        &mut profile,
        screen,
        data,
        &world.resource::<WorldState>().game_vars,
        world.resource::<Party>(),
        Some(world.resource::<GameTime>()),
        world.resource::<ActiveSave>(),
    );
    world.insert_resource(profile);
}
fn click(app: &mut App, index: usize) {
    app.world_mut().write_message(HouseAction::Choose(index));
    app.update();
}

#[test]
#[ignore = "requires installed MM6 data"]
fn native_services_use_the_live_world_and_existing_transition_queue() {
    let mut app = service_app();
    enter(&mut app, 113, "bank");
    click(&mut app, 0);
    for command in [HouseAction::Digit(5), HouseAction::Digit(0), HouseAction::Confirm] {
        app.world_mut().write_message(command);
    }
    app.update();
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.bank_gold), (150, 50));
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 0;
    enter(&mut app, 92, "tavern");
    click(&mut app, 0);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.food, vars.gold), (6, 148));
    click(&mut app, 0);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 148);
    let mut clock = app.world_mut().resource_mut::<GameTime>();
    while clock.day_of_week() != 0 {
        clock.advance_hours(24.);
    }
    let before = clock.total_minutes();
    // A non-speaking passenger recovers on the coach to Castle Ironfist.
    let passenger = &mut app.world_mut().resource_mut::<Party>().members[2];
    passenger.hp = 1;
    passenger.conditions = 1 << 1;
    app.world_mut().resource_mut::<ActiveSave>().party.characters[2].recovery_delay = 100;
    enter(&mut app, 48, "travel");
    click(&mut app, 0);
    let world = app.world_mut();
    let vars = &world.resource::<WorldState>().game_vars;
    assert_eq!(vars.gold, 123);
    let passenger = &world.resource::<Party>().members[2];
    let saved = &world.resource::<ActiveSave>().party.characters[2];
    assert_eq!((passenger.hp, passenger.conditions), (passenger.max_hp, 0));
    assert_eq!((saved.hp, saved.recovery_delay), (i32::from(passenger.hp), 0));
    assert_eq!(world.resource::<GameTime>().total_minutes(), before + 2 * 24 * 60);
    assert_eq!(world.resource::<UiState>().mode, UiMode::Building);
    world
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(1499));
    click(&mut app, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, 123);
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(1));
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<UiState>().mode, UiMode::World);
    let event = world.resource_mut::<EventQueue>().pop().unwrap();
    assert!(
        matches!(&event.steps[0].event,GameEvent::MoveToMap{map_name,x:14317,y:2696,z:96,direction:1024,..} if map_name=="outd3.odm")
    );

    let member = &mut world.resource_mut::<Party>().members[0];
    member.hp = 1;
    member.conditions = 1;
    world.resource_mut::<WorldState>().game_vars.gold = 10000;
    enter(&mut app, 69, "temple");
    click(&mut app, 1);
    assert_eq!(app.world().resource::<ActiveSave>().party.reputation, 200);
    click(&mut app, 0);
    let member = &app.world().resource::<Party>().members[0];
    assert_eq!((member.hp, member.conditions), (member.max_hp, 0));
    let after = app.world().resource::<ActiveSave>().party.gold;
    assert!(after < 10000);
    click(&mut app, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after);
    enter(&mut app, 92, "tavern");
    let before = app.world().resource::<GameTime>().total_minutes();
    click(&mut app, 1);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after - 3);
    assert!(app.world().resource::<GameTime>().total_minutes() > before);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::World);
    enter(&mut app, 42, "general_store");
    let services = &app.world().resource::<HouseProfile>().services;
    assert_eq!(
        services.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(),
        ["Buy", "Sell"]
    );
    click(&mut app, 1);
    let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
        panic!()
    };
    let (slot, price) = items
        .iter()
        .enumerate()
        .find_map(|(i, row)| match row.as_ref()?.quote {
            crate::mm6::game::ui::house::Quote::Price(price) => Some((i, price)),
            _ => None,
        })
        .unwrap();
    app.add_message::<PlayUiSoundEvent>();
    for expected in [vec![200], vec![]] {
        app.world_mut().write_message(HouseAction::ServiceItem(slot));
        app.update();
        assert_eq!(sounds(&mut app), expected);
    }
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after - 3 + price);
    assert!(
        app.world().resource::<ActiveSave>().party.characters[0]
            .pack_item(slot)
            .is_none()
    );
    enter(&mut app, 137, "guild");
    let data = app.world().resource::<GameAssets>();
    let services = &data.data().houses.as_ref().unwrap().services;
    let offer = services.membership(381).unwrap();
    assert_eq!((services.guild_award(137), offer.award, offer.fee), (Some(64), 64, 100));
}

#[test]
#[ignore = "installed New Sorpigal training and boat services"]
fn training_charges_once_per_level_and_travel_rechecks_departure() {
    let mut app = service_app();
    app.world_mut().resource_mut::<GameTime>().set_clock("04:59");
    let before = app.world().resource::<GameTime>().total_minutes();
    let mut party = app.world_mut().resource_mut::<Party>();
    let member = &mut party.members[0];
    member.level = 14;
    member.experience = required_xp(15);
    member.class = crate::mm6::game::player::party::class::Class::from_id(0).unwrap();
    member.set_skill(openmm_data::enums::EvtVariable::SKILL_MERCHANT, 0);
    let points = member.skill_points;
    party.members[1].conditions = 1 << 1;
    enter(&mut app, 79, "training");
    click(&mut app, 0);
    assert_eq!(app.world().resource::<Party>().members[0].level, 15);
    assert_eq!(app.world().resource::<Party>().members[0].skill_points, points + 6);
    assert_eq!(app.world().resource::<Party>().members[1].conditions, 0);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 60);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 1000;
    click(&mut app, 0);
    assert_eq!(app.world().resource::<Party>().members[0].level, 15);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 1000);
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), before + 10321);
    let mut clock = app.world_mut().resource_mut::<GameTime>();
    while clock.day_of_week() != 1 {
        clock.advance_minutes(1440);
    }
    enter(&mut app, 57, "travel");
    assert_eq!(app.world().resource::<HouseProfile>().services.len(), 1);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1440);
    let now = app.world().resource::<GameTime>().total_minutes();
    click(&mut app, 0);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 1000);
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), now);
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
}

#[test]
#[ignore = "installed New Sorpigal weapon and spell shops"]
fn browsing_keeps_purchases_sold_until_the_first_minute_past_refill() {
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    app.world_mut().resource_mut::<GameTime>().set_clock("09:00");
    let browse = |app: &mut App| {
        enter(app, 1, "weapon_shop");
        click(app, 0);
        let Page::Goods { offers, .. } = &app.world().resource::<HouseProfile>().page else {
            panic!("missing shop rack")
        };
        offers[0].as_ref().map(|offer| offer.id)
    };
    let id = browse(&mut app).unwrap();
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert!(
        app.world().resource::<ActiveSave>().party.characters[0]
            .item_ids()
            .any(|n| n == id)
    );
    assert_eq!(browse(&mut app), None);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(2 * 1440);
    assert_eq!(browse(&mut app), None);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    assert!(browse(&mut app).is_some());
    let gold = app.world().resource::<WorldState>().game_vars.gold;
    // Outsiders cannot browse, so nothing generates this row for them.
    // Stock it here instead of relying on the installed new.lod.
    app.world_mut().resource_scope(|world, mut save: Mut<ActiveSave>| {
        let now = world.resource::<GameTime>().ticks();
        let assets = world.resource::<GameAssets>().assets();
        assert_eq!(save.party.refill_shop(assets, 137, now, &mut 0, |_| 0), Some(true));
    });
    enter(&mut app, 137, "guild");
    click(&mut app, 0);
    let book = app
        .world()
        .resource::<ActiveSave>()
        .party
        .shop_item(137, Stock::Guild, 0)
        .unwrap();
    assert!((300..344).contains(&book));
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, gold);
    assert_eq!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .shop_item(137, Stock::Guild, 0),
        Some(book)
    );
}

/// Effects first, then spoken lines in request order.
fn sounds(app: &mut App) -> Vec<u32> {
    let mut ids: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<PlayUiSoundEvent>>()
        .drain()
        .map(|m| m.sound_id)
        .collect();
    ids.extend(speakers(app).into_iter().map(|(_, id)| id));
    ids
}
fn speakers(app: &mut App) -> Vec<(Speaker, u32)> {
    app.world_mut()
        .resource_mut::<Messages<PlaySpeechEvent>>()
        .drain()
        .map(|m| (m.speaker, m.sound_id))
        .collect()
}

#[test]
#[ignore = "installed MM6 shops and Audio.snd"]
fn house_audio_buy_and_leave() {
    use bevy::audio::Decodable;
    let mut app = service_app();
    app.add_message::<PlayUiSoundEvent>()
        .init_resource::<audio::Visit>()
        .add_systems(Update, audio::update.after(handle));
    let assets = app.world().resource::<GameAssets>();
    let mut manager = crate::mm6::game::sound::SoundManager::from_game_assets(assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    let db = assets.data().houses.as_ref().unwrap();
    let greet = db.movies[&db.houses[&1].picture_id].enter_sound().unwrap();
    let layers = app.world().resource::<crate::mm6::screens::runtime::ScreenLayers>();
    let bindings = &layers.screens["ingame"].feedback_sounds;
    for (cue, id) in [
        (FeedbackSound::HouseEntered, 6),
        (FeedbackSound::HouseExited, 7),
        (FeedbackSound::GoldChanged, 200),
        (FeedbackSound::TempleHealed, 202),
        (FeedbackSound::ItemPickedUp, 212),
    ] {
        let sound = assets.dsounds().unwrap().get_by_name(&bindings[&cue]).unwrap();
        assert_eq!(sound.sound_id, id);
    }
    for id in [6, 7, 200, greet, greet + 1, greet + 2, greet + 3] {
        let clip = manager
            .load_sound(id, &mut audio)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert!(
            audio.get(&clip).unwrap().decoder().any(|sample| sample.abs() > 0.001),
            "silent {id}"
        );
    }
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.world_mut().resource_mut::<GameTime>().set_clock("09:00");
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 0;
    enter(&mut app, 1, "weapon_shop");
    app.update();
    assert_eq!(sounds(&mut app), [6, greet]);
    click(&mut app, 0);
    app.world_mut().write_message(HouseAction::Inspect(0));
    app.update();
    assert!(sounds(&mut app).is_empty());
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert_eq!(sounds(&mut app), [greet + 1]);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 500;
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert_eq!(sounds(&mut app), [200]);
    // A replayed purchase on the empty slot cannot charge or sound twice.
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert!(sounds(&mut app).is_empty());
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.world_mut().remove_resource::<HouseProfile>();
    app.update();
    assert_eq!(sounds(&mut app), [7, greet + 3]);
    app.update();
    assert!(sounds(&mut app).is_empty());
}

fn greeting_app() -> App {
    use crate::mm6::game::{
        events::{reactions, scripting::dispatch::process_events},
        save::campaign_tests::campaign,
        sound::SoundManager,
    };
    let mut app = campaign();
    let manager = SoundManager::from_game_assets(app.world().resource::<GameAssets>()).unwrap();
    app.insert_resource(manager)
        .insert_resource(test_hud())
        .add_message::<PlayUiSoundEvent>()
        .add_message::<PlaySpeechEvent>()
        .init_resource::<audio::Visit>()
        .add_systems(Update, (audio::update, reactions::update).chain().after(process_events));
    app.world_mut().resource_mut::<Party>().active = 2;
    app
}

#[test]
#[ignore = "installed MM6 voices and street residents"]
fn outdoor_greeting_plays_once_for_the_selected_member() {
    use crate::mm6::game::events::{GENERATED_NPC_ID_BASE, MapEvents};
    let mut app = greeting_app();
    let npc = openmm_data::GeneratedNpc::for_actor(app.world().resource::<GameAssets>().data(), "oute3", 0, false);
    let npc_id = GENERATED_NPC_ID_BASE;
    app.world_mut()
        .resource_mut::<MapEvents>()
        .generated_npcs
        .insert(npc_id, npc);
    app.world_mut()
        .resource_mut::<EventQueue>()
        .push_single(GameEvent::SpeakNPC { npc_id });
    app.update();
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::NpcDialogue);
    let lines = speakers(&mut app);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].0, Speaker::Member(2));
    app.update();
    assert!(sounds(&mut app).is_empty());
}

#[test]
#[ignore = "installed MM6 houses"]
fn house_audio_leaves_direct_greetings_to_speak_npc() {
    for count in [1, 2] {
        let mut app = greeting_app();
        enter(&mut app, 204, "building");
        app.world_mut().resource_mut::<HouseProfile>().residents =
            (2..2 + count).map(|id| (id, format!("Resident {id}"))).collect();
        app.update();
        let mut lines = speakers(&mut app);
        assert_eq!(sounds(&mut app), [6]);
        if let Some(id) = app.world().resource::<HouseProfile>().sole_resident() {
            // The overlay can queue the conversation a frame after the door opens.
            assert!(lines.is_empty(), "premature greeting: {lines:?}");
            app.world_mut().resource_mut::<EventQueue>().speak_to(id);
            app.update();
            assert_eq!(app.world().resource::<UiState>().mode, UiMode::NpcDialogue);
            lines = speakers(&mut app);
        }
        assert_eq!(lines.len(), 1, "{count} residents: {lines:?}");
        assert_eq!(lines[0].0, Speaker::Member(2));
    }
}

#[test]
#[ignore = "installed MM6 voices and shops"]
fn house_audio_rude_reply_and_resident_greeting() {
    use crate::mm6::game::{events::reactions, sound::SoundManager};
    use bevy::audio::Decodable;
    let mut app = service_app();
    let manager = SoundManager::from_game_assets(app.world().resource::<GameAssets>()).unwrap();
    app.insert_resource(manager)
        .add_message::<PlayUiSoundEvent>()
        .init_resource::<audio::Visit>()
        .add_systems(Update, (audio::update, reactions::update).chain().after(handle));
    let mut clips = Assets::<AudioSource>::default();
    let spoken = |app: &mut App, clips: &mut Assets<AudioSource>, ids: &[u32]| {
        assert_eq!(ids.len(), 1, "{ids:?}");
        assert!(openmm_data::assets::portraits::is_character_voice(ids[0]));
        let clip = app
            .world_mut()
            .resource_mut::<SoundManager>()
            .load_sound(ids[0], clips)
            .unwrap();
        assert!(clips.get(&clip).unwrap().decoder().any(|sample| sample.abs() > 0.001));
    };
    let mut party = app.world_mut().resource_mut::<Party>();
    for (i, m) in party.members.iter_mut().enumerate() {
        m.hp = if i == 0 { 10 } else { 0 };
    }
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10001;
    enter(&mut app, 1, "weapon_shop");
    app.update();
    assert_eq!(sounds(&mut app), [6, 33301]);
    for mode in [UiMode::NpcDialogue, UiMode::Building] {
        app.world_mut().resource_mut::<UiState>().mode = mode;
        app.update();
        assert!(sounds(&mut app).is_empty());
    }
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
    assert_eq!(sounds(&mut app), [7, 33303]);
    // The owner is still talking at the 384-tick mark, so the reply waits for the line to end.
    let line = app
        .world_mut()
        .spawn(Speech {
            speaker: Speaker::Owner,
            sound_id: 33303,
        })
        .id();
    for seconds in [2, 1, 1, 1] {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(seconds));
        if app.world().resource::<Time>().elapsed_secs() == 5. {
            app.world_mut().despawn(line);
        }
        app.update();
        let said = speakers(&mut app);
        if app.world().resource::<Time>().elapsed_secs() == 5. {
            assert_eq!(said.len(), 1);
            assert_eq!(said[0].0, Speaker::Member(0));
            spoken(&mut app, &mut clips, &[said[0].1]);
        } else {
            assert!(said.is_empty(), "{said:?}");
        }
    }
    enter(&mut app, 204, "building");
    app.update();
    let ids = sounds(&mut app);
    assert_eq!(ids.first(), Some(&6));
    spoken(&mut app, &mut clips, &ids[1..]);
}

#[test]
#[ignore = "requires installed MM6 data"]
fn changing_pupil_refreshes_an_open_lesson_before_acceptance() {
    use crate::mm6::{game::actors::npc_dialogue::NpcProfile, screens::PropertySource};
    let mut app = service_app();
    let world = app.world_mut();
    world.resource_mut::<UiState>().mode = UiMode::NpcDialogue;
    world.resource_mut::<WorldState>().game_vars.gold = 4000;
    world.resource_mut::<Party>().members[0].skills[0] = 0;
    world.resource_mut::<Party>().members[1].skills[0] = 4;
    world.insert_resource(NpcProfile {
        topics: vec![(200, "Staff".into())],
        ..default()
    });
    world.write_message(HouseAction::Offer(200));
    app.update();
    let npc = app.world().resource::<NpcProfile>();
    assert!(npc.greeting_text.is_some() && npc.resolve("topic_0").is_none());
    app.world_mut().write_message(HouseAction::Select(None));
    app.update();
    let npc = app.world().resource::<NpcProfile>();
    assert_eq!(
        npc.resolve("topic_0").as_deref(),
        Some("Become Expert in Staff for 2000 gold")
    );
    for key in ["topic_1", "topic_2", "day_topic", "invitation"] {
        assert!(npc.resolve(key).is_none());
    }
    for cmd in [
        HouseAction::Select(Some(0)),
        HouseAction::Accept,
        HouseAction::Select(Some(1)),
        HouseAction::Accept,
        HouseAction::Accept,
    ] {
        app.world_mut().write_message(cmd);
    }
    app.update();
    let party = app.world().resource::<Party>();
    assert_eq!((party.members[0].skills[0], party.members[1].skills[0]), (0, 0x44));
    let saved = &app.world().resource::<ActiveSave>().party;
    assert_eq!((saved.gold, saved.characters[1].skills[0]), (2000, 0x44));
}

#[test]
#[ignore = "requires installed MM6 data"]
fn cycling_portraits_preserves_training_visit_pack_and_bank_entry() {
    let mut app = service_app();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    for member in &mut app.world_mut().resource_mut::<Party>().members[..2] {
        member.level = 14;
        member.experience = required_xp(14);
        member.class = crate::mm6::game::player::party::class::Class::from_id(0).unwrap();
        member.set_skill(openmm_data::enums::EvtVariable::SKILL_MERCHANT, 0);
    }
    enter(&mut app, 79, "training");
    let house = app.world().resource::<HouseProfile>();
    assert_eq!(house.services.len(), 1);
    assert_eq!(house.services[0].label, "Train to level 15 for 140 gold");
    app.world_mut().write_message(HouseAction::Select(None));
    click(&mut app, 0);
    assert!(
        app.world()
            .resource::<UiState>()
            .footer
            .text()
            .ends_with("is now Level 15 and has earned 6 Skill Points!")
    );
    let elapsed = app.world().resource::<GameTime>().total_minutes();
    let party = app.world().resource::<Party>();
    assert_eq!((party.members[0].level, party.members[1].level), (14, 15));
    app.world_mut().write_message(HouseAction::Select(Some(0)));
    click(&mut app, 0);
    assert_eq!(elapsed, app.world().resource::<GameTime>().total_minutes());
    let saved = &app.world().resource::<ActiveSave>().party;
    assert_eq!(
        (saved.gold, saved.characters[0].level, saved.characters[1].level),
        (9720, 15, 15)
    );
    enter(&mut app, 42, "general_store");
    click(&mut app, 1);
    app.world_mut().write_message(HouseAction::Select(Some(3)));
    app.update();
    assert!(matches!(
        app.world().resource::<HouseProfile>().page,
        Page::Pack { recipient: 3, .. }
    ));
    enter(&mut app, 113, "bank");
    for cmd in [
        HouseAction::Select(None),
        HouseAction::Choose(0),
        HouseAction::Digit(1),
        HouseAction::Digit(4),
        HouseAction::Confirm,
    ] {
        app.world_mut().write_message(cmd);
    }
    app.update();
    assert_eq!(app.world().resource::<Party>().active, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, 9706);
}

#[test]
#[ignore = "requires installed MM6 data"]
fn incapacitated_portraits_can_receive_treatment_but_cannot_train() {
    let mut app = service_app();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    let mut party = app.world_mut().resource_mut::<Party>();
    for member in &mut party.members[..2] {
        member.level = 1;
        member.experience = 1000;
        member.conditions = 1 << 12;
        member.hp = 0;
    }
    enter(&mut app, 79, "training");
    app.world_mut().write_message(HouseAction::Select(None));
    click(&mut app, 0);
    assert!(
        app.world()
            .resource::<UiState>()
            .footer
            .text()
            .ends_with("is in no condition to do anything")
    );
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 10000);
    enter(&mut app, 69, "temple");
    assert_eq!(app.world().resource::<HouseProfile>().services.len(), 2);
    click(&mut app, 0);
    let party = app.world().resource::<Party>();
    assert_eq!((party.members[0].conditions, party.members[1].conditions), (1 << 12, 0));
    enter(&mut app, 79, "training");
    click(&mut app, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[1].level, 2);
}

#[test]
#[ignore = "installed MM6 travel, training, banking and temple data"]
fn house_audio_follows_service_result_and_active_portrait() {
    use crate::mm6::game::events::reactions::Kind;
    let mut app = service_app();
    app.add_message::<PlayUiSoundEvent>();
    app.world_mut().resource_mut::<Party>().active = 2;
    let line = |app: &App, id, slot| {
        let db = app.world().resource::<GameAssets>().data().houses.as_ref().unwrap();
        db.movies[&db.houses[&id].picture_id].enter_sound().unwrap() + slot - 1
    };
    let reaction = |app: &mut App| {
        app.world_mut()
            .resource_mut::<Messages<Reaction>>()
            .drain()
            .map(|r| match r.kind {
                Kind::Animation(id) => (r.member, id),
                _ => panic!(),
            })
            .collect::<Vec<_>>()
    };
    enter(&mut app, 113, "bank");
    click(&mut app, 0);
    for cmd in [HouseAction::Digit(5), HouseAction::Confirm] {
        app.world_mut().write_message(cmd);
    }
    app.update();
    assert_eq!(reaction(&mut app), [(2, 81)]);
    assert_eq!(sounds(&mut app), [200]);
    let mut party = app.world_mut().resource_mut::<Party>();
    party.members[2].experience = 0;
    party.members[2].level = 1;
    enter(&mut app, 79, "training");
    click(&mut app, 0);
    assert_eq!(sounds(&mut app), [line(&app, 79, 3)]);
    assert!(reaction(&mut app).is_empty());
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 0;
    enter(&mut app, 69, "temple");
    click(&mut app, 1);
    assert_eq!(sounds(&mut app), [line(&app, 69, 2)]);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 1000;
    click(&mut app, 1);
    assert_eq!(sounds(&mut app), [200]);
    assert_eq!(reaction(&mut app), [(2, 83)]);
    for (house, cue) in [(48, 71), (57, 72)] {
        for _ in 0..7 {
            enter(&mut app, house, "travel");
            if !app.world().resource::<HouseProfile>().services.is_empty() {
                break;
            }
            app.world_mut().resource_mut::<GameTime>().advance_hours(24.);
        }
        app.world_mut().resource_mut::<WorldState>().game_vars.gold = 0;
        click(&mut app, 0);
        assert_eq!(sounds(&mut app), [line(&app, house, 3)]);
        assert!(reaction(&mut app).is_empty());
        app.world_mut().resource_mut::<WorldState>().game_vars.gold = 1000;
        click(&mut app, 0);
        assert_eq!(sounds(&mut app), [200, line(&app, house, 2)]);
        assert_eq!(reaction(&mut app), [(2, cue)]);
        let delay = if house == 48 { 1500 } else { 2500 };
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(delay - 1));
        app.update();
        assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(1));
        app.update();
        assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_some());
    }
}

#[test]
#[ignore = "requires installed MM6 data"]
fn active_portrait_changes_temples_and_departures_and_bank_prompts() {
    use crate::mm6::screens::PropertySource;
    let mut app = service_app();
    let mut party = app.world_mut().resource_mut::<Party>();
    party.members[0].conditions = 1 << 12;
    party.members[1].conditions = 0;
    party.members[1].hp = party.members[1].max_hp;
    party.members[1].sp = party.members[1].max_sp;
    let mut clock = app.world_mut().resource_mut::<GameTime>();
    while clock.day_of_week() != 0 {
        clock.advance_hours(24.);
    }
    enter(&mut app, 48, "travel");
    assert!(app.world().resource::<HouseProfile>().services.is_empty());
    app.world_mut().write_message(HouseAction::Select(None));
    app.update();
    assert!(!app.world().resource::<HouseProfile>().services.is_empty());
    enter(&mut app, 69, "temple");
    let house = app.world().resource::<HouseProfile>();
    assert_eq!(house.resolve("service_0").as_deref(), Some(""));
    assert_eq!(house.resolve("service_1").as_deref(), Some("Donate"));
    app.world_mut().write_message(HouseAction::Select(Some(0)));
    app.update();
    let house = app.world().resource::<HouseProfile>();
    assert!(house.resolve("service_0").unwrap().starts_with("Heal "));
    enter(&mut app, 113, "bank");
    click(&mut app, 1);
    app.world_mut().write_message(HouseAction::Digit(2));
    app.update();
    let bank = app.world().resource::<HouseProfile>();
    assert_eq!(bank.resolve("service_0").as_deref(), Some("Withdraw\nHow Much?"));
    assert_eq!(bank.resolve("service_1"), None);
    assert_eq!(bank.resolve("amount").as_deref(), Some("2_"));
    assert_eq!(bank.resolve("balance").as_deref(), Some("Balance: 0"));
}

#[test]
#[ignore = "installed MM6 shop and sound tables"]
fn house_audio_ron_override_can_replace_or_mute_gold() {
    use crate::mm6::screens::{Screen, runtime::ScreenLayers};
    let mut app = service_app();
    app.add_message::<PlayUiSoundEvent>();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    app.world_mut().resource_mut::<GameTime>().set_clock("09:00");
    enter(&mut app, 1, "weapon_shop");
    click(&mut app, 0);
    for (slot, name, expected) in [(0, "pickup", vec![212]), (1, "", vec![])] {
        let ron = format!(r#"(id:"weapon_shop",feedback_sounds:{{GoldChanged:"{name}"}})"#);
        let screen: Screen = ron::from_str(&ron).unwrap();
        let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
        if slot == 0 {
            layers.order.push(screen.id.clone());
        }
        layers.screens.insert(screen.id.clone(), screen);
        let before = app.world().resource::<WorldState>().game_vars.gold;
        app.world_mut().write_message(HouseAction::Buy(slot));
        app.update();
        assert!(app.world().resource::<WorldState>().game_vars.gold < before);
        assert_eq!(sounds(&mut app), expected);
    }
}

#[test]
#[ignore = "installed MM6 temple and spell records"]
fn temple_rewards_use_each_donor_and_survive_party_roundtrip() {
    use openmm_data::save::{
        SaveParty,
        buffs::{PartyBuff, Personal},
    };
    let mut app = service_app();
    app.insert_resource(GameTime::from_ticks(1440 * 256));
    let now = app.world().resource::<GameTime>().total_minutes();
    assert_eq!(app.world().resource::<GameTime>().day_of_week(), 1);
    let vars = &mut app.world_mut().resource_mut::<WorldState>().game_vars;
    vars.reputation = 1001;
    vars.gold = 0;
    enter(&mut app, 69, "temple");
    click(&mut app, 1);
    assert_eq!(app.world().resource::<HouseProfile>().donations, [0; 4]);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    click(&mut app, 1);
    app.world_mut().write_message(HouseAction::Select(Some(2)));
    click(&mut app, 1);
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .buff(PartyBuff::GuardianAngel, now)
            .is_none()
    );
    click(&mut app, 1);
    assert_eq!(app.world().resource::<HouseProfile>().donations, [1, 0, 2, 0]);
    let saved = SaveParty::parse(&app.world().resource::<ActiveSave>().party.to_bytes());
    assert_eq!(saved.buff(PartyBuff::GuardianAngel, now).unwrap().mastery, 3);
    assert!(saved.buff(PartyBuff::GuardianAngel, now + 120).is_none());
    assert!(saved.buff(PartyBuff::Magic, now).is_some());
    assert!(
        saved
            .characters
            .iter()
            .all(|c| c.personal(Personal::Bless, now) == Some(7))
    );
    enter(&mut app, 69, "temple");
    assert_eq!(app.world().resource::<HouseProfile>().donations, [0; 4]);
}

#[test]
#[ignore = "uses the installed news table and LOD directory"]
fn tavern_drink_unlocks_one_regional_tip_and_survives_reload() {
    use openmm_data::save::SaveParty;
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.world_mut().resource_mut::<WorldState>().map.name = openmm_data::utils::MapName::try_from("oute3.odm").unwrap();
    enter(&mut app, 92, "tavern");
    let gold = app.world().resource::<WorldState>().game_vars.gold;
    click(&mut app, 3);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, gold);
    assert!(app.world().resource::<HouseProfile>().reply.is_none());
    click(&mut app, 2);
    click(&mut app, 3);
    let text = app.world().resource::<HouseProfile>().reply.clone().unwrap();
    let data = app.world().resource::<GameAssets>().data();
    assert!(data.news_table.as_ref().unwrap().for_map(40).any(|n| n.text == text));
    let bytes = app.world().resource::<ActiveSave>().party.to_bytes();
    let saved = SaveParty::parse(&bytes);
    assert!(saved.had_drink(92) && !saved.had_drink(93));
    assert_eq!(saved.gold, gold - 2);
    app.world_mut().resource_mut::<ActiveSave>().party = saved;
    enter(&mut app, 92, "tavern");
    click(&mut app, 3);
    assert_eq!(app.world().resource::<HouseProfile>().reply.as_ref(), Some(&text));
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, gold - 3);
}

#[test]
#[ignore = "uses the installed MM6 class, skill and guild tables"]
fn guild_hides_known_and_forbidden_skills_and_rechecks_after_payment() {
    use crate::mm6::game::player::party::class::Class;
    use openmm_data::save::SaveParty;
    let mut app = service_app();
    let w = app.world_mut();
    let award = w
        .resource::<GameAssets>()
        .data()
        .houses
        .as_ref()
        .unwrap()
        .services
        .guild_award(137)
        .unwrap();
    for c in &mut w.resource_mut::<ActiveSave>().party.characters {
        c.grant_guild_award(award);
    }
    w.resource_mut::<WorldState>().game_vars.gold = 10000;
    let mut party = w.resource_mut::<Party>();
    party.members[0].class = Class::from_id(0).unwrap();
    party.members[1].class = Class::from_id(6).unwrap();
    party.members[1].skills[12] = 0x44;
    party.members[1].skills[13] = 0;
    enter(&mut app, 137, "guild");
    let visible = |app: &App| {
        app.world()
            .resource::<HouseProfile>()
            .services
            .iter()
            .enumerate()
            .filter_map(|(i, row)| match row.action {
                Service::Study(skill) if !row.label.is_empty() => Some((i, skill)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(visible(&app).is_empty());
    assert!(matches!(
        app.world().resource::<HouseProfile>().services[0].action,
        Service::Browse(Stock::Guild)
    ));
    app.world_mut().write_message(HouseAction::Select(None));
    app.update();
    assert!(!visible(&app).iter().any(|r| r.1 == 12));
    let row = visible(&app).into_iter().find(|r| r.1 == 13).unwrap().0;
    click(&mut app, row);
    let gold = app.world().resource::<WorldState>().game_vars.gold;
    assert!(gold < 10000);
    assert!(!visible(&app).iter().any(|r| r.1 == 13));
    click(&mut app, row);
    let save = SaveParty::parse(&app.world().resource::<ActiveSave>().party.to_bytes());
    assert_eq!(save.gold, gold);
    assert_eq!(save.characters[1].skills[13], 1);
}

#[test]
#[ignore = "uses the installed MM6 party inventory and sounds"]
fn shop_rejections_leave_backpack_and_gold_unchanged() {
    use crate::mm6::game::{events::reactions::Kind, ui::house::Quote};
    let mut app = service_app();
    app.add_message::<PlayUiSoundEvent>();
    let original = app.world().resource::<ActiveSave>().party.characters[0].to_bytes();
    for (row, quote, cue, sound) in [
        (2, Quote::WrongShop, 79, vec![27]),
        (4, Quote::NoServiceNeeded, 76, vec![]),
    ] {
        enter(&mut app, 1, "weapon_shop");
        click(&mut app, row);
        let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
            panic!()
        };
        let cell = items
            .iter()
            .position(|v| v.as_ref().is_some_and(|o| o.quote == quote))
            .unwrap();
        app.world_mut().write_message(HouseAction::InspectItem(cell));
        app.update();
        assert!(sounds(&mut app).is_empty());
        app.world_mut().write_message(HouseAction::ServiceItem(cell));
        app.update();
        assert_eq!(sounds(&mut app), sound);
        let r = app
            .world_mut()
            .resource_mut::<Messages<Reaction>>()
            .drain()
            .next()
            .unwrap();
        assert!(matches!(r.kind,Kind::Animation(n) if n==cue));
        assert_eq!(r.member, 0);
        assert!(!app.world().resource::<HouseProfile>().traded);
        assert_eq!(
            app.world().resource::<ActiveSave>().party.characters[0].to_bytes(),
            original
        );
        assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 200);
    }
}

#[test]
#[ignore = "installed MM6 shop and tavern"]
fn incapacitated_speaker_cannot_keep_a_shop_page_or_order_a_drink() {
    let mut app = service_app();
    app.world_mut().resource_mut::<Party>().members[1].conditions = 1 << 12;
    enter(&mut app, 42, "general_store");
    click(&mut app, 1);
    assert!(matches!(app.world().resource::<HouseProfile>().page, Page::Pack { .. }));
    app.world_mut().write_message(HouseAction::Select(Some(1)));
    app.update();
    let house = app.world().resource::<HouseProfile>();
    assert!(matches!(house.page, Page::Main));
    assert!(house.services.is_empty());
    assert!(house.notice.contains(&app.world().resource::<Party>().members[1].name));
    enter(&mut app, 92, "tavern");
    click(&mut app, 2);
    assert!(app.world().resource::<HouseProfile>().services.is_empty());
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 200);
    app.world_mut().write_message(HouseAction::Select(Some(0)));
    click(&mut app, 2);
    assert!(app.world().resource::<HouseProfile>().notice.is_empty());
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 199);
}

#[test]
#[ignore = "installed MM6 temple prices and character template"]
fn temple_treats_rest_resistant_conditions_without_resetting_fatigue() {
    let mut app = service_app();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 100000;
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    let mut p = app.world_mut().resource_mut::<ActiveSave>();
    for day in 1..=4 {
        p.party.missed_rest(day * 1440 + 180, || 30);
    }
    let c = &mut p.party.characters[0];
    c.class = 3;
    c.birth_year = 1140;
    c.level = 1;
    c.base_stats.fill(13);
    c.base_stats[3] = 15;
    let mask = c.condition_mask();
    assert_eq!(mask, (1 << 1) | (1 << 5));
    let mut party = app.world_mut().resource_mut::<Party>();
    let m = &mut party.members[0];
    m.conditions = mask;
    m.max_hp = 25;
    m.max_sp = 15;
    m.hp = 30;
    m.sp = 0;
    enter(&mut app, 69, "temple");
    click(&mut app, 0);
    let party = app.world().resource::<Party>();
    let m = &party.members[0];
    assert_eq!((m.conditions, m.hp, m.sp), (0, 24, 13));
    let saved = &app.world().resource::<ActiveSave>().party;
    assert_eq!(saved.characters[0].condition_mask(), 0);
    assert_eq!(saved.days_awake(), 4);
    for (house, condition, cured) in [
        (69, 0, true),
        (69, 10, true),
        (69, 11, true),
        (69, 12, true),
        (78, 14, false),
        (69, 14, true),
        (78, 15, false),
        (69, 15, true),
        (69, 16, false),
        (70, 16, true),
    ] {
        let mask = 1 << condition;
        app.world_mut().resource_mut::<Party>().members[0].conditions = mask;
        app.world_mut().resource_mut::<ActiveSave>().party.characters[0].sync_conditions(mask, 9000);
        let before = app.world().resource::<WorldState>().game_vars.gold;
        enter(&mut app, house, "temple");
        click(&mut app, 0);
        assert_eq!(app.world().resource::<WorldState>().game_vars.gold < before, cured);
        let expected = if cured { 0 } else { mask };
        assert_eq!(app.world().resource::<Party>().members[0].conditions, expected);
        assert_eq!(
            app.world().resource::<ActiveSave>().party.characters[0].condition_mask(),
            expected
        );
    }
}

#[test]
#[ignore = "requires installed MM6 house records and indoor map"]
fn oracle_exit_requires_the_live_cube_quest_and_uses_the_control_center_spawn() {
    let mut app = service_app();
    enter(&mut app, 170, "library");
    assert!(app.world().resource::<HouseProfile>().services.is_empty());
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(169);
    enter(&mut app, 170, "library");
    assert!(matches!(
        app.world().resource::<HouseProfile>().services[0].action,
        Service::EnterMap
    ));
    // A queued click cannot bypass the restriction.
    app.world_mut().resource_mut::<WorldState>().game_vars.clear_qbit(169);
    click(&mut app, 0);
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::Building);
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(169);
    click(&mut app, 0);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::World);
    assert!(!app.world().contains_resource::<HouseProfile>());
    let event = app.world_mut().resource_mut::<EventQueue>().pop().unwrap();
    assert!(matches!(&event.steps[0].event, GameEvent::MoveToMap {
        map_name, x: -9280, y: 4160, z: 196, direction: 0, house_id: 0, icon: 0, ..
    } if map_name == "sci-fi.blv"));
}

#[test]
#[ignore = "installed MM6 weapon shop and item tables"]
fn shop_repairs_then_identifies_loot_once_per_quote() {
    use crate::mm6::game::ui::house::Quote;
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut app = service_app();
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    let assets = app.world().resource::<GameAssets>().assets();
    assert!(c.receive_loot(assets, openmm_data::save::inventory::rewards::LootItem::Fixed(2)));
    let item = c.pack_item(0).unwrap();
    assert!(!item.identified());
    // Use a covered cell below the anchor for both quotes and purchases.
    let cell = SaveCharacter::COLUMNS;
    assert_eq!(c.pack_item_at(cell), Some(item));
    // A failed spell damages the actual loot record.
    assert_eq!(c.cast_on_item(item, 79, 1, 1, assets, |_| 99), Some(0));
    assert!(c.pack_item(0).unwrap().broken());
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0] = c;
    let mut gold = 10000;
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = gold;
    for row in [4, 3] {
        enter(&mut app, 1, "weapon_shop");
        click(&mut app, row);
        let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
            panic!()
        };
        let Quote::Price(price) = items[0].as_ref().unwrap().quote else {
            panic!()
        };
        assert!(price > 0);
        app.world_mut().write_message(HouseAction::InspectItem(cell));
        app.update();
        assert_eq!(app.world().resource::<WorldState>().game_vars.gold, gold);
        gold -= price;
        for _ in 0..2 {
            app.world_mut().write_message(HouseAction::ServiceItem(cell));
            app.update();
            let saved = &app.world().resource::<ActiveSave>().party;
            assert_eq!(saved.gold, gold);
            let current = saved.characters[0].pack_item(0).unwrap();
            assert_eq!(current.id, item.id);
            assert!(!current.broken());
            assert_eq!(current.identified(), row == 3);
            let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
                panic!()
            };
            let offer = items[0].as_ref().unwrap();
            assert_eq!(offer.item, current);
            assert_eq!(offer.quote, Quote::NoServiceNeeded);
        }
    }
}

fn open_native_topics(app: &mut App, id: i32) {
    use crate::mm6::game::{actors::npc_dialogue::NpcProfile, events::MapEvents};
    let world = app.world_mut();
    let assets = world.resource::<GameAssets>();
    let events = MapEvents {
        global: Some(openmm_data::EvtFile::parse(assets.assets(), "global").unwrap()),
        npc_table: assets.data().street_npcs.clone(),
        ..default()
    };
    let mut profile = NpcProfile { id, ..default() };
    profile.refresh_topics(&events, assets, &world.resource::<WorldState>().game_vars);
    world.resource_mut::<UiState>().mode = UiMode::NpcDialogue;
    world.insert_resource(profile);
}

fn ask_native(app: &mut App, topic: u16) {
    use crate::mm6::game::actors::npc_dialogue::NpcProfile;
    assert!(
        app.world()
            .resource::<NpcProfile>()
            .topics
            .iter()
            .any(|(id, _)| *id == topic)
    );
    app.world_mut().write_message(HouseAction::Offer(topic));
    app.update();
}

#[test]
#[ignore = "uses the installed Seer, items and native topic data"]
fn native_topics_recover_only_missing_items_and_renew_once_per_month() {
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    open_native_topics(&mut app, 9);
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(177);
    for _ in 0..2 {
        ask_native(&mut app, 45);
        assert_eq!(app.world().resource::<WorldState>().game_vars.item_count(544), 1);
    }
    for expected in [false, true] {
        let vars = &mut app.world_mut().resource_mut::<WorldState>().game_vars;
        vars.set_qbit(205);
        vars.set_qbit(206);
        ask_native(&mut app, 41);
        let vars = &app.world().resource::<WorldState>().game_vars;
        assert_eq!(vars.has_qbit(205), expected);
        assert_eq!(vars.has_qbit(206), expected);
    }
    app.insert_resource(GameTime::from_calendar(1165, 1, 1, 10, 0));
    ask_native(&mut app, 41);
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(206));
}

#[test]
#[ignore = "uses installed bounty NPCs, monster levels and hirelings"]
fn native_topics_bounty_kill_credit_pays_only_once() {
    use openmm_data::save::party::towns::Bounty;
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.insert_resource(HouseProfile { id: 89, ..default() });
    open_native_topics(&mut app, 291);
    ask_native(&mut app, 399);
    let ticks = app.world().resource::<GameTime>().ticks();
    let mut save = app.world_mut().resource_mut::<ActiveSave>();
    let Some(Bounty::Hunt(kind)) = save.party.bounty(89, ticks, || unreachable!()) else {
        panic!()
    };
    save.party.credit_bounty(kind.into());
    let level = i32::from(
        app.world()
            .resource::<GameAssets>()
            .data()
            .monsters
            .by_monlist_id(kind - 1)
            .unwrap()
            .level,
    );
    let before = app.world().resource::<WorldState>().game_vars.gold;
    for _ in 0..2 {
        ask_native(&mut app, 399);
        assert_eq!(
            app.world().resource::<WorldState>().game_vars.gold,
            before + 100 * level
        );
    }
}

#[test]
#[ignore = "uses installed Arena topics, monster sprites and combat data"]
fn native_topics_arena_declines_early_claim_and_prevents_double_payment() {
    use crate::mm6::{
        game::{
            actors::Actor, events::scripting::spawn_pending_groups, map::CurrentMap, player::Player,
            sprites::material::SpriteMaterial,
        },
        system::config::GameConfig,
    };
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    let map = openmm_data::utils::MapName::try_from("zarena.blv").unwrap();
    app.world_mut().resource_mut::<WorldState>().map.name = map.clone();
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].level = 10;
    app.insert_resource(CurrentMap(map.clone()))
        .init_resource::<Assets<SpriteMaterial>>()
        .init_resource::<Assets<Mesh>>()
        .insert_resource(GameConfig::default());
    app.world_mut().spawn((Player, Transform::default()));
    open_native_topics(&mut app, 307);
    ask_native(&mut app, 400);
    use crate::mm6::{game::actors::npc_dialogue::NpcProfile, screens::PropertySource};
    let npc = app.world().resource::<NpcProfile>();
    for row in ["topic_0", "topic_1", "topic_2", "day_topic"] {
        assert!(npc.resolve(row).is_some_and(|s| !s.is_empty()));
    }
    ask_native(&mut app, 581);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::World);
    spawn_pending_groups(app.world_mut());
    let before = app.world().resource::<WorldState>().game_vars.gold;
    open_native_topics(&mut app, 307);
    ask_native(&mut app, 400);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, before);
    let world = app.world_mut();
    let mut actors = world.query::<&mut Actor>();
    assert_eq!(actors.iter(world).count(), 20);
    for mut actor in actors.iter_mut(world) {
        assert!(actor.hostile);
        actor.hp = 0;
    }
    for _ in 0..2 {
        ask_native(&mut app, 400);
        assert_eq!(app.world().resource::<WorldState>().game_vars.gold, before + 5000);
    }
    let mut save = app.world_mut().resource_mut::<ActiveSave>();
    save.enter_encounter_map(&map, 800, 0, true);
    assert!(save.arena().is_none());
}

#[test]
#[ignore = "installed New Sorpigal weapon shop and stock"]
fn purchased_weapon_can_be_sold_once_after_party_reload() {
    use crate::mm6::game::ui::house::Quote;
    use openmm_data::save::SaveParty;
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    let initial = 10000;
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = initial;
    app.world_mut().resource_mut::<GameTime>().set_clock("09:00");
    enter(&mut app, 1, "weapon_shop");
    click(&mut app, 0);
    let id = app
        .world()
        .resource::<ActiveSave>()
        .party
        .shop_item(1, Stock::Standard, 0)
        .unwrap();
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    let reload = |app: &mut App| {
        let mut save = app.world_mut().resource_mut::<ActiveSave>();
        save.party = SaveParty::parse(&save.party.to_bytes());
        assert_eq!(save.party.shop_item(1, Stock::Standard, 0), None);
        let gold = save.party.gold;
        assert_eq!(app.world().resource::<WorldState>().game_vars.gold, gold);
        gold
    };
    let paid = reload(&mut app);
    assert!(paid < initial);
    let c = &app.world().resource::<ActiveSave>().party.characters[0];
    assert_eq!(c.pack_item(0).unwrap().id, id);
    enter(&mut app, 1, "weapon_shop");
    click(&mut app, 2);
    let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
        panic!()
    };
    let Quote::Price(price) = items[0].as_ref().unwrap().quote else {
        panic!()
    };
    assert!(price > 0);
    for _ in 0..2 {
        app.world_mut().write_message(HouseAction::ServiceItem(0));
        app.update();
        assert_eq!(reload(&mut app), paid + price);
        assert!(
            app.world().resource::<ActiveSave>().party.characters[0]
                .pack_item(0)
                .is_none()
        );
    }
}

#[test]
#[ignore = "installed New Sorpigal coach and boat routes"]
fn autosave_paid_travel_keeps_departure_clock_and_does_not_repeat_after_rest() {
    use crate::mm6::game::{
        player::{Player, PlayerSettings},
        save::write::autosave::Probe,
    };
    for (house, day, delay) in [(48, 0, 1500), (57, 1, 2500)] {
        let mut app = service_app();
        let w = app.world_mut();
        let slot = Probe::install(w);
        w.init_resource::<PlayerSettings>();
        w.spawn((Player, Transform::default()));
        w.resource_mut::<ActiveSave>().party.start_campaign();
        w.resource_mut::<WorldState>().map.name = openmm_data::utils::MapName::try_from("oute3.odm").unwrap();
        w.resource_mut::<WorldState>().game_vars.gold = 0;
        w.resource_mut::<Party>().members[2].hp = 1;
        let mut clock = w.resource_mut::<GameTime>();
        while clock.day_of_week() != day {
            clock.advance_minutes(1440);
        }
        let before = clock.ticks();
        enter(&mut app, house, "travel");
        click(&mut app, 0);
        assert!(!slot.0.exists());
        app.world_mut().resource_mut::<WorldState>().game_vars.gold = 1000;
        click(&mut app, 0);
        let saved = slot.read();
        assert_eq!(saved.map_name.filename(), "oute3.odm");
        assert_eq!(saved.party.ticks(), before);
        assert_eq!(saved.party.characters[2].hp, 1);
        assert!(app.world().resource::<GameTime>().ticks() > before);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(delay));
        app.update();
        assert!(
            app.world_mut()
                .resource_mut::<EventQueue>()
                .pop()
                .unwrap()
                .skip_autosave
        );
    }
}
