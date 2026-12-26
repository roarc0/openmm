//! LodDecoder — high-level asset decoder built on top of raw LOD archive access.
//!
//! `Assets` provides raw archive access (bytes, decompression, palette loading).
//! `LodDecoder` wraps an `Assets` reference and returns decoded, game-ready data:
//! sprites, bitmaps, icons, fonts, and NPC tables.

use super::npc;
use crate::assets::ddeclist::DDecListItem;
use crate::assets::dsft::DSFTFrame;
use crate::assets::font;
use crate::assets::provider::Assets;
use image::{DynamicImage, GenericImageView};

/// High-level LOD decoder: returns game-ready decoded assets from LOD archives.
/// Constructed via `Assets::game()`.
pub struct LodDecoder<'a> {
    assets: &'a Assets,
}

pub struct BillboardSprite {
    pub image: DynamicImage,
    pub d_declist_item: DDecListItem,
    pub d_sft_frame: DSFTFrame,
}

impl BillboardSprite {
    pub fn dimensions(&self) -> (f32, f32) {
        let (px_w, px_h) = self.image.dimensions();
        let mut height = px_h as f32;
        let mut width = height * (px_w as f32 / px_h as f32);

        // Apply dsft scale (fixed-point 16.16: divide by 65536)
        if self.d_sft_frame.scale > 0 {
            let scale = self.d_sft_frame.scale as f32 / 65536.0;
            width *= scale;
            height *= scale;
        }

        (width, height)
    }
}

impl<'a> LodDecoder<'a> {
    pub fn new(assets: &'a Assets) -> Self {
        Self { assets }
    }

    /// Load a sprite image from the sprites archive.
    pub fn sprite(&self, name: &str) -> Option<DynamicImage> {
        let sprite = self.assets.get_bytes(format!("sprites/{}", name.to_lowercase())).ok()?;
        let palettes = self.assets.palettes().ok()?;
        let sprite = crate::assets::image::Image::try_from((sprite.as_slice(), palettes)).ok()?;
        sprite.to_image_buffer().ok()
    }

    /// Load a sprite using a specific palette ID (for monster variant palette swaps).
    pub fn sprite_with_palette(&self, name: &str, palette_id: u16) -> Option<DynamicImage> {
        let sprite_data = self.assets.get_bytes(format!("sprites/{}", name.to_lowercase())).ok()?;
        let palettes = self.assets.palettes().ok()?;
        let sprite =
            crate::assets::image::Image::try_from_with_palette(sprite_data.as_slice(), palettes, palette_id).ok()?;
        sprite.to_image_buffer().ok()
    }

    /// Load a bitmap image from the bitmaps archive.
    pub fn bitmap(&self, name: &str) -> Option<DynamicImage> {
        let bitmap = self.assets.get_bytes(format!("bitmaps/{}", name.to_lowercase())).ok()?;
        let bitmap = crate::assets::image::Image::try_from(bitmap.as_slice()).ok()?;
        bitmap.to_image_buffer().ok()
    }

    /// Positive treasure weights from RNDITEMS.TXT, in the original row order.
    pub fn item_weights(&self, level: u8) -> Option<Vec<(u16, u16)>> {
        if !(1..=6).contains(&level) {
            return None;
        }
        let raw = self.assets.get_decompressed("icons/rnditems.txt").ok()?;
        let rows = String::from_utf8_lossy(&raw)
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let id = fields.next()?.trim().parse::<u16>().ok()?;
                let weight = fields.nth(usize::from(level))?.trim().parse::<u16>().ok()?;
                (id > 0 && weight > 0).then_some((id, weight))
            })
            .collect();
        Some(rows)
    }

    /// Item pictures use palette index zero as the mask. RGB keys vary per item.
    pub fn item_icon(&self, name: &str) -> Option<DynamicImage> {
        let raw = self.assets.get_bytes(format!("icons/{}", name.to_lowercase())).ok()?;
        let icon = crate::assets::image::Image::try_from(raw.as_slice()).ok()?;
        let mut pixels = icon.to_image_buffer().ok()?.into_rgba8();
        for (pixel, &index) in pixels.pixels_mut().zip(&icon.data) {
            pixel[3] = if index == 0 { 0 } else { 255 };
        }
        Some(DynamicImage::ImageRgba8(pixels))
    }

    /// Load a UI image from the icons archive.
    /// Handles PCX format (title screens, loading) and MM6 custom bitmap format (buttons).
    pub fn icon(&self, name: &str) -> Option<DynamicImage> {
        let path = format!("icons/{}", name.to_lowercase());
        let raw = self.assets.get_bytes(&path).ok()?;
        // Try LodData decompression once; fall back to raw bytes if not compressed.
        let data = match crate::assets::lod_data::LodData::try_from(raw.as_slice()) {
            Ok(d) => d.data,
            Err(_) => raw, // move: no copy needed when data is already uncompressed
        };
        if data.len() > 4 && data[0] == 0x0A {
            crate::assets::pcx::decode(&data)
        } else {
            let img = crate::assets::image::Image::try_from(data.as_slice()).ok()?;
            img.to_image_buffer().ok()
        }
    }

    /// Load a bitmap font from the icons archive.
    pub fn font(&self, name: &str) -> Option<font::Font> {
        let data = self
            .assets
            .get_decompressed(format!("icons/{}", name.to_lowercase()))
            .ok()?;
        font::Font::parse(&data).ok()
    }

    /// List all .fnt font names available in the icons archive.
    pub fn font_names(&self) -> Vec<String> {
        self.assets
            .files_in("icons")
            .map(|files| {
                files
                    .into_iter()
                    .filter_map(|f: String| {
                        let lower = f.to_lowercase();
                        lower.strip_suffix(".fnt").map(|s| s.to_string())
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Load and parse the global NPC metadata table from `npcdata.txt`.
    pub fn npc_table(&self) -> Option<npc::StreetNpcs> {
        npc::StreetNpcs::load(self.assets).ok()
    }

    /// Load the NPC name pool from `npcnames.txt` for generating street NPC names.
    pub fn npc_name_pool(&self) -> Option<crate::assets::npcnames::NpcNamePools> {
        crate::assets::npcnames::NpcNamePools::load(self.assets).ok()
    }

    /// Get the decoration list item for a given declist_id.
    pub fn billboard_item(&self, id: u16) -> Option<&DDecListItem> {
        self.assets.data().ddeclist.items.get(id as usize)
    }

    /// Find a declist item by case-insensitive name match.
    pub fn billboard_item_by_name(&self, name: &str) -> Option<(u16, &DDecListItem)> {
        let lower = name.to_lowercase();
        self.assets
            .data()
            .ddeclist
            .items
            .iter()
            .enumerate()
            .find_map(|(i, item)| {
                item.name()
                    .filter(|n| n.to_lowercase() == lower)
                    .map(|_| (i as u16, item))
            })
    }

    /// Get the DSFT scale factor for a decoration item.
    pub fn billboard_scale(&self, item: &DDecListItem) -> Option<f32> {
        let frame = self.assets.data().dsft.frames.get(item.sft_index() as usize)?;
        if frame.scale > 0 {
            Some(frame.scale as f32 / 65536.0)
        } else {
            None
        }
    }

    pub fn dsft_scale_for_group(&self, group: &str) -> f32 {
        self.assets.data().dsft.scale_for_group(group)
    }

    pub fn billboard_luminous_light_radius(&self, id: u16) -> u16 {
        let data = self.assets.data();
        let Some(item) = data.ddeclist.items.get(id as usize) else {
            return 0;
        };
        if item.light_radius > 0 {
            return 0;
        }
        let sft_idx = item.sft_index();
        if sft_idx < 0 {
            return 0;
        }
        let Some(frame) = data.dsft.frames.get(sft_idx as usize) else {
            return 0;
        };
        if frame.is_luminous() && frame.light_radius > 0 {
            frame.light_radius as u16
        } else {
            0
        }
    }

    pub fn billboard_animation_frame_count(&self, id: u16) -> usize {
        let data = self.assets.data();
        let Some(item) = data.ddeclist.items.get(id as usize) else {
            return 1;
        };
        let sft_idx = item.sft_index();
        if sft_idx < 0 {
            return 1;
        }
        let mut count = 0;
        let mut idx = sft_idx as usize;
        loop {
            let Some(frame) = data.dsft.frames.get(idx) else {
                break;
            };
            count += 1;
            if !frame.is_not_group_end() {
                break;
            }
            idx += 1;
        }
        count.max(1)
    }

    pub fn billboard_animation_frames(&self, name: &str, id: u16) -> Vec<BillboardSprite> {
        let data = self.assets.data();
        let Some(item) = data.ddeclist.items.get(id as usize) else {
            return vec![];
        };
        let sft_idx = item.sft_index();
        if sft_idx < 0 {
            return vec![];
        }

        let dec_name = item.name().unwrap_or_default();
        let mut results = vec![];
        let mut idx = sft_idx as usize;
        loop {
            let Some(frame) = data.dsft.frames.get(idx) else {
                break;
            };
            let sft_name = frame.sprite_name().unwrap_or_default();
            let is_first = idx == sft_idx as usize;

            let image = if is_first {
                self.sprite(&dec_name)
                    .or_else(|| self.sprite(&sft_name))
                    .or_else(|| self.sprite(name))
                    .or_else(|| self.sprite(&format!("{}0", dec_name)))
                    .or_else(|| self.sprite(&format!("{}0", sft_name)))
                    .or_else(|| self.sprite(&format!("{}0", name)))
            } else {
                self.sprite(&sft_name).or_else(|| self.sprite(name))
            };

            match image {
                Some(img) => results.push(BillboardSprite {
                    image: img,
                    d_declist_item: item.clone(),
                    d_sft_frame: frame.clone(),
                }),
                Option::None => {
                    log::warn!(
                        "billboard: animation frame {} for '{}' not found",
                        idx - sft_idx as usize,
                        name
                    );
                }
            }
            if !frame.is_not_group_end() {
                break;
            }
            idx += 1;
        }
        results
    }

    pub fn billboard(&self, name: &str, id: u16) -> Option<BillboardSprite> {
        let data = self.assets.data();
        let item = data.ddeclist.items.get(id as usize)?;
        let frame = data.dsft.frames.get(item.sft_index() as usize)?;

        let dec_name = item.name().unwrap_or_default();
        let sft_name = frame.sprite_name().unwrap_or_default();
        let image = self
            .sprite(&dec_name)
            .or_else(|| self.sprite(&sft_name))
            .or_else(|| self.sprite(name))
            .or_else(|| self.sprite(&format!("{}0", dec_name)))
            .or_else(|| self.sprite(&format!("{}0", sft_name)))
            .or_else(|| self.sprite(&format!("{}0", name)));

        let image = match image {
            Some(img) => img,
            Option::None => {
                log::warn!(
                    "billboard sprite not found: declist[{}] name='{}' sft='{}'",
                    id,
                    dec_name,
                    sft_name
                );
                self.sprite("pending")?
            }
        };

        Some(BillboardSprite {
            image,
            d_declist_item: item.clone(),
            d_sft_frame: frame.clone(),
        })
    }
}

#[test]
fn equipment_keeps_detail_but_masks_palette_zero() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    for id in [1, 23] {
        let item = assets.data().items_table.as_ref().unwrap().get(id).unwrap();
        let image = assets.lod().item_icon(&item.pic_file).unwrap().to_rgba8();
        assert!(image.pixels().any(|p| p[3] == 0));
        assert!(image.pixels().any(|p| p[3] == 255));
    }
}

#[test]
#[ignore = "requires installed MM6 icons.lod"]
fn native_jewelry_masks_keep_the_black_checkerboard() {
    let assets = crate::test_lod().unwrap();
    let lod = assets.lod();
    let glass = lod.item_icon("magnif-b").unwrap().into_rgba8();
    assert_eq!(glass.dimensions(), (33, 51));
    assert!(!glass.pixels().any(|p| p.0 == [255; 4]));
    let hand = lod.item_icon("backhand").unwrap().into_rgba8();
    assert_eq!(hand.dimensions(), (153, 353));
    assert_eq!(hand.pixels().filter(|p| p[3] == 0).count(), 14399);
    assert_eq!(hand.pixels().filter(|p| p.0 == [0, 0, 0, 255]).count(), 14057);
    assert!(
        !hand
            .pixels()
            .any(|p| p[0] == 0 && p[1] > 200 && p[2] > 200 && p[3] != 0)
    );
}
