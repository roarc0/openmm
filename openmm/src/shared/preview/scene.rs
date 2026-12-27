//! Load outdoor resources from one installation and build terrain batches.
use super::{GameConfig, water, world};
use crate::shared::textures::*;
use bevy::prelude::*;
use openmm_data::games::presentation::Scenery;
use openmm_data::{
    games::{Installation, outdoor::Outdoor},
    odm::ODM_SIZE,
    terrain::{Diagonal, vertex},
};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

pub(super) struct Scene {
    pub map: Outdoor,
    pub scenery: Scenery,
    pub textures: HashMap<String, Image>,
    pub sky: Option<Handle<Image>>,
    pub water: water::Water,
    pub lava: Option<water::Water>,
}
impl Scene {
    pub fn load(cfg: &GameConfig, root: &std::path::Path, images: &mut Assets<Image>) -> Result<Self, Box<dyn Error>> {
        if cfg.save.is_some() || cfg.editor {
            return Err("VII and VIII support read-only outdoor maps. Remove --save and --editor.".into());
        }
        let game = cfg.game;
        let source = Installation::locate(game, root)?;
        let map = source
            .maps()?
            .load(cfg.map.as_deref().unwrap_or(game.edition().first_map))?;
        let bitmaps = source.open("bitmaps")?;
        let terrain: HashSet<_> = map.tiles.iter().map(|&id| map.textures[id as usize].as_str()).collect();
        let models: HashSet<_> = world::model_texture_names(&map.models).collect();
        let mut textures = HashMap::new();
        let mut missing = Vec::new();
        let bitmap = |name: &str| {
            bitmaps
                .member(name)
                .and_then(|b| openmm_data::Image::try_from(b).ok())
                .and_then(|img| img.to_image_buffer().ok())
                .map(|img| img.into_rgba8())
        };
        let sky = map
            .sky
            .as_deref()
            .and_then(bitmap)
            .or_else(|| bitmap("sky01"))
            .map(|pixels| {
                let mut image = rgba8_to_bevy_image(pixels);
                image.sampler = repeat_linear_sampler();
                images.add(image)
            });
        let layout = water::Layout::read(game)?;
        let water = bitmap(&layout.surface);
        let lava_layout = water::Layout::lava(game)?.filter(|l| {
            terrain.contains(l.surface.as_str())
                || models.contains(l.surface.as_str())
                || l.edge_prefix
                    .as_ref()
                    .is_some_and(|p| terrain.iter().any(|name| name.starts_with(p)))
        });
        let lava_tile = lava_layout.as_ref().and_then(|l| bitmap(&l.surface));
        let mut lava_masks = HashMap::new();
        let mut masks = HashMap::new();
        for &name in terrain.union(&models) {
            let pixels = layout
                .shoreline_name(name)
                .and_then(|alias| bitmap(&alias))
                .or_else(|| bitmap(name));
            if let Some(mut pixels) = pixels {
                let is_lava = lava_layout
                    .as_ref()
                    .and_then(|l| l.edge_prefix.as_ref())
                    .is_some_and(|prefix| name.starts_with(prefix));
                let (fill, edges) = if is_lava {
                    (&lava_tile, &mut lava_masks)
                } else {
                    (&water, &mut masks)
                };
                if terrain.contains(name)
                    && let Some(water) = fill
                    && let Some(mask) = openmm_data::games::outdoor::fill_water_mask(&mut pixels, water)
                {
                    edges.insert(name.to_owned(), mask);
                }
                // Terrain UVs span exactly one tile. Model UVs can wrap, even
                // for a bitmap that also appears on the ground.
                let clamp = !models.contains(name) || edges.contains_key(name);
                let image = texture(pixels, clamp, cfg.lighting == "enhanced");
                textures.insert(name.to_string(), image);
            } else {
                missing.push(name);
            }
        }
        info!(
            "{} {} • {} models • {} bitmaps",
            game.edition().title,
            map.name,
            map.models.len(),
            textures.len()
        );
        if !missing.is_empty() {
            warn!("Unavailable bitmaps: {missing:?}");
        }
        let scenery = source.scenery(&map, &bitmaps)?;
        let mode = if !textures.contains_key(&layout.surface) && masks.is_empty() {
            None
        } else if cfg.uses_reflective_water()
            && let Some(sky) = sky.clone()
        {
            Some(water::reflective(&map, sky, bitmap(&map.textures[1]), images))
        } else {
            let animation = layout.prepare(bitmap, cfg.lighting == "enhanced", images);
            if animation.is_none() {
                warn!("Water frames missing or inconsistent, using static water");
            }
            animation.map(water::Mode::Animated)
        };
        let water = water::Water::new(layout, masks, mode);
        let lava = lava_layout.map(|layout| {
            let mode = layout
                .prepare(bitmap, cfg.lighting == "enhanced", images)
                .map(water::Mode::Animated);
            water::Water::new(layout, lava_masks, mode)
        });
        Ok(Self {
            lava,
            map,
            textures,
            scenery,
            sky,
            water,
        })
    }
}

#[derive(Default)]
pub(super) struct Batch {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub normals: Vec<[f32; 3]>,
}

pub(super) fn terrain(map: &Outdoor, batches: &mut HashMap<String, Batch>) {
    let point = |x: usize, y: usize| Vec3::from_array(vertex(&map.heights, x as i32, y as i32));
    for y in 0..ODM_SIZE - 1 {
        for x in 0..ODM_SIZE - 1 {
            let name = &map.textures[map.tiles[y * ODM_SIZE + x] as usize];
            let batch = batches.entry(name.clone()).or_default();
            let corners = [point(x, y), point(x + 1, y), point(x, y + 1), point(x + 1, y + 1)];
            let coords = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
            for [a, b, c] in Diagonal::TopLeft.triangles() {
                let normal = (corners[b] - corners[a]).cross(corners[c] - corners[a]).normalize();
                for i in [a, b, c] {
                    batch.positions.push(corners[i].to_array());
                    batch.uvs.push(coords[i]);
                    batch.normals.push(normal.to_array());
                }
            }
        }
    }
}

fn texture(pixels: image::RgbaImage, clamp: bool, linear: bool) -> Image {
    let mut image = rgba8_to_bevy_image(pixels);
    image.sampler = match (clamp, linear) {
        (true, true) => bevy::image::ImageSampler::linear(),
        (true, false) => nearest_sampler(),
        (false, true) => repeat_linear_sampler(),
        (false, false) => repeat_nearest_sampler(),
    };
    if linear { filtered_image(image) } else { image }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::image::{ImageAddressMode, ImageSampler};
    fn check_sampler(image: &Image, mode: ImageAddressMode) {
        let ImageSampler::Descriptor(s) = &image.sampler else {
            panic!("missing sampler")
        };
        assert_eq!(s.address_mode_u, mode);
        assert_eq!(s.address_mode_v, mode);
    }
    #[test]
    fn tile_edges_clamp_and_building_textures_repeat() {
        for linear in [true, false] {
            let pixels = image::RgbaImage::new(4, 4);
            check_sampler(&texture(pixels.clone(), true, linear), ImageAddressMode::ClampToEdge);
            check_sampler(&texture(pixels, false, linear), ImageAddressMode::Repeat);
        }
    }

    #[test]
    fn installed_islands_keep_shore_masks_aligned_in_both_profiles() {
        use crate::system::config::Profile;
        use openmm_data::games::Game;
        for game in [Game::Mm7, Game::Mm8] {
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            for profile in [Profile::Classic, Profile::Modern] {
                let mut cfg = GameConfig::default();
                cfg.game = game;
                cfg.reflective_water = true;
                cfg.apply_profile(profile);
                let mut images = Assets::default();
                let mut scene = Scene::load(&cfg, &root, &mut images).unwrap();
                assert!(matches!(
                    (&scene.water.mode, profile),
                    (Some(water::Mode::Animated(_)), Profile::Classic)
                        | (Some(water::Mode::Reflective(_)), Profile::Modern)
                ));
                let mut shores = 0;
                for (name, texture) in &scene.textures {
                    if let Some(Some(handle)) = scene.water.mask(name, &mut images) {
                        let mask = images.get(&handle).unwrap();
                        assert_eq!(mask.size(), texture.size());
                        check_sampler(mask, ImageAddressMode::ClampToEdge);
                        check_sampler(texture, ImageAddressMode::ClampToEdge);
                        shores += 1;
                    }
                }
                assert!(shores > 0, "{game:?}");
                assert!(water::shoreline(&scene.map, &scene.water.surface, Vec3::ZERO).is_some());
            }
        }
    }
    #[test]
    fn installed_lava_stays_separate_from_reflective_water() {
        use openmm_data::games::Game;
        let root = Game::Mm8.root();
        if !root.is_dir() {
            return;
        }
        let mut cfg = GameConfig::default();
        cfg.game = Game::Mm8;
        cfg.map = Some("pbp".into());
        cfg.reflective_water = true;
        cfg.apply_profile(crate::system::config::Profile::Modern);
        let mut images = Assets::default();
        let mut scene = Scene::load(&cfg, &root, &mut images).unwrap();
        let mut lava = scene.lava.unwrap();
        assert!(matches!(lava.mode, Some(water::Mode::Animated(_))));
        assert!(matches!(scene.water.mode, Some(water::Mode::Reflective(_))));
        assert!(scene.water.mask("lvdrn", &mut images).is_none());
        assert!(matches!(lava.mask("lvdrn", &mut images), Some(Some(_))));
    }
}
