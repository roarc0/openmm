//! Native control panel. Selected overlays are also the hit rectangles.
use super::{
    REF_H, REF_W,
    runtime::{RuntimeElement, ScreenLayers},
    ui_assets::UiAssets,
};
use crate::mm6::{
    assets::GameAssets,
    game::controls::{ControlSettings, Turning},
    system::config::GameConfig,
};
use bevy::{prelude::*, window::PrimaryWindow};
const PANEL: &str = "ingame_controls_menu";

#[test]
fn classic_defaults_to_smooth_turning_and_allows_stepped_turns() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(crate::system::config::Profile::Classic);
    let mut settings = ControlSettings::default();
    assert!(selected("smoo", &cfg, &settings));
    for id in ["16x", "32x", "smoo"] {
        change(id, &mut cfg, &mut settings);
        for option in ["16x", "32x", "smoo"] {
            assert_eq!(selected(option, &cfg, &settings), option == id);
        }
    }
}

#[test]
fn native_controls_have_ten_steps_per_channel_and_repeatable_toggles() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    let screen = super::loader::load_screen_in(&dir, PANEL).unwrap();
    let mut cfg = GameConfig::default();
    let mut settings = ControlSettings::default();
    for channel in ["sfx", "music", "voice"] {
        for step in 0..10 {
            let id = format!("{channel}_{step}");
            let cell = screen
                .elements
                .iter()
                .find(|e| e.id() == id)
                .unwrap()
                .as_image()
                .unwrap();
            assert_eq!(cell.position.0, 278. + 16. * step as f32);
            change(&id, &mut cfg, &mut settings);
            assert!(selected(&id, &cfg, &settings));
        }
        change(&format!("{channel}_plus"), &mut cfg, &mut settings);
        assert!(selected(&format!("{channel}_9"), &cfg, &settings));
    }
    let previous = settings.walk_sound;
    change("walk", &mut cfg, &mut settings);
    assert_ne!(settings.walk_sound, previous);
    assert_eq!(settings.voice_volume, 1.);
    assert_eq!(level(0.), 0);
    assert_eq!(level(1.), 9);
}

fn level(volume: f32) -> usize {
    (volume.clamp(0., 1.) * 9.).round() as usize
}
fn change(id: &str, cfg: &mut GameConfig, settings: &mut ControlSettings) {
    match id {
        "low" => cfg.render_scale = 0.5,
        "med" => cfg.render_scale = 0.75,
        "high" => cfg.render_scale = 1.,
        "16x" => settings.turning = Turning::Sixteen,
        "32x" => settings.turning = Turning::ThirtyTwo,
        "smoo" => settings.turning = Turning::Smooth,
        "walk" => settings.walk_sound = !settings.walk_sound,
        "damage" => settings.show_damage = !settings.show_damage,
        _ => {
            let Some((channel, command)) = id.split_once('_') else {
                return;
            };
            let volume = match channel {
                "sfx" => &mut cfg.sfx_volume,
                "music" => &mut cfg.music_volume,
                "voice" => &mut settings.voice_volume,
                _ => return,
            };
            let next = match command {
                "minus" => level(*volume).saturating_sub(1),
                "plus" => level(*volume) + 1,
                n => match n.parse() {
                    Ok(n) => n,
                    Err(_) => return,
                },
            };
            *volume = next.min(9) as f32 / 9.;
        }
    }
}

fn selected(id: &str, cfg: &GameConfig, settings: &ControlSettings) -> bool {
    match id {
        "low" => cfg.render_scale < 0.625,
        "med" => (0.625..0.875).contains(&cfg.render_scale),
        "high" => cfg.render_scale >= 0.875,
        "16x" => settings.turning.steps() == Some(16),
        "32x" => settings.turning.steps() == Some(32),
        "smoo" => settings.turning.steps().is_none(),
        "walk" => settings.walk_sound,
        "damage" => settings.show_damage,
        _ => {
            let Some((channel, index)) = id.split_once('_') else {
                return false;
            };
            let volume = match channel {
                "sfx" => cfg.sfx_volume,
                "music" => cfg.music_volume,
                "voice" => settings.voice_volume,
                _ => return false,
            };
            index.parse().ok() == Some(level(volume))
        }
    }
}

pub(super) fn update(
    layers: Res<ScreenLayers>,
    focus: Res<super::gamepad::Focus>,
    mut cfg: ResMut<GameConfig>,
    mut settings: ResMut<ControlSettings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut overlays: Query<(&RuntimeElement, &mut Visibility, &mut ImageNode)>,
    assets: Res<GameAssets>,
    mut ui_assets: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(screen) = layers.input_screen(PANEL) else {
        return;
    };
    let Ok(window) = windows.single() else { return };
    let cursor = window
        .cursor_position()
        .map(|pos| pos * Vec2::new(REF_W / window.width(), REF_H / window.height()));
    let selected_control = focus
        .target
        .and_then(|id| overlays.get(id).ok())
        .map(|(elem, _, _)| elem.element_id.as_str());
    let hovered = cursor
        .and_then(|pos| {
            screen.elements.iter().filter_map(|e| e.as_image()).find(|e| {
                if !e.hidden {
                    return false;
                }
                let start = Vec2::from(e.position);
                let width = if matches!(e.id.as_str(), "walk" | "damage") {
                    224.
                } else {
                    e.size.0
                };
                Rect::from_corners(start, start + Vec2::new(width, e.size.1)).contains(pos)
            })
        })
        .map(|e| e.id.as_str());
    let activated = if focus.select {
        selected_control
    } else {
        hovered.filter(|_| mouse.just_pressed(MouseButton::Left))
    };
    if let Some(id) = activated.filter(|id| !matches!(*id, "resume" | "panel")) {
        change(id, &mut cfg, &mut settings);
    }
    for (element, mut vis, mut image) in &mut overlays {
        if element.screen_id != PANEL {
            continue;
        }
        let id = element.element_id.as_str();
        if matches!(id, "panel" | "resume") {
            continue;
        }
        let enabled = selected(id, &cfg, &settings);
        let pressed = hovered == Some(id)
            && mouse.pressed(MouseButton::Left)
            && (id.ends_with("_plus") || id.ends_with("_minus"));
        vis.set_if_neq(if enabled || pressed {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if enabled
            && let Some((_, index)) = id.split_once('_')
            && let Ok(i) = index.parse::<usize>()
        {
            let name = format!("convol{}0", (i + 1) % 10);
            if let Some(handle) = ui_assets.get_or_load(&name, &assets, &mut images, &cfg)
                && image.image != handle
            {
                image.image = handle;
            }
        }
    }
}
