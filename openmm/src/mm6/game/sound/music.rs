use bevy::{ecs::message::MessageReader, prelude::*};

use bevy::audio::{AddAudioSource, Decodable};
use std::{io::Cursor, sync::Arc};

use crate::mm6::game::InGame;

// PlaybackMode::Loop buffers every decoded sample on its first pass.
// Rewind compressed input instead, keeping one decoder per active track.
#[derive(Asset, TypePath)]
pub(super) struct Track(pub(super) Arc<[u8]>);

impl Decodable for Track {
    type Decoder = Box<dyn rodio::Source + Send>;
    fn decoder(&self) -> Self::Decoder {
        match rodio::Decoder::builder()
            .with_byte_len(self.0.len() as u64)
            .with_data(Cursor::new(self.0.clone()))
            .build_looped()
        {
            Ok(decoder) => Box::new(decoder),
            Err(error) => {
                warn!("Failed to decode map music: {error}");
                Box::new(rodio::source::Empty::new())
            }
        }
    }
}

/// Menu and map players share volume control but have different lifetimes.
#[derive(Component, Default)]
pub(crate) struct MusicVolume;

/// Only map music is replaced by a map transition.
#[derive(Component)]
#[require(MusicVolume)]
pub struct MapMusic;

/// Message to request music playback. Sent by odm.rs or blv.rs when a map loads.
#[derive(Message)]
pub struct PlayMusicEvent {
    pub track: u8,
    pub volume: f32,
}

pub struct MusicPlugin;

impl Plugin for MusicPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<Track>()
            .add_message::<PlayMusicEvent>()
            .add_systems(
                Update,
                (
                    handle_play_music.run_if(resource_exists::<super::SoundManager>),
                    sync_music_volume,
                ),
            );
    }
}

fn handle_play_music(
    mut commands: Commands,
    mut audio_sources: ResMut<Assets<Track>>,
    mut events: MessageReader<PlayMusicEvent>,
    existing_music: Query<Entity, With<MapMusic>>,
    game_assets: Res<crate::mm6::assets::GameAssets>,
    mut sound_manager: ResMut<super::SoundManager>,
) {
    for ev in events.read() {
        for entity in existing_music.iter() {
            commands.entity(entity).despawn();
        }

        // Keep a muted track available for live volume changes after a load.
        if ev.track == 0 {
            continue;
        }

        let track = ev.track.to_string();
        let handle = sound_manager.get_music(&track, &game_assets, &mut audio_sources);

        if let Some(handle) = handle {
            commands.spawn((
                AudioPlayer(handle),
                PlaybackSettings {
                    mode: bevy::audio::PlaybackMode::Once,
                    volume: bevy::audio::Volume::Linear(ev.volume),
                    ..default()
                },
                MapMusic,
                InGame,
            ));
            info!("Playing music track {} (vol={:.1})", ev.track, ev.volume);
        } else {
            warn!("Music track {} not found", ev.track);
        }
    }
}

/// Bevy can attach the sink after the most recent volume change.
pub(crate) fn sync_music_volume(
    cfg: Res<crate::system::config::GameConfig>,
    mut music_sinks: Query<&mut AudioSink, With<MusicVolume>>,
) {
    for mut sink in &mut music_sinks {
        if cfg.is_changed() || sink.is_added() {
            sink.set_volume(bevy::audio::Volume::Linear(cfg.music_volume));
        }
    }
}

#[test]
#[ignore = "requires installed MM6 archives"]
fn loading_while_muted_keeps_a_track_to_unmute() {
    use crate::mm6::assets::GameAssets;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = super::SoundManager::from_game_assets(&assets).unwrap();
    // Exercise the playback request without a device or original music.
    manager.track_cache.insert("music/2".into(), Handle::default());
    let mut app = App::new();
    app.insert_resource(assets)
        .insert_resource(manager)
        .init_resource::<Assets<Track>>()
        .add_message::<PlayMusicEvent>()
        .add_systems(Update, handle_play_music);
    for (track, expected) in [(2, 1), (0, 0)] {
        app.world_mut().write_message(PlayMusicEvent { track, volume: 0. });
        app.update();
        let world = app.world_mut();
        let mut query = world.query_filtered::<&PlaybackSettings, With<MapMusic>>();
        assert_eq!(query.iter(world).count(), expected);
        if track != 0 {
            assert_eq!(query.single(world).unwrap().volume, bevy::audio::Volume::Linear(0.));
        }
    }
}

#[test]
fn track_rewinds_after_the_last_sample() {
    // Mono PCM at 8 kHz, two silent samples. Exercise the decoder without an audio device.
    let bytes = b"RIFF(\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x80\x3e\0\0\x02\0\x10\0data\x04\0\0\0\0\0\0\0";
    let track = Track(bytes.as_slice().into());
    let mut decoder = track.decoder();
    for _ in 0..10 {
        assert_eq!(decoder.next(), Some(0.));
    }
}

#[test]
fn invalid_track_finishes_without_panicking() {
    assert_eq!(Track(Arc::from(&b"bad"[..])).decoder().next(), None);
}
