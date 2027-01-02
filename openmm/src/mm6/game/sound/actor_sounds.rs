//! MM6 actor voices are action cues. Keep cosmetic rolls separate from combat and steering.
use bevy::prelude::*;
use openmm_data::ActorSoundSlot;

use super::effects::{PlayOnceSoundEvent, SoundSource};
use crate::mm6::game::{actors::Actor, player::party::creation::SplitMix64};

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Pursue,
    Stand,
    Fidget,
}

impl Action {
    // MM6.exe 0x402D46, 0x403CD9 and 0x40368E.
    fn cue(self, roll: u64) -> Option<ActorSoundSlot> {
        match self {
            Self::Pursue if roll < 2 => Some(ActorSoundSlot::GotHit),
            Self::Stand if roll < 2 => Some(ActorSoundSlot::Fidget),
            Self::Fidget if roll < 5 => Some(ActorSoundSlot::Fidget),
            _ => None,
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct MovementSounds<'w, 's> {
    random: Local<'s, Option<SplitMix64>>,
    output: Option<MessageWriter<'w, PlayOnceSoundEvent>>,
}

impl MovementSounds<'_, '_> {
    pub fn begin(&mut self, action: Action, id: Entity, actor: &Actor, position: Vec3) {
        let Some(output) = self.output.as_mut() else { return };
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        if let Some(slot) = action.cue(rng.next_u64() % 100) {
            play(output, id, actor, position, slot);
        }
    }

    pub fn rest(&mut self, id: Entity, actor: &Actor, position: Vec3) {
        // 0x404589 chooses between fidgeting and standing at a pause.
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        let action = if rng.next_u64() & 1 == 1 {
            Action::Fidget
        } else {
            Action::Stand
        };
        self.begin(action, id, actor, position);
    }
}

fn play(
    output: &mut MessageWriter<PlayOnceSoundEvent>,
    id: Entity,
    actor: &Actor,
    position: Vec3,
    slot: ActorSoundSlot,
) {
    let sound_id = actor.sound_ids[slot as usize].into();
    if sound_id != 0 {
        output.write(PlayOnceSoundEvent {
            source: SoundSource::Actor(id),
            sound_id,
            position,
        });
    }
}

pub(crate) fn flinch(
    event: On<crate::mm6::game::actors::damage::ActorHit>,
    actors: Query<(&Actor, &Transform)>,
    output: Option<MessageWriter<PlayOnceSoundEvent>>,
) {
    if event.flinched
        && let Some(mut output) = output
        && let Ok((actor, at)) = actors.get(event.victim)
    {
        play(&mut output, event.victim, actor, at.translation, ActorSoundSlot::GotHit);
    }
}

#[test]
fn movement_voices_use_native_slot_and_chance() {
    for roll in 0..100 {
        assert_eq!(Action::Pursue.cue(roll), (roll < 2).then_some(ActorSoundSlot::GotHit));
        assert_eq!(Action::Stand.cue(roll), (roll < 2).then_some(ActorSoundSlot::Fidget));
        assert_eq!(Action::Fidget.cue(roll), (roll < 5).then_some(ActorSoundSlot::Fidget));
    }
}
