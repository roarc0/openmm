//! House sounds follow a visit, including any nested resident dialogue.
use super::{Cue, Feedback, FeedbackSound, GameAssets, HouseProfile, Party, Reaction, UiMode, UiState, WorldState};
use crate::mm6::game::{
    player::party::creation::SplitMix64,
    save::ActiveSave,
    sound::effects::{Speaker, Speech},
};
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
pub(crate) struct VisitContext<'w, 's> {
    ui: Res<'w, UiState>,
    party: Res<'w, Party>,
    state: Res<'w, WorldState>,
    save: Res<'w, ActiveSave>,
    house: Option<Res<'w, HouseProfile>>,
    speech: Query<'w, 's, &'static Speech>,
}

pub(crate) fn update(
    mut visit: ResMut<Visit>,
    context: VisitContext,
    assets: Res<GameAssets>,
    time: Res<Time>,
    mut sounds: Feedback,
    mut reactions: MessageWriter<Reaction>,
) {
    let VisitContext {
        ui,
        party,
        state,
        save,
        house,
        speech,
    } = context;
    let now = time.elapsed_secs_f64();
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
        sounds.play(FeedbackSound::HouseEntered); // 0x43e0da, enter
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
            sounds.say(Speaker::Owner, if denied { m.guild_refusal() } else { m.enter_sound() });
        }
        // A sole resident opens SpeakNPC on the next update. Starting the same member’s
        // house greeting now would let its first samples play before it is replaced.
        if (204..=550).contains(&id) && house.sole_resident().is_none() && party.capable(party.active) {
            reactions.write(Reaction::house(party.active, Cue::HelloHouse));
        }
    } else if ui.mode == UiMode::World {
        if let Some((id, traded)) = visit.inside {
            visit.inside = None;
            let (line, rude) = movie(id)
                .map(|m| m.farewell(traded, state.game_vars.gold))
                .unwrap_or_default();
            let said = sounds.say(Speaker::Owner, line);
            sounds.play(FeedbackSound::HouseExited); // 0x42bd03, wooddrclose
            // 0x496395 schedules the reply even for a silent owner. Answer only an audible line.
            if rude && said {
                let ready: Vec<_> = (0..party.members.len()).filter(|&i| party.capable(i)).collect();
                if !ready.is_empty() {
                    // 0x4963f0 schedules reaction 80 after 384 ticks at 128 Hz.
                    let member = ready[SplitMix64::seeded().index(ready.len())];
                    visit.reply = Some((member, now + 3.));
                }
            }
        }
        // Wait for the owner to finish, so the reply never talks over the line.
        if let Some((member, due)) = visit.reply
            && now >= due
            && !speech.iter().any(|s| s.speaker == Speaker::Owner)
        {
            visit.reply = None;
            if party.capable(member) {
                reactions.write(Reaction::house(member, Cue::ShopRude));
            }
        }
    }
}
