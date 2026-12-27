//! Read-only outdoor geometry shared by the installation inspector and map viewer.
use super::{Game, Installation, decode_member};
use crate::{
    LodArchive,
    bsp_model::{BSPModel, read_bsp_models},
    dtile::Dtile,
    odm::ODM_AREA,
};
use byteorder::{ByteOrder, LittleEndian as Le};
use std::{error::Error, io::Cursor};

pub struct Outdoor {
    pub name: String,
    pub file: String,
    pub heights: Vec<u8>,
    pub tiles: Vec<u8>,
    pub textures: Vec<String>,
    pub models: Vec<BSPModel>,
}

pub struct MapCatalog {
    game: Game,
    games: LodArchive,
    stats: String,
    tiles: Dtile,
}

impl Installation {
    pub fn maps(&self) -> Result<MapCatalog, Box<dyn Error>> {
        let tables = self.open(self.game.edition().tables)?;
        let stats = decode_member(tables.member("mapstats.txt").ok_or("missing mapstats.txt")?)?;
        let stats = encoding_rs::WINDOWS_1252.decode(&stats).0.into_owned();
        let data = decode_member(tables.member("dtile.bin").ok_or("missing dtile.bin")?)?;
        if data.len() < 4 || Le::read_u32(&data) as usize > (data.len() - 4) / 26 {
            return Err("invalid tile table".into());
        }
        Ok(MapCatalog {
            game: self.game,
            games: self.open("games")?,
            stats,
            tiles: Dtile::parse(&data)?,
        })
    }
}

impl MapCatalog {
    pub fn outdoor_files(&self) -> impl Iterator<Item = &str> {
        self.games.members().map(|(e, _)| e.name.as_str()).filter(|n| {
            n.rsplit_once('.')
                .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("odm"))
        })
    }
    pub fn load(&self, map: &str) -> Result<Outdoor, Box<dyn Error>> {
        let file = if map.contains('.') {
            map.to_ascii_lowercase()
        } else {
            format!("{}.odm", map.to_ascii_lowercase())
        };
        let raw = self
            .games
            .member(&file)
            .filter(|_| file.ends_with(".odm"))
            .ok_or_else(|| {
                format!(
                    "No outdoor map {file}. Available maps: {}",
                    self.outdoor_files().collect::<Vec<_>>().join(", ")
                )
            })?;
        let name = self
            .stats
            .lines()
            .find_map(|line| {
                let mut fields = line.split('\t').skip(1);
                let name = fields.next()?;
                fields
                    .next()?
                    .trim()
                    .eq_ignore_ascii_case(&file)
                    .then(|| name.trim().to_owned())
            })
            .unwrap_or_else(|| file.clone());
        let data = decode_member(raw)?;
        let edition = self.game.edition();
        let start = edition.terrain_offset;
        let mut offset = start + 3 * ODM_AREA;
        if data.len() < offset + 4 {
            return Err("truncated outdoor terrain".into());
        }
        let heights = data[start..start + ODM_AREA].to_vec();
        let tiles = data[start + ODM_AREA..start + 2 * ODM_AREA].to_vec();
        // Four banks of terrain textures follow the 90 fixed tiles.
        let mut textures = Vec::with_capacity(256);
        for id in 0..256 {
            let index = match id {
                0..90 => id,
                _ => {
                    let bank = ((id - 90) / 36).min(3);
                    let base = Le::read_u16(&data[162 + bank * 4..]) as usize;
                    base + id - 90 - bank * 36
                }
            };
            let tile = self.tiles.tiles.get(index).ok_or("invalid terrain texture index")?;
            textures.push(tile.name().ok_or("invalid terrain texture name")?);
        }
        if edition.normals {
            // Two triangles per cell, each with a float distance and a u16 normal index.
            let normals = Le::read_u32(&data[offset..]) as usize;
            if normals > data.len() / 12 {
                return Err("invalid outdoor normal count".into());
            }
            offset += 4 + ODM_AREA * 2 * 6 + normals * 12;
        }
        let count = Le::read_u32(data.get(offset..offset + 4).ok_or("missing outdoor models")?) as usize;
        let models = read_bsp_models(&mut Cursor::new(&data[offset + 4..]), count)?;
        Ok(Outdoor {
            name,
            file,
            heights,
            tiles,
            textures,
            models,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_campaigns_load_independently() {
        for (game, title, count) in [
            (Game::Mm6, "New Sorpigal", None),
            (Game::Mm7, "Emerald Island", Some(98)),
            (Game::Mm8, "Dagger Wound Island", Some(128)),
        ] {
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            let maps = Installation::locate(game, &root).unwrap().maps().unwrap();
            let start = maps.load(game.edition().first_map).unwrap();
            assert_eq!(start.name, title);
            if let Some(n) = count {
                assert_eq!(start.models.len(), n);
            }
            assert!(maps.load("unknown.blv").is_err());
            for file in maps.outdoor_files() {
                let m = maps.load(file).unwrap_or_else(|e| panic!("{game:?} {file}: {e}"));
                assert_eq!(m.heights.len(), ODM_AREA);
                assert_eq!(m.tiles.len(), ODM_AREA);
            }
        }
    }
}

/// MM7/8 shoreline tiles key water with magenta. Resolve before generating filtered levels.
pub fn fill_water(tile: &mut image::RgbaImage, water: &image::RgbaImage) {
    let (w, h) = water.dimensions();
    if w == 0 || h == 0 {
        return;
    }
    for (x, y, pixel) in tile.enumerate_pixels_mut() {
        if pixel[0] > 230 && pixel[1] < 26 && pixel[2] > 230 {
            *pixel = *water.get_pixel(x % w, y % h);
        }
    }
}

#[test]
fn shoreline_uses_native_water_only_for_keyed_pixels() {
    let mut tile = image::RgbaImage::from_raw(2, 1, vec![255, 0, 255, 255, 36, 64, 88, 255]).unwrap();
    let water = image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]));
    fill_water(&mut tile, &water);
    assert_eq!(tile.as_raw(), &[1, 2, 3, 255, 36, 64, 88, 255]);
}
