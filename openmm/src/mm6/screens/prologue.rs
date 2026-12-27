//! New game story panel. Compose once, scroll the cropped image at runtime.
use bevy::prelude::*;
use image::{DynamicImage, RgbaImage};

use super::bindings::CroppedImage;
use crate::mm6::assets::GameAssets;

pub(super) fn compose(game: &GameAssets, background: &mut DynamicImage) {
    let Some(font) = game.lod().font("quick.fnt") else {
        return;
    };
    let width = background.width();
    let mut lines = Vec::new();
    for paragraph in openmm_data::evt::parse_str_table(game.assets(), "intro") {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
        } else {
            crate::mm6::game::ui::journal::wrap(&paragraph, |s| font.measure(s) <= width as i32 - 20, &mut lines);
        }
    }
    // MM6 0x452e33 and 0x452ea0 draw the shadow one row lower than the foreground.
    for (row, line) in lines.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        let y = row as i64 * (i64::from(font.height) - 3);
        let (w, h, mut pixels) = font.render_text(line, [239, 231, 156, 255]);
        let x = (i64::from(width) - i64::from(w)) / 2;
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if pixel[3] != 0 {
                pixel[3] = 255;
            }
        }
        if let Some(text) = RgbaImage::from_raw(w, h, pixels) {
            let shadow = RgbaImage::from_fn(w, h, |i, j| image::Rgba([0, 0, 0, text[(i, j)][3]]));
            image::imageops::overlay(background, &shadow, x, y + 1);
            image::imageops::overlay(background, &text, x, y);
        }
    }
}

#[derive(Component)]
pub(super) struct Prologue {
    pub narration: Option<String>,
    pub height: f32,
    pub elapsed: std::time::Duration,
}

// MM6 0x452fba and 0x453217 hold for 29 seconds then advance one row every 50 ms.
fn offset(elapsed: std::time::Duration, max: f32) -> f32 {
    ((elapsed.as_millis().saturating_sub(29_000) / 50) as f32).min(max.max(0.0))
}

/// Keep the voice on a child so leaving the story immediately stops playback.
pub(super) fn narrate(
    mut commands: Commands,
    panels: Query<(Entity, &Prologue), Added<Prologue>>,
    manager: Option<ResMut<crate::mm6::game::sound::SoundManager>>,
    mut audio: ResMut<Assets<AudioSource>>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    let Some(mut manager) = manager else { return };
    for (entity, panel) in &panels {
        if let Some(name) = panel.narration.as_deref()
            && let Some(id) = manager.dsounds.get_by_name(name).map(|s| s.sound_id)
            && let Some(handle) = manager.load_sound(id, &mut audio)
        {
            commands.spawn((
                ChildOf(entity),
                AudioPlayer(handle),
                PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(cfg.sfx_volume)),
            ));
        }
    }
}

pub(super) fn scroll(time: Res<Time<Real>>, mut panels: Query<(&mut Node, &CroppedImage, &mut Prologue)>) {
    for (mut node, crop, mut panel) in &mut panels {
        panel.elapsed += time.delta();
        let top = Val::Percent(-100.0 * offset(panel.elapsed, panel.height - crop.crop_h) / crop.crop_h);
        if node.top != top {
            node.top = top;
        }
    }
}

#[test]
fn prologue_waits_then_stops_at_the_last_row() {
    use std::time::Duration;
    assert_eq!(offset(Duration::from_secs(29), 580.), 0.);
    assert_eq!(offset(Duration::from_millis(29050), 580.), 1.);
    assert_eq!(offset(Duration::from_secs(30), 580.), 20.);
    assert_eq!(offset(Duration::from_secs(90), 580.), 580.);
}
