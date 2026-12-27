pub(crate) use crate::shared::textures::*;
use std::error::Error;

use bevy::prelude::*;
use openmm_data::Assets;

/// Wraps Assets Hub with global game data loaded once at startup.
#[derive(Resource, Clone)]
pub struct GameAssets {
    assets: std::sync::Arc<Assets>,
    media: std::sync::Arc<std::sync::RwLock<openmm_data::assets::MediaCache>>,
}

impl GameAssets {
    pub fn new(path: std::path::PathBuf) -> Result<Self, Box<dyn Error>> {
        let assets = Assets::new(&*path.to_string_lossy())?;
        Ok(Self {
            assets: assets.into(),
            media: std::sync::RwLock::new(openmm_data::assets::MediaCache::new()).into(),
        })
    }

    pub fn assets(&self) -> &Assets {
        &self.assets
    }

    pub fn data(&self) -> &openmm_data::GameData {
        self.assets.data()
    }

    pub fn quests(&self) -> &openmm_data::quests::QuestNames {
        &self.assets.data().quests
    }

    pub fn autonotes(&self) -> Option<&openmm_data::autonotes::AutonotesTable> {
        self.assets.data().autonotes_table.as_ref()
    }

    pub fn npcbtb(&self) -> Option<&openmm_data::npcbtb::NpcBtbTable> {
        self.assets.data().npcbtb_table.as_ref()
    }

    pub fn npctext(&self) -> Option<&openmm_data::npctext::NpcTextTable> {
        self.assets.data().npctext_table.as_ref()
    }

    pub fn npctopic(&self) -> Option<&openmm_data::npctopic::NpcTopicTable> {
        self.assets.data().npctopic_table.as_ref()
    }

    pub fn proftext(&self) -> Option<&openmm_data::proftext::ProfTextTable> {
        self.assets.data().proftext_table.as_ref()
    }

    /// Game-engine API: decoded, game-ready assets (sprites, bitmaps, icons, fonts, NPC tables).
    pub fn lod(&self) -> openmm_data::assets::LodDecoder<'_> {
        self.assets.lod()
    }

    /// Retrieve an already-opened SND archive by stem name (e.g. `"audio"` for `Audio.snd`).
    pub fn get_snd(&self, name: &str) -> Option<&openmm_data::assets::SndArchive> {
        self.assets.get_snd(name)
    }

    /// Access the loaded dsounds.bin table (sound ID → filename mapping).
    pub fn dsounds(&self) -> Option<&openmm_data::dsounds::DSounds> {
        self.assets.dsounds()
    }

    /// Get raw SMK video bytes by name (e.g. `"3dologo"`).
    /// Searches all loaded VID archives including the `Anims/` directory.
    pub fn smk_bytes(&self, name: &str) -> Option<Vec<u8>> {
        self.assets.get_smk(name).ok()
    }

    // ── Media Caching API ───────────────────────────────────────────────────

    /// Preload the decoded WAV audio for an SMK video so it's ready instantly.
    pub fn preload_smk_audio(&self, name: &str) {
        if let Ok(mut media) = self.media.write() {
            media.preload_video_audio(name, &self.assets);
        }
    }

    /// Retrieve pre-decoded WAV audio for an SMK video (cached or decodes instantly).
    pub fn smk_audio(&self, name: &str) -> Option<Vec<u8>> {
        self.media.write().ok()?.video_audio_wav(name, &self.assets)
    }

    /// Preload a music file into memory (e.g., `"13"` → `Music/13.mp3`).
    pub fn preload_music(&self, track: &str) {
        if let Ok(mut media) = self.media.write() {
            media.preload_music(track, &self.assets);
        }
    }

    /// Retrieve music bytes for a track (cached or reads instantly).
    pub fn music_bytes(&self, track: &str) -> Option<Vec<u8>> {
        self.media.write().ok()?.music_bytes(track, &self.assets)
    }

    // ────────────────────────────────────────────────────────────────────────

    /// Load a LOD icon by name as a nearest-neighbor Bevy Image handle.
    /// Returns `None` if the icon is not found.
    pub fn load_icon(&self, name: &str, images: &mut bevy::asset::Assets<Image>) -> Option<bevy::asset::Handle<Image>> {
        let img = self.lod().icon(name)?;
        let mut bevy_img = dynamic_to_bevy_image(img);
        bevy_img.sampler = bevy::image::ImageSampler::nearest();
        Some(images.add(bevy_img))
    }
}
