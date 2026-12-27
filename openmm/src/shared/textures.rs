use bevy::{
    image::{ImageFilterMode, ImageSampler},
    prelude::*,
    render::render_resource::TextureFormat,
};
// ── Shared image/sampler helpers ────────────────────────────

/// Convert an `image::DynamicImage` into a Bevy `Image` suitable for rendering.
pub fn dynamic_to_bevy_image(img: image::DynamicImage) -> Image {
    Image::from_dynamic(img, true, bevy::asset::RenderAssetUsages::RENDER_WORLD)
}

/// Convert a raw RGBA8 buffer into a Bevy `Image`. Shortcut for the
/// `dynamic_to_bevy_image(DynamicImage::ImageRgba8(rgba))` pattern used at
/// every billboard / sprite spawn site.
pub fn rgba8_to_bevy_image(rgba: image::RgbaImage) -> Image {
    dynamic_to_bevy_image(image::DynamicImage::ImageRgba8(rgba))
}

/// Image sampler that repeats in both axes with linear filtering.
pub fn repeat_linear_sampler() -> bevy::image::ImageSampler {
    bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        min_filter: bevy::image::ImageFilterMode::Linear,
        mag_filter: bevy::image::ImageFilterMode::Linear,
        ..default()
    })
}

/// Image sampler that repeats in both axes with default (linear) filtering.
pub fn repeat_sampler() -> bevy::image::ImageSampler {
    bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        ..default()
    })
}

/// Select sampler based on filtering mode string ("nearest" or "linear").
/// Always uses Repeat address mode so tiling textures work correctly.
pub fn sampler_for_filtering(mode: &str) -> bevy::image::ImageSampler {
    if mode == "nearest" {
        repeat_nearest_sampler()
    } else {
        repeat_linear_sampler()
    }
}

/// Image sampler using nearest-neighbor filtering with Repeat address mode.
pub fn repeat_nearest_sampler() -> bevy::image::ImageSampler {
    bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        address_mode_v: bevy::image::ImageAddressMode::Repeat,
        min_filter: bevy::image::ImageFilterMode::Nearest,
        mag_filter: bevy::image::ImageFilterMode::Nearest,
        mipmap_filter: bevy::image::ImageFilterMode::Nearest,
        ..default()
    })
}

/// Image sampler using nearest-neighbor filtering (no interpolation, no repeat).
/// Use only for non-tiling textures (UI sprites, overlays, etc.).
pub fn nearest_sampler() -> bevy::image::ImageSampler {
    bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        min_filter: bevy::image::ImageFilterMode::Nearest,
        mag_filter: bevy::image::ImageFilterMode::Nearest,
        mipmap_filter: bevy::image::ImageFilterMode::Nearest,
        ..default()
    })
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
    let image = filtered_image(rgba8_to_bevy_image(source.clone()));
    assert_eq!(image.texture_descriptor.mip_level_count, 3);
    let bytes = image.data.unwrap();
    assert_eq!(&bytes[..32], source.as_raw());
    assert_eq!(&bytes[32..], &[188, 0, 0, 255].repeat(3));
}
