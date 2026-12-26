//! Paid NPCs use two party records. The HUD stays usable away from their home map.
use super::{NpcPortrait, RuntimeElement, UiMode, UiState};
use crate::{
    assets::GameAssets,
    game::{
        actors::{
            npc_dialogue::NpcProfile,
            npc_text::{SubstitutionContext, substitute_npc_text},
        },
        events::GENERATED_NPC_ID_BASE,
        player::party::Party,
        save::ActiveSave,
        state::{GameTime, WorldState},
        ui::set_ui_mode,
    },
};
use bevy::{
    prelude::*,
    window::{CursorOptions, PrimaryWindow},
};
use openmm_data::assets::global_text::Label;

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Join,
    Info,
    Follower(usize),
}

pub(super) fn handle(
    mut requests: MessageReader<Command>,
    mut commands: Commands,
    mut profile: Option<ResMut<NpcProfile>>,
    mut save: ResMut<ActiveSave>,
    mut world: ResMut<WorldState>,
    party: Res<Party>,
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
            if ui.mode != UiMode::World {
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
            let size = images.get(&image).map_or(Vec2::ZERO, |img| img.size().as_vec2());
            commands.insert_resource(NpcPortrait { image, size });
            commands.insert_resource(NpcProfile {
                follower: Some(slot),
                hire_label: Some(label(Label::Dismiss).replace("%s", &npc.name)),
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
                Ok(slot) => slot,
                Err(reason) => {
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
        vars.npcs_in_party = (0..2).filter(|&i| save.party.hireling(i).is_some()).count() as i32;
        set_ui_mode(&mut ui, &mut cursor, UiMode::World);
    }
}

/// 0x48679a uses two linear framebuffer offsets at 0x4c28d0.
pub(super) fn portraits(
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
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

#[test]
#[ignore = "uses the installed MM6 NPC profession and portrait tables"]
fn dialogue_offer_requires_confirmation_and_dismissal_is_not_a_refund() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::game::save::slots::new_game_template()).unwrap();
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
        .add_message::<Command>()
        .add_systems(Update, handle);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 199;
    let run = |app: &mut App, command| {
        app.world_mut().write_message(command);
        app.update();
    };
    run(&mut app, Command::Join);
    assert_eq!(
        app.world().resource::<NpcProfile>().greeting_text.as_deref(),
        Some("Offer")
    );
    run(&mut app, Command::Info);
    assert_eq!(
        app.world().resource::<NpcProfile>().greeting_text.as_deref(),
        Some("Benefit")
    );
    run(&mut app, Command::Join);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 199);
    assert!(app.world().resource::<ActiveSave>().party.hireling(0).is_none());
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 200;
    run(&mut app, Command::Join);
    assert_eq!(app.world().resource::<WorldState>().game_vars.npcs_in_party, 1);
    assert_eq!(
        app.world().resource::<ActiveSave>().party.hireling(0).unwrap().name,
        "Ada"
    );
    run(&mut app, Command::Follower(0));
    run(&mut app, Command::Join);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.npcs_in_party, vars.gold), (0, 0));
    assert!(app.world().resource::<ActiveSave>().party.hireling(0).is_none());
}
