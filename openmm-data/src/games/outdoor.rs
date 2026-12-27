//! Outdoor geometry for gameplay, map previews and the installation inspector.
use super::{Game, Installation, decode_member};
use crate::{
    LodArchive,
    bsp_model::{BSPModel, read_bsp_models},
    games::tables::WorldTables,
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
    tables: WorldTables,
}

impl Installation {
    pub fn maps(&self) -> Result<MapCatalog, Box<dyn Error>> {
        let tables = WorldTables::load(self)?;
        Ok(MapCatalog {
            game: self.game,
            games: self.open("games")?,
            tables,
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
        let name = self.tables.names.get(&file).cloned().unwrap_or_else(|| file.clone());
        let data = decode_member(raw)?;
        let geometry = read_geometry(&mut Cursor::new(data.as_ref()), self.game)?;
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
            let tile = self
                .tables
                .tiles
                .tiles
                .get(index)
                .ok_or("invalid terrain texture index")?;
            textures.push(tile.name().ok_or("invalid terrain texture name")?);
        }
        Ok(Outdoor {
            name,
            file,
            heights: geometry.heights.to_vec(),
            tiles: geometry.tiles.to_vec(),
            textures,
            models: geometry.models,
        })
    }
}

/// The three grids borrow the original member. Leave the cursor immediately
/// after BSP data so the gameplay loader can continue with its own records.
pub(crate) struct Geometry<'a> {
    pub heights: &'a [u8; ODM_AREA],
    pub tiles: &'a [u8; ODM_AREA],
    pub attributes: &'a [u8; ODM_AREA],
    pub models: Vec<BSPModel>,
}

pub(crate) fn read_geometry<'a>(cursor: &mut Cursor<&'a [u8]>, game: Game) -> Result<Geometry<'a>, Box<dyn Error>> {
    let data = *cursor.get_ref();
    let edition = game.edition();
    let start = edition.terrain_offset;
    let mut offset = start + 3 * ODM_AREA;
    let grids = data.get(start..offset).ok_or("truncated outdoor terrain")?;
    let (heights, rest) = grids.split_at(ODM_AREA);
    let (tiles, attributes) = rest.split_at(ODM_AREA);
    if edition.normals {
        // VII and VIII store a distance and normal index for each triangle.
        let normals = Le::read_u32(data.get(offset..offset + 4).ok_or("missing outdoor normal count")?) as usize;
        if normals > data.len() / 12 {
            return Err("invalid outdoor normal count".into());
        }
        offset += 4 + ODM_AREA * 2 * 6 + normals * 12;
    }
    let count = Le::read_u32(data.get(offset..offset + 4).ok_or("missing outdoor models")?) as usize;
    cursor.set_position((offset + 4) as u64);
    Ok(Geometry {
        heights: heights.try_into()?,
        tiles: tiles.try_into()?,
        attributes: attributes.try_into()?,
        models: read_bsp_models(cursor, count)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_leaves_campaign_records_after_the_models() {
        for game in [Game::Mm6, Game::Mm7, Game::Mm8] {
            let start = match game {
                Game::Mm8 => 180,
                _ => 176,
            };
            let tail = start + 3 * ODM_AREA + if game == Game::Mm6 { 0 } else { 4 + 12 * ODM_AREA + 12 };
            let mut data = vec![0; tail + 5];
            data[start] = 9;
            data[start + ODM_AREA] = 10;
            data[start + 2 * ODM_AREA] = 11;
            if game != Game::Mm6 {
                data[start + 3 * ODM_AREA] = 1;
            }
            data[tail + 4] = 42;
            let mut cursor = Cursor::new(data.as_slice());
            let g = read_geometry(&mut cursor, game).unwrap();
            assert_eq!((g.heights[0], g.tiles[0], g.attributes[0]), (9, 10, 11));
            assert_eq!(&data[cursor.position() as usize..], &[42]);
            assert!(read_geometry(&mut Cursor::new(&data[..tail + 3]), game).is_err());
        }
    }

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
