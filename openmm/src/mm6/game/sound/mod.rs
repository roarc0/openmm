pub(crate) mod actor_sounds;
pub(crate) mod decoration_sounds;
pub(crate) mod effects;
pub(crate) mod footsteps;
pub(crate) mod music;

use bevy::prelude::*;
use openmm_data::{Archive, dsounds::DSounds, snd::SndArchive, snd::SndExt};
use std::collections::{HashMap, HashSet};

use crate::mm6::assets::GameAssets;

/// Central resource for all audio: music and sound effects.
#[derive(Resource)]
pub struct SoundManager {
    pub dsounds: DSounds,
    pub snd_archive: SndArchive,
    cache: HashMap<u32, Handle<AudioSource>>,
    /// Compressed map tracks, keyed by name.
    track_cache: HashMap<String, Handle<music::Track>>,
    /// Sound IDs that failed to load — never retry or re-warn.
    failed: HashSet<u32>,
}

// VI has duplicate speech IDs in DSOUNDS. Keep the original descriptor table intact
// and correct the voice bank only in the playback copy, before caching by ID.
fn playback_sounds(mut sounds: DSounds) -> DSounds {
    use crate::mm6::game::player::party::portrait::PortraitId;
    let mut ids = HashSet::new();
    let duplicates: HashSet<_> = sounds
        .items
        .iter()
        .map(|s| s.sound_id)
        .filter(|id| !ids.insert(*id))
        .collect();
    for entry in &mut sounds.items {
        let id = entry.sound_id;
        if !duplicates.contains(&id) || !openmm_data::assets::portraits::is_character_voice(id) {
            continue;
        }
        let Some(name) = entry.name() else { continue };
        if let Some(face) = PortraitId::ALL
            .iter()
            .position(|p| name.get(..5).is_some_and(|s| s.eq_ignore_ascii_case(p.prefix())))
        {
            let corrected = 5000 + 100 * face as u32 + id % 100;
            if ids.insert(corrected) {
                entry.sound_id = corrected;
            }
        }
    }
    sounds
}

#[test]
fn duplicate_voice_ids_are_separated_before_caching() {
    let mut bytes = 3u32.to_le_bytes().to_vec();
    for (name, id) in [("MaleB09a", 5018u32), ("MaleA09a", 5018), ("other", 210)] {
        let mut row = [0; 112];
        row[..name.len()].copy_from_slice(name.as_bytes());
        row[32..36].copy_from_slice(&id.to_le_bytes());
        bytes.extend(row);
    }
    let sounds = playback_sounds(DSounds::parse(&bytes).unwrap());
    for (id, name) in [(5018, "malea09a"), (5118, "maleb09a"), (210, "other")] {
        assert_eq!(sounds.get_by_id(id).unwrap().name().as_deref(), Some(name));
    }
}

impl SoundManager {
    /// Build a SoundManager from already-loaded game assets.
    /// Returns None if dsounds or Audio.snd are missing.
    #[cfg(any(test, feature = "editor"))]
    pub fn from_game_assets(game_assets: &GameAssets) -> Option<Self> {
        let dsounds = game_assets.dsounds()?.clone();
        let snd_archive = game_assets.get_snd("audio")?.clone();

        Some(Self {
            dsounds: playback_sounds(dsounds),
            snd_archive,
            cache: HashMap::new(),
            track_cache: HashMap::new(),
            failed: HashSet::new(),
        })
    }

    /// Load a sound by dsounds ID into Bevy assets, caching the handle.
    /// Returns None if the sound ID doesn't exist or the WAV can't be extracted.
    /// Failed IDs are cached so we warn exactly once per bad ID.
    pub fn load_sound(
        &mut self,
        sound_id: u32,
        audio_sources: &mut Assets<AudioSource>,
    ) -> Option<Handle<AudioSource>> {
        if let Some(handle) = self.cache.get(&sound_id) {
            return Some(handle.clone());
        }
        if self.failed.contains(&sound_id) {
            return None;
        }

        let info = self.dsounds.get_by_id(sound_id).or_else(|| {
            warn!("Sound ID {} not found in dsounds.bin", sound_id);
            None
        });
        let Some(info) = info else {
            self.failed.insert(sound_id);
            return None;
        };
        // MM6.exe 0x48E0E1 and 0x48EF60: unnamed slots and missing samples
        // have no playback buffer. Never substitute another monster's voice.
        let name = info.name().unwrap_or_default();
        if name.is_empty() || !self.snd_archive.contains(&name) {
            debug!("No sample for sound ID {sound_id} ({name:?})");
            self.failed.insert(sound_id);
            return None;
        }
        let Some(wav_bytes) = self.snd_archive.get(&name).or_else(|| {
            warn!("Cannot decode '{}' (id={}) in Audio.snd", name, sound_id);
            None
        }) else {
            self.failed.insert(sound_id);
            return None;
        };

        // Validate WAV: RIFF header + PCM format
        if wav_bytes.len() < 44 || &wav_bytes[0..4] != b"RIFF" || &wav_bytes[8..12] != b"WAVE" {
            warn!("Sound '{}' (id={}) is not a valid WAV header", name, sound_id);
            self.failed.insert(sound_id);
            return None;
        }
        if let Some(fmt_pos) = wav_bytes.windows(4).position(|w| w == b"fmt ")
            && wav_bytes.len() > fmt_pos + 9
        {
            let audio_fmt = u16::from_le_bytes([wav_bytes[fmt_pos + 8], wav_bytes[fmt_pos + 9]]);
            if audio_fmt != 1 && audio_fmt != 17 {
                // 1=PCM, 17=IMA ADPCM (handled by SndExt)
                warn!("Sound '{}' (id={}) unsupported format {}", name, sound_id, audio_fmt);
                self.failed.insert(sound_id);
                return None;
            }
        }

        debug!("Loaded sound '{}' (id={}): {} bytes", name, sound_id, wav_bytes.len());

        let source = AudioSource {
            bytes: wav_bytes.into(),
        };
        let handle = audio_sources.add(source);
        self.cache.insert(sound_id, handle.clone());
        Some(handle)
    }

    /// Retrieve or read music bytes for a track, caching the Bevy handle.
    fn get_music(
        &mut self,
        track: &str,
        game_assets: &GameAssets,
        audio_sources: &mut Assets<music::Track>,
    ) -> Option<Handle<music::Track>> {
        let key = format!("music/{}", track);
        if let Some(handle) = self.track_cache.get(&key) {
            return Some(handle.clone());
        }

        if let Some(bytes) = game_assets.music_bytes(track)
            && !bytes.is_empty()
        {
            let handle = audio_sources.add(music::Track(bytes.into()));
            self.track_cache.insert(key, handle.clone());
            return Some(handle);
        }
        None
    }
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        // MM6 world units are large (512 per tile). Scale so ~2 tiles = normal attenuation distance.
        app.add_plugins((
            music::MusicPlugin,
            effects::EffectsPlugin,
            footsteps::FootstepsPlugin,
            decoration_sounds::DecorationSoundsPlugin,
        ))
        .insert_resource(bevy::audio::DefaultSpatialScale(bevy::audio::SpatialScale::new(
            1.0 / 800.0,
        )))
        .add_systems(Startup, init_sound_manager);
    }
}

fn init_sound_manager(mut commands: Commands, game_assets: Res<GameAssets>) {
    let Some(dsounds) = game_assets.dsounds().cloned() else {
        warn!("dsounds.bin not loaded — sound effects disabled");
        return;
    };

    let Some(snd_archive) = game_assets.get_snd("audio").cloned() else {
        warn!("Audio.snd not found in loaded archives — sound effects disabled");
        return;
    };

    info!(
        "Sound system initialized: {} descriptors, {} audio files",
        dsounds.items.len(),
        snd_archive.list_files().len()
    );
    commands.insert_resource(SoundManager {
        dsounds: playback_sounds(dsounds),
        snd_archive,
        cache: HashMap::new(),
        track_cache: HashMap::new(),
        failed: HashSet::new(),
    });
}

#[test]
#[ignore = "installed MM6 DSounds and Audio.snd"]
fn unavailable_samples_stay_silent() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    for id in [1403, 1443, 1453, 18081, 1192, 1193, 1452, 6074, 5674, 31405] {
        let name = manager.dsounds.get_by_id(id).unwrap().name().unwrap();
        assert!(name.is_empty() || !manager.snd_archive.contains(&name));
        assert!(manager.load_sound(id, &mut audio).is_none());
        assert!(manager.failed.contains(&id));
    }
    assert!(audio.is_empty());
    assert!(manager.load_sound(227, &mut audio).is_some());
}

#[test]
#[ignore = "installed MM6 monster sound descriptors and Audio.snd"]
fn monster_voices_decode_when_the_sample_exists() {
    use bevy::audio::Decodable;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    let mut checked = HashSet::new();
    for monster in &assets.data().monlist.monsters {
        for id in monster.sound_ids.map(u32::from) {
            if id == 0 || !checked.insert(id) {
                continue;
            }
            let available = manager
                .dsounds
                .get_by_id(id)
                .and_then(|row| row.name())
                .is_some_and(|name| !name.is_empty() && manager.snd_archive.contains(&name));
            let handle = manager.load_sound(id, &mut audio);
            assert_eq!(handle.is_some(), available, "sample {id}");
            if let Some(handle) = handle {
                assert!(audio.get(&handle).unwrap().decoder().next().is_some(), "sample {id}");
            }
        }
    }
    assert!(!audio.is_empty());
    for bat in &assets.data().monlist.monsters[6..=8] {
        for id in bat.sound_ids.map(u32::from) {
            assert!(manager.cache.contains_key(&id), "missing bat sample {id}");
        }
    }
}

#[test]
#[ignore = "installed MM6.exe, MapStats, DSounds and Audio.snd"]
fn dungeon_door_samples_decode_for_both_opening_dungeons() {
    use bevy::audio::Decodable;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut manager = SoundManager::from_game_assets(&assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    for map in ["d01.blv", "d02.blv"] {
        let base = assets.data().door_sound(map).unwrap();
        for id in [base, base + 1] {
            let handle = manager.load_sound(id, &mut audio).unwrap();
            assert!(audio.get(&handle).unwrap().decoder().next().is_some());
        }
    }
    assert!(assets.data().door_sound("unknown.blv").is_none());
}
