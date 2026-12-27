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

/// Original Z-up map position and heading in 2048 units per turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartyStart {
    pub position: [i32; 3],
    pub direction: i32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Decoration {
    pub id: u16,
    pub position: [i32; 3],
}

pub struct Outdoor {
    pub sky: Option<String>,
    pub placements: Vec<super::population::Placement>,
    pub spawns: Vec<super::population::Spawn>,
    pub encounters: Option<[String; 3]>,
    pub decorations: Vec<Decoration>,
    pub party_start: Option<PartyStart>,
    pub deep_water: Vec<bool>,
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
    pub fn display_name<'a>(&'a self, file: &'a str) -> &'a str {
        self.tables
            .names
            .get(&file.to_ascii_lowercase())
            .map_or(file, String::as_str)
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
        let name = self.display_name(&file).to_owned();
        let data = decode_member(raw)?;
        let mut cursor = Cursor::new(data.as_ref());
        let geometry = read_geometry(&mut cursor, self.game)?;
        let (party_start, decorations) = read_decorations(&data[cursor.position() as usize..], self.game)?;
        let mut water = [false; 256];
        // Four banks of terrain textures follow the 90 fixed tiles.
        let mut textures = Vec::with_capacity(256);
        for (id, deep) in water.iter_mut().enumerate() {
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
            *deep = tile.is_water() && !tile.is_water_transition();
            textures.push(tile.name().ok_or("invalid terrain texture name")?);
        }
        let mut placements = Vec::new();
        let mut spawns = Vec::new();
        let mut sky = None;
        if let Some(layout) = super::population::layout(self.game) {
            let tail = &data[cursor.position() as usize..];
            // Use the raw count, including invisible markers omitted above.
            let count = Le::read_u32(tail) as usize;
            spawns = super::population::spawns(&tail[4 + count * 64..])?;
            if let Some(raw) = self.games.member(&file.replace(".odm", ".ddm")) {
                let faces = geometry.models.iter().map(|m| m.faces.len()).sum();
                placements = super::population::fixed(layout, &decode_member(raw)?, faces, count)?;
            }
            let name = String::from_utf8_lossy(data[96..128].split(|b| *b == 0).next().unwrap_or_default())
                .to_ascii_lowercase();
            if name.starts_with("sky") {
                sky = Some(name);
            }
        }
        Ok(Outdoor {
            placements,
            spawns,
            sky,
            encounters: self.tables.encounters.get(&file).cloned(),
            party_start,
            decorations,
            deep_water: geometry.tiles.iter().map(|&id| water[id as usize]).collect(),
            name,
            file,
            heights: geometry.heights.to_vec(),
            tiles: geometry.tiles.to_vec(),
            textures,
            models: geometry.models,
        })
    }
}

/// Decorations follow the models. VII/VIII extend each VI record by four
/// bytes. Names are a separate parallel array, not inline with the records.
fn read_decorations(bytes: &[u8], game: Game) -> Result<(Option<PartyStart>, Vec<Decoration>), Box<dyn Error>> {
    let stride = match game {
        Game::Mm6 => 28,
        Game::Mm7 | Game::Mm8 => 32,
    };
    let count = Le::read_u32(bytes.get(..4).ok_or("missing decoration count")?) as usize;
    let bytes = &bytes[4..];
    if count > bytes.len() / (stride + 32) {
        return Err("truncated outdoor decorations".into());
    }
    let (records, names) = bytes.split_at(count * stride);
    let mut start = None;
    let mut decorations = Vec::new();
    for (record, name) in records.chunks_exact(stride).zip(names.as_chunks::<32>().0) {
        let position = [4, 8, 12].map(|i| Le::read_i32(&record[i..]));
        if name
            .split(|&b| b == 0)
            .next()
            .unwrap_or_default()
            .eq_ignore_ascii_case(b"party start")
        {
            start.get_or_insert(PartyStart {
                position,
                direction: Le::read_i32(&record[16..]),
            });
        } else if Le::read_u16(&record[2..]) & 0x20 == 0 {
            decorations.push(Decoration {
                id: Le::read_u16(record),
                position,
            });
        }
    }
    Ok((start, decorations))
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
    fn decoration_names_must_fit_the_member() {
        assert!(read_decorations(&u32::MAX.to_le_bytes(), Game::Mm7).is_err());
        assert_eq!(read_decorations(&[0; 4], Game::Mm8).unwrap(), (None, vec![]));
        assert!(read_decorations(&[1, 0, 0, 0, 0], Game::Mm8).is_err());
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
            let expected = match game {
                Game::Mm6 => None,
                Game::Mm7 => Some(([12552, 800, 193], 512)),
                Game::Mm8 => Some(([3560, 7696, 544], 0)),
            };
            if let Some((position, direction)) = expected {
                assert_eq!(start.party_start, Some(PartyStart { position, direction }));
            }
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
    fill_water_mask(tile, water);
}

/// Preserve a mask only for tiles with a keyed shoreline. The filled bitmap
/// remains usable as a static fallback when the animation is unavailable.
pub fn fill_water_mask(tile: &mut image::RgbaImage, water: &image::RgbaImage) -> Option<image::GrayImage> {
    let size = tile.dimensions();
    let mut mask = None;
    let (w, h) = water.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    for (x, y, pixel) in tile.enumerate_pixels_mut() {
        if pixel[0] > 230 && pixel[1] < 26 && pixel[2] > 230 {
            *pixel = *water.get_pixel(x % w, y % h);
            mask.get_or_insert_with(|| image::GrayImage::new(size.0, size.1))
                .put_pixel(x, y, image::Luma([255]));
        }
    }
    mask
}

#[test]
fn shoreline_uses_native_water_only_for_keyed_pixels() {
    let mut tile = image::RgbaImage::from_raw(2, 1, vec![255, 0, 255, 255, 36, 64, 88, 255]).unwrap();
    let water = image::RgbaImage::from_pixel(1, 1, image::Rgba([1, 2, 3, 255]));
    assert_eq!(fill_water_mask(&mut tile, &water).unwrap().as_raw(), &[255, 0]);
    assert!(fill_water_mask(&mut tile, &water).is_none());
    assert_eq!(tile.as_raw(), &[1, 2, 3, 255, 36, 64, 88, 255]);
}
