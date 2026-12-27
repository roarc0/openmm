//! Game identity is independent of the LOD header version.
use crate::{LodArchive, find_path_case_insensitive};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

pub mod equipment;
pub mod mm6;
mod mm7;
pub mod mm8;
pub mod outdoor;
pub mod population;
mod tables;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Game {
    #[default]
    Mm6,
    Mm7,
    Mm8,
}

impl std::str::FromStr for Game {
    type Err = &'static str;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "6" | "mm6" => Ok(Self::Mm6),
            "7" | "mm7" => Ok(Self::Mm7),
            "8" | "mm8" => Ok(Self::Mm8),
            _ => Err("choose 6, 7 or 8"),
        }
    }
}

pub struct Edition {
    pub folder: &'static str,
    pub title: &'static str,
    pub first_map: &'static str,
    pub tables: &'static str,
    pub terrain_offset: usize,
    pub normals: bool,
}

impl Game {
    pub fn edition(self) -> &'static Edition {
        match self {
            Self::Mm6 => &mm6::EDITION,
            Self::Mm7 => &mm7::EDITION,
            Self::Mm8 => &mm8::EDITION,
        }
    }

    pub fn env_var(self) -> String {
        format!("OPENMM_PATH_{}", self.edition().folder.to_ascii_uppercase())
    }

    pub fn root(self) -> PathBuf {
        std::env::var_os(self.env_var())
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new("data").join(self.edition().folder))
    }
}

pub struct Installation {
    pub game: Game,
    pub directory: PathBuf,
    archives: BTreeMap<String, PathBuf>,
}

impl Installation {
    pub fn locate(game: Game, root: &Path) -> Result<Self, Box<dyn Error>> {
        let directory = find_path_case_insensitive(root, "data")
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| root.to_owned());
        let mut archives = BTreeMap::new();
        for entry in fs::read_dir(&directory).map_err(|e| {
            format!(
                "{}: {e}. Set {} to the installed game directory",
                directory.display(),
                game.env_var()
            )
        })? {
            let path = entry?.path();
            if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lod")) || !path.is_file() {
                continue;
            }
            let key = path
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or("invalid archive filename")?
                .to_ascii_lowercase();
            if archives.insert(key.clone(), path).is_some() {
                return Err(format!("ambiguous archive {key}").into());
            }
        }
        if !archives.contains_key("games") {
            return Err(format!("No games.lod in {}", directory.display()).into());
        }
        Ok(Self {
            game,
            directory,
            archives,
        })
    }

    pub fn archives(&self) -> impl Iterator<Item = &str> {
        self.archives.keys().map(String::as_str)
    }
    pub fn open(&self, key: &str) -> Result<LodArchive, Box<dyn Error>> {
        let file = self
            .archives
            .get(&key.to_ascii_lowercase())
            .ok_or_else(|| format!("Missing {key}.lod in {}", self.directory.display()))?;
        LodArchive::open(file).map_err(|e| format!("{}: {e}", file.display()).into())
    }
}

/// Decode map and table wrappers only. Texture and sprite codecs own their headers.
pub fn decode_member(raw: &[u8]) -> Result<std::borrow::Cow<'_, [u8]>, Box<dyn Error>> {
    use byteorder::{ByteOrder, LittleEndian as Le};
    let (header, sizes) = if raw.get(..8) == Some(b"Ag\x01\0mvii") {
        (16, (8, 12))
    } else if raw.len() >= 96 && Le::read_u32(&raw[68..]) as usize == raw.len() - 96 && Le::read_u32(&raw[92..]) == 256
    {
        (96, (68, 88))
    } else {
        return Ok(crate::LodData::decode_or_raw(raw).1);
    };
    let payload = raw.get(header..).ok_or("short game data header")?;
    let packed = Le::read_u32(&raw[sizes.0..]) as usize;
    let size = Le::read_u32(&raw[sizes.1..]) as usize;
    if size == 0 && payload.len() == packed {
        return Ok(payload.into());
    }
    Ok(crate::zlib::decompress(payload, packed, size)?.into())
}

#[test]
fn wrappers_use_their_own_length_fields() {
    use byteorder::{ByteOrder, LittleEndian as Le};
    let text = b"Emerald Island";
    let packed = crate::zlib::compress(text);
    for (header, compressed, expanded) in [(16, 8, 12), (96, 68, 88)] {
        let mut bytes = vec![0; header];
        if header == 16 {
            bytes[..8].copy_from_slice(b"Ag\x01\0mvii");
        } else {
            Le::write_u32(&mut bytes[92..], 256);
        }
        Le::write_u32(&mut bytes[compressed..], packed.len() as u32);
        Le::write_u32(&mut bytes[expanded..], text.len() as u32);
        bytes.extend_from_slice(&packed);
        assert_eq!(decode_member(&bytes).unwrap().as_ref(), text);
        Le::write_u32(&mut bytes[expanded..], 1);
        assert!(decode_member(&bytes).is_err());
    }
    assert!(decode_member(b"Ag\x01\0mvii").is_err());
}
pub mod presentation;
