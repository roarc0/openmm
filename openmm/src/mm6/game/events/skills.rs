//! Skill sheet commands address visible rows, not raw slots in party.bin.
use super::reactions::{Cue, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{player::party::Party, save::ActiveSave, sound::effects::PlayUiSoundEvent, ui::UiState},
    screens::runtime::{ScreenLayers, ScreenUiHovered},
};
use bevy::prelude::*;
use openmm_data::assets::{
    global_text::Label,
    progression::{SKILL_SOUND, SkillLimit, advance_skill},
};

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Inspect(usize),
    Raise(usize),
}

#[test]
#[ignore = "uses the installed MM6 data and save template"]
fn spending_respects_visible_order_and_updates_both_records() {
    use crate::mm6::screens::Screen;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let mut party = Party::default();
    party.active = 2;
    let member = &mut party.members[2];
    member.skills.fill(0);
    member.skills[1] = 2;
    member.skills[15] = 0x46;
    member.skill_points = 9;
    let mut app = App::new();
    let mut layers = ScreenLayers::default();
    let id = "chdetails_skills";
    let screen: Screen = ron::from_str(include_str!("../../../../assets/mm6/screens/chdetails_skills.ron")).unwrap();
    layers.order.push(id.into());
    layers.screens.insert(id.into(), screen);
    app.insert_resource(layers)
        .insert_resource(assets)
        .insert_resource(save)
        .insert_resource(party)
        .insert_resource(Time::<()>::default())
        .init_resource::<UiState>()
        .init_resource::<crate::mm6::game::state::GameTime>()
        .add_message::<Command>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_systems(Update, handle);
    let send = |app: &mut App, cmd| {
        app.world_mut().write_message(cmd);
        app.update();
    };
    app.insert_resource(ScreenUiHovered(true));
    send(&mut app, Command::Inspect(1));
    assert_eq!(app.world().resource::<UiState>().footer.color(), "white");
    assert_eq!(
        app.world().resource::<UiState>().footer.text(),
        "Clicking here will spend 7 Skill Points"
    );
    app.world_mut().resource_mut::<ScreenUiHovered>().0 = false;
    app.update();
    assert!(app.world().resource::<UiState>().footer.text().is_empty());
    send(&mut app, Command::Raise(1));
    send(&mut app, Command::Raise(1));
    let m = &app.world().resource::<Party>().members[2];
    let c = &app.world().resource::<ActiveSave>().party.characters[2];
    assert_eq!((m.skills[1], m.skills[15], m.skill_points), (2, 0x47, 2));
    assert_eq!((c.skills[15], c.skill_points), (0x47, 2));
    assert_eq!(
        app.world().resource::<UiState>().footer.text(),
        "You don't have enough skill points!"
    );
    assert_eq!(app.world().resource::<UiState>().footer.color(), "#ffff9b");
    app.world_mut().resource_mut::<ScreenLayers>().order.clear();
    app.world_mut().resource_mut::<Party>().members[2].skill_points = 10;
    send(&mut app, Command::Raise(1));
    assert_eq!(app.world().resource::<Party>().members[2].skill_points, 10);
}

pub(crate) fn handle(
    mut commands: MessageReader<Command>,
    hovered: Option<Res<ScreenUiHovered>>,
    mut hint_generation: Local<Option<u64>>,
    layers: Res<ScreenLayers>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
    clock: Res<crate::mm6::game::state::GameTime>,
    mut reactions: MessageWriter<Reaction>,
    mut sfx: Option<MessageWriter<PlayUiSoundEvent>>,
) {
    let active = layers.input_screen("chdetails_skills").is_some();
    if (!active || hovered.is_some_and(|h| !h.0)) && hint_generation.take() == Some(ui.footer.generation) {
        ui.footer.clear();
    }
    if !active {
        commands.clear();
        return;
    }
    let text = &assets.data().text;
    let label = |key| text.get(key).unwrap_or_default();
    for &command in commands.read() {
        let (Command::Inspect(row) | Command::Raise(row)) = command;
        let active = party.active;
        let member = &party.members[active];
        let Some((slot, skill, _)) = text.learned_skills(&member.skills).nth(row) else {
            continue;
        };
        let result = advance_skill(skill, member.skill_points);
        let hint = match (command, result) {
            (_, Err(SkillLimit::Unknown)) => continue,
            (_, Err(SkillLimit::Maximum)) => label(Label::SkillMaximum).to_owned(),
            (Command::Inspect(_), Err(SkillLimit::Short(n))) => {
                label(Label::MissingPoints).replace("%d", &n.to_string())
            }
            (Command::Raise(_), Err(SkillLimit::Short(_))) => label(Label::InsufficientPoints).to_owned(),
            (Command::Inspect(_), Ok((_, remaining))) => {
                label(Label::SpendPoints).replace("%d", &(member.skill_points - remaining).to_string())
            }
            (Command::Raise(_), Ok((next, remaining))) => {
                let member = &mut party.members[active];
                let saved = &mut save.party.characters[active];
                member.skills[slot] = next;
                member.skill_points = remaining;
                saved.skills[slot] = next;
                saved.skill_points = remaining;
                member.refresh_maxima(assets.data().growth.as_ref(), saved, clock.total_minutes());
                ui.footer.dismiss_status();
                reactions.write(Reaction::house(active, Cue::SkillUp));
                if let Some(writer) = sfx.as_mut() {
                    writer.write(PlayUiSoundEvent { sound_id: SKILL_SOUND });
                }
                continue;
            }
        };
        if matches!(command, Command::Inspect(_)) {
            ui.footer.set(&hint);
            *hint_generation = Some(ui.footer.generation);
        } else {
            ui.footer.set_status(&hint, 2., time.elapsed_secs_f64());
        }
    }
}
