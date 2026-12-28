use bevy::{ecs::message::MessageReader, prelude::*, transform::TransformSystems};

use super::SoundManager;
use crate::mm6::{
    assets::GameAssets,
    screens::{FeedbackSound, runtime::ScreenLayers},
};

/// Resolve the outcome after the transaction, independently of the input device.
/// The topmost screen with a binding wins, even when it deliberately mutes a cue.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Feedback<'w> {
    layers: Option<Res<'w, ScreenLayers>>,
    assets: Res<'w, GameAssets>,
    events: Option<MessageWriter<'w, PlayUiSoundEvent>>,
    speech: Option<MessageWriter<'w, PlaySpeechEvent>>,
}

impl Feedback<'_> {
    pub fn play(&mut self, cue: FeedbackSound) {
        let Some(layers) = self.layers.as_deref() else { return };
        let Some(name) = layers
            .order
            .iter()
            .rev()
            .find_map(|id| layers.screens.get(id)?.feedback_sounds.get(&cue))
        else {
            return;
        };
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        if let Some(table) = self.assets.dsounds()
            && let Some(writer) = self.events.as_mut()
        {
            if let Some(sound) = table.get_by_name(name) {
                writer.write(PlayUiSoundEvent {
                    sound_id: sound.sound_id,
                });
            } else {
                warn!("No sound named {name:?} for {cue:?}");
            }
        }
    }

    /// Owner voices vary by building and come from the installed movie table.
    pub fn play_id(&mut self, id: Option<u32>) {
        if let Some(sound_id) = id
            && let Some(writer) = self.events.as_mut()
            && self
                .assets
                .dsounds()
                .is_some_and(|table| table.get_by_id(sound_id).is_some())
        {
            writer.write(PlayUiSoundEvent { sound_id });
        }
    }

    /// Owner lines share one channel, so a new line replaces the previous one.
    pub fn say(&mut self, speaker: Speaker, id: Option<u32>) -> bool {
        let Some(sound_id) = id.filter(|&id| self.assets.dsounds().is_some_and(|t| t.get_by_id(id).is_some())) else {
            return false;
        };
        let Some(writer) = self.speech.as_mut() else {
            return false;
        };
        writer.write(PlaySpeechEvent { speaker, sound_id });
        true
    }
}

#[cfg(test)]
pub(crate) fn test_hud() -> ScreenLayers {
    let hud: crate::mm6::screens::Screen =
        ron::from_str(include_str!("../../../../assets/mm6/screens/ingame.ron")).unwrap();
    let mut layers = ScreenLayers::default();
    layers.order.push(hud.id.clone());
    layers.screens.insert(hud.id.clone(), hud);
    layers
}

use crate::mm6::game::InGame;
use crate::mm6::game::player::Player;

/// Marker for looping spatial sounds that should be distance-culled.
#[derive(Component)]
struct LoopingSpatialSound(Handle<AudioSource>);

/// Max distance (world units) for looping spatial sounds.
/// At spatial scale 1/800, a sound at
/// 2000 units is ~2.5x reference distance — practically inaudible.
const SOUND_CULL_DISTANCE: f32 = 2000.0;

/// Message to play a sound effect at a 3D position.
#[derive(Message)]
pub struct PlaySoundEvent {
    pub terrain: Entity,
    pub sound_id: u32,
    pub position: Vec3,
}

/// Message to play a non-positional UI sound.
#[derive(Message)]
pub struct PlayUiSoundEvent {
    pub sound_id: u32,
}

/// A voice channel. VI 0x48EDB2 stops a playing sample with the same object ID
/// unless it is the same sound. Members use 0x138 + 8 × index | 4 (0x488D87),
/// house owners 0x326 (0x496385).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Speaker {
    Member(usize),
    Owner,
}

/// Message to say a line on a speaker's channel.
#[derive(Message)]
pub struct PlaySpeechEvent {
    pub speaker: Speaker,
    pub sound_id: u32,
}

/// The line a speaker is saying. Despawns when it finishes.
#[derive(Component)]
pub(crate) struct Speech {
    pub speaker: Speaker,
    pub sound_id: u32,
}

/// Message to play a one-shot spatial sound (plays once then despawns).
#[derive(Message)]
pub struct PlayOnceSoundEvent {
    pub actor: Option<Entity>,
    pub sound_id: u32,
    pub position: Vec3,
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaySoundEvent>()
            .add_message::<PlayUiSoundEvent>()
            .add_message::<PlayOnceSoundEvent>()
            .add_message::<PlaySpeechEvent>()
            .add_systems(
                Update,
                (
                    handle_play_sound,
                    handle_play_ui_sound,
                    handle_play_speech,
                    handle_play_once_sound,
                ),
            )
            .add_systems(
                PostUpdate,
                cull_distant_looping_sounds
                    .after(TransformSystems::Propagate)
                    .run_if(in_state(crate::mm6::GameState::Game)),
            );
    }
}

/// PlaybackSettings only configures a sink when Bevy creates it. Keep distant
/// sources out of the mixer entirely, including the ones on adjacent maps.
fn cull_distant_looping_sounds(
    mut commands: Commands,
    cfg: Res<crate::system::config::GameConfig>,
    player_q: Query<&GlobalTransform, With<Player>>,
    mut sounds: Query<(
        Entity,
        &GlobalTransform,
        &LoopingSpatialSound,
        Option<&mut PlaybackSettings>,
        Option<&mut SpatialAudioSink>,
    )>,
) {
    let Ok(player) = player_q.single() else { return };
    let volume = bevy::audio::Volume::Linear(cfg.sfx_volume);
    for (entity, transform, source, settings, sink) in &mut sounds {
        let distance = transform.translation().distance_squared(player.translation());
        let audible = cfg.sfx_volume > 0. && distance < SOUND_CULL_DISTANCE * SOUND_CULL_DISTANCE;
        match (audible, settings) {
            (true, None) => {
                commands.entity(entity).insert((
                    AudioPlayer(source.0.clone()),
                    PlaybackSettings::LOOP.with_spatial(true).with_volume(volume),
                ));
            }
            (true, Some(mut settings)) if settings.volume != volume => {
                settings.volume = volume;
                if let Some(mut sink) = sink {
                    sink.set_volume(volume);
                }
            }
            (false, Some(_)) => {
                commands
                    .entity(entity)
                    .remove::<(AudioPlayer, PlaybackSettings, SpatialAudioSink)>();
            }
            _ => {}
        }
    }
}

fn handle_play_sound(
    mut commands: Commands,
    mut sound_manager: Option<ResMut<SoundManager>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut events: MessageReader<PlaySoundEvent>,
) {
    let Some(ref mut sound_manager) = sound_manager else {
        events.clear();
        return;
    };

    for ev in events.read() {
        let Some(handle) = sound_manager.load_sound(ev.sound_id, &mut audio_sources) else {
            debug!("Sound id {} not found or failed to load", ev.sound_id);
            continue;
        };

        if let Ok(mut terrain) = commands.get_entity(ev.terrain) {
            terrain.with_child((LoopingSpatialSound(handle), Transform::from_translation(ev.position)));
        }
    }
}

fn handle_play_ui_sound(
    mut commands: Commands,
    mut sound_manager: Option<ResMut<SoundManager>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut events: MessageReader<PlayUiSoundEvent>,
    cfg: Res<crate::system::config::GameConfig>,
    controls: Option<Res<crate::mm6::game::controls::ControlSettings>>,
) {
    let Some(ref mut sound_manager) = sound_manager else {
        for _ in events.read() {}
        return;
    };

    for ev in events.read() {
        let volume = ui_volume(ev.sound_id, &cfg, controls.as_deref());
        if volume <= 0. {
            continue;
        }
        let Some(handle) = sound_manager.load_sound(ev.sound_id, &mut audio_sources) else {
            debug!("UI sound id {} not found", ev.sound_id);
            continue;
        };

        commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                volume: bevy::audio::Volume::Linear(volume),
                ..default()
            },
            InGame,
        ));
    }
}

fn ui_volume(
    sound_id: u32,
    cfg: &crate::system::config::GameConfig,
    controls: Option<&crate::mm6::game::controls::ControlSettings>,
) -> f32 {
    if openmm_data::assets::portraits::is_character_voice(sound_id) {
        controls.map_or(1., |c| c.voice_volume)
    } else {
        cfg.sfx_volume
    }
}

fn handle_play_speech(
    mut commands: Commands,
    mut sound_manager: Option<ResMut<SoundManager>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut events: MessageReader<PlaySpeechEvent>,
    playing: Query<(Entity, &Speech)>,
    cfg: Res<crate::system::config::GameConfig>,
    controls: Option<Res<crate::mm6::game::controls::ControlSettings>>,
) {
    let Some(ref mut sound_manager) = sound_manager else {
        events.clear();
        return;
    };
    let mut channels: std::collections::HashMap<_, _> =
        playing.iter().map(|(e, s)| (s.speaker, (e, s.sound_id))).collect();
    for ev in events.read() {
        let volume = ui_volume(ev.sound_id, &cfg, controls.as_deref());
        say(&mut commands, &mut channels, ev, volume, |id| {
            sound_manager.load_sound(id, &mut audio_sources)
        });
    }
}

/// Requests in one frame are resolved in order, so only the last one is heard.
fn say(
    commands: &mut Commands,
    channels: &mut std::collections::HashMap<Speaker, (Entity, u32)>,
    ev: &PlaySpeechEvent,
    volume: f32,
    load: impl FnOnce(u32) -> Option<Handle<AudioSource>>,
) {
    match channels.get(&ev.speaker) {
        Some(&(_, id)) if id == ev.sound_id => return,
        Some(&(old, _)) => {
            commands.entity(old).try_despawn();
            channels.remove(&ev.speaker);
        }
        None => {}
    }
    if volume <= 0. {
        return;
    }
    let Some(handle) = load(ev.sound_id) else {
        debug!("Speech sound id {} not found", ev.sound_id);
        return;
    };
    let entity = commands
        .spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                volume: bevy::audio::Volume::Linear(volume),
                ..default()
            },
            Speech {
                speaker: ev.speaker,
                sound_id: ev.sound_id,
            },
            InGame,
        ))
        .id();
    channels.insert(ev.speaker, (entity, ev.sound_id));
}

fn voice_speed(effects: &openmm_data::assets::ddm::effects::ActorEffects, ticks: u64) -> f32 {
    1. + 0.5 * f32::from(effects.shrink(ticks) - 1)
}

#[derive(bevy::ecs::system::SystemParam)]
struct ActorVoices<'w, 's> {
    actors: Query<'w, 's, &'static crate::mm6::game::actors::Actor>,
    listener: Query<'w, 's, &'static Transform, With<Player>>,
    settings: Option<Res<'w, crate::mm6::game::player::PlayerSettings>>,
    clock: Option<Res<'w, crate::mm6::game::state::GameTime>>,
}

fn handle_play_once_sound(
    mut commands: Commands,
    voices: ActorVoices,
    mut sound_manager: Option<ResMut<SoundManager>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut events: MessageReader<PlayOnceSoundEvent>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    let Some(ref mut sound_manager) = sound_manager else {
        for _ in events.read() {}
        return;
    };

    if cfg.sfx_volume <= 0.0 {
        for _ in events.read() {}
        return;
    }

    let party = voices.listener.single().ok().zip(voices.settings.as_deref());
    for ev in events.read() {
        let actor = ev.actor.and_then(|id| voices.actors.get(id).ok());
        if let (Some(actor), Some((player, settings))) = (actor, party)
            && !actor_audible(actor.integer_delta(ev.position, player.translation, settings.eye_height))
        {
            continue;
        }
        let Some(handle) = sound_manager.load_sound(ev.sound_id, &mut audio_sources) else {
            continue;
        };
        let speed = actor
            .zip(voices.clock.as_ref())
            .map_or(1., |(actor, time)| voice_speed(&actor.effects, time.ticks()));
        commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings {
                mode: bevy::audio::PlaybackMode::Despawn,
                spatial: true,
                speed,
                volume: bevy::audio::Volume::Linear(cfg.sfx_volume),
                ..default()
            },
            Transform::from_translation(ev.position),
            InGame,
        ));
    }
}

#[test]
fn ambient_audio_only_queues_nearby_sources_and_recovers_after_mute() {
    let mut app = App::new();
    app.init_resource::<crate::system::config::GameConfig>()
        .add_systems(Update, cull_distant_looping_sounds);
    app.world_mut().spawn((Player, GlobalTransform::IDENTITY));
    let source = app
        .world_mut()
        .spawn((LoopingSpatialSound(Handle::default()), GlobalTransform::IDENTITY))
        .id();
    for (x, volume, audible) in [
        (3000., 1., false),
        (100., 1., true),
        (100., 0., false),
        (100., 0.5, true),
        (100., 0.25, true),
        (3000., 1., false),
    ] {
        app.world_mut()
            .entity_mut(source)
            .insert(GlobalTransform::from_xyz(x, 0., 0.));
        app.world_mut()
            .resource_mut::<crate::system::config::GameConfig>()
            .sfx_volume = volume;
        app.update();
        let emitter = app.world().entity(source);
        assert_eq!(emitter.contains::<AudioPlayer>(), audible);
        if audible {
            let settings = emitter.get::<PlaybackSettings>().unwrap();
            assert!(!settings.paused && settings.spatial);
            assert_eq!(settings.volume, bevy::audio::Volume::Linear(volume));
        }
    }
}

#[test]
fn a_new_line_replaces_only_the_same_speakers_line() {
    let mut app = App::new();
    app.add_message::<PlaySpeechEvent>().add_systems(
        Update,
        |mut commands: Commands, mut events: MessageReader<PlaySpeechEvent>, playing: Query<(Entity, &Speech)>| {
            let mut channels = playing.iter().map(|(e, s)| (s.speaker, (e, s.sound_id))).collect();
            for ev in events.read() {
                say(&mut commands, &mut channels, ev, 1., |_| Some(Handle::default()));
            }
        },
    );
    let mut lines = |requests: &[(Speaker, u32)]| {
        for &(speaker, sound_id) in requests {
            app.world_mut().write_message(PlaySpeechEvent { speaker, sound_id });
        }
        app.update();
        let mut heard: Vec<_> = app
            .world_mut()
            .query::<&Speech>()
            .iter(app.world())
            .map(|s| (s.speaker, s.sound_id))
            .collect();
        heard.sort_by_key(|&(_, id)| id);
        heard
    };
    use Speaker::*;
    // Two requests for one member in one frame: only the last is heard.
    assert_eq!(
        lines(&[(Member(0), 5840), (Member(0), 5820), (Owner, 30101)]),
        [(Member(0), 5820), (Owner, 30101)]
    );
    // Repeating the line keeps it. Another member and the owner overlap.
    assert_eq!(
        lines(&[(Member(0), 5820), (Member(1), 5920)]),
        [(Member(0), 5820), (Member(1), 5920), (Owner, 30101)]
    );
    assert_eq!(
        lines(&[(Owner, 30103)]),
        [(Member(0), 5820), (Member(1), 5920), (Owner, 30103)]
    );
}

#[test]
fn shrinking_ray_speeds_up_actor_sounds_only_while_active() {
    use openmm_data::{assets::ddm::effects::ActorEffects, utils::time::TICKS_PER_MINUTE};
    for (rank, speed) in [1.5, 2., 2.5].into_iter().enumerate() {
        let mut effects = ActorEffects::default();
        effects.control(93, 1, rank, 100, default(), || 0);
        assert_eq!(voice_speed(&effects, 100), speed);
        assert_eq!(voice_speed(&effects, 100 + 5 * TICKS_PER_MINUTE), 1.);
    }
}

// MM6.exe 0x48ECE4 calls 0x445360 on absolute foot-coordinate deltas.
fn actor_audible(delta: [u32; 3]) -> bool {
    openmm_data::utils::approximate_distance(delta) <= 4096
}

#[test]
fn actor_hearing_includes_the_native_boundary() {
    assert!(actor_audible([4096, 0, 0]));
    assert!(!actor_audible([0, 4097, 0]));
    assert!(actor_audible([32, 4085, 0]));
    assert!(!actor_audible([4085, 32, 4]));
}
