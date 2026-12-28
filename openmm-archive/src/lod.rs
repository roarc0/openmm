//! Single-directory MM6–8 LOD containers. Payload codecs belong to the owning game.
use super::{Archive, ArchiveEntry};
use byteorder::{ByteOrder, LittleEndian as Le};
use std::{borrow::Cow, collections::HashMap, error::Error, path::Path};

mod write;
pub use write::LodWriter;
#[cfg(test)]
mod tests;

const ROOT: usize = 256;
const DIRECTORY: usize = ROOT + 32;
const NAME: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    MM6,
    MM7,
    MM8,
}

/// All editions share the 32-byte root. MM8 extends the member name field from 16 to 64 bytes.
#[derive(Clone, Copy)]
struct Layout {
    stride: usize,
    fields: usize,
}
impl Layout {
    const CLASSIC: Self = Self { stride: 32, fields: 16 };
    const MM8: Self = Self { stride: 76, fields: 64 };
    fn for_version(version: Version) -> Self {
        match version {
            Version::MM6 | Version::MM7 => Self::CLASSIC,
            Version::MM8 => Self::MM8,
        }
    }
}

impl std::str::FromStr for Version {
    type Err = &'static str;

    fn from_str(data: &str) -> Result<Self, Self::Err> {
        match data {
            "GameMMVI" | "MMVI" => Ok(Version::MM6),
            "GameMMVII" | "MMVII" => Ok(Version::MM7),
            "GameMMVIII" | "MMVIII" => Ok(Version::MM8),
            _ => Err("Invalid game version"),
        }
    }
}

impl TryFrom<&str> for Version {
    type Error = &'static str;

    fn try_from(data: &str) -> Result<Self, Self::Error> {
        data.parse()
    }
}

fn text(field: &[u8]) -> Result<&str, std::str::Utf8Error> {
    std::str::from_utf8(&field[..field.iter().position(|&b| b == 0).unwrap_or(field.len())])
}

fn key(name: &str) -> Cow<'_, str> {
    if name.is_ascii() && !name.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Borrowed(name)
    } else {
        Cow::Owned(name.to_lowercase())
    }
}

/// Immutable input buffer and validated index. Names resolve to the first occurrence.
pub struct LodArchive {
    source: crate::usage::Source,
    data: Vec<u8>,
    pub version: Version,
    layout: Layout,
    directory: usize,
    entries: Vec<ArchiveEntry>,
    lookup: HashMap<String, usize>,
    offsets: Vec<usize>,
}

impl LodArchive {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Box<dyn Error>> {
        let mut archive = Self::from_bytes(std::fs::read(&path)?)?;
        archive.source = crate::usage::Source::new(path.as_ref());
        Ok(archive)
    }

    /// Take ownership of an archive without an extra copy or filesystem round trip.
    pub fn from_bytes(data: Vec<u8>) -> Result<Self, Box<dyn Error>> {
        let header = data.get(..DIRECTORY).ok_or("truncated LOD header")?;
        if &header[..4] != b"LOD\0" {
            return Err("invalid LOD magic".into());
        }
        let tag = text(&header[4..84])?;
        let version = Version::try_from(tag)?;
        let roots = Le::read_u32(&header[172..]);
        // Early OpenMM writers emitted a zero count and classic records for every GameMM* tag.
        let layout = match roots {
            1 => Layout::for_version(version),
            0 if tag.starts_with("GameMM") => Layout::CLASSIC,
            _ => return Err(format!("unsupported LOD directory count {roots}").into()),
        };
        let directory = Le::read_u32(&header[272..]) as usize;
        let count = Le::read_u16(&header[284..]) as usize;
        let length = count * layout.stride;
        let end = directory.checked_add(length).ok_or("LOD directory overflow")?;
        if directory < DIRECTORY || end > data.len() {
            return Err("invalid LOD directory".into());
        }
        // Some editions underreport the root size. Bound every member by the actual buffer.
        let mut entries = Vec::with_capacity(count);
        let mut offsets = Vec::with_capacity(count);
        let mut lookup = HashMap::with_capacity(count);
        for (i, row) in data[directory..end].chunks_exact(layout.stride).enumerate() {
            let name = text(&row[..layout.fields])?;
            let fields = &row[layout.fields..];
            let relative = Le::read_u32(fields) as usize;
            let size = Le::read_u32(&fields[4..]) as usize;
            let start = directory.checked_add(relative).ok_or("LOD offset overflow")?;
            if start < end || start > data.len() || size > data.len() - start {
                return Err(format!("LOD entry {i} '{name}' out of bounds at {start} size {size}").into());
            }
            if layout.stride == 32 && Le::read_u16(&row[28..]) != 0 {
                return Err(format!("unsupported nested LOD directory '{name}'").into());
            }
            entries.push(ArchiveEntry::with_name_tail(
                name.into(),
                size,
                0,
                row[12..16].try_into()?,
            ));
            offsets.push(start);
            lookup.entry(name.to_lowercase()).or_insert(i);
        }
        Ok(Self {
            source: Default::default(),
            data,
            version,
            layout,
            directory,
            entries,
            offsets,
            lookup,
        })
    }

    /// Directory label before any NUL padding or native metadata.
    pub fn root_name(&self) -> Result<&str, std::str::Utf8Error> {
        text(&self.data[ROOT..ROOT + NAME])
    }

    /// Raw bytes as stored, without decompression or allocation for lowercase ASCII keys.
    pub fn member(&self, name: &str) -> Option<&[u8]> {
        self.member_at(*self.lookup.get(key(name).as_ref())?)
    }

    /// Access duplicate names by their directory ordinal.
    pub fn member_at(&self, index: usize) -> Option<&[u8]> {
        let start = *self.offsets.get(index)?;
        self.source.read(index, &self.entries[index]);
        Some(&self.data[start..start + self.entries[index].size])
    }

    pub fn members(&self) -> impl ExactSizeIterator<Item = (&ArchiveEntry, &[u8])> {
        self.entries
            .iter()
            .zip(&self.offsets)
            .map(|(entry, &start)| (entry, &self.data[start..start + entry.size]))
    }

    pub fn get_file_case_insensitive(&self, name: &str) -> Option<Vec<u8>> {
        self.get_file_raw(name)
    }
}

impl Archive for LodArchive {
    fn list_files(&self) -> &[ArchiveEntry] {
        &self.entries
    }
    fn get_file_raw(&self, name: &str) -> Option<Vec<u8>> {
        self.member(name).map(<[u8]>::to_vec)
    }
    fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        self.get_file_raw(name)
    }
    fn contains(&self, name: &str) -> bool {
        self.lookup.contains_key(key(name).as_ref())
    }
}
