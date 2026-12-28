use bevy::camera::{Hdr, ImageRenderTarget, RenderTarget, Viewport};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureFormat, TextureUsages};
use bevy::window::PrimaryWindow;

use crate::mm6::game::player::PlayerCamera;
use crate::mm6::screens::ui_assets::UiAssets;
use crate::system::config::GameConfig;

/// Keep the target size on the display node so map teardown invalidates
/// the cache together with the image shown behind the HUD.
#[derive(Component)]
pub(crate) struct RenderScaleState {
    cached_key: (u32, u32, u32),
}

// MM6 reference dimensions — all HUD dimensions scale relative to these
pub(super) const REF_H: f32 = 480.0;
pub(super) const REF_W: f32 = 640.0;

// Footer layout constants (reference pixels at 640x480)
pub(super) const FOOTER_EXPOSED_H: f32 = 19.0; // FOOTER_H(24) - FOOTER_OVERLAP(10) + FOOTER_LIFT(5)

pub(super) struct HudDimensions {
    pub scale_y: f32,
    pub border1_w: f32,
    pub border2_h: f32,
    pub border3_h: f32,
}

impl HudDimensions {
    pub fn scale_h(&self, ref_px: f32) -> f32 {
        ref_px * self.scale_y
    }
}

/// Compute all HUD dimensions from letterboxed logical size and actual asset dimensions.
pub(super) fn hud_dimensions(width: f32, height: f32, ui: &UiAssets) -> HudDimensions {
    if ui.modern_hud {
        return HudDimensions {
            scale_y: 0.,
            border1_w: 0.,
            border2_h: 0.,
            border3_h: 0.,
        };
    }
    let scale_x = width / REF_W;
    let scale_y = height / REF_H;

    let dim_or = |name: &str, fw: f32, fh: f32| -> (f32, f32) {
        ui.dimensions(name)
            .map(|(w, h)| (w as f32, h as f32))
            .unwrap_or((fw, fh))
    };
    let border1 = dim_or("border1.pcx", 172.0, 339.0);
    let border2 = dim_or("border2.pcx", 469.0, 109.0);
    let border3 = dim_or("border3", 468.0, 8.0);

    HudDimensions {
        scale_y,
        border1_w: border1.0 * scale_x,
        border2_h: border2.1 * scale_y,
        border3_h: border3.1 * scale_y,
    }
}

/// Parse aspect ratio string like "4:3" into a float (width/height).
pub fn parse_aspect_ratio(s: &str) -> Option<f32> {
    let (lhs, rhs) = s.split_once(':')?;
    let w: f32 = lhs.trim().parse().ok()?;
    let h: f32 = rhs.trim().parse().ok()?;
    if h > 0.0 { Some(w / h) } else { None }
}

/// Compute the letterboxed region within the physical window.
/// Returns (offset_x, offset_y, width, height) in physical pixels.
pub(super) fn letterbox_rect(window: &Window, cfg: &GameConfig) -> (u32, u32, u32, u32) {
    let pw = window.physical_width();
    let ph = window.physical_height();
    if let Some(target) = parse_aspect_ratio(&cfg.aspect_ratio) {
        let current = pw as f32 / ph as f32;
        if (current - target).abs() < 0.01 {
            (0, 0, pw, ph)
        } else if current > target {
            let w = (ph as f32 * target) as u32;
            let ox = (pw - w) / 2;
            (ox, 0, w, ph)
        } else {
            let h = (pw as f32 / target) as u32;
            let oy = (ph - h) / 2;
            (0, oy, pw, h)
        }
    } else {
        (0, 0, pw, ph)
    }
}

/// Shared preamble for viewport calculations: letterbox, scale, offsets, dimensions.
/// Returns (bar_x, bar_y, lw, lh, dims).
fn viewport_base(window: &Window, cfg: &GameConfig, ui: &UiAssets) -> (f32, f32, f32, f32, HudDimensions) {
    let sf = window.scale_factor();
    let (_, _, lpw, lph) = letterbox_rect(window, cfg);
    let lw = lpw as f32 / sf;
    let lh = lph as f32 / sf;
    let d = hud_dimensions(lw, lh, ui);
    let bar_x = (window.width() - lw) / 2.0;
    let bar_y = (window.height() - lh) / 2.0;
    (bar_x, bar_y, lw, lh, d)
}

/// Compute the 3D viewport rect in logical pixels: (left, top, width, height).
/// This is the playable area — letterboxed region minus HUD borders.
pub fn viewport_rect(window: &Window, cfg: &GameConfig, ui: &UiAssets) -> (f32, f32, f32, f32) {
    let (bar_x, bar_y, lw, lh, d) = viewport_base(window, cfg, ui);
    let footer_exposed = d.scale_h(FOOTER_EXPOSED_H);
    (
        bar_x,
        bar_y + d.border3_h,
        lw - d.border1_w,
        lh - d.border3_h - d.border2_h - footer_exposed,
    )
}

/// Map the window pointer into the camera's target, including reduced render scales.
pub(crate) fn pointer_direction(camera: &Camera, tf: &GlobalTransform, viewport: Rect, point: Vec2) -> Option<Vec3> {
    if !viewport.contains(point) {
        return None;
    }
    let target = camera.logical_viewport_rect()?;
    let pixel = target.min + (point - viewport.min) / viewport.size() * target.size();
    Some(*camera.viewport_to_world(tf, pixel).ok()?.direction)
}

#[test]
fn free_cursor_aim_ignores_hud_and_tracks_downscaled_targets() {
    let rect = Rect::new(25., 40., 825., 640.);
    let tf = GlobalTransform::IDENTITY;
    let mut camera = Camera::default();
    use bevy::camera::CameraProjection;
    camera.computed.clip_from_view = PerspectiveProjection::default().get_clip_from_view();
    for size in [UVec2::new(800, 600), UVec2::new(400, 300)] {
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: size,
            ..default()
        });
        let aim = |point| pointer_direction(&camera, &tf, rect, point);
        assert!(aim(Vec2::new(900., 400.)).is_none());
        assert!(aim(Vec2::new(300., 670.)).is_none());
        assert!(aim(rect.center()).unwrap().abs_diff_eq(Vec3::NEG_Z, 0.001));
        let ray = aim(Vec2::new(625., 190.)).unwrap();
        assert!(ray.x > 0. && ray.y > 0. && ray.z < 0.);
    }
}

/// Update the 3D camera viewport to the letterboxed area minus HUD borders.
/// When `render_scale < 1.0` or an effect needs its own target, renders to a texture and displays
/// it stretched via a UI node — HUD stays at native resolution.
pub(crate) fn update_viewport(
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    cfg: Res<GameConfig>,
    ui_assets: Res<UiAssets>,
    mut images: ResMut<Assets<Image>>,
    mut player_cameras: Query<(Entity, &mut Camera, Option<&RenderTarget>), With<PlayerCamera>>,
    mut displays: Query<(Entity, &ImageNode, &mut RenderScaleState)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    let (lx, ly, lw, lh) = letterbox_rect(window, &cfg);
    let sf = window.scale_factor();
    let lw_logical = lw as f32 / sf;
    let lh_logical = lh as f32 / sf;
    let d = hud_dimensions(lw_logical, lh_logical, &ui_assets);

    let sidebar_w = (d.border1_w * sf) as u32;
    let top_h = (d.border3_h * sf) as u32;
    let footer_exposed = (d.scale_h(FOOTER_EXPOSED_H) * sf) as u32;
    let bottom_h = (d.border2_h * sf) as u32 + footer_exposed;

    let vp_x = lx;
    let vp_y = ly + top_h;
    let vp_w = lw.saturating_sub(sidebar_w).max(1);
    let vp_h = lh.saturating_sub(top_h + bottom_h).max(1);

    let scale = cfg.render_scale.clamp(0.1, 1.0);

    if scale >= 1.0 && !crate::shared::engine::needs_own_target(&cfg) {
        // Native resolution: render directly to window viewport.
        // Tear down render-to-texture state if it exists.
        if let Ok((display, _, _)) = displays.single() {
            commands.entity(display).despawn();
            // Restore camera to render to the primary window.
            for (cam_entity, _, _) in player_cameras.iter() {
                commands.entity(cam_entity).insert(RenderTarget::default());
            }
        }

        let pos = UVec2::new(vp_x, vp_y);
        let size = UVec2::new(vp_w, vp_h);
        for (_, mut camera, _) in player_cameras.iter_mut() {
            let changed = camera
                .viewport
                .as_ref()
                .is_none_or(|v| v.physical_position != pos || v.physical_size != size);
            if changed {
                camera.viewport = Some(Viewport {
                    physical_position: pos,
                    physical_size: size,
                    ..default()
                });
            }
        }
        return;
    }

    // Scaled rendering: render 3D to a lower-res texture, display via UI node.
    let scaled_w = ((vp_w as f32 * scale) as u32).max(1);
    let scaled_h = ((vp_h as f32 * scale) as u32).max(1);
    // Quantize scale to integer permille for cheap change detection.
    let scale_key = (scale * 1000.0) as u32;
    let key = (vp_w, vp_h, scale_key);

    // Logical position/size for the UI display node.
    let logical_left = vp_x as f32 / sf;
    let logical_top = vp_y as f32 / sf;
    let logical_w = vp_w as f32 / sf;
    let logical_h = vp_h as f32 / sf;

    let layout = || Node {
        position_type: PositionType::Absolute,
        left: Val::Px(logical_left),
        top: Val::Px(logical_top),
        width: Val::Px(logical_w),
        height: Val::Px(logical_h),
        ..default()
    };
    let image_target = |handle: Handle<Image>| -> RenderTarget {
        RenderTarget::Image(ImageRenderTarget {
            handle,
            scale_factor: 1.0,
        })
    };

    if let Ok((display, node, mut state)) = displays.single_mut() {
        if state.cached_key != key {
            // Resolution or scale changed — resize the render target.
            if let Some(mut img) = images.get_mut(&node.image) {
                img.resize(Extent3d {
                    width: scaled_w,
                    height: scaled_h,
                    depth_or_array_layers: 1,
                });
            }
            state.cached_key = key;
            commands.entity(display).insert(layout());
        }
        // A camera can be replaced while the scaled texture is still alive.
        for (entity, mut camera, target) in &mut player_cameras {
            if !matches!(target, Some(RenderTarget::Image(image)) if image.handle == node.image) {
                commands.entity(entity).insert(image_target(node.image.clone()));
            }
            if camera.viewport.is_some() {
                camera.viewport = None;
            }
        }
    } else {
        // First time at this scale — create render target and display node.
        let size = Extent3d {
            width: scaled_w,
            height: scaled_h,
            depth_or_array_layers: 1,
        };
        let mut image = Image::default();
        image.texture_descriptor.size = size;
        image.texture_descriptor.format = TextureFormat::Bgra8UnormSrgb;
        image.texture_descriptor.usage =
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
        image.resize(size);
        let image_handle = images.add(image);

        // UI node that stretches the render texture to fill the viewport area.
        // Rendered behind the HUD (default UI ordering).
        commands.spawn((
            RenderScaleState { cached_key: key },
            layout(),
            ImageNode::new(image_handle.clone()).with_mode(NodeImageMode::Stretch),
            // Low z-index so HUD renders on top.
            ZIndex(-100),
            crate::mm6::game::InGame,
        ));

        for (cam_entity, mut camera, _) in player_cameras.iter_mut() {
            commands.entity(cam_entity).insert(image_target(image_handle.clone()));
            camera.viewport = None;
        }
    }
}

/// Bevy keys a shared window texture by format and MSAA count. A no-clear
/// HUD with a different key can composite an old frame over the world.
pub(crate) fn match_hud_target(
    mut commands: Commands,
    world: Query<(&Msaa, Has<Hdr>, &RenderTarget), With<PlayerCamera>>,
    hud: Query<(Entity, &Msaa, Has<Hdr>), (With<Camera2d>, With<bevy::ui::IsDefaultUiCamera>)>,
) {
    let Ok((&samples, hdr, target)) = world.single() else {
        return;
    };
    let (samples, hdr) = if matches!(target, RenderTarget::Image(_)) {
        (Msaa::Off, false)
    } else {
        (samples, hdr)
    };
    for (entity, &current, is_hdr) in &hud {
        if current != samples {
            commands.entity(entity).insert(samples);
        }
        if hdr != is_hdr {
            if hdr {
                commands.entity(entity).insert(Hdr);
            } else {
                commands.entity(entity).remove::<Hdr>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_tracks_world_target_across_bloom_changes() {
        let mut app = App::new();
        app.add_systems(PostUpdate, match_hud_target);
        let player = app
            .world_mut()
            .spawn((Camera3d::default(), PlayerCamera, RenderTarget::default()))
            .id();
        let hud = app
            .world_mut()
            .spawn((Camera2d, Msaa::default(), bevy::ui::IsDefaultUiCamera))
            .id();
        for (samples, hdr) in [(Msaa::Off, true), (Msaa::Sample4, false), (Msaa::Off, false)] {
            let mut entity = app.world_mut().entity_mut(player);
            entity.insert(samples);
            if hdr {
                entity.insert(Hdr);
            } else {
                entity.remove::<Hdr>();
            }
            app.update();
            let camera = app.world().entity(hud);
            assert_eq!(camera.contains::<Hdr>(), hdr);
            assert_eq!(camera.get::<Msaa>(), Some(&samples));
        }
    }

    fn displayed_image(world: &mut World) -> Option<Handle<Image>> {
        world
            .query_filtered::<&ImageNode, With<RenderScaleState>>()
            .single(world)
            .ok()
            .map(|node| node.image.clone())
    }

    #[test]
    fn whole_texture_effects_move_the_view_off_the_window_and_back() {
        let mut app = App::new();
        app.init_resource::<GameConfig>()
            .init_resource::<UiAssets>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, update_viewport);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = app.world_mut().spawn((Camera::default(), PlayerCamera)).id();
        for on in [false, true, false] {
            app.world_mut().resource_mut::<GameConfig>().occlusion_culling = on;
            app.update();
            assert_eq!(displayed_image(app.world_mut()).is_some(), on);
            assert_eq!(app.world().get::<Camera>(cam).unwrap().viewport.is_none(), on);
        }
    }

    #[test]
    fn map_change_restores_the_image_displayed_behind_the_hud() {
        use crate::mm6::game::InGame;
        use bevy::ecs::system::RunSystemOnce;
        for (render_scale, auto_exposure, contact_shadows) in
            [(1.0, true, false), (1.0, false, true), (0.5, false, false)]
        {
            let mut app = App::new();
            app.insert_resource(GameConfig {
                render_scale,
                auto_exposure,
                contact_shadows,
                ..default()
            })
            .init_resource::<UiAssets>()
            .init_resource::<Assets<Image>>()
            .add_systems(Update, update_viewport);
            app.world_mut().spawn((Window::default(), PrimaryWindow));
            for _ in 0..3 {
                let camera = app.world_mut().spawn((Camera::default(), PlayerCamera, InGame)).id();
                app.update();
                let world = app.world_mut();
                let image = displayed_image(world).expect("missing world view");
                assert!(
                    matches!(world.get::<RenderTarget>(camera), Some(RenderTarget::Image(target)) if target.handle == image)
                );
                world.run_system_once(crate::despawn_all::<InGame>).unwrap();
            }
        }
    }

    #[test]
    fn scaled_view_reuses_target_and_rebinds_new_camera() {
        let mut app = App::new();
        app.insert_resource(GameConfig {
            render_scale: 0.5,
            ..default()
        })
        .init_resource::<UiAssets>()
        .init_resource::<Assets<Image>>()
        .add_systems(Update, update_viewport);
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let cam = app.world_mut().spawn((Camera::default(), PlayerCamera)).id();
        app.update();
        let ticks = |app: &App| {
            let entity = app.world().entity(cam);
            (
                entity.get_ref::<RenderTarget>().unwrap().last_changed(),
                entity.get_ref::<Camera>().unwrap().last_changed(),
            )
        };
        let initial = ticks(&app);
        app.update();
        assert_eq!(initial, ticks(&app));
        let other = app.world_mut().spawn((Camera::default(), PlayerCamera)).id();
        app.update();
        let image = displayed_image(app.world_mut()).unwrap();
        assert!(
            matches!(app.world().get::<RenderTarget>(other), Some(RenderTarget::Image(target)) if target.handle == image)
        );
    }
}
