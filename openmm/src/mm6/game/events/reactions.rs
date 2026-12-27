//! Both native house commands and EVT reactions use the installed portrait tables.
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::{
            Party,
            creation::SplitMix64,
            portrait::{PortraitFrame, PortraitId, VoiceLine},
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
    CannotRest = 13,
    SkillUp = 14,
    CannotLearn = 20,
    Learned = 21,
    Closed = 3,
    CantCarry = 15,
    ShopRude = 80,
    HelloHouse = 84,
    Full = 67,
    Drink = 68,
    Hiccup = 69,
    Tip = 70,
    Coach = 71,
    Ship = 72,
    Deposit = 81,
    Identify = 73,
    Repair = 74,
    Purchase = 75,
    NoServiceNeeded = 76,
    Sale = 77,
    WrongShop = 79,
    Study = 78,
    Heal = 82,
    Donate = 83,
    Mastery = 85,
    Membership = 86,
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
use openmm_data::assets::portraits::{FRAME_RATE, damage_group, idle_delay, idle_group};

#[derive(Default)]
struct Track {
    action: Option<(u8, f64)>,
    idle_at: f64,
}
pub(crate) struct Playback {
    faces: [Track; 4],
    rng: SplitMix64,
}
impl Default for Playback {
    fn default() -> Self {
        Self {
            faces: default(),
            rng: SplitMix64::seeded(),
        }
    }
}
impl Track {
    fn frame(
        &mut self,
        table: &openmm_data::assets::interface::Interface,
        now: f64,
        conditions: u32,
        rng: &mut SplitMix64,
    ) -> PortraitFrame {
        let condition = table.condition_group(conditions);
        if let Some((group, start)) = self.action {
            let ticks = ((now - start) * FRAME_RATE) as u32;
            if (condition.is_none() || damage_group(group))
                && let Some(frame) = table.frame(group, ticks).and_then(PortraitFrame::from_index)
            {
                return frame;
            }
            self.action = None;
            self.idle_at = 0.;
        }
        if let Some(group) = condition {
            return table
                .frame(group, 0)
                .and_then(PortraitFrame::from_index)
                .unwrap_or(PortraitFrame::NEUTRAL);
        }
        if now >= self.idle_at {
            if self.idle_at > 0. && rng.index(5) == 0 {
                let group = idle_group(rng.index(100));
                self.action = Some((group, now));
                self.idle_at = 0.;
                return table
                    .frame(group, 0)
                    .and_then(PortraitFrame::from_index)
                    .unwrap_or(PortraitFrame::NEUTRAL);
            }
            self.idle_at = now + idle_delay(rng.next_u64() as usize);
        }
        PortraitFrame::NEUTRAL
    }
}
pub(crate) fn update(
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
    let Playback { faces, rng } = &mut *playback;
    for event in events.read() {
        let Some(member) = party.members.get(event.member) else {
            continue;
        };
        let seed = rng.next_u64() as usize;
        let (speech, group) = match event.kind {
            Kind::Animation(id) => table.reaction(id, seed),
            Kind::Expression(group) => (None, Some(group)),
        };
        if let (Some(manager), Some(voice), Some(writer)) = (
            manager.as_deref(),
            speech.and_then(VoiceLine::from_index),
            sounds.as_mut(),
        ) {
            let face = PortraitId::ALL.iter().position(|p| *p == member.portrait);
            let native = face
                .and_then(|i| table.voice_id(i, voice.index(), rng.next_u64() as usize))
                .filter(|&id| manager.dsounds.get_by_id(id).is_some());
            let sound = native.or_else(|| member.portrait.voice_by_name(voice, manager, seed));
            if let Some(sound_id) = sound {
                debug!(
                    "portrait {} speech {} sound {} expression {:?}",
                    event.member,
                    voice.index(),
                    sound_id,
                    group
                );
                writer.write(PlayUiSoundEvent { sound_id });
            }
        }
        if let Some(id) = group
            && table.frame(id, 0).is_some()
        {
            faces[event.member].action = Some((id, now))
        }
    }
    for (i, track) in faces.iter_mut().enumerate() {
        let next = track.frame(table, now, party.members[i].conditions, rng);
        if next != party.members[i].expression {
            party.members[i].expression = next
        }
    }
}
#[test]
#[ignore = "uses the installed audio archive and portrait tables"]
fn speech_and_face_share_the_target_and_reset() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    for portrait in PortraitId::ALL {
        let face = PortraitId::ALL.iter().position(|p| p == portrait).unwrap();
        for speech in [9, 18, 20, 24] {
            let id = assets.data().interface.voice_id(face, speech, 0).unwrap();
            assert!(manager.load_sound(id, &mut audio).is_some(), "missing {id}");
        }
    }
    let mut party = Party::default();
    party.members[2].portrait = PortraitId::GirlA;
    let mut app = App::new();
    app.insert_resource(party)
        .insert_resource(assets)
        .insert_resource(manager)
        .insert_resource(Time::<()>::default())
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_systems(Update, update);
    app.world_mut().write_message(Reaction::house(2, Cue::Closed));
    app.update();
    let w = app.world_mut();
    let ids = w
        .resource_mut::<Messages<PlayUiSoundEvent>>()
        .drain()
        .map(|m| m.sound_id)
        .collect::<Vec<_>>();
    assert_eq!(ids, [5818]);
    assert_eq!(
        w.resource::<Party>().members.each_ref().map(|m| m.expression.index()),
        [1, 1, 25, 1]
    );
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(260));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[2].expression.index(), 26);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(800));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[2].expression.index(), 1);
}

#[test]
#[ignore = "uses the installed portrait frames"]
fn idle_glance_uses_the_native_duration_then_returns_to_neutral() {
    let a = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut face = Track {
        action: Some((54, 1.)),
        idle_at: 0.,
    };
    let mut rng = SplitMix64::seeded();
    let table = &a.data().interface;
    assert_eq!(face.frame(table, 1.49, 0, &mut rng).index(), 21);
    assert_eq!(face.frame(table, 1.5, 0, &mut rng).index(), 1);
    assert!((1.75..3.75).contains(&face.idle_at));
}

#[derive(Message, Clone, Copy)]
pub(crate) struct PortraitEffect {
    pub member: usize,
    pub sparkle: openmm_data::assets::portraits::Sparkle,
}
