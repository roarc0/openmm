//! Water tile mipmaps and terrain atlas masks.
use bevy::{asset::RenderAssetUsages, prelude::*};
pub(crate) fn water_mask_image(mask: image::DynamicImage) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    // Image::from_dynamic expands grayscale to RGBA. Both water passes only sample red.
    let mask = mask.into_luma8();
    Image::new(
        Extent3d {
            width: mask.width(),
            height: mask.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        mask.into_raw(),
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Keep dry pixels at 0 and water above the original 0.5 cutoff. Encode
/// distance to the dry edge in the remaining bits of the same R8 mask.
/// Sweep each padded slot separately so adjacent atlas tiles never leak in.
pub(crate) fn feather_shore(mask: &mut [u8], width: usize, slot: usize) {
    for strip in mask.chunks_exact_mut(width * slot) {
        for left in (0..width).step_by(slot) {
            if !strip
                .chunks_exact(width)
                .any(|row| row[left..left + slot].contains(&255))
            {
                continue;
            }
            for reverse in [false, true] {
                let mut previous = vec![255u8; slot];
                for y in 0..slot {
                    let row = if reverse { slot - 1 - y } else { y };
                    let start = row * width + left;
                    let mut side = 255u8;
                    for x in 0..slot {
                        let col = if reverse { slot - 1 - x } else { x };
                        let pixel = &mut strip[start + col];
                        if *pixel != 0 {
                            *pixel = (*pixel).min(side.min(previous[col]).saturating_add(12));
                        }
                        side = (*pixel).max(128);
                        previous[col] = side;
                    }
                }
            }
        }
    }
}

#[test]
fn shoreline_fades_inside_each_tile_without_changing_coverage() {
    let mut mask = vec![255; 8 * 4];
    mask[3] = 0;
    feather_shore(&mut mask, 8, 4);
    assert_eq!(&mask[..5], &[164, 152, 140, 0, 255]);
    assert_eq!(mask[11], 140);
    assert_eq!(mask[27], 164);
    assert!(mask.iter().enumerate().all(|(i, &v)| (v > 127) == (i != 3)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrain_mask_keeps_one_byte_per_pixel() {
        let mask = image::GrayImage::from_raw(2, 1, vec![0, 255]).unwrap();
        let texture = water_mask_image(image::DynamicImage::ImageLuma8(mask));
        assert_eq!(
            texture.texture_descriptor.format,
            bevy::render::render_resource::TextureFormat::R8Unorm
        );
        assert_eq!(texture.data.unwrap(), [0, 255]);
    }
}

/// Keep the original tile at level zero. Downsample only this repeating
/// texture, never the atlas where adjacent tiles would bleed together.
pub(crate) fn water_mips(source: image::DynamicImage) -> Image {
    let mut tile = source.into_rgba8();
    let mut water = crate::shared::textures::rgba8_to_bevy_image(tile.clone());
    if let Some(data) = water.data.as_mut() {
        while tile.width() > 1 || tile.height() > 1 {
            tile = image::imageops::thumbnail(&tile, (tile.width() / 2).max(1), (tile.height() / 2).max(1));
            data.extend_from_slice(tile.as_raw());
            water.texture_descriptor.mip_level_count += 1;
        }
    }
    water
}

#[test]
fn water_keeps_native_tile_and_complete_mip_chain() {
    let tile = image::RgbaImage::from_pixel(8, 4, image::Rgba([4, 8, 16, 255]));
    let water = water_mips(tile.clone().into());
    assert_eq!(water.texture_descriptor.mip_level_count, 4);
    let bytes = water.data.unwrap();
    assert_eq!(&bytes[..tile.len()], tile.as_raw());
    assert_eq!(bytes.len(), (32 + 8 + 2 + 1) * 4);
}
