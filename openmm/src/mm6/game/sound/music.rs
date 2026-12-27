use bevy::{ecs::message::MessageReader, prelude::*};

use crate::mm6::game::InGame;

/// Marker for the map music entity, so we can despawn it on map change.
#[derive(Component)]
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
        app.add_message::<PlayMusicEvent>().add_systems(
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
    mut audio_sources: ResMut<Assets<AudioSource>>,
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
                    mode: bevy::audio::PlaybackMode::Loop,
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

/// Sync music volume with config changes (from console commands).
fn sync_music_volume(
    cfg: Res<crate::system::config::GameConfig>,
    mut music_sinks: Query<&mut AudioSink, With<MapMusic>>,
) {
    if !cfg.is_changed() {
        return;
    }
    for mut sink in music_sinks.iter_mut() {
        sink.set_volume(bevy::audio::Volume::Linear(cfg.music_volume));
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
        .init_resource::<Assets<AudioSource>>()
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
