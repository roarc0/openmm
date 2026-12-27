//! Terrain type queries for outdoor maps.

use crate::assets::dtile::{Dtile, Tileset};
use crate::assets::odm::{ODM_SIZE, ODM_TILE_SCALE, Odm};

/// Precomputed terrain lookup for a specific map.
/// Built once from Dtile + Odm tile_data, maps tile_map values (0-255) to Tileset.
pub struct TerrainLookup {
    tilesets: Vec<i16>, // 256 entries: tile_map value -> tile_set
}

impl TerrainLookup {
    /// Empty lookup (all dirt). Used as fallback.
    pub fn empty() -> Self {
        Self { tilesets: vec![4; 256] } // 4 = dirt in MM6 dtile.bin
    }

    /// Build from dtile and the per-map tile_data offsets.
    pub fn new(dtile: &Dtile, tile_data: [u16; 8]) -> Self {
        Self {
            tilesets: dtile.tileset_lookup(tile_data),
        }
    }

    /// Get the terrain tileset at a Bevy world position.
    /// The terrain grid is centered: world origin is at grid center (64, 64).
    pub fn tileset_at(&self, odm: &Odm, x: f32, z: f32) -> Option<Tileset> {
        let half = ODM_SIZE as f32 / 2.0;
        let col = (x / ODM_TILE_SCALE + half) as i32;
        let row = (z / ODM_TILE_SCALE + half) as i32;

        if col < 0 || row < 0 || col >= ODM_SIZE as i32 || row >= ODM_SIZE as i32 {
            return None;
        }

        let idx = row as usize * ODM_SIZE + col as usize;
        let tile_id = *odm.tile_map.get(idx)? as usize;
        let tile_set = *self.tilesets.get(tile_id)?;
        Tileset::from_raw(tile_set)
    }
}

/// Sample a world vertex. Coordinates outside the map extend the boundary
/// height to the horizon without moving the map's origin.
#[inline]
pub fn vertex(heights: &[u8], x: i32, z: i32) -> [f32; 3] {
    let edge = ODM_SIZE as i32 - 1;
    let sample = z.clamp(0, edge) as usize * ODM_SIZE + x.clamp(0, edge) as usize;
    let center = ODM_SIZE as f32 * 0.5;
    [
        (x as f32 - center) * ODM_TILE_SCALE,
        heights[sample] as f32 * crate::odm::ODM_HEIGHT_SCALE,
        (z as f32 - center) * ODM_TILE_SCALE,
    ]
}

/// Corner order is top left, top right, bottom left, bottom right.
/// Keep vertex and UV winding identical for either diagonal.
#[derive(Clone, Copy)]
pub enum Diagonal {
    TopLeft,
    TopRight,
}

impl Diagonal {
    pub fn shortest([tl, tr, bl, br]: [f32; 4]) -> Self {
        if (tl - br).abs() <= (tr - bl).abs() {
            Self::TopLeft
        } else {
            Self::TopRight
        }
    }
    pub fn triangles(self) -> [[usize; 3]; 2] {
        match self {
            Self::TopLeft => [[0, 2, 3], [0, 3, 1]],
            Self::TopRight => [[0, 2, 1], [1, 2, 3]],
        }
    }
}

#[test]
fn extended_grid_keeps_center_and_diagonal_winding() {
    let mut heights = vec![0; ODM_SIZE * ODM_SIZE];
    heights[0] = 2;
    assert_eq!(vertex(&heights, 64, 64), [0., 0., 0.]);
    assert_eq!(vertex(&heights, -1, 0), [-33280., 64., -32768.]);
    assert_eq!(Diagonal::shortest([0.; 4]).triangles(), [[0, 2, 3], [0, 3, 1]]);
    assert_eq!(Diagonal::shortest([1., 0., 0., 0.]).triangles(), [[0, 2, 1], [1, 2, 3]]);
}
