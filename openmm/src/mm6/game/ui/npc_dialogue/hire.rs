//! Paid NPCs use two party records. The HUD stays usable away from their home map.
use super::{NpcPortrait, RuntimeElement, UiMode, UiState};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::{
            npc_dialogue::NpcProfile,
            npc_text::{SubstitutionContext, substitute_npc_text},
        },
        events::{
            GENERATED_NPC_ID_BASE,
            reactions::{Cue, Reaction},
        },
        optional::OptionalWrite,
        player::{air::AirMagic, party::Party},
        save::ActiveSave,
        sound::effects::Feedback,
        state::{GameTime, WorldState},
        ui::set_ui_mode,
    },
    screens::{FeedbackSound, runtime::ScreenLayers},
};
use bevy::{
    prelude::*,
    window::{CursorOptions, PrimaryWindow},
};
use openmm_data::{
    assets::global_text::Label,
    save::party::hire::{HireAction, HireSpell},
    utils::time::{MINS_PER_DAY, MINS_PER_HOUR},
};

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Join,
    Info,
    UseAbility,
    Follower(usize),
    Persuade(usize),
}

/// At 0x4881C4–0x488230, the new day for NPC abilities begins at 03:00.
#[derive(Resource, Default, PartialEq)]
pub(super) struct HireDay(u64);

fn hire_day(clock: &GameTime) -> u64 {
    (clock.total_minutes() + MINS_PER_DAY - 3 * MINS_PER_HOUR) / MINS_PER_DAY
}

pub(super) fn on_enter(mut day: ResMut<HireDay>, clock: Res<GameTime>) {
    day.0 = hire_day(&clock);
}

pub(super) fn reset_daily(mut day: ResMut<HireDay>, clock: Res<GameTime>, mut save: ResMut<ActiveSave>) {
    let now = hire_day(&clock);
    if now > day.0 {
        save.party.reset_hire_actions();
    }
    day.set_if_neq(HireDay(now));
}

pub(crate) fn handle(
    mut requests: MessageReader<Command>,
    mut reactions: Option<MessageWriter<Reaction>>,
    mut air: Option<ResMut<AirMagic>>,
    mut sounds: Feedback,
    time: Option<Res<Time>>,
    mut commands: Commands,
    mut profile: Option<ResMut<NpcProfile>>,
    mut save: ResMut<ActiveSave>,
    mut world: ResMut<WorldState>,
    mut party: ResMut<Party>,
    clock: Res<GameTime>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<UiState>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    for &request in requests.read() {
        let Some(table) = assets.data().prof_table.as_ref() else {
            continue;
        };
        let label = |id| assets.data().text.get(id).unwrap_or_default().to_owned();
        if let Command::Follower(slot) = request {
            if !matches!(ui.mode, UiMode::World | UiMode::TurnBattle) {
                continue;
            }
            let Some(npc) = save.party.hireling(slot) else {
                continue;
            };
            let Some(job) = table.get(npc.profession) else {
                continue;
            };
            let speaker = &party.members[party.active];
            let ctx = SubstitutionContext {
                npc_name: &npc.name,
                hour: clock.hour(),
                player: &speaker.name,
                male: speaker.portrait.is_male(),
                profession: &job.name,
                cost: job.cost_per_week,
            };
            let benefit = substitute_npc_text(&job.in_party_benefit, &ctx);
            let image = assets
                .load_icon(&format!("NPC{:03}", npc.portrait), &mut images)
                .unwrap_or_default();
            commands.insert_resource(NpcPortrait { image });
            commands.insert_resource(NpcProfile {
                follower: Some(slot),
                return_mode: ui.mode,
                action_text: save
                    .party
                    .hire_action(slot)
                    .map(|_| substitute_npc_text(&job.action_text, &ctx))
                    .filter(|s| !s.is_empty()),
                hire_label: Some(label(Label::Dismiss).replace("%s", &npc.name)),
                title: Some(assets.data().text.npc_title(&npc.name, &job.name)),
                name: npc.name,
                profession: Some(job.name.clone()),
                greeting_text: Some(benefit),
                ..default()
            });
            set_ui_mode(&mut ui, &mut cursor, UiMode::NpcDialogue);
            continue;
        }
        if ui.mode != UiMode::NpcDialogue {
            continue;
        }
        let Some(npc) = profile.as_deref_mut() else {
            continue;
        };
        if npc.offer.is_some() {
            continue;
        }
        if let Command::Persuade(index) = request {
            if let Some(cue) = npc.persuade(index, &assets, &mut save, &mut world, &party) {
                match cue {
                    Cue::Bribed => sounds.play(FeedbackSound::GoldChanged),
                    Cue::InsufficientGold => ui.footer.set_status(
                        &label(Label::Insufficient),
                        2.,
                        time.as_ref().map_or(0., |t| t.elapsed_secs_f64()),
                    ),
                    _ => {}
                }
                reactions.try_write(Reaction::animation(party.active, cue as u8));
            }
            continue;
        }
        if npc.refused() {
            continue;
        }
        if request == Command::UseAbility {
            let Some(slot) = npc.follower.filter(|_| npc.action_text.is_some()) else {
                continue;
            };
            match save.party.use_hire_action(slot, world.game_vars.food) {
                Err(reason) => {
                    npc.greeting_text = Some(label(reason));
                    continue;
                }
                Ok(None) => continue,
                Ok(Some(HireAction::PrepareFood(_))) => world.game_vars.food = save.party.food,
                Ok(Some(HireAction::Cast(spell))) => {
                    let now = clock.total_minutes();
                    let indoor = save.map_name.is_indoor();
                    let sound_id = spell.apply(&mut save.party, now, indoor);
                    sounds.play_id(Some(sound_id));
                    if spell == HireSpell::Fly {
                        if indoor {
                            ui.footer.set_status(
                                &label(Label::FlyIndoors),
                                2.,
                                time.as_ref().map_or(0., |t| t.elapsed_secs_f64()),
                            );
                        } else if let Some(air) = air.as_mut() {
                            air.takeoff(now);
                        }
                    }
                }
                Ok(Some(HireAction::Heal { keep_conditions })) => {
                    for (member, saved) in party.members.iter_mut().zip(&mut save.party.characters) {
                        use openmm_data::save::character::primary_condition;
                        let before = primary_condition(member.conditions);
                        member.conditions &= keep_conditions;
                        saved.sync_conditions(member.conditions, clock.total_minutes());
                        // VI 0x4A2B86 measures HP after the healer clears conditions.
                        if before != primary_condition(member.conditions) {
                            member.refresh_maxima(assets.data().growth.as_ref(), saved, clock.total_minutes());
                        }
                        member.hp = member.max_hp;
                        saved.hp = i32::from(member.hp);
                    }
                }
            }
            npc.action_text = None;
            set_ui_mode(&mut ui, &mut cursor, npc.return_mode);
            continue;
        }
        if request == Command::Info {
            if npc.recruiting {
                npc.greeting_text = npc.in_party_benefit.clone();
            }
            continue;
        }
        let map = world.map.name.to_string();
        let vars = &mut world.game_vars;
        if let Some(slot) = npc.follower {
            if save.party.hireling(slot).is_none() {
                continue;
            }
            save.party.dismiss(slot);
            if let Some((_, id)) = vars.hires[slot].take()
                && let Some(row) = save.npcs.iter_mut().find(|row| row.id == id)
            {
                row.hired = false;
                vars.npc_locations.insert(id, row.location);
            }
        } else {
            let Some(candidate) = npc.recruit.as_ref() else {
                continue;
            };
            let Some(job) = table.get(candidate.profession) else {
                continue;
            };
            let key = (
                if npc.id >= GENERATED_NPC_ID_BASE {
                    map
                } else {
                    String::new()
                },
                npc.id,
            );
            if vars.hires.iter().flatten().any(|id| *id == key)
                || save.npcs.iter().any(|row| row.hired && row.id == npc.id)
            {
                npc.greeting_text = npc.in_party_benefit.clone();
                npc.hire_label = None;
                continue;
            }
            if !npc.recruiting {
                npc.recruiting = true;
                npc.greeting_text = npc.join_text.clone();
                npc.hire_label = Some(label(Label::Hire));
                npc.more_label = Some(label(Label::MoreInformation));
                continue;
            }
            if !party.capable(party.active) {
                continue;
            }
            let slot = match save.party.hire(candidate, job, &mut vars.gold) {
                Ok(slot) => {
                    reactions.try_write(Reaction::animation(party.active, 61));
                    slot
                }
                Err(reason) => {
                    if matches!(reason, Label::Insufficient) {
                        reactions.try_write(Reaction::animation(party.active, 38));
                    }
                    npc.greeting_text = Some(label(reason));
                    continue;
                }
            };
            save.party.gold = vars.gold;
            vars.hires[slot] = Some(key);
            if let Some(row) = save.npcs.iter_mut().find(|row| row.id == npc.id) {
                row.hired = true;
                if let Some(location) = vars.npc_locations.insert(npc.id, 0) {
                    row.location = location;
                }
            }
        }
        vars.sync_followers(&save);
        set_ui_mode(&mut ui, &mut cursor, npc.return_mode);
    }
}

// Character tabs and books can cover the playing HUD without changing UiMode.
fn occupied_portrait_visibility(layers: &ScreenLayers) -> Visibility {
    if layers.input_screen("playing").is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

#[test]
fn hired_portraits_hide_under_modals_and_return_to_play() {
    let mut layers = ScreenLayers::default();
    let push = |layers: &mut ScreenLayers, id: &str| {
        layers.order.push(id.into());
        layers
            .screens
            .insert(id.into(), crate::mm6::screens::load_screen(id).unwrap());
    };
    push(&mut layers, "playing");
    assert_eq!(occupied_portrait_visibility(&layers), Visibility::Inherited);
    for overlay in [&["chdetails", "chdetails_inventory"][..], &["spellbook"]] {
        for &id in overlay {
            push(&mut layers, id);
            assert_eq!(occupied_portrait_visibility(&layers), Visibility::Hidden, "{id}");
        }
        for &id in overlay.iter().rev() {
            layers.order.pop();
            layers.screens.remove(id);
        }
        assert_eq!(occupied_portrait_visibility(&layers), Visibility::Inherited);
    }
}

/// 0x48679a uses two linear framebuffer offsets at 0x4c28d0.
pub(super) fn portraits(
    layers: Res<ScreenLayers>,
    save: Res<ActiveSave>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<[Option<(u32, Handle<Image>)>; 2]>,
    mut query: Query<(&RuntimeElement, &mut ImageNode, &mut Visibility)>,
) {
    for (element, mut node, mut visibility) in &mut query {
        if element.screen_id != "playing" {
            continue;
        }
        let slot = match element.element_id.as_str() {
            "follower_0" => 0,
            "follower_1" => 1,
            _ => continue,
        };
        if let Some(npc) = save.party.hireling(slot) {
            if cache[slot].as_ref().is_none_or(|(id, _)| *id != npc.portrait) {
                let image = assets
                    .load_icon(&format!("NPC{:03}", npc.portrait), &mut images)
                    .unwrap_or_default();
                cache[slot] = Some((npc.portrait, image));
            }
            if let Some((_, image)) = &cache[slot]
                && node.image != *image
            {
                node.image = image.clone();
            }
            visibility.set_if_neq(occupied_portrait_visibility(&layers));
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[test]
#[ignore = "uses the installed MM6 NPC profession and portrait tables"]
fn dialogue_offer_requires_confirmation_and_dismissal_is_not_a_refund() {
    use crate::mm6::game::events::reactions::{Kind, Reaction};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    save.party.dismiss(0);
    save.party.dismiss(1);
    let npc = NpcProfile {
        id: GENERATED_NPC_ID_BASE,
        recruit: Some(openmm_data::save::party::hire::Hireling {
            name: "Ada".into(),
            portrait: 81,
            profession: 1,
        }),
        join_text: Some("Offer".into()),
        in_party_benefit: Some("Benefit".into()),
        ..default()
    };
    let mut app = App::new();
    let mut party = Party::default();
    party.members[0].hp = 10;
    party.active = 0;
    app.insert_resource(save)
        .insert_resource(assets)
        .insert_resource(npc)
        .insert_resource(party)
        .init_resource::<WorldState>()
        .init_resource::<GameTime>()
        .init_resource::<Assets<Image>>()
        .insert_resource(UiState {
            mode: UiMode::NpcDialogue,
            ..default()
        })
        .add_message::<Reaction>()
        .add_message::<Command>()
        .add_systems(Update, handle);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 199;
    let run = |app: &mut App, command, expected| {
        app.world_mut().write_message(command);
        app.update();
        let events = app
            .world_mut()
            .resource_mut::<Messages<Reaction>>()
            .drain()
            .map(|event| {
                assert_eq!(event.member, 0);
                let Kind::Animation(id) = event.kind else { panic!() };
                id
            })
            .collect::<Vec<_>>();
        assert_eq!(events, expected);
    };
    run(&mut app, Command::Join, vec![]);
    assert_eq!(
        app.world().resource::<NpcProfile>().greeting_text.as_deref(),
        Some("Offer")
    );
    run(&mut app, Command::Info, vec![]);
    assert_eq!(
        app.world().resource::<NpcProfile>().greeting_text.as_deref(),
        Some("Benefit")
    );
    run(&mut app, Command::Join, vec![38]);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 199);
    assert!(app.world().resource::<ActiveSave>().party.hireling(0).is_none());
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 200;
    run(&mut app, Command::Join, vec![61]);
    assert_eq!(app.world().resource::<WorldState>().game_vars.npcs_in_party, 1);
    assert_eq!(
        app.world().resource::<ActiveSave>().party.hireling(0).unwrap().name,
        "Ada"
    );
    run(&mut app, Command::Follower(0), vec![]);
    run(&mut app, Command::Join, vec![]);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.npcs_in_party, vars.gold), (0, 0));
    assert!(app.world().resource::<ActiveSave>().party.hireling(0).is_none());
}

#[test]
#[ignore = "uses the installed MM6 NPC profession and portrait tables"]
fn follower_action_uses_native_topic_and_daily_clock() {
    use crate::mm6::screens::PropertySource;
    use openmm_data::save::party::hire::Hireling;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let table = assets.data().prof_table.as_ref().unwrap();
    let mut gold = 10000;
    for (slot, profession) in [34, 11].into_iter().enumerate() {
        save.party.dismiss(slot);
        let npc = Hireling {
            name: "Ada".into(),
            portrait: 81,
            profession,
        };
        assert_eq!(
            save.party
                .hire(&npc, table.get(profession).unwrap(), &mut gold)
                .unwrap(),
            slot
        );
    }
    let mut party = Party::default();
    for member in &mut party.members {
        member.hp = 1;
        member.max_hp = 70;
        member.conditions = (1 << 14) | 1;
    }
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(assets)
        .insert_resource(party)
        .init_resource::<WorldState>()
        .init_resource::<HireDay>()
        .insert_resource(GameTime::from_calendar(1165, 0, 1, 2, 59))
        .init_resource::<Assets<Image>>()
        .init_resource::<UiState>()
        .add_message::<Command>()
        .add_systems(Startup, on_enter)
        .add_systems(Update, (reset_daily, handle).chain());
    let run = |app: &mut App, command| {
        app.world_mut().write_message(command);
        app.update();
    };
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 14;
    run(&mut app, Command::Follower(0));
    assert_eq!(
        app.world().resource::<NpcProfile>().resolve("topic_0").as_deref(),
        Some("Prepare Feast")
    );
    run(&mut app, Command::UseAbility);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::NpcDialogue);
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 11;
    run(&mut app, Command::UseAbility);
    assert_eq!(app.world().resource::<WorldState>().game_vars.food, 13);
    assert_eq!(app.world().resource::<ActiveSave>().party.food, 13);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::TurnBattle;
    run(&mut app, Command::Follower(1));
    run(&mut app, Command::UseAbility);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::TurnBattle);
    for member in &app.world().resource::<Party>().members {
        assert_eq!((member.hp, member.conditions), (70, 1 << 14));
    }
    let saved = &app.world().resource::<ActiveSave>().party;
    assert_eq!(saved.characters[0].condition_mask(), 1 << 14);
    assert_eq!(saved.characters[0].hp, 70);
    assert!(saved.hire_action(0).is_none());
    assert!(saved.hire_action(1).is_none());
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    run(&mut app, Command::Follower(0));
    assert!(app.world().resource::<NpcProfile>().resolve("topic_0").is_some());
    run(&mut app, Command::UseAbility);
    assert_eq!(app.world().resource::<WorldState>().game_vars.food, 14);

    let w = app.world_mut();
    let mut save = w.remove_resource::<ActiveSave>().unwrap();
    save.party.dismiss(1);
    let healer = Hireling {
        name: "Ada".into(),
        portrait: 81,
        profession: 12,
    };
    let job = w
        .resource::<GameAssets>()
        .data()
        .prof_table
        .as_ref()
        .unwrap()
        .get(12)
        .unwrap();
    assert_eq!(save.party.hire(&healer, job, &mut gold).unwrap(), 1);
    let mask = (1 << 14) | (1 << 15) | (1 << 16);
    let now = w.resource::<GameTime>().total_minutes();
    let c = &mut save.party.characters[0];
    c.sync_conditions(mask, now);
    c.hp = 0;
    let (hp, _) = w
        .resource::<GameAssets>()
        .data()
        .growth
        .as_ref()
        .unwrap()
        .live_maxima(c, 0, now)
        .unwrap();
    let member = &mut w.resource_mut::<Party>().members[0];
    member.conditions = mask;
    member.hp = 0;
    member.max_hp = 1;
    w.insert_resource(save);
    run(&mut app, Command::Follower(1));
    run(&mut app, Command::UseAbility);
    let member = &app.world().resource::<Party>().members[0];
    assert_eq!((member.conditions, member.hp, member.max_hp), (0, hp, hp));
    let saved = &app.world().resource::<ActiveSave>().party;
    assert_eq!(
        (saved.characters[0].condition_mask(), saved.characters[0].hp),
        (0, hp.into())
    );
    assert!(saved.hire_action(1).is_none());
}
