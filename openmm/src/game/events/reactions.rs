//! Both native house commands and EVT reactions use the installed portrait tables.
use crate::{
    assets::GameAssets,
    game::{
        player::party::{
            Party,
            portrait::{Expression, Speech},
        },
        sound::{SoundManager, effects::PlayUiSoundEvent},
    },
};
use bevy::prelude::*;

#[derive(Message, Clone, Copy)]
pub(crate) struct Reaction {
    pub member: usize,
    pub kind: Kind,
}
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Expression(u8),
    Animation(u8),
}
#[repr(u8)]
#[derive(Clone, Copy)]
pub(crate) enum Cue {
    CannotLearn = 20,
    Learned = 21,
    Closed = 3,
    Full = 67,
    Identify = 73,
    Repair = 74,
    Purchase = 75,
    Sale = 77,
    Study = 78,
    Heal = 82,
    Donate = 83,
    Train = 87,
}
impl Reaction {
    pub fn house(member: usize, cue: Cue) -> Self {
        Self {
            member,
            kind: Kind::Animation(cue as u8),
        }
    }
}
#[derive(Default)]
pub(crate) struct Playback {
    groups: [Option<(u8, f64)>; 4],
    sequence: usize,
}
pub(super) fn update(
    mut events: MessageReader<Reaction>,
    mut playback: Local<Playback>,
    assets: Res<GameAssets>,
    manager: Option<Res<SoundManager>>,
    mut sounds: Option<MessageWriter<PlayUiSoundEvent>>,
    mut party: ResMut<Party>,
    time: Res<Time>,
) {
    let table = &assets.data().interface;
    let now = time.elapsed_secs_f64();
    for event in events.read() {
        let Some(member) = party.members.get(event.member) else {
            continue;
        };
        let seed = playback.sequence;
        playback.sequence = seed.wrapping_add(1);
        let (speech, group) = match event.kind {
            Kind::Animation(id) => table.reaction(id, seed),
            Kind::Expression(group) => (None, Some(group)),
        };
        let voice = speech
            .and_then(Speech::from_index)
            .or_else(|| matches!(event.kind, Kind::Animation(3)).then_some(Speech::Closed));
        if let (Some(manager), Some(voice)) = (manager.as_deref(), voice) {
            let variants = member.portrait.available_variants(voice, manager);
            if let Some(&v) = variants.get(seed % variants.len().max(1)) {
                super::event_handlers::play_ui_sound_named(
                    &member.portrait.voice_name(voice, v),
                    Some(manager),
                    &mut sounds,
                );
            }
        }
        if let Some(id) = group {
            playback.groups[event.member] = Some((id, now));
        }
    }
    for (i, slot) in playback.groups.iter_mut().enumerate() {
        let Some((id, start)) = *slot else { continue };
        let frame = table
            .frame(id, ((now - start) * 32.) as u32)
            .and_then(Expression::from_index);
        if frame.is_none() {
            *slot = None;
        }
        let next = frame.unwrap_or(Expression::Unk1);
        if next != party.members[i].expression {
            party.members[i].expression = next;
        }
    }
}
