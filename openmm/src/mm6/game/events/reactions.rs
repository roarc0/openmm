//! Both native house commands and EVT reactions use the installed portrait tables.
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::{
            Party,
            creation::SplitMix64,
            portrait::{PortraitFrame, PortraitId, VoiceLine},
        },
        sound::{
            SoundManager,
            effects::{PlaySpeechEvent, Speaker},
        },
    },
};
use bevy::prelude::*;

#[derive(Message, Clone, Copy)]
pub(crate) struct Reaction {
    pub member: usize,
    pub kind: Kind,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Kind {
    Expression(u8),
    Animation(u8),
}
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    InsufficientGold = 38,
    Begged = 53,
    BegRefused = 54,
    Threatened = 55,
    ThreatRefused = 56,
    Bribed = 57,
    BribeRefused = 58,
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
    pub fn animation(member: usize, id: u8) -> Self {
        Self {
            member,
            kind: Kind::Animation(id),
        }
    }

    pub fn house(member: usize, cue: Cue) -> Self {
        Self::animation(member, cue as u8)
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
fn voice_sound(
    table: &openmm_data::assets::interface::Interface,
    manager: &SoundManager,
    portrait: PortraitId,
    voice: VoiceLine,
    roll: usize,
) -> Option<u32> {
    let face = PortraitId::ALL.iter().position(|p| *p == portrait)?;
    table
        .voice_id(face, voice.index(), roll)
        .filter(|&id| manager.dsounds.get_by_id(id).is_some())
        .or_else(|| portrait.voice_by_name(voice, manager, roll))
}

pub(crate) fn update(
    mut events: MessageReader<Reaction>,
    mut playback: Local<Playback>,
    assets: Res<GameAssets>,
    manager: Option<Res<SoundManager>>,
    mut sounds: Option<MessageWriter<PlaySpeechEvent>>,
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
        let sound = manager.as_deref().and_then(|manager| {
            let voice = VoiceLine::from_index(speech?)?;
            voice_sound(table, manager, member.portrait, voice, rng.next_u64() as usize)
        });
        debug!(
            "portrait {} {:?} speech {:?} sound {:?} expression {:?}",
            event.member, event.kind, speech, sound, group
        );
        if let (Some(sound_id), Some(writer)) = (sound, sounds.as_mut()) {
            writer.write(PlaySpeechEvent {
                speaker: Speaker::Member(event.member),
                sound_id,
            });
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
#[ignore = "uses installed MM6 reaction, portrait and sound tables"]
fn installed_reaction_variants_resolve_for_each_portrait() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    use openmm_data::Archive;
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    let mut unavailable = std::collections::BTreeSet::new();
    let table = &assets.data().interface;
    let mut populated = 0;
    for id in 0..=102 {
        if table.reaction(id, 0) != (None, None) {
            populated += 1;
        }
        // Two speech slots and five expression slots, with zero entries skipped.
        for seed in 0..10 {
            let (speech, group) = table.reaction(id, seed);
            if let Some(group) = group {
                assert!(
                    table.frame(group, 0).and_then(PortraitFrame::from_index).is_some(),
                    "reaction {id}, group {group}"
                );
            }
            if let Some(line) = speech {
                let voice = VoiceLine::from_index(line).unwrap();
                for (face, portrait) in PortraitId::ALL.iter().enumerate() {
                    for roll in 0..3 {
                        let Some(sound) = voice_sound(table, &manager, *portrait, voice, roll) else {
                            unavailable.insert((face, line));
                            continue;
                        };
                        let name = manager
                            .dsounds
                            .get_by_id(sound)
                            .unwrap()
                            .name()
                            .unwrap()
                            .to_ascii_lowercase();
                        assert!(
                            name.starts_with(&format!("{}{:02}", portrait.prefix().to_ascii_lowercase(), line)),
                            "reaction {id}, face {face}, speech {line}, got {name}"
                        );
                        if manager.snd_archive.contains(&name) {
                            assert!(manager.load_sound(sound, &mut audio).is_some(), "unreadable {name}");
                        } else {
                            unavailable.insert((face, line));
                        }
                    }
                }
            }
        }
    }
    assert_eq!(populated, 97);
    // Missing samples in the VI reference install. Never borrow another character's voice.
    assert!(
        unavailable
            .iter()
            .all(|pair| matches!(pair, (5, 39) | (6, 37) | (10, 37))),
        "{unavailable:?}"
    );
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
        .add_message::<PlaySpeechEvent>()
        .add_systems(Update, update);
    app.world_mut().write_message(Reaction::house(2, Cue::Closed));
    app.update();
    let w = app.world_mut();
    let ids = w
        .resource_mut::<Messages<PlaySpeechEvent>>()
        .drain()
        .map(|m| (m.speaker, m.sound_id))
        .collect::<Vec<_>>();
    assert_eq!(ids, [(Speaker::Member(2), 5818)]);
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

#[test]
#[ignore = "uses installed MM6 portrait, overlay and audio resources"]
fn monster_conditions_resolve_for_every_portrait() {
    use openmm_data::assets::{monsters::bonus::Effect::*, portraits::condition_image};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    let ui = &assets.data().interface;
    let mut rng = SplitMix64::seeded();
    for (slot, effect) in [
        Curse,
        Weak,
        Sleep,
        Fear,
        Drunk,
        Insane,
        Poison1,
        Disease1,
        Poison2,
        Disease2,
        Poison3,
        Disease3,
        Paralyze,
        Unconscious,
        Dead,
        Stone,
        Eradicated,
        Age,
        DrainSp,
    ]
    .into_iter()
    .enumerate()
    {
        let (reaction, sound) = effect.feedback();
        assert!(
            manager.load_sound(sound, &mut audio).is_some(),
            "{effect:?} sound {sound}"
        );
        let voiced = reaction.and_then(|id| ui.reaction(id, 0).0).is_some();
        assert_eq!(
            voiced,
            !matches!(
                effect,
                Sleep | Fear | Paralyze | Unconscious | Stone | Dead | Eradicated
            ),
            "{effect:?}"
        );
        if slot >= 17 {
            continue;
        }
        assert_eq!(effect as usize, slot);
        let mask = 1 << slot;
        let group = ui.condition_group(mask).unwrap();
        let frame = Track::default().frame(ui, 0., mask, &mut rng);
        if !matches!(effect, Dead | Eradicated) {
            assert_eq!(Some(frame.index()), ui.frame(group, 0), "{effect:?}");
            assert_ne!(frame.index(), 1, "{effect:?}");
        }
        for portrait in PortraitId::ALL {
            let path = portrait.status_texture(frame, mask);
            assert!(
                assets.lod().icon(path.strip_prefix("icons/").unwrap()).is_some(),
                "{path}"
            );
        }
    }
    assert_eq!(condition_image(1 << 14), Some("DEAD"));
    assert_eq!(condition_image((1 << 14) | (1 << 15)), None);
    assert_eq!(condition_image((1 << 15) | (1 << 16)), Some("ERADCATE"));
}

#[test]
#[ignore = "installed MM6 combat voices and portrait frames"]
fn combat_feedback_uses_the_affected_portrait_and_respects_silent_rows() {
    use bevy::ecs::system::RunSystemOnce;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut w = World::new();
    w.insert_resource(assets);
    w.insert_resource(manager);
    w.init_resource::<Time>();
    w.init_resource::<Party>();
    w.init_resource::<Messages<Reaction>>();
    w.init_resource::<Messages<PlaySpeechEvent>>();
    for id in [1, 2, 24, 40, 48, 49, 50, 51, 52] {
        w.write_message(Reaction::animation(2, id));
        w.run_system_once(update).unwrap();
        w.resource_mut::<Messages<Reaction>>().clear();
        let speech: Vec<_> = w.resource_mut::<Messages<PlaySpeechEvent>>().drain().collect();
        let member = &w.resource::<Party>().members[2];
        let table = &w.resource::<GameAssets>().data().interface;
        let manager = w.resource::<SoundManager>();
        assert!(
            (0..10).any(|seed| {
                let (voice, group) = table.reaction(id, seed);
                let frame = group
                    .and_then(|g| table.frame(g, 0))
                    .and_then(PortraitFrame::from_index)
                    .unwrap_or(PortraitFrame::NEUTRAL);
                frame == member.expression
                    && match (voice, speech.as_slice()) {
                        (None, []) => true,
                        (
                            Some(line),
                            [
                                PlaySpeechEvent {
                                    speaker: Speaker::Member(2),
                                    sound_id,
                                },
                            ],
                        ) => (0..3).any(|roll| {
                            voice_sound(
                                table,
                                manager,
                                member.portrait,
                                VoiceLine::from_index(line).unwrap(),
                                roll,
                            ) == Some(*sound_id)
                        }),
                        _ => false,
                    }
            }),
            "combat reaction {id}"
        );
    }
}
