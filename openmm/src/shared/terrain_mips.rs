//! The native atlas stays intact for Classic, close views and the water mask.
//! Each distant tile gets a separate array layer, so even its last 1x1 mip
//! cannot pull color from the adjacent atlas slot.
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};
use openmm_data::image::{ATLAS_TILE_PAD, ATLAS_TILE_SIZE};

const SIDE: u32 = ATLAS_TILE_SIZE / 2;
const SLOT: u32 = ATLAS_TILE_SIZE + 2 * ATLAS_TILE_PAD;

pub(crate) fn build(atlas: &Image) -> Image {
    let columns = atlas.width() / SLOT;
    let rows = atlas.height() / SLOT;
    // The final row can contain empty slots. Tile indices are bytes.
    let layers = (columns * rows).min(u8::MAX as u32 + 1);
    let mut image = Image::new_uninit(
        Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: layers,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = SIDE.ilog2() + 1;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..default()
    });
    let pixels = atlas.data.as_deref().expect("Terrain is prepared from an RGBA atlas");
    let linear: [f32; 256] = std::array::from_fn(|i| Srgba::gamma_function(i as f32 / 255.));
    // Sum of the square mip areas from SIDE down to one texel.
    let layer_bytes = ((4 * SIDE * SIDE - 1) / 3 * 4) as usize;
    let mut data = vec![0; layers as usize * layer_bytes];
    for layer in 0..layers {
        let x = layer % columns * SLOT + ATLAS_TILE_PAD;
        let y = layer / columns * SLOT + ATLAS_TILE_PAD;
        let offset = ((y * atlas.width() + x) * 4) as usize;
        let mut level = &mut data[layer as usize * layer_bytes..][..layer_bytes];
        let mut side = SIDE as usize;
        downsample(&pixels[offset..], atlas.width() as usize, side, &linear, level);
        while side > 1 {
            let (src, rest) = level.split_at_mut(side * side * 4);
            downsample(src, side, side / 2, &linear, rest);
            level = rest;
            side /= 2;
        }
    }
    image.data = Some(data);
    image
}

/// The land pass is opaque. Average the four source colors in linear light.
fn downsample(src: &[u8], stride: usize, side: usize, linear: &[f32; 256], dst: &mut [u8]) {
    for y in 0..side {
        for x in 0..side {
            let top = (2 * y * stride + 2 * x) * 4;
            let bottom = top + stride * 4;
            let pixel = &mut dst[(y * side + x) * 4..][..4];
            for c in 0..3 {
                let read = |i: usize| linear[src[i + c] as usize];
                let mean = (read(top) + read(top + 4) + read(bottom) + read(bottom + 4)) * 0.25;
                pixel[c] = (Srgba::gamma_function_inverse(mean) * 255.).round() as u8;
            }
            pixel[3] = 255;
        }
    }
}

#[test]
fn distant_tiles_average_in_linear_light_without_sampling_padding_or_neighbors() {
    // Magenta padding around a checkerboard and a solid green tile.
    let atlas = image::RgbaImage::from_fn(SLOT * 2, SLOT, |x, y| {
        let inner = ATLAS_TILE_PAD..ATLAS_TILE_PAD + ATLAS_TILE_SIZE;
        image::Rgba(if !inner.contains(&(x % SLOT)) || !inner.contains(&y) {
            [255, 0, 255, 255]
        } else if x >= SLOT {
            [0, 255, 0, 255]
        } else if (x + y) % 2 == 0 {
            [255; 4]
        } else {
            [0, 0, 0, 255]
        })
    });
    let image = build(&crate::shared::textures::rgba8_to_bevy_image(atlas));
    assert_eq!(image.texture_descriptor.size.depth_or_array_layers, 2);
    assert_eq!(image.texture_descriptor.mip_level_count, 7);
    let bytes = image.data.unwrap();
    let (a, b) = bytes.split_at(bytes.len() / 2);
    assert!(a.chunks_exact(4).all(|p| p == [188, 188, 188, 255]));
    assert!(b.chunks_exact(4).all(|p| p == [0, 255, 0, 255]));
}
