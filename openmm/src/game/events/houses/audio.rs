//! House sounds follow a visit, including any nested resident dialogue.
use super::{Cue, GameAssets, HouseProfile, Party, PlayUiSoundEvent, Reaction, UiMode, UiState, WorldState};
use crate::game::{player::party::creation::SplitMix64, save::ActiveSave};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct Visit {
    inside: Option<(u32, bool)>,
    reply: Option<(usize, f64)>,
}

pub(crate) fn reset(mut visit: ResMut<Visit>) {
    *visit = Visit::default();
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct VisitContext<'w> {
    ui: Res<'w, UiState>,
    party: Res<'w, Party>,
    state: Res<'w, WorldState>,
    save: Res<'w, ActiveSave>,
    house: Option<Res<'w, HouseProfile>>,
}

pub(crate) fn update(
    mut visit: ResMut<Visit>,
    context: VisitContext,
    assets: Res<GameAssets>,
    time: Res<Time>,
    mut sounds: Option<MessageWriter<PlayUiSoundEvent>>,
    mut reactions: MessageWriter<Reaction>,
) {
    let VisitContext {
        ui,
        party,
        state,
        save,
        house,
    } = context;
    let now = time.elapsed_secs_f64();
    let mut play = |sound_id| {
        if let Some(writer) = sounds.as_mut()
            && assets.dsounds().is_some_and(|t| t.get_by_id(sound_id).is_some())
        {
            writer.write(PlayUiSoundEvent { sound_id });
        }
    };
    let movie = |id| {
        let db = assets.data().houses.as_ref()?;
        db.movies.get(&db.houses.get(&id)?.picture_id)
    };
    if ui.mode == UiMode::Building
        && let Some(house) = house
    {
        let id = house.id;
        if let Some((old, traded)) = visit.inside
            && old == id
        {
            if traded != house.traded {
                visit.inside = Some((id, house.traded));
            }
            return;
        }
        visit.inside = Some((id, house.traded));
        visit.reply = None;
        play(6); // 0x43e0da, enter
        // The route check at 0x43c770 suppresses the greeting on days without departures.
        if (48..=68).contains(&id) && house.services.is_empty() {
            return;
        }
        if let Some(m) = movie(id) {
            let denied = assets
                .data()
                .houses
                .as_ref()
                .and_then(|db| db.services.guild_award(id))
                .is_some_and(|award| !save.party.characters[party.active].has_guild_award(award));
            if let Some(line) = if denied { m.guild_refusal() } else { m.enter_sound() } {
                play(line);
            }
        }
        if (204..=550).contains(&id) && party.capable(party.active) {
            reactions.write(Reaction::house(party.active, Cue::HelloHouse));
        }
    } else if ui.mode == UiMode::World {
        if let Some((id, traded)) = visit.inside {
            visit.inside = None;
            let (line, rude) = movie(id)
                .map(|m| m.farewell(traded, state.game_vars.gold))
                .unwrap_or_default();
            if let Some(line) = line {
                play(line);
            }
            play(7); // 0x42bd03, wooddrclose
            if rude {
                let ready: Vec<_> = (0..party.members.len()).filter(|&i| party.capable(i)).collect();
                if !ready.is_empty() {
                    // 0x4963f0 schedules reaction 80 after 384 ticks at 128 Hz.
                    let member = ready[SplitMix64::seeded().index(ready.len())];
                    visit.reply = Some((member, now + 3.));
                }
            }
        }
        if let Some((member, due)) = visit.reply
            && now >= due
        {
            visit.reply = None;
            if party.capable(member) {
                reactions.write(Reaction::house(member, Cue::ShopRude));
            }
        }
    }
}
