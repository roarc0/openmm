//! North-up map projection, native compass strip and zoom controls.
use super::{Art, area};
use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Rect, TextureHandle, pos2, vec2};
use openmm_data::odm::{ODM_SIZE, ODM_TILE_SCALE};

fn position(p: Vec3) -> egui::Pos2 {
    pos2(0.5, 0.5) + vec2(p.x, p.z) / (ODM_SIZE as f32 * ODM_TILE_SCALE)
}

// The native strips repeat every 240 pixels. North is centered at x=210.
// The numbered arrow sprites start at NE and run counterclockwise.
fn heading(yaw: f32) -> (usize, f32) {
    let octant = (yaw / std::f32::consts::FRAC_PI_4).round() as i32;
    let center = 30. + (0.75 - yaw / std::f32::consts::TAU).rem_euclid(1.) * 240.;
    ((octant + 1).rem_euclid(8) as usize, center)
}

pub(super) struct Minimap {
    pub full: bool,
    zoom: i32,
}
impl Minimap {
    pub fn new() -> Self {
        Self { zoom: 1, full: false }
    }
    pub fn zoom(&mut self, delta: i32) {
        self.zoom = (self.zoom + delta).clamp(0, 3);
    }
    pub fn draw(&mut self, paint: &egui::Painter, art: &Art<TextureHandle>, view: &Transform, frame: Rect, scale: f32) {
        let layout = &art.layout;
        let rect = |r| area(frame.min, scale, r);
        let ctx = paint.ctx();
        let map = rect(layout.map);
        let click = ctx.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
        if let Some(p) = click
            && !art.party.as_ref().is_some_and(|party| party.open)
            && !ctx.is_pointer_over_egui()
        {
            if self.full || map.contains(p) {
                self.full = !self.full;
            } else if rect(layout.plus).contains(p) {
                self.zoom(1);
            } else if rect(layout.minus).contains(p) {
                self.zoom(-1);
            }
        }
        let uv = position(view.translation).clamp(egui::Pos2::ZERO, pos2(1., 1.));
        let yaw = view.rotation.to_euler(EulerRot::YXZ).0;
        let (index, center) = heading(yaw);
        let arrow = &art.arrows[index];
        let image = |t: &TextureHandle, r: Rect, uv: Rect| paint.image(t.id(), r, uv, Color32::WHITE);
        let unit = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
        let marker = |p, size| image(arrow, Rect::from_center_size(p, vec2(size, size) * scale), unit);
        if self.full {
            let chart = rect((80, 0, 480, 480));
            paint.rect_filled(ctx.content_rect(), 0., Color32::BLACK);
            image(&art.map, chart, unit);
            marker(chart.min + chart.size() * uv.to_vec2(), 14.);
            return;
        }
        let span = map.size() / (scale * 256. * 2f32.powi(self.zoom));
        let min = (uv - span * 0.5).clamp(unit.min, unit.max - span);
        image(&art.map, map, Rect::from_min_size(min, span));
        marker(map.min + (uv - min) / span * map.size(), 7.);
        image(&art.frame, frame, unit);
        let compass = rect(layout.compass);
        image(
            &art.compass,
            compass,
            Rect::from_center_size(
                pos2(center / art.compass.size_vec2().x, 0.5),
                vec2(layout.compass.2 as f32 / art.compass.size_vec2().x, 1.),
            ),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_compass_and_arrows_agree_with_world_axes() {
        use std::f32::consts::{FRAC_PI_2, PI};
        assert_eq!(heading(0.), (1, 210.));
        assert_eq!(heading(FRAC_PI_2), (3, 150.));
        assert_eq!(heading(PI), (5, 90.));
        assert_eq!(heading(-FRAC_PI_2), (7, 30.));
        assert_eq!(position(Vec3::new(16384., 100., -16384.)), pos2(0.75, 0.25));
    }

    #[test]
    fn zoom_stops_at_both_limits() {
        let mut map = Minimap::new();
        for _ in 0..6 {
            map.zoom(1);
        }
        assert_eq!(map.zoom, 3);
        for _ in 0..6 {
            map.zoom(-1);
        }
        assert_eq!(map.zoom, 0);
    }
}
