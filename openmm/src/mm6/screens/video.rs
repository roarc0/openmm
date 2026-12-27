//! Inline SMK video playback: spawning and per-frame tick.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::message::MessageWriter;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use openmm_data::assets::SmkDecoder;

use super::runtime::{InlineVideo, ScreenActions, ScreenLayer};
use super::{REF_H, REF_W, VideoElement};
use crate::mm6::assets::GameAssets;
use crate::mm6::game::optional::OptionalWrite;

// ── Video spawning ──────────────────────────────────────────────────────────

pub(super) fn spawn_video_element(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    audio_sources: &mut Assets<AudioSource>,
    vid: &VideoElement,
    layer_tag: &ScreenLayer,
    game_assets: &GameAssets,
) {
    // A missing archive or invalid stream must not strand a modal movie.
    let finish = |commands: &mut Commands| {
        if !vid.on_end.is_empty() {
            commands.write_message(ScreenActions {
                actions: vid.on_end.clone(),
            });
        }
    };
    let Some(bytes) = game_assets.smk_bytes(&vid.video) else {
        warn!(
            "video element '{}': '{}' not found in Anims VID archives",
            vid.id, vid.video
        );
        finish(commands);
        return;
    };

    let decoder = match SmkDecoder::new(bytes.clone()) {
        Ok(d) => d,
        Err(e) => {
            warn!("video element '{}': failed to decode '{}': {e}", vid.id, vid.video);
            finish(commands);
            return;
        }
    };

    let native_w = decoder.width;
    let native_h = decoder.height;
    if decoder.audio.is_some()
        && let Some(wav) = game_assets.smk_audio(&vid.video)
        && !wav.is_empty()
    {
        let handle = audio_sources.add(AudioSource { bytes: wav.into() });
        let mode = if vid.looping {
            bevy::audio::PlaybackMode::Loop
        } else {
            bevy::audio::PlaybackMode::Despawn
        };
        commands.spawn((
            AudioPlayer(handle),
            PlaybackSettings { mode, ..default() },
            layer_tag.clone(),
        ));
    }

    let mut playback = playback(images, bytes, decoder);
    playback.looping = vid.looping;
    playback.skippable = vid.skippable;
    playback.on_skip = vid.on_skip.clone();
    playback.on_end = vid.on_end.clone();
    let image_handle = playback.image_handle.clone();
    let spf = playback.spf;
    let (w, h) = if vid.size.0 > 0.0 && vid.size.1 > 0.0 {
        vid.size
    } else {
        (native_w as f32, native_h as f32)
    };

    let initial_vis = if vid.hidden {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    let _video_entity = commands.spawn((
        ImageNode::new(image_handle.clone()).with_mode(NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(vid.position.0 / REF_W * 100.0),
            top: Val::Percent(vid.position.1 / REF_H * 100.0),
            width: Val::Percent(w / REF_W * 100.0),
            height: Val::Percent(h / REF_H * 100.0),
            ..default()
        },
        ZIndex(vid.z),
        initial_vis,
        layer_tag.clone(),
        playback,
    ));

    info!(
        "video element '{}': '{}' ({}x{}, {:.1}fps, loop={})",
        vid.id,
        vid.video,
        native_w,
        native_h,
        1.0 / spf,
        vid.looping
    );
}

/// Advance inline video frames and dispatch on_end actions.
pub(super) fn video_tick(
    pads: Query<&Gamepad>,
    console: Option<Res<super::debug::console::ConsoleState>>,
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut InlineVideo)>,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut actions: Option<MessageWriter<ScreenActions>>,
) {
    for (entity, mut vid) in &mut query {
        if vid.finished {
            continue;
        }
        vid.life_timer += time.delta_secs();

        // A startup skip bypasses the rest of the sequence, unlike natural completion.
        let override_skip = !vid.on_skip.is_empty();
        if vid.skippable
            && vid.life_timer > 0.1
            && !console.as_ref().is_some_and(|c| c.open)
            && (keys.just_pressed(KeyCode::Escape)
                || (override_skip && keys.get_just_pressed().next().is_some())
                || pads.iter().any(|p| p.just_pressed(GamepadButton::East)))
        {
            vid.finished = true;
            let skip = if override_skip { &vid.on_skip } else { &vid.on_end };
            if !skip.is_empty() {
                actions.try_write(ScreenActions { actions: skip.clone() });
            }
            commands.entity(entity).despawn();
            continue;
        }

        vid.frame_timer += time.delta_secs();

        // Process all frames that should have occurred since the last update.
        // Using a while loop ensures we catch up if the game frame rate hits a snag.
        while vid.frame_timer >= vid.spf {
            vid.frame_timer -= vid.spf;

            match vid.advance_frame() {
                Some(rgba) => {
                    if let Some(mut img) = images.get_mut(&vid.image_handle) {
                        img.data = Some(rgba);
                    }
                }
                None => {
                    if vid.looping {
                        // Restart decoder from beginning.
                        match SmkDecoder::new(vid.smk_bytes.clone()) {
                            Ok(mut new_dec) => {
                                // Immediately fetch the first frame of the new loop to prevent
                                // a one-frame "blank" or "last-frame" gap.
                                if let Some(rgba) = new_dec.next_frame()
                                    && let Some(mut img) = images.get_mut(&vid.image_handle)
                                {
                                    img.data = Some(rgba);
                                }
                                vid.decoder = new_dec;
                                vid.frames_shown = 1;
                                // Note: we keep the remaining frame_timer to preserve timing alignment.
                            }
                            Err(e) => {
                                warn!("video element '{}': loop restart failed: {e}", vid.id_str());
                                vid.finished = true;
                                break;
                            }
                        }
                    } else {
                        vid.finished = true;
                        if !vid.on_end.is_empty() {
                            actions.try_write(ScreenActions {
                                actions: vid.on_end.clone(),
                            });
                        }
                        commands.entity(entity).despawn();
                        break; // Stop processing frames for this despawned entity.
                    }
                }
            }
        }
    }
}

impl InlineVideo {
    // At 0x4A605E MM6 ends a one-shot after frame count - 1. Some SMK
    // streams (including Comped and End_dome) also encode a ring frame
    // to bridge loops. It does not belong to one-shot playback.
    fn advance_frame(&mut self) -> Option<Vec<u8>> {
        if !self.looping && self.frames_shown >= self.decoder.frame_count {
            return None;
        }
        let rgba = self.decoder.next_frame()?;
        self.frames_shown += 1;
        Some(rgba)
    }

    fn id_str(&self) -> &str {
        // Simple helper for error logging since InlineVideo doesn't store the ID string directly.
        "InlineVideo"
    }
}

pub(super) fn playback(images: &mut Assets<Image>, bytes: Vec<u8>, mut decoder: SmkDecoder) -> InlineVideo {
    let (native_w, native_h) = (decoder.width, decoder.height);
    let spf = if decoder.fps > 0.0 {
        1.0 / decoder.fps
    } else {
        1.0 / 15.0
    };

    let mut image = Image::new_fill(
        Extent3d {
            width: native_w,
            height: native_h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let first = decoder.next_frame();
    let frames_shown = u32::from(first.is_some());
    if let Some(rgba) = first {
        image.data = Some(rgba);
    }
    let image_handle = images.add(image);

    InlineVideo {
        decoder,
        frames_shown,
        image_handle,
        frame_timer: 0.,
        spf,
        looping: true,
        skippable: false,
        on_skip: Vec::new(),
        on_end: Vec::new(),
        smk_bytes: bytes,
        finished: false,
        life_timer: 0.,
    }
}
