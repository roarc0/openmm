//! One projection for the BLV outlines, journal arrow, HUD scroll and Wizard Eye.
use bevy::prelude::*;
use openmm_data::utils::MapName;

use super::ui_assets::{hud_sampler, load_map_overview};
use crate::mm6::{assets::GameAssets, prepare::loading::PreparedIndoorWorld, system::config::GameConfig};

#[test]
fn north_is_up_and_off_center_dungeons_keep_their_aspect() {
    let edge = [Vec2::new(200., -600.), Vec2::new(600., -400.)];
    let view = Projection::fit(&[edge]).unwrap();
    assert_eq!(view.locate(Vec3::new(400., 75., -500.)), Vec2::splat(0.5));
    let delta = view.project(edge[1]) - view.project(edge[0]);
    assert!(delta.x > 0.9 && delta.x < 1.);
    assert!((delta.x - 2. * delta.y).abs() < 0.001);
    assert_eq!(Projection::default().locate(Vec3::ZERO), Vec2::splat(0.5));
    assert!(Projection::fit(&[]).is_none());
}

#[test]
#[ignore = "requires installed MM6"]
fn installed_outlines_align_with_their_world_vertices() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let files = assets.files_in("games").unwrap();
    let mut checked = 0;
    for file in files
        .iter()
        .map(String::as_str)
        .filter(|f| f.to_ascii_lowercase().ends_with(".blv"))
    {
        let blv = openmm_data::blv::Blv::load(&assets, file).unwrap_or_else(|err| panic!("{file}: {err}"));
        let edges = crate::mm6::prepare::build_indoor::map_edges(&blv);
        let Some(view) = Projection::fit(&edges) else {
            assert!(blv.map_outlines.is_empty(), "{file}");
            continue;
        };
        checked += 1;
        let ink = image::Rgba([1, 2, 3, 255]);
        let canvas = view.render(&edges, 265, ink);
        let outline = blv
            .map_outlines
            .iter()
            .find(|line| {
                !blv.faces[line.face1_id as usize].is_invisible() && !blv.faces[line.face2_id as usize].is_invisible()
            })
            .unwrap();
        let first = &blv.vertices[outline.vertex1_id as usize];
        let point = view.locate(Vec3::new(first.x as f32, 0., -(first.y as f32)));
        let pos = (point * 264.).round().as_uvec2();
        assert_eq!(*canvas.get_pixel(pos.x, pos.y), ink);
        assert!(canvas.pixels().filter(|p| **p == ink).count() > 10, "{file}");
        assert!(edges.iter().flatten().all(|v| {
            let p = view.project(*v);
            p.min_element() > 0. && p.max_element() < 1.
        }));
    }
    assert!(checked > 1);
    println!("Checked {checked} dungeon maps");
}

#[derive(Clone, Copy)]
pub(super) struct Projection {
    center: Vec2,
    span: f32,
}

impl Default for Projection {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            span: 128. * openmm_data::odm::ODM_TILE_SCALE,
        }
    }
}

impl Projection {
    fn fit(edges: &[[Vec2; 2]]) -> Option<Self> {
        let mut points = edges.iter().flatten().copied();
        let first = points.next()?;
        let (min, max) = points.fold((first, first), |(min, max), p| (min.min(p), max.max(p)));
        let width = (max - min).max_element();
        // Leave room for the seven-pixel MAPDIR arrow at both ends.
        (width > 0.).then_some(Self {
            center: (min + max) * 0.5,
            span: width * 1.06,
        })
    }

    fn project(self, point: Vec2) -> Vec2 {
        (point - self.center) / self.span + Vec2::splat(0.5)
    }

    pub(super) fn locate(self, point: Vec3) -> Vec2 {
        self.project(point.xz())
    }

    fn render(self, edges: &[[Vec2; 2]], size: u32, ink: image::Rgba<u8>) -> image::RgbaImage {
        let mut canvas = image::RgbaImage::new(size, size);
        for edge in edges {
            let [start, end] = edge.map(|v| self.project(v) * (size - 1) as f32);
            let steps = (end - start).abs().max_element().ceil().max(1.) as u32;
            for step in 0..=steps {
                let p = start.lerp(end, step as f32 / steps as f32).round().as_uvec2();
                canvas.put_pixel(p.x, p.y, ink);
            }
        }
        canvas
    }
}

#[derive(Resource, Default)]
pub(super) struct MapCache {
    name: Option<MapName>,
    pub(super) projection: Projection,
    pub(super) hud: Option<Handle<Image>>,
    pub(super) overview: Option<Handle<Image>>,
}

impl MapCache {
    pub(super) fn resolve(
        &mut self,
        name: Option<&MapName>,
        indoor: Option<&PreparedIndoorWorld>,
        game_assets: &GameAssets,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
    ) {
        if self.name.as_ref() == name {
            return;
        }
        *self = Self::default();
        match name {
            Some(MapName::Outdoor(odm)) => {
                self.hud = load_map_overview(&odm.base_name(), game_assets, images, cfg);
                self.overview = self.hud.clone();
            }
            Some(MapName::Indoor(base)) => {
                let Some(map) = indoor.filter(|m| m.map_base == *base) else {
                    // Retry next frame if the new world's geometry isn't available yet.
                    return;
                };
                if let Some(view) = Projection::fit(&map.map_edges) {
                    self.projection = view;
                    let mut draw = |size, color| {
                        let pixels = view.render(&map.map_edges, size, image::Rgba(color));
                        let mut image = crate::mm6::assets::rgba8_to_bevy_image(pixels);
                        image.sampler = hud_sampler(cfg);
                        images.add(image)
                    };
                    // Transparent on the original book paper and MAPBACK, respectively.
                    self.overview = Some(draw(265, [67, 45, 28, 255]));
                    self.hud = Some(draw(516, [226, 218, 183, 255]));
                }
            }
            None => {}
        }
        self.name = name.cloned();
    }
}
