//! VII and VIII title art and outdoor decoration records.
use super::{Game, Installation, decode_member, outdoor::Decoration};
use crate::{Image, LodArchive, Palettes};
use byteorder::{ByteOrder, LittleEndian as Le};
use image::RgbaImage;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

/// EnglishD uses a 64-byte name field instead of the usual 16 bytes.
pub fn menu_image(archive: &LodArchive, game: Game, key: &str) -> Result<RgbaImage, Box<dyn Error>> {
    let raw = archive.member(key).ok_or_else(|| format!("missing {key}"))?;
    if key.to_ascii_lowercase().ends_with(".pcx") {
        return Ok(crate::pcx::decode(&decode_member(raw)?)
            .ok_or("invalid menu PCX")?
            .into_rgba8());
    }
    let offset = if game == Game::Mm8 { 48 } else { 0 };
    Ok(Image::try_from(raw.get(offset..).ok_or("short button")?)?
        .to_image_buffer()?
        .into_rgba8())
}

impl Installation {
    pub fn credits(&self) -> Result<String, Box<dyn Error>> {
        let tables = self.open(self.game.edition().tables)?;
        let text = decode_member(tables.member("credits.txt").ok_or("missing credits.txt")?)?;
        Ok(encoding_rs::WINDOWS_1252.decode(&text).0.into_owned())
    }
}

pub struct Frame {
    pub pixels: RgbaImage,
    pub scale: f32,
    pub seconds: f32,
    pub centered: bool,
    pub luminous: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct LightSource {
    pub radius: u16,
    pub height: u16,
    pub rgb: [u8; 3],
    pub animated: bool,
}

#[derive(Default)]
pub struct Scenery {
    pub lights: HashMap<u16, LightSource>,
    pub groups: HashMap<u16, Vec<Frame>>,
    pub missing: Vec<String>,
}

fn table(bytes: &[u8], header: usize, stride: usize) -> Result<&[u8], Box<dyn Error>> {
    let count = Le::read_u32(bytes.get(..4).ok_or("missing record count")?) as usize;
    let records = bytes.get(header..).ok_or("short table header")?;
    records
        .get(..count.checked_mul(stride).ok_or("table overflow")?)
        .ok_or_else(|| "truncated table".into())
}

impl Installation {
    /// Resolve only the decorations referenced by this map. The numeric
    /// decoration ID points directly at an 84-byte description, whose SFT
    /// index points at the first 60-byte frame of a contiguous animation.
    pub fn scenery(&self, items: &[Decoration], bitmaps: &LodArchive) -> Result<Scenery, Box<dyn Error>> {
        if self.game == Game::Mm6 {
            return Err("VI uses its own decoration tables".into());
        }
        let tables = self.open(self.game.edition().tables)?;
        let desc = decode_member(tables.member("ddeclist.bin").ok_or("missing ddeclist.bin")?)?;
        let frames = decode_member(tables.member("dsft.bin").ok_or("missing dsft.bin")?)?;
        let desc = table(&desc, 4, 84)?.as_chunks::<84>().0;
        let frames = table(&frames, 8, 60)?.as_chunks::<60>().0;
        let palettes = Palettes::from_archive(bitmaps);
        let sprites = self.open("sprites")?;
        let mut scene = Scenery::default();
        for id in items.iter().map(|d| d.id).collect::<HashSet<_>>() {
            let Some(row) = desc.get(id as usize) else {
                scene.missing.push(format!("decoration {id}"));
                continue;
            };
            let index = Le::read_u16(&row[72..]) as usize;
            if index == 0 || Le::read_u16(&row[74..]) & 0x22 != 0 {
                continue;
            }
            let Some(first) = frames.get(index) else {
                scene.missing.push(format!("frame {index}"));
                continue;
            };
            // Both the description and the sprite can supply a light.
            let radius = Le::read_u16(&row[70..]).max(Le::read_u16(&first[48..]));
            if radius > 0 {
                scene.lights.insert(
                    id,
                    LightSource {
                        radius,
                        height: Le::read_u16(&row[66..]),
                        rgb: [row[80], row[81], row[82]],
                        animated: first[44] & 1 != 0,
                    },
                );
            }
            let mut group = Vec::new();
            for frame in frames.iter().skip(index) {
                let name = String::from_utf8_lossy(frame[12..24].split(|b| *b == 0).next().unwrap_or_default())
                    .to_ascii_lowercase();
                let flags = Le::read_u32(&frame[44..]);
                let scale = Le::read_i32(&frame[40..]) as f32 / 65536.;
                let sprite = sprites.member(&name).or_else(|| sprites.member(&format!("{name}0")));
                let pixels = sprite
                    .and_then(|data| Image::try_from((data, &palettes)).ok())
                    .and_then(|image| image.to_image_buffer().ok());
                if let Some(image) = pixels {
                    group.push(Frame {
                        pixels: image.into_rgba8(),
                        scale,
                        seconds: Le::read_u16(&frame[54..]).max(1) as f32 / 32.,
                        centered: flags & 32 != 0,
                        luminous: flags & 2 != 0,
                    });
                } else {
                    scene.missing.push(name);
                }
                if flags & 1 == 0 {
                    break;
                }
            }
            if !group.is_empty() {
                scene.groups.insert(id, group);
            }
        }
        Ok(scene)
    }
}

#[test]
fn installed_title_and_decoration_frames() {
    for game in [Game::Mm7, Game::Mm8] {
        let root = game.root();
        if !root.is_dir() {
            continue;
        }
        let src = Installation::locate(game, &root).unwrap();
        assert!(src.credits().unwrap().contains("Van Caneghem"));
        let maps = src.maps().unwrap();
        let bitmaps = src.open("bitmaps").unwrap();
        let mut total = 0;
        for file in maps.outdoor_files() {
            let map = maps.load(file).unwrap();
            let scenery = src.scenery(&map.decorations, &bitmaps).unwrap();
            assert!(scenery.missing.is_empty(), "{game:?} {file} {:?}", scenery.missing);
            let count = map
                .decorations
                .iter()
                .filter(|d| scenery.groups.contains_key(&d.id))
                .count();
            if file.split('.').next() == Some(game.edition().first_map) {
                assert_eq!(count, if game == Game::Mm7 { 141 } else { 731 });
                assert!(scenery.lights.values().any(|s| s.animated && s.radius > 0));
                assert!(scenery.groups.values().any(|frames| frames.len() > 1));
            }
            total += count;
        }
        assert_eq!(total, if game == Game::Mm7 { 4586 } else { 7160 });
    }
}
