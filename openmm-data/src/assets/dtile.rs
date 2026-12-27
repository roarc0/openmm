use serde::{Deserialize, Serialize};

use crate::LodSerialise;
use crate::{
    Assets, assets::enums::TileFlags, assets::image::get_atlas, assets::lod_data::LodData, utils::try_read_name,
};

/// Terrain tileset types from MM6 dtile.bin.
/// Raw tile_set values: 0=grass, 1=snow, 2=sand, 3=volcanic, 4=dirt,
/// 5=water, 6=cracked swamp, 7=swamp, 8+=roads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tileset {
    Grass,
    Snow,
    Desert,
    Volcanic,
    Dirt,
    Water,
    CrackedSwamp,
    Swamp,
    Road,
}

impl std::fmt::Display for Tileset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tileset::Grass => write!(f, "GRASS"),
            Tileset::Snow => write!(f, "SNOW"),
            Tileset::Desert => write!(f, "DESERT"),
            Tileset::Volcanic => write!(f, "VOLCANIC"),
            Tileset::Dirt => write!(f, "DIRT"),
            Tileset::Water => write!(f, "WATER"),
            Tileset::CrackedSwamp => write!(f, "CRACKED"),
            Tileset::Swamp => write!(f, "SWAMP"),
            Tileset::Road => write!(f, "ROAD"),
        }
    }
}

impl Tileset {
    /// Convert raw tile_set value from dtile.bin to Tileset enum.
    /// MM6 dtile.bin uses: 0=grass, 1=snow, 2=sand, 3=volcanic, 4=dirt, 5=water, 6=cracked, 7=swamp, 8+=roads.
    pub fn from_raw(v: i16) -> Option<Self> {
        match v {
            0 => Some(Self::Grass),
            1 => Some(Self::Snow),
            2 => Some(Self::Desert),
            3 => Some(Self::Volcanic), // voltyl
            4 => Some(Self::Dirt),
            5 => Some(Self::Water),
            6 => Some(Self::CrackedSwamp), // crktyl
            7 => Some(Self::Swamp),        // swmtyl
            8..=255 => Some(Self::Road),
            _ => None,
        }
    }
}
use byteorder::{LittleEndian, ReadBytesExt};
use image::DynamicImage;
use std::{
    error::Error,
    io::{Cursor, Read},
};

#[derive(Debug, Serialize, Deserialize)]
pub struct Dtile {
    pub tiles: Vec<Tile>,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tile {
    pub name: [u8; 16],
    pub id: i16,
    pub bitmap: i16,
    pub tile_set: i16,
    pub section: i16,
    pub attributes: TileFlags,
}

#[allow(dead_code)]
impl Tile {
    pub fn is_burn(&self) -> bool {
        self.attributes.contains(TileFlags::BURN)
    }

    pub fn is_water(&self) -> bool {
        self.attributes.contains(TileFlags::WATER)
    }

    pub fn is_block(&self) -> bool {
        self.attributes.contains(TileFlags::BLOCK)
    }

    pub fn is_repulse(&self) -> bool {
        self.attributes.contains(TileFlags::REPULSE)
    }

    pub fn is_flat(&self) -> bool {
        self.attributes.contains(TileFlags::FLAT)
    }

    pub fn is_wave(&self) -> bool {
        self.attributes.contains(TileFlags::WAVY)
    }

    pub fn is_no_draw(&self) -> bool {
        self.attributes.contains(TileFlags::DONT_DRAW)
    }

    pub fn is_water_transition(&self) -> bool {
        self.attributes.contains(TileFlags::SHORE)
    }

    pub fn is_transition(&self) -> bool {
        self.attributes.contains(TileFlags::TRANSITION)
    }

    pub fn is_scroll_down(&self) -> bool {
        self.attributes.contains(TileFlags::SCROLL_DOWN)
    }

    pub fn is_scroll_up(&self) -> bool {
        self.attributes.contains(TileFlags::SCROLL_UP)
    }

    pub fn is_scroll_left(&self) -> bool {
        self.attributes.contains(TileFlags::SCROLL_LEFT)
    }

    pub fn is_scroll_right(&self) -> bool {
        self.attributes.contains(TileFlags::SCROLL_RIGHT)
    }

    pub fn name(&self) -> Option<String> {
        try_read_name(&self.name).map(|v| if v.is_empty() { "pending".into() } else { v })
    }
}

impl Dtile {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let raw = assets.get_bytes("icons/dtile.bin")?;
        Self::try_from(raw.as_slice())
    }

    pub fn parse(data: &[u8]) -> Result<Self, Box<dyn Error>> {
        let mut cursor = Cursor::new(data);
        let tile_count = cursor.read_u32::<LittleEndian>()?;
        // Each record has a 16-byte name and five 16-bit fields.
        if tile_count as usize > (data.len() - 4) / 26 {
            return Err("invalid tile table".into());
        }
        let mut tiles = Vec::with_capacity(tile_count as usize);
        for _ in 0..tile_count {
            let mut name = [0u8; 16];
            cursor.read_exact(&mut name)?;
            let id = cursor.read_i16::<LittleEndian>()?;
            let bitmap = cursor.read_i16::<LittleEndian>()?;
            let tile_set = cursor.read_i16::<LittleEndian>()?;
            let section = cursor.read_i16::<LittleEndian>()?;
            let attributes = TileFlags::from_bits_truncate(cursor.read_u16::<LittleEndian>()?);
            tiles.push(Tile {
                name,
                id,
                bitmap,
                tile_set,
                section,
                attributes,
            });
        }

        Ok(Self { tiles })
    }

    /// Get the tile_set value for a raw tile_map index (0-255).
    /// Requires the per-map `tile_data` offsets to remap indices correctly.
    /// Returns the tileset enum: 0=invalid, 1=grass, 2=snow, 3=desert, 4=dirt, 5=water, 6=badlands, 7=swamp, 8=road
    pub fn tile_set(&self, tile_index: u8) -> i16 {
        self.tiles.get(tile_index as usize).map(|t| t.tile_set).unwrap_or(0)
    }

    /// Get name and tile_set for a dtile entry (for debugging).
    pub fn tile_info(&self, index: usize) -> (String, i16) {
        self.tiles
            .get(index)
            .map(|t| (t.name().unwrap_or("?".into()), t.tile_set))
            .unwrap_or(("OOB".into(), -1))
    }

    /// Build a tileset lookup table for tile_map values 0-255 using the per-map tile_data offsets.
    /// This applies the same remapping as `table()` to resolve the actual dtile entry.
    pub fn tileset_lookup(&self, tile_data: [u16; 8]) -> Vec<i16> {
        (0..=255u16)
            .map(|i| {
                let index = if (90..125).contains(&i) {
                    i - 90 + tile_data[1] // primary terrain
                } else if (126..161).contains(&i) {
                    i // water (no remap)
                } else if (162..197).contains(&i) {
                    i - 162 + tile_data[5] // secondary terrain
                } else if i >= 198 {
                    i - 198 + tile_data[7] // roads
                } else {
                    i // dirt/base
                };
                self.tiles.get(index as usize).map(|t| t.tile_set).unwrap_or(0)
            })
            .collect()
    }

    /// Check if a tile index is pure water (blocks movement).
    /// Returns false for water transition tiles (shore) which are passable.
    pub fn is_deep_water_tile(&self, tile_index: u8) -> bool {
        if let Some(tile) = self.tiles.get(tile_index as usize) {
            tile.is_water() && !tile.is_water_transition()
        } else {
            false
        }
    }

    /// Check if a tile index has any water (deep or transition).
    pub fn is_any_water_tile(&self, tile_index: u8) -> bool {
        if let Some(tile) = self.tiles.get(tile_index as usize) {
            tile.is_water()
        } else {
            false
        }
    }

    pub fn table(&self, tile_data: [u16; 8]) -> Option<TileTable> {
        let mut names_table: Vec<String> = Vec::with_capacity(256);
        for i in 0_u16..=255_u16 {
            let index = if (90..125).contains(&i) {
                i - 90 + tile_data[1] // primary
            } else if (126..161).contains(&i) {
                i
                //i - 126 + tile_data[3] // water
            } else if (162..197).contains(&i) {
                i - 162 + tile_data[5] // secondary
            } else if i >= 198 {
                i - 198 + tile_data[7] // roads
            } else {
                i // dirt
            };

            let tile = self.tiles.get(index as usize)?;
            names_table.push(tile.name().unwrap_or("pending".into()));
        }

        Some(TileTable::new(names_table.try_into().unwrap()))
    }
}

impl TryFrom<&[u8]> for Dtile {
    type Error = Box<dyn Error>;

    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let data = LodData::try_from(data)?;
        Self::parse(&data.data)
    }
}

impl LodSerialise for Dtile {
    fn to_bytes(&self) -> Vec<u8> {
        use byteorder::{LittleEndian, WriteBytesExt};
        let mut buf: Vec<u8> = Vec::with_capacity(4 + self.tiles.len() * 26);
        buf.write_u32::<LittleEndian>(self.tiles.len() as u32).unwrap();
        for t in &self.tiles {
            buf.extend_from_slice(&t.name);
            buf.write_i16::<LittleEndian>(t.id).unwrap();
            buf.write_i16::<LittleEndian>(t.bitmap).unwrap();
            buf.write_i16::<LittleEndian>(t.tile_set).unwrap();
            buf.write_i16::<LittleEndian>(t.section).unwrap();
            buf.write_u16::<LittleEndian>(t.attributes.bits()).unwrap();
        }
        buf
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TileTable {
    size: (u8, u8),
    names_table: Vec<String>,
    names_set: Vec<String>,
    coordinates_table: Vec<(u8, u8)>,
}

impl TileTable {
    pub fn new(names_table: [String; 256]) -> Self {
        let names_set = Self::names_set(&names_table);
        let mut t = TileTable {
            size: Self::matrix_dimensions(names_set.len() as u8, 10),
            names_set,
            names_table: names_table.to_vec(),
            coordinates_table: vec![(0, 0); 256],
        };
        t.generate_coordinates_table();
        t
    }

    fn matrix_dimensions(total_elements: u8, row_size: u8) -> (u8, u8) {
        let num_rows = (total_elements as f32 / row_size as f32).ceil() as u8;
        let num_cols = if total_elements < row_size {
            total_elements
        } else {
            row_size
        };
        (num_cols, num_rows)
    }

    pub fn size(&self) -> (u8, u8) {
        self.size
    }

    fn index_to_coordinate(&self, i: u8) -> (u8, u8) {
        (i.rem_euclid(self.size.0), i.div_euclid(self.size.0))
    }

    pub fn name(&self, tile_index: u8) -> &str {
        self.names_table[tile_index as usize].as_str()
    }

    pub fn coordinate(&self, tile_index: u8) -> (u8, u8) {
        self.coordinates_table[tile_index as usize]
    }

    /// Use the map's primary terrain, with bare dirt under grassy shores.
    /// The atlas is deduplicated and sorted, so tile IDs aren't layer IDs.
    pub fn water_bed_layer(&self, primary: u16) -> u32 {
        let tile = match Tileset::from_raw(primary as i16) {
            Some(Tileset::Grass | Tileset::Water | Tileset::Road) | None => 1,
            _ => 90,
        };
        let (x, y) = self.coordinate(tile);
        u32::from(y) * u32::from(self.size.0) + u32::from(x)
    }

    fn generate_coordinates_table(&mut self) {
        let set: Vec<(usize, &String)> = self.names_set.iter().enumerate().collect();
        for i in 0..=255 {
            self.coordinates_table[i] = self.index_to_coordinate(
                set.iter()
                    .find_map(|v| if *v.1 == self.names_table[i] { Some(v.0) } else { None })
                    .unwrap_or(set.len() - 1) as u8,
            );
        }
    }

    fn names_set(name_table: &[String; 256]) -> Vec<String> {
        let mut set: Vec<String> = name_table.iter().filter(|&d| !d.starts_with("drr")).cloned().collect();
        set.sort_by(|a, b| {
            if a == "pending" {
                std::cmp::Ordering::Greater
            } else if b == "pending" {
                std::cmp::Ordering::Less
            } else {
                a.cmp(b)
            }
        });
        set.dedup();
        set
    }

    pub fn atlas_image(&self, assets: &Assets) -> Result<DynamicImage, Box<dyn Error>> {
        let ts: Vec<&str> = self.names_set.iter().map(|s| s.as_str()).collect();
        get_atlas(assets, ts.as_slice(), self.size.0 as usize)
    }
}

#[cfg(test)]
#[path = "dtile_tests.rs"]
mod tests;
