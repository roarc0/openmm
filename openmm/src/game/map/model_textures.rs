//! Map-local bitmap sharing for BSP faces, dungeons, doors and EVT replacements.
use crate::system::config::GameConfig;
use bevy::{
    image::{ImageFilterMode, ImageSampler},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::TextureFormat,
};

#[derive(Resource, Default)]
pub(crate) struct ModelTextures {
    // Doors originally used the default repeat sampler, independent of models_filtering.
    images: HashMap<(String, bool), [Handle<Image>; 2]>,
    pub swaps: HashMap<String, Handle<StandardMaterial>>,
    enhanced: bool,
}

impl ModelTextures {
    pub fn new(cfg: &GameConfig) -> Self {
        Self {
            enhanced: cfg.lighting == "enhanced",
            ..default()
        }
    }

    pub(crate) fn warm(
        &mut self,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
        name: String,
        mut native: Image,
        filtered: Image,
    ) {
        native.sampler = crate::assets::sampler_for_filtering(&cfg.models_filtering);
        self.images
            .insert((name, false), [images.add(native), images.add(filtered)]);
    }

    pub fn get(
        &mut self,
        images: &mut Assets<Image>,
        name: &str,
        source: &Image,
        cfg: &GameConfig,
        door: bool,
    ) -> Handle<Image> {
        let pair = self.images.entry((name.to_ascii_lowercase(), door)).or_insert_with(|| {
            let mut native = source.clone();
            native.sampler = if door {
                crate::assets::repeat_sampler()
            } else {
                crate::assets::sampler_for_filtering(&cfg.models_filtering)
            };
            let filtered = filtered_image(native.clone());
            [images.add(native), images.add(filtered)]
        });
        pair[usize::from(self.enhanced)].clone()
    }
}

// Rebind only model images when lighting changes. Cached EVT materials are
// included even if a different material is currently attached to the face.
pub(crate) fn switch(
    cfg: Res<GameConfig>,
    mut textures: ResMut<ModelTextures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let enhanced = cfg.lighting == "enhanced";
    if textures.enhanced == enhanced {
        return;
    }
    textures.enhanced = enhanced;
    let index = usize::from(enhanced);
    let replacements: HashMap<_, _> = textures
        .images
        .values()
        .map(|pair| (pair[1 - index].id(), &pair[index]))
        .collect();
    let changes: Vec<_> = materials
        .iter()
        .filter_map(|(id, mat)| {
            let next = replacements.get(&mat.base_color_texture.as_ref()?.id())?;
            Some((id, (*next).clone()))
        })
        .collect();
    for (id, next) in changes {
        if let Some(mut mat) = materials.get_mut(id) {
            mat.base_color_texture = Some(next);
        }
    }
}

// Opaque LOD bitmaps. Keep level zero and magnification intact. Average
// linear light to avoid darkening mortar and fine highlights at a distance.
pub(crate) fn filtered_image(mut image: Image) -> Image {
    if image.texture_descriptor.format != TextureFormat::Rgba8UnormSrgb {
        return image;
    }
    let (mut w, mut h) = (image.width() as usize, image.height() as usize);
    let Some(data) = image.data.as_mut() else { return image };
    let linear: [f32; 256] = std::array::from_fn(|i| Srgba::gamma_function(i as f32 / 255.));
    while w > 1 || h > 1 {
        let start = data.len() - w * h * 4;
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        for y in 0..nh {
            for x in 0..nw {
                let mut rgb = [0.; 3];
                let mut count = 0.;
                for sy in y * h / nh..(y + 1) * h / nh {
                    for sx in x * w / nw..(x + 1) * w / nw {
                        let offset = start + (sy * w + sx) * 4;
                        for c in 0..3 {
                            rgb[c] += linear[data[offset + c] as usize];
                        }
                        count += 1.;
                    }
                }
                data.extend(rgb.map(|v| (Srgba::gamma_function_inverse(v / count) * 255.).round() as u8));
                data.push(255);
            }
        }
        image.texture_descriptor.mip_level_count += 1;
        (w, h) = (nw, nh);
    }
    if let ImageSampler::Descriptor(s) = &mut image.sampler {
        s.min_filter = ImageFilterMode::Linear;
        s.mipmap_filter = ImageFilterMode::Linear;
        // Anisotropy requires all three filters to be linear.
        if s.mag_filter == ImageFilterMode::Linear {
            s.anisotropy_clamp = 4;
        }
    }
    image
}

#[test]
fn rectangular_mips_keep_the_native_pixels_and_average_in_linear_light() {
    let source = image::RgbaImage::from_fn(4, 2, |x, _| image::Rgba([if x % 2 == 0 { 255 } else { 0 }, 0, 0, 255]));
    let image = filtered_image(crate::assets::rgba8_to_bevy_image(source.clone()));
    assert_eq!(image.texture_descriptor.mip_level_count, 3);
    let bytes = image.data.unwrap();
    assert_eq!(&bytes[..32], source.as_raw());
    assert_eq!(&bytes[32..], &[188, 0, 0, 255].repeat(3));
}

#[test]
fn repeated_faces_share_images_and_switch_back_to_the_native_handle() {
    let mut cfg = GameConfig {
        lighting: "classic".into(),
        ..default()
    };
    let mut textures = ModelTextures::new(&cfg);
    let mut images = Assets::default();
    let source = crate::assets::rgba8_to_bevy_image(image::RgbaImage::new(4, 4));
    let native = textures.get(&mut images, "Wall", &source, &cfg, false);
    assert_eq!(native, textures.get(&mut images, "wall", &source, &cfg, false));
    assert_eq!(images.len(), 2);
    let mut materials = Assets::default();
    let handle = materials.add(StandardMaterial {
        base_color_texture: Some(native.clone()),
        ..default()
    });
    let mut app = App::new();
    cfg.lighting = "enhanced".into();
    app.insert_resource(cfg)
        .insert_resource(textures)
        .insert_resource(materials)
        .add_systems(Update, switch);
    app.update();
    let texture = |app: &App| {
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .unwrap()
            .base_color_texture
            .clone()
            .unwrap()
    };
    assert_ne!(texture(&app), native);
    app.world_mut().resource_mut::<GameConfig>().lighting = "classic".into();
    app.update();
    assert_eq!(texture(&app), native);
}
