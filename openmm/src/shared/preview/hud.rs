//! Native 640×480 artwork over a viewport that keeps the horizon centered in the opening.
mod minimap;
mod party;
use super::{Page, Viewer};
use bevy::{camera::Viewport, prelude::*};
use bevy_egui::{
    EguiContexts, EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext,
    egui::{self, Color32, Rect, TextureHandle, vec2},
};
use openmm_data::{
    games::{Game, Installation, outdoor::Outdoor, presentation::icon_image},
    odm::ODM_SIZE,
};
use std::{error::Error, path::Path};

type Area = (u32, u32, u32, u32);
type Layer = (String, u32, u32);
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    view: Area,
    layers: Vec<Layer>,
    mask: Layer,
    map: Area,
    compass: Area,
    plus: Area,
    minus: Area,
    status: (u32, u32),
}

pub(super) struct Art<T> {
    layout: Layout,
    name: String,
    frame: T,
    map: T,
    compass: T,
    arrows: Vec<T>,
    party: Option<party::Party<T>>,
}

pub(super) type Pixels = Art<image::RgbaImage>;

pub(super) fn load(game: Game, root: &Path, map: &Outdoor) -> Option<Pixels> {
    match Pixels::read(game, root, map) {
        Ok(art) => Some(art),
        Err(e) => {
            warn!("HUD unavailable for {}: {e}", map.file);
            None
        }
    }
}

impl Pixels {
    fn read(game: Game, root: &Path, map: &Outdoor) -> Result<Self, Box<dyn Error>> {
        let path = crate::system::screens_dir(game).join("hud.ron");
        let layout: Layout = ron::from_str(&std::fs::read_to_string(path)?)?;
        let src = Installation::locate(game, root)?;
        let archive = src.open("icons")?;
        let icon = |key: &str| icon_image(&archive, key);
        let mut frame = image::RgbaImage::new(640, 480);
        let paint = |frame: &mut image::RgbaImage, (key, x, y): &Layer| -> Result<(), Box<dyn Error>> {
            let layer = icon(key)?;
            for (dx, dy, pixel) in layer.enumerate_pixels() {
                if !matches!(pixel.0, [0, 252, 252, _] | [0, 255, 255, _])
                    && let Some(dest) = frame.get_pixel_mut_checked(x.saturating_add(dx), y.saturating_add(dy))
                {
                    *dest = *pixel;
                }
            }
            Ok(())
        };
        for layer in &layout.layers {
            paint(&mut frame, layer)?;
        }
        // Cut the blank inset before painting the irregular overhanging edges.
        let (mx, my, w, h) = layout.map;
        if mx.saturating_add(w) > 640 || my.saturating_add(h) > 480 {
            return Err("minimap outside the HUD".into());
        }
        for j in my..my + h {
            for i in mx..mx + w {
                frame.get_pixel_mut(i, j).0[3] = 0;
            }
        }
        paint(&mut frame, &layout.mask)?;
        let mut arrows = Vec::new();
        for n in 1..=8 {
            let mut arrow = icon(&format!("mapdir{n}"))?;
            for p in arrow.pixels_mut() {
                if p.0[..3] == [0, 0, 0] {
                    p.0[3] = 0;
                }
            }
            arrows.push(arrow);
        }
        let key = map.file.trim_end_matches(".odm");
        let chart = if archive.member(key).is_some() {
            icon(key)?
        } else {
            // VIII's out15 has an ODM but no corresponding Icons member.
            image::RgbaImage::from_fn(ODM_SIZE as u32, ODM_SIZE as u32, |x, y| {
                let i = y as usize * ODM_SIZE + x as usize;
                let v = map.heights[i] / 2;
                image::Rgba(if map.deep_water[i] {
                    [34, 72, 105, 255]
                } else {
                    [72 + v, 92 + v, 53 + v, 255]
                })
            })
        };
        let party = party::Party::read(&src, &archive, &mut frame)
            .map_err(|e| warn!("Party HUD unavailable: {e}"))
            .ok();
        Ok(Self {
            party,
            layout,
            name: map.name.clone(),
            frame,
            map: chart,
            compass: icon("ib-comp-a")?,
            arrows,
        })
    }

    fn upload(self, ctx: &egui::Context) -> Art<TextureHandle> {
        let upload = |img: image::RgbaImage| {
            ctx.load_texture(
                "hud",
                egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img),
                egui::TextureOptions::NEAREST,
            )
        };
        Art {
            party: self.party.map(|party| party.upload(upload)),
            layout: self.layout,
            name: self.name,
            frame: upload(self.frame),
            map: upload(self.map),
            compass: upload(self.compass),
            arrows: self.arrows.into_iter().map(upload).collect(),
        }
    }
}

#[derive(Resource)]
pub(super) struct Hud {
    pending: Option<Pixels>,
    art: Option<Art<TextureHandle>>,
    label: String,
    pub(super) controls: &'static str,
    hidden: bool,
    help: bool,
    minimap: minimap::Minimap,
}

pub(super) fn register(app: &mut App) {
    app.insert_resource(EguiGlobalSettings {
        auto_create_primary_context: false,
        ..default()
    })
    .add_plugins(EguiPlugin::default())
    .add_systems(EguiPrimaryContextPass, draw.run_if(in_state(Page::Outdoor)))
    .add_systems(OnExit(Page::Outdoor), |mut commands: Commands| {
        commands.remove_resource::<Hud>()
    });
}

pub(super) fn spawn(commands: &mut Commands, pending: Option<Pixels>, label: String, controls: &'static str) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        PrimaryEguiContext,
        DespawnOnExit(Page::Outdoor),
    ));
    commands.insert_resource(Hud {
        help: pending.is_none(),
        pending,
        art: None,
        label,
        controls,
        hidden: false,
        minimap: minimap::Minimap::new(),
    });
}

impl Hud {
    pub(super) fn input(&mut self, keys: &ButtonInput<KeyCode>) -> bool {
        use KeyCode::*;
        if keys.just_pressed(KeyH) {
            self.hidden = !self.hidden;
            self.minimap.full = false;
            if let Some(party) = self.art.as_mut().and_then(|a| a.party.as_mut()) {
                party.close();
            }
        }
        if self.hidden || (self.pending.is_none() && self.art.is_none()) {
            return false;
        }
        if !self.minimap.full
            && let Some(party) = self.art.as_mut().and_then(|a| a.party.as_mut())
            && party.input(keys)
        {
            return true;
        }
        if keys.just_pressed(Tab) || self.minimap.full && keys.just_pressed(Escape) {
            self.minimap.full = !self.minimap.full;
            return true;
        }
        if keys.just_pressed(F1) {
            self.help = !self.help;
        }
        if keys.just_pressed(Equal) || keys.just_pressed(NumpadAdd) {
            self.minimap.zoom(1);
        }
        if keys.just_pressed(Minus) || keys.just_pressed(NumpadSubtract) {
            self.minimap.zoom(-1);
        }
        self.minimap.full
    }
}

fn canvas(screen: Rect) -> (Rect, f32) {
    let scale = (screen.width() / 640.).min(screen.height() / 480.);
    (Rect::from_center_size(screen.center(), vec2(640., 480.) * scale), scale)
}
fn area(origin: egui::Pos2, scale: f32, (x, y, w, h): Area) -> Rect {
    Rect::from_min_size(
        origin + vec2(x as f32, y as f32) * scale,
        vec2(w as f32, h as f32) * scale,
    )
}

pub(super) fn viewport(hud: Option<Res<Hud>>, windows: Query<&Window>, mut cameras: Query<&mut Camera, With<Viewer>>) {
    let (Some(hud), Ok(window), Ok(mut camera)) = (hud, windows.single(), cameras.single_mut()) else {
        return;
    };
    let layout = hud
        .art
        .as_ref()
        .map(|a| &a.layout)
        .or_else(|| hud.pending.as_ref().map(|a| &a.layout));
    let next = layout.filter(|_| !hud.hidden).map(|layout| {
        let (frame, scale) = canvas(Rect::from_min_size(
            egui::Pos2::ZERO,
            vec2(window.physical_width() as f32, window.physical_height() as f32),
        ));
        let r = area(frame.min, scale, layout.view);
        let physical_position = UVec2::new(r.left().floor() as u32, r.top().floor() as u32);
        let end = UVec2::new(r.right().ceil() as u32, r.bottom().ceil() as u32);
        Viewport {
            physical_position,
            physical_size: (end - physical_position).max(UVec2::ONE),
            ..default()
        }
    });
    let bounds = |v: &Viewport| (v.physical_position, v.physical_size);
    if camera.viewport.as_ref().map(bounds) != next.as_ref().map(bounds) {
        camera.viewport = next;
    }
}

fn draw(
    time: Res<Time>,
    mut contexts: EguiContexts,
    hud: Option<ResMut<Hud>>,
    camera: Query<&Transform, With<Viewer>>,
) {
    let (Ok(ctx), Some(mut hud), Ok(view)) = (contexts.ctx_mut(), hud, camera.single()) else {
        return;
    };
    if hud.hidden {
        return;
    }
    if let Some(pixels) = hud.pending.take() {
        hud.art = Some(pixels.upload(ctx));
    }
    let screen = ctx.content_rect();
    let (frame, scale) = canvas(screen);
    let paint = ctx.layer_painter(egui::LayerId::background());
    let Hud {
        art,
        minimap,
        help,
        label,
        controls,
        ..
    } = &mut *hud;
    if let Some(art) = art {
        let layout = &art.layout;
        let rect = |r| area(frame.min, scale, r);
        let point = |(x, y)| rect((x, y, 0, 0)).min;
        for r in [
            Rect::from_min_max(screen.min, frame.left_bottom()),
            Rect::from_min_max(frame.right_top(), screen.max),
            Rect::from_min_max(screen.min, frame.right_top()),
            Rect::from_min_max(frame.left_bottom(), screen.max),
        ] {
            paint.rect_filled(r, 0., Color32::BLACK);
        }
        minimap.draw(&paint, art, view, frame, scale);
        if minimap.full {
            return;
        }
        let message = art
            .party
            .as_mut()
            .and_then(|p| p.draw(&paint, frame, scale, time.elapsed_secs_f64()));
        let text = |pos, msg: &str, color| {
            paint.text(
                pos,
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(13. * scale),
                color,
            );
        };
        let status = if let Some(msg) = message {
            msg
        } else if *controls == super::BLOCKED {
            controls.to_string()
        } else {
            format!(
                "{}     ·     C  Stats   ·   Tab  Map   ·   F1  Help   ·   H  HUD",
                art.name
            )
        };
        let caption = |p, msg: &str| {
            text(p + vec2(1., 1.) * scale, msg, Color32::BLACK);
            text(p, msg, Color32::from_rgb(255, 235, 174));
        };
        caption(point(layout.status), &status);
    }
    if *help {
        egui::Window::new("Outdoor controls")
            .collapsible(false)
            .resizable(false)
            .open(help)
            .show(ctx, |ui| {
                ui.label(label.as_str());
                ui.label(*controls);
                if let Some(party) = art.as_ref().and_then(|a| a.party.as_ref()) {
                    ui.label(party.help());
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_huds_cover_outdoor_maps() {
        for game in [Game::Mm7, Game::Mm8] {
            let layout: Layout =
                ron::from_str(&std::fs::read_to_string(crate::system::screens_dir(game).join("hud.ron")).unwrap())
                    .unwrap();
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(640., 480.));
            for r in [layout.map, layout.compass, layout.view, layout.plus, layout.minus] {
                assert!(screen.contains_rect(area(screen.min, 1., r)));
            }
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            let catalog = Installation::locate(game, &root).unwrap().maps().unwrap();
            for file in catalog.outdoor_files() {
                let map = catalog.load(file).unwrap();
                let art = Pixels::read(game, &root, &map).unwrap();
                assert_eq!(
                    art.map.width(),
                    if game == Game::Mm8 && map.file == "out15.odm" {
                        128
                    } else {
                        512
                    },
                    "{file}"
                );
                assert!(art.party.is_some());
                assert_eq!(art.compass.dimensions(), (325, 9));
                assert!(art.arrows.iter().all(|a| a.dimensions() == (7, 7)));
                for (x, y, w, h) in [layout.map, layout.view] {
                    assert_eq!(art.frame.get_pixel(x + w / 2, y + h / 2).0[3], 0);
                }
            }
        }
    }
}
