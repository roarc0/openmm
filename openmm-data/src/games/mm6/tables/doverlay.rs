use byteorder::{LittleEndian, ReadBytesExt};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::io::Cursor;

use crate::LodSerialise;
use crate::{Assets, assets::lod_data::LodData};

/// A spell/buff overlay visual descriptor from doverlay.bin. 8 bytes per record.
#[derive(Debug, Serialize, Deserialize)]
pub struct OverlayDesc {
    /// Overlay ID used in EVT scripts and spell effects. Offset 0x00.
    pub id: i16,
    /// Overlay category: 0=on character, 1=on map object. Offset 0x02.
    pub overlay_type: i16,
    /// DSFT sprite frame table index for the overlay animation. Offset 0x04.
    pub sft_index: i16,
    /// Padding byte. Offset 0x06.
    pub _pad: i16,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct OverlayList {
    pub overlays: Vec<OverlayDesc>,
}

/// Actor overlays use a damage curve and per-monster vertical corrections from VI.
#[derive(Default)]
pub struct HitOverlays {
    pub art: OverlayList,
    curve: Vec<f32>,
    offsets: Vec<i16>,
}

impl HitOverlays {
    pub(super) fn load(assets: &Assets, exe: &[u8]) -> Self {
        let art = OverlayList::load(assets).unwrap_or_else(|e| {
            log::warn!("doverlay.bin: {e}");
            OverlayList::default()
        });
        let curve = exe
            .get(0xbe5d8..0xbe600)
            .unwrap_or_default()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&v| f32::from_le_bytes(v))
            .collect();
        let offsets = exe
            .get(0xbe600..0xbe600 + 173 * 2)
            .unwrap_or_default()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&v| i16::from_le_bytes(v))
            .collect();
        Self { art, curve, offsets }
    }

    // 0x43276E and 0x432811 interpolate between five damage thresholds.
    pub fn scale(&self, damage: i16) -> Option<f32> {
        let (sizes, thresholds) = self.curve.split_at_checked(5)?;
        if damage <= 0
            || !sizes.iter().all(|s| *s > 0. && *s <= 1.)
            || !thresholds.windows(2).all(|p| p[0] > 0. && p[0] < p[1])
        {
            return None;
        }
        let d = f32::from(damage);
        let i = thresholds.partition_point(|&t| t <= d);
        Some(match i {
            0 => sizes[0],
            5 => sizes[4],
            _ => {
                let fraction = (d - thresholds[i - 1]) / (thresholds[i] - thresholds[i - 1]);
                sizes[i - 1] + fraction * (sizes[i] - sizes[i - 1])
            }
        })
    }

    // 0x4363F8 anchors the center four fifths of the way up the body.
    pub fn height(&self, monster_id: u16, body_height: f32) -> f32 {
        let correction = monster_id.checked_sub(1).and_then(|i| self.offsets.get(usize::from(i)));
        (0.8 * body_height).round() - f32::from(correction.copied().unwrap_or_default())
    }
}

#[test]
fn hit_scale_interpolates_clamps_and_skips_zero() {
    let hits = HitOverlays {
        curve: vec![0.1, 0.2, 0.4, 0.6, 0.8, 2., 4., 8., 10., 12.],
        ..Default::default()
    };
    assert_eq!(hits.scale(0), None);
    assert_eq!(hits.scale(1), Some(0.1));
    assert_eq!(hits.scale(6), Some(0.3));
    assert_eq!(hits.scale(12), Some(0.8));
    assert_eq!(hits.scale(100), Some(0.8));
    assert_eq!(HitOverlays::default().scale(1), None);
}

impl OverlayList {
    /// Resolve a descriptor to a complete, bounded DSFT sequence.
    pub fn frames<'a>(&self, id: i16, dsft: &'a super::dsft::DSFT) -> Option<&'a [super::dsft::DSFTFrame]> {
        let desc = self.overlays.iter().find(|d| d.id == id)?;
        let frames = dsft.frames.get(usize::try_from(desc.sft_index).ok()?..)?;
        let end = frames.iter().position(|f| !f.is_not_group_end())?;
        Some(&frames[..=end])
    }

    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let raw = assets.get_bytes("icons/doverlay.bin")?;
        Self::try_from(raw.as_slice())
    }

    pub fn parse(data: &[u8]) -> Result<Self, Box<dyn Error>> {
        let mut cursor = Cursor::new(data);
        let count = cursor.read_u32::<LittleEndian>()? as usize;
        if count > (data.len() - 4) / 8 {
            return Err("Truncated overlay table".into());
        }
        let mut overlays = Vec::with_capacity(count);

        for _ in 0..count {
            let id = cursor.read_i16::<LittleEndian>()?;
            let overlay_type = cursor.read_i16::<LittleEndian>()?;
            let sft_index = cursor.read_i16::<LittleEndian>()?;
            let _pad = cursor.read_i16::<LittleEndian>()?;
            overlays.push(OverlayDesc {
                id,
                overlay_type,
                sft_index,
                _pad,
            });
        }

        Ok(OverlayList { overlays })
    }
}

impl TryFrom<&[u8]> for OverlayList {
    type Error = Box<dyn Error>;

    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let data = LodData::try_from(data)?;
        Self::parse(&data.data)
    }
}

impl LodSerialise for OverlayList {
    fn to_bytes(&self) -> Vec<u8> {
        use byteorder::{LittleEndian, WriteBytesExt};
        let mut buf = Vec::new();
        buf.write_u32::<LittleEndian>(self.overlays.len() as u32).unwrap();
        for o in &self.overlays {
            buf.write_i16::<LittleEndian>(o.id).unwrap();
            buf.write_i16::<LittleEndian>(o.overlay_type).unwrap();
            buf.write_i16::<LittleEndian>(o.sft_index).unwrap();
            buf.write_i16::<LittleEndian>(o._pad).unwrap();
        }
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::OverlayList;
    use crate::assets::test_lod;

    #[test]
    fn parse_doverlay() {
        let Some(assets) = test_lod() else {
            return;
        };
        let overlaylist = OverlayList::load(&assets).unwrap();
        assert!(!overlaylist.overlays.is_empty(), "should have overlays");
        println!("doverlay: {} entries", overlaylist.overlays.len());
        for o in overlaylist.overlays.iter().take(5) {
            println!("  id={} type={} sft_index={}", o.id, o.overlay_type, o.sft_index);
        }
    }
}
