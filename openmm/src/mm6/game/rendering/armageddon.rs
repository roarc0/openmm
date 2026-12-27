//! Keep the quake in the 3D viewport, below the HUD and out of saved angles.
use super::viewport::viewport_rect;
use crate::mm6::{
    game::{
        InGame,
        map::coords::mm6_to_bevy_pitch,
        player::{PlayerCamera, party::creation::SplitMix64},
        save::ActiveSave,
    },
    screens::ui_assets::UiAssets,
};
use crate::system::config::GameConfig;
use bevy::{camera::SubCameraView, prelude::*, ui::FocusPolicy, window::PrimaryWindow};
use std::time::Duration;

#[derive(Component)]
pub(crate) struct RedSky;

pub(crate) fn update(
    mut commands: Commands,
    save: Option<Res<ActiveSave>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    (cfg, ui): (Res<GameConfig>, Res<UiAssets>),
    mut cameras: Query<(&mut Camera, &Projection), With<PlayerCamera>>,
    mut overlay: Query<(Entity, &mut Node), With<RedSky>>,
    mut last: Local<Option<(Duration, Vec2)>>,
) {
    let Some(remaining) = save.and_then(|s| s.armageddon_remaining()) else {
        if last.take().is_some() {
            for (mut camera, _) in &mut cameras {
                camera.sub_camera_view = None;
            }
            for (entity, _) in &overlay {
                commands.entity(entity).despawn();
            }
        }
        return;
    };
    let Ok(window) = windows.single() else { return };
    let (x, y, w, h) = viewport_rect(window, &cfg, &ui);
    let node = Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    };
    if let Ok((_, mut current)) = overlay.single_mut() {
        current.set_if_neq(node);
    } else {
        commands.spawn((
            RedSky,
            InGame,
            node,
            BackgroundColor(Color::srgba(1., 0., 0., 0.52)),
            FocusPolicy::Pass,
            ZIndex(-99),
        ));
    }
    // 0x4017EC–0x401830 rolls two signed offsets in -8..=7. Freeze them
    // while the combat clock is stopped, including in an open spellbook.
    let angles = match *last {
        Some((time, angles)) if time == remaining => angles,
        _ => {
            let mut rng = SplitMix64::seeded();
            let mut roll = || mm6_to_bevy_pitch(rng.index(16) as i32 - 8);
            Vec2::new(roll(), roll())
        }
    };
    *last = Some((remaining, angles));
    for (mut camera, projection) in &mut cameras {
        let Projection::Perspective(lens) = projection else {
            continue;
        };
        let Some(size) = camera.physical_viewport_size() else {
            continue;
        };
        let focal = size.y as f32 * 0.5 / (lens.fov * 0.5).tan();
        camera.sub_camera_view = Some(SubCameraView {
            full_size: size,
            size,
            offset: angles * focal,
        });
    }
}
