//! SMK video decoder — thin wrapper around the `smk` crate.

use ::smk::{FrameStatus, Smk};
use std::convert::TryInto;

pub use ::smk::SmkError;

/// Basic SMK header info extracted without a full decoder.
#[derive(Debug, Clone, Copy)]
pub struct SmkInfo {
    pub magic: [u8; 4],
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub frame_rate: i32,
}

impl SmkInfo {
    pub fn fps(&self) -> f32 {
        match self.frame_rate {
            0 => 10.0,
            r if r > 0 => 1000.0 / r as f32,
            r => 100_000.0 / (-r) as f32,
        }
    }
}

pub fn parse_smk_info(smk: &[u8]) -> Option<SmkInfo> {
    if smk.len() < 24 {
        return None;
    }
    let magic: [u8; 4] = smk[0..4].try_into().ok()?;
    if &magic != b"SMK2" && &magic != b"SMK4" {
        return None;
    }
    let width = u32::from_le_bytes(smk[4..8].try_into().ok()?);
    let height = u32::from_le_bytes(smk[8..12].try_into().ok()?);
    let frames = u32::from_le_bytes(smk[12..16].try_into().ok()?);
    let frame_rate = i32::from_le_bytes(smk[16..20].try_into().ok()?);
    Some(SmkInfo {
        magic,
        width,
        height,
        frames,
        frame_rate,
    })
}

/// Audio properties for the active track in an SMK file.
#[derive(Debug, Clone, Copy)]
pub struct SmkAudioInfo {
    pub track: u8,
    pub rate: u32,
    pub channels: u8,
    pub bitdepth: u8,
}

/// Decodes an SMK video frame by frame, yielding RGBA pixel data.
pub struct SmkDecoder {
    inner: Smk,
    pub width: u32,
    pub height: u32,
    pub frame_count: u32,
    /// Frames per second derived from the `usf` (microseconds per frame) field.
    pub fps: f32,
    /// Active audio track and its properties, if any audio is present.
    pub audio: Option<SmkAudioInfo>,
    started: bool,
    done: bool,
}

impl SmkDecoder {
    /// Create a decoder from raw SMK bytes.
    pub fn new(data: impl AsRef<[u8]>) -> Result<Self, SmkError> {
        let mut inner = Smk::open_memory(data.as_ref())?;

        let info = inner.info();
        let frame_count = info.frame_count;
        let fps = if info.microseconds_per_frame > 0.0 {
            1_000_000.0 / info.microseconds_per_frame as f32
        } else {
            10.0
        };

        let video = inner.info_video();
        let (width, height) = (video.width, video.height);

        let ai = inner.info_audio();
        let audio = (0..7u8).find(|&t| ai.track_mask & (1 << t) != 0).map(|t| SmkAudioInfo {
            track: t,
            rate: ai.rate[t as usize],
            channels: ai.channels[t as usize],
            bitdepth: ai.bitdepth[t as usize],
        });

        inner.enable_video(true);
        for t in 0..7u8 {
            inner.enable_audio(t, audio.is_some_and(|a| a.track == t));
        }

        Ok(Self {
            inner,
            width,
            height,
            frame_count,
            fps,
            audio,
            started: false,
            done: false,
        })
    }

    /// Restart a looping clip using the decoder's existing frame data.
    pub fn rewind(&mut self) {
        self.started = false;
        self.done = false;
    }

    /// Decode and return the next frame as RGBA pixels (`width * height * 4` bytes).
    /// Returns `None` when all frames are exhausted.
    pub fn next_frame(&mut self) -> Option<Vec<u8>> {
        self.advance().then(|| self.decode_current_frame())
    }

    fn advance(&mut self) -> bool {
        if self.done {
            return false;
        }

        let result = if !self.started {
            self.started = true;
            self.inner.first_frame()
        } else {
            self.inner.next_frame()
        };

        match result {
            Err(_) | Ok(FrameStatus::Done) => {
                self.done = true;
                false
            }
            Ok(FrameStatus::Last) => {
                self.done = true;
                true
            }
            Ok(FrameStatus::More) => true,
        }
    }

    /// Return raw PCM bytes for the current frame's audio chunk.
    /// Returns an empty vec if no audio track is active or the chunk is empty.
    pub fn decode_current_audio(&self) -> Vec<u8> {
        let Some(info) = self.audio else { return Vec::new() };
        self.inner
            .audio_data(info.track)
            .map(|d| d.to_vec())
            .unwrap_or_default()
    }

    fn decode_current_frame(&self) -> Vec<u8> {
        let pixels = self.width as usize * self.height as usize;
        let palette = self.inner.palette();
        let video = self.inner.video_data();
        let mut rgba = vec![0u8; pixels * 4];
        for i in 0..pixels {
            let [r, g, b] = palette[video[i] as usize];
            rgba[i * 4] = r;
            rgba[i * 4 + 1] = g;
            rgba[i * 4 + 2] = b;
            rgba[i * 4 + 3] = 255;
        }
        rgba
    }

    /// Decode all audio from raw SMK bytes into a WAV buffer.
    ///
    /// Creates a temporary decoder, iterates every frame to collect PCM samples,
    /// and wraps the result in a minimal RIFF/WAV header.  Returns `None` if the
    /// SMK has no audio track or decoding fails.
    pub fn extract_audio_wav(smk_bytes: &[u8]) -> Option<Vec<u8>> {
        let mut dec = Self::new(smk_bytes).ok()?;
        let info = dec.audio?;
        let mut pcm: Vec<u8> = Vec::new();
        // Menu preloading needs only the soundtrack. Avoid decoding and
        // allocating an RGBA image for every frame of a long movie.
        dec.inner.enable_video(false);
        while dec.advance() {
            pcm.extend_from_slice(&dec.decode_current_audio());
        }
        if pcm.is_empty() {
            return None;
        }
        Some(build_wav(&pcm, info.channels, info.rate, info.bitdepth))
    }
}

/// Build a minimal RIFF/WAV from raw PCM bytes.
fn build_wav(pcm: &[u8], channels: u8, sample_rate: u32, bitdepth: u8) -> Vec<u8> {
    let data_len = pcm.len() as u32;
    let block_align = (channels as u32) * (bitdepth as u32 / 8);
    let byte_rate = sample_rate * block_align;
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&(channels as u16).to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&(block_align as u16).to_le_bytes());
    wav.extend_from_slice(&(bitdepth as u16).to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    wav.extend_from_slice(pcm);
    wav
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed MM6 video archives"]
    fn building_video_rewinds_without_another_archive_read() {
        let assets = crate::Assets::new(crate::get_data_path()).unwrap();
        let mut clip = SmkDecoder::new(assets.get_smk("d01").unwrap()).unwrap();
        let first = clip.next_frame().unwrap();
        while clip.advance() {}
        clip.rewind();
        assert!(first == clip.next_frame().unwrap());
    }

    #[test]
    #[ignore = "requires installed MM6 video archives"]
    fn smk_decoder_reads_3dologo() {
        let assets = crate::Assets::new(crate::get_data_path()).unwrap();
        let bytes = assets.get_smk("3dologo").unwrap();

        let audio_only = SmkDecoder::extract_audio_wav(&bytes);
        let mut dec = SmkDecoder::new(bytes).expect("SmkDecoder::new");
        assert_eq!(dec.width, 640);
        assert_eq!(dec.height, 480);
        assert!(dec.frame_count > 0, "should have frames");
        assert!(dec.fps > 0.0, "fps should be positive");

        let frame = dec.next_frame().expect("first frame should exist");
        assert_eq!(frame.len(), (dec.width * dec.height * 4) as usize);
        if let Some(info) = dec.audio {
            let mut pcm = dec.decode_current_audio();
            while dec.advance() {
                pcm.extend(dec.decode_current_audio());
            }
            assert_eq!(
                audio_only.unwrap(),
                super::build_wav(&pcm, info.channels, info.rate, info.bitdepth)
            );
        }
        assert!(frame.iter().skip(3).step_by(4).all(|&a| a == 255));
    }
}
