//! VII and VIII title art, outdoor sprite groups and placed objects.
use super::{
    Game, Installation, decode_member,
    outdoor::Outdoor,
    population::{self, Placement, Visual},
};
use crate::{Image, LodArchive, Palettes};
use byteorder::{ByteOrder, LittleEndian as Le};
use image::RgbaImage;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

/// EnglishD uses a 64-byte name field instead of the usual 16 bytes.
pub fn menu_image(archive: &LodArchive, game: Game, key: &str) -> Result<RgbaImage, Box<dyn Error>> {
    interface_image(archive, key, if game == Game::Mm8 { 48 } else { 0 })
}

/// Both games keep HUD panels and outdoor maps in the standard Icons archive.
pub fn icon_image(archive: &LodArchive, key: &str) -> Result<RgbaImage, Box<dyn Error>> {
    interface_image(archive, key, 0)
}

fn interface_image(archive: &LodArchive, key: &str, offset: usize) -> Result<RgbaImage, Box<dyn Error>> {
    let raw = archive.member(key).ok_or_else(|| format!("missing {key}"))?;
    if key.to_ascii_lowercase().ends_with(".pcx") {
        return Ok(crate::pcx::decode(&decode_member(raw)?)
            .ok_or("invalid interface PCX")?
            .into_rgba8());
    }
    Ok(Image::try_from(raw.get(offset..).ok_or("short interface image")?)?
        .to_image_buffer()?
        .into_rgba8())
}

impl Installation {
    /// One portrait image number per tick in VII/VIII's side-to-side glance.
    pub fn portrait_glance(&self) -> Result<Vec<u16>, Box<dyn Error>> {
        let archive = self.open(self.game.edition().tables)?;
        let bytes = decode_member(archive.member("dpft.bin").ok_or("missing dpft.bin")?)?;
        let mut ticks = Vec::new();
        // Continuation records carry a zero group number.
        for row in table(&bytes, 4, 10)?.as_chunks::<10>().0 {
            let group = Le::read_u16(row);
            if group == 25 || (group == 0 && !ticks.is_empty()) {
                let duration = Le::read_u16(&row[4..]);
                if duration == 0 || duration > 32 {
                    return Err("invalid glance duration".into());
                }
                ticks.extend(std::iter::repeat_n(Le::read_u16(&row[2..]), usize::from(duration)));
            } else if !ticks.is_empty() {
                break;
            }
        }
        Ok(ticks)
    }

    pub fn credits(&self) -> Result<String, Box<dyn Error>> {
        let tables = self.open(self.game.edition().tables)?;
        let text = decode_member(tables.member("credits.txt").ok_or("missing credits.txt")?)?;
        Ok(encoding_rs::WINDOWS_1252.decode(&text).0.into_owned())
    }
}

pub struct Frame {
    pub views: Vec<RgbaImage>,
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
    pub placements: Vec<Placement>,
    pub groups: HashMap<Visual, Vec<Frame>>,
    pub missing: Vec<String>,
}

fn table(bytes: &[u8], header: usize, stride: usize) -> Result<&[u8], Box<dyn Error>> {
    let count = Le::read_u32(bytes.get(..4).ok_or("missing record count")?) as usize;
    let records = bytes.get(header..).ok_or("short table header")?;
    records
        .get(..count.checked_mul(stride).ok_or("table overflow")?)
        .ok_or_else(|| "truncated table".into())
}

fn name(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes.split(|b| *b == 0).next().unwrap_or_default())
        .trim()
        .to_ascii_lowercase()
}

struct Sprites<'a> {
    archive: LodArchive,
    palettes: Palettes,
    frames: &'a [[u8; 60]],
}
impl Sprites<'_> {
    fn pixels(&self, key: &str, palette: Option<u16>) -> Option<RgbaImage> {
        let raw = self.archive.member(key)?;
        let img = match palette {
            Some(id) if id != 0 => Image::try_from_with_palette(raw, &self.palettes, id),
            _ => Image::try_from((raw, &self.palettes)),
        }
        .ok()?;
        img.to_image_buffer().ok().map(|pixels| pixels.into_rgba8())
    }

    fn animation(&self, index: usize, actor: bool, missing: &mut Vec<String>) -> Vec<Frame> {
        let mut group = Vec::new();
        for row in self.frames.iter().skip(index) {
            let base = name(&row[12..24]);
            let flags = Le::read_u32(&row[44..]);
            let mut views = Vec::new();
            if actor && flags & 16 == 0 {
                let palette = Some(Le::read_u16(&row[50..]));
                for direction in 0..5 {
                    let key = format!("{base}{direction}");
                    if let Some(image) = self.pixels(&key, palette) {
                        views.push(image);
                    } else {
                        missing.push(key);
                        break;
                    }
                }
            } else if let Some(image) = self
                .pixels(&base, None)
                .or_else(|| self.pixels(&format!("{base}0"), None))
            {
                views.push(image);
            } else {
                missing.push(base);
            }
            if !views.is_empty() {
                group.push(Frame {
                    views,
                    scale: Le::read_i32(&row[40..]) as f32 / 65536.,
                    seconds: Le::read_u16(&row[54..]).max(1) as f32 / 32.,
                    centered: flags & 32 != 0,
                    luminous: flags & 2 != 0,
                });
            }
            if flags & 1 == 0 {
                break;
            }
        }
        group
    }
}

impl Installation {
    /// Resolve each visual once, even when dozens of placements use it.
    pub fn scenery(&self, map: &Outdoor, bitmaps: &LodArchive) -> Result<Scenery, Box<dyn Error>> {
        let layout = population::layout(self.game).ok_or("VI uses its own decoration tables")?;
        let tables = self.open(self.game.edition().tables)?;
        let read = |key: &str| decode_member(tables.member(key).ok_or_else(|| format!("missing {key}"))?);
        let desc = read("ddeclist.bin")?;
        let frames = read("dsft.bin")?;
        let monsters = read("dmonlist.bin")?;
        let objects = read("dobjlist.bin")?;
        let desc = table(&desc, 4, 84)?.as_chunks::<84>().0;
        let objects = table(&objects, 4, 56)?.as_chunks::<56>().0;
        let monsters: Vec<_> = table(&monsters, 4, layout.monster_size)?
            .chunks_exact(layout.monster_size)
            .collect();
        let art = Sprites {
            archive: self.open("sprites")?,
            palettes: Palettes::from_archive(bitmaps),
            frames: table(&frames, 8, 60)?.as_chunks::<60>().0,
        };
        let mut scene = Scenery::default();
        scene.placements.extend(map.decorations.iter().map(|d| Placement {
            visual: Visual::Decoration(d.id),
            position: d.position,
            heading: 0,
            encounter: false,
        }));
        scene.placements.extend_from_slice(&map.placements);
        population::preview_encounters(map, &monsters, layout, &mut scene.placements, &mut scene.missing);
        let indices: HashMap<_, _> = art
            .frames
            .iter()
            .enumerate()
            .filter(|(_, r)| r[0] != 0)
            .map(|(i, r)| (name(&r[..12]), i))
            .collect();
        for visual in scene.placements.iter().map(|p| p.visual).collect::<HashSet<_>>() {
            let index = match visual {
                Visual::Decoration(id) => desc.get(id as usize).map(|row| {
                    if Le::read_u16(&row[74..]) & 0x22 != 0 {
                        0
                    } else {
                        Le::read_u16(&row[72..]) as usize
                    }
                }),
                Visual::Object(id) => objects.get(id as usize).map(|row| Le::read_u16(&row[40..]) as usize),
                Visual::Actor(id) => monsters.get((id as usize).wrapping_sub(1)).and_then(|row| {
                    let offset = layout.monster_size - 100;
                    indices.get(&name(&row[offset..offset + 10])).copied()
                }),
            };
            if index == Some(0) {
                continue;
            }
            let Some(index) = index.filter(|i| *i < art.frames.len()) else {
                scene.missing.push(format!("{visual:?}"));
                continue;
            };
            if let Visual::Decoration(id) = visual {
                let row = desc[id as usize];
                let first = &art.frames[index];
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
            }
            let frames = art.animation(index, matches!(visual, Visual::Actor(_)), &mut scene.missing);
            if !frames.is_empty() {
                scene.groups.insert(visual, frames);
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
        let mut totals = [0; 3];
        for file in maps.outdoor_files() {
            let map = maps.load(file).unwrap();
            let scenery = src.scenery(&map, &bitmaps).unwrap();
            assert!(scenery.missing.is_empty(), "{game:?} {file} {:?}", scenery.missing);
            let mut counts = [0; 3];
            for item in &scenery.placements {
                let category = match item.visual {
                    Visual::Decoration(_) => continue,
                    Visual::Object(_) => 1,
                    Visual::Actor(_) if item.encounter => 2,
                    Visual::Actor(_) => 0,
                };
                assert!(
                    scenery.groups.contains_key(&item.visual),
                    "{game:?} {file} {:?}",
                    item.visual
                );
                counts[category] += 1;
                totals[category] += 1;
            }
            if game == Game::Mm7 && file == "out03.odm" {
                assert_eq!(map.sky.as_deref(), Some("sky13"));
            }
            let count = map
                .decorations
                .iter()
                .filter(|d| scenery.groups.contains_key(&Visual::Decoration(d.id)))
                .count();
            if file.split('.').next() == Some(game.edition().first_map) {
                let (expected, first, pos) = if game == Game::Mm7 {
                    ([32, 9, 11], 151, [15696, 7864, 96])
                } else {
                    ([62, 35, 46], 3, [3440, 7960, 544])
                };
                assert_eq!(counts, expected);
                assert_eq!(map.placements[0].position, pos);
                assert_eq!(map.placements[0].visual, Visual::Actor(first));
                assert_eq!(scenery.groups[&Visual::Actor(first)][0].views.len(), 5);
                assert_eq!(count, if game == Game::Mm7 { 141 } else { 731 });
                assert!(scenery.lights.values().any(|s| s.animated && s.radius > 0));
                assert!(scenery.groups.values().any(|frames| frames.len() > 1));
            }
            total += count;
        }
        assert_eq!(
            totals,
            if game == Game::Mm7 {
                [414, 484, 621]
            } else {
                [358, 441, 932]
            }
        );
        assert_eq!(total, if game == Game::Mm7 { 4586 } else { 7160 });
    }
}
