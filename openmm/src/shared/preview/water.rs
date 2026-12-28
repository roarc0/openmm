//! Shared shader, edition-owned animation sequences. Only wet batches pay
//! for an extension. Only reflective water requires the scene color and depth.
use super::super::{textures::*, water::water_mask_image};
use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use openmm_data::games::Game;
use std::collections::HashMap;

use crate::shared::{
    sky::SKY_PROJECTION,
    water::{ReflectiveWater, depth_map, feather_shore},
};
use bevy::render::render_resource::{TextureViewDescriptor, TextureViewDimension};
use openmm_data::{
    games::outdoor::Outdoor,
    odm::{ODM_SIZE, ODM_TILE_SCALE},
};

pub(super) type Surface = ExtendedMaterial<StandardMaterial, Waves>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(super) struct Waves {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    frames: Handle<Image>,
    // Bevy's white fallback covers the entire open-water tile.
    #[texture(102)]
    #[sampler(103)]
    mask: Option<Handle<Image>>,
    #[uniform(105)]
    lava: u32,
    #[uniform(104)]
    rate: f32,
}

impl MaterialExtension for Waves {
    fn fragment_shader() -> ShaderRef {
        "shared/shaders/animated_water.wesl".into()
    }
}

pub(super) fn register(app: &mut App) {
    app.add_plugins(MaterialPlugin::<ReflectiveWater>::default());
    app.add_plugins(MaterialPlugin::<Surface>::default());
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Layout {
    pub surface: String,
    shoreline: Option<(String, String)>,
    pub edge_prefix: Option<String>,
    frames: Vec<String>,
    frames_per_second: f32,
}

impl Layout {
    pub fn read(game: Game) -> Result<Self, Box<dyn std::error::Error>> {
        let path = crate::system::edition_assets(game).join("shaders/water.ron");
        Self::from_path(path)
    }
    pub fn lava(game: Game) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let path = crate::system::edition_assets(game).join("shaders/lava.ron");
        if !path.try_exists()? {
            return Ok(None);
        }
        Self::from_path(path).map(Some)
    }
    fn from_path(path: std::path::PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let layout: Self = ron::from_str(&std::fs::read_to_string(path)?)?;
        if !(2..=64).contains(&layout.frames.len()) || !(0.1..=60.).contains(&layout.frames_per_second) {
            return Err("invalid water animation length or rate".into());
        }
        Ok(layout)
    }

    pub fn shoreline_name(&self, name: &str) -> Option<String> {
        let (from, to) = self.shoreline.as_ref()?;
        name.strip_prefix(from).map(|suffix| format!("{to}{suffix}"))
    }

    pub fn prepare(
        &self,
        load: impl Fn(&str) -> Option<image::RgbaImage>,
        linear: bool,
        images: &mut Assets<Image>,
    ) -> Option<Animation> {
        let mut layers = self.frames.iter().map(|name| {
            let mut image = rgba8_to_bevy_image(load(name)?);
            image.sampler = if linear {
                repeat_linear_sampler()
            } else {
                repeat_nearest_sampler()
            };
            Some(if linear { filtered_image(image) } else { image })
        });
        let mut array = layers.next()??;
        for layer in layers {
            let layer = layer?;
            if layer.size() != array.size() {
                return None;
            }
            array.data.as_mut()?.extend(layer.data?);
        }
        array.texture_descriptor.size.depth_or_array_layers = self.frames.len() as u32;
        Some(Animation {
            frames: images.add(array),
            rate: self.frames_per_second,
        })
    }
}

pub(super) struct Animation {
    frames: Handle<Image>,
    rate: f32,
}

pub(super) enum Mode {
    Animated(Animation),
    Reflective(ReflectiveWater),
}

pub(super) struct Water {
    pub surface: String,
    pub mode: Option<Mode>,
    masks: HashMap<String, image::GrayImage>,
}

impl Water {
    pub fn new(layout: Layout, masks: HashMap<String, image::GrayImage>, mode: Option<Mode>) -> Self {
        Self {
            surface: layout.surface,
            masks,
            mode,
        }
    }
    pub fn mask(&mut self, name: &str, images: &mut Assets<Image>) -> Option<Option<Handle<Image>>> {
        if self.surface == name {
            return Some(None);
        }
        let mut pixels = self.masks.remove(name)?;
        let w = pixels.width() as usize;
        if w > 0 && w == pixels.height() as usize {
            feather_shore(pixels.as_mut(), w, w);
        }
        let mut mask = water_mask_image(pixels.into());
        mask.sampler = nearest_sampler();
        Some(Some(images.add(mask)))
    }
}
impl Animation {
    pub fn waves(&self, mask: Option<Handle<Image>>, lava: bool) -> Waves {
        Waves {
            mask,
            frames: self.frames.clone(),
            rate: self.rate,
            lava: u32::from(lava),
        }
    }
}

pub fn reflective(
    map: &Outdoor,
    sky: Handle<Image>,
    bed: Option<image::RgbaImage>,
    images: &mut Assets<Image>,
) -> Mode {
    let bed = bed.map(|tile| {
        let mut image = filtered_image(rgba8_to_bevy_image(tile));
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2Array),
            ..default()
        });
        images.add(image)
    });
    Mode::Reflective(ReflectiveWater {
        mask: None,
        stone: None,
        stone_visibility: 0.,
        sky,
        sky_projection: SKY_PROJECTION,
        bed_layer: if bed.is_some() { 0 } else { -1 },
        bed,
        depth: depth_map(&map.deep_water).map(|d| images.add(d)),
        map_span: ODM_SIZE as f32 * ODM_TILE_SCALE,
    })
}

/// Find a view over the nearest water tile looking towards land.
pub(super) fn shoreline(map: &Outdoor, surface: &str, origin: Vec3) -> Option<Transform> {
    let mut best = None;
    let mut distance = f32::MAX;
    let edge = ODM_SIZE as i32 - 1;
    for z in 1..edge - 1 {
        for x in 1..edge - 1 {
            let at = |x: i32, z: i32| (z as usize) * ODM_SIZE + x as usize;
            if map.textures[map.tiles[at(x, z)] as usize] != surface {
                continue;
            }
            for (dx, dz) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                if map.deep_water[at(x + dx, z + dz)] || !map.deep_water[at(x - dx, z - dz)] {
                    continue;
                }
                let pos = Vec3::from_array(openmm_data::terrain::vertex(&map.heights, x, z))
                    + Vec3::new(0.5 * ODM_TILE_SCALE, 188., 0.5 * ODM_TILE_SCALE);
                let pos = pos - Vec3::new(dx as f32, 0., dz as f32) * 300.;
                let d = pos.distance_squared(origin);
                if d < distance
                    && !map.models.iter().any(|m| {
                        let b = &m.header.bounding_box;
                        let pad = ODM_TILE_SCALE * 1.25;
                        (b.min_x as f32 - pad..=b.max_x as f32 + pad).contains(&pos.x)
                            && (b.min_y as f32 - pad..=b.max_y as f32 + pad).contains(&-pos.z)
                    })
                {
                    distance = d;
                    best = Some(
                        Transform::from_translation(pos).looking_to(Vec3::new(dx as f32, -0.36, dz as f32), Vec3::Y),
                    );
                }
            }
        }
    }
    best
}
