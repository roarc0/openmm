use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufReader, Cursor, Read, Seek, SeekFrom, Write},
    path::Path,
};

use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};

use crate::assets::provider::archive::{Archive, ArchiveEntry};

// ── LOD Archive Reader ────────────────────────────────────────────────────────

const FILE_HEADER_SIZE: usize = 32;
const FILE_INDEX_OFFSET: u64 = 256;
const DIRECTORY: usize = FILE_INDEX_OFFSET as usize + FILE_HEADER_SIZE;

#[derive(Debug, Clone)]
pub enum Version {
    MM6,
    MM7,
    MM8,
}

impl Version {
    fn version_str(&self) -> &'static str {
        match self {
            Version::MM6 => "GameMMVI",
            Version::MM7 => "GameMMVII",
            Version::MM8 => "GameMMVIII",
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

fn try_read_string(reader: &mut impl Read) -> Result<String, Box<dyn Error>> {
    let mut buf = [0u8; 256];
    let mut i = 0;
    while i < buf.len() {
        let mut byte = [0u8; 1];
        if reader.read(&mut byte)? == 0 {
            break;
        }
        if byte[0] == 0 {
            break;
        }
        buf[i] = byte[0];
        i += 1;
    }
    Ok(String::from_utf8_lossy(&buf[..i]).to_string())
}

#[derive(Debug)]
struct FileHeader {
    name: String,
    /// Bytes 12-15 of the 16-byte name field (after the null terminator).
    /// MM6 save LODs use this to tag entries written in the same save cycle.
    name_tail: [u8; 4],
    offset: i32,
    size: usize,
    count: u16,
}

impl TryFrom<&[u8; FILE_HEADER_SIZE]> for FileHeader {
    type Error = Box<dyn Error>;

    fn try_from(data: &[u8; FILE_HEADER_SIZE]) -> Result<Self, Self::Error> {
        let first_zero_idx = data[..16].iter().position(|&x| x == 0).unwrap_or(16);
        let name: &str = std::str::from_utf8(&data[0..first_zero_idx])?;
        let name_tail: [u8; 4] = [data[12], data[13], data[14], data[15]];

        let mut cursor = Cursor::new(&data[16..]);
        let offset = cursor.read_i32::<LittleEndian>()?;
        let size_raw = cursor.read_i32::<LittleEndian>()?;
        let size = usize::try_from(size_raw).map_err(|_| "negative LOD member size")?;
        let _ = cursor.read_i32::<LittleEndian>()?;
        let count = cursor.read_u16::<LittleEndian>()?;
        Ok(FileHeader {
            name: name.to_string(),
            name_tail,
            offset,
            size,
            count,
        })
    }
}

/// Read-only structure of an LOD file.
/// Entire file is loaded into RAM at open time; reads are zero-copy slices from that buffer.
pub struct LodArchive {
    data: Vec<u8>,
    pub version: Version,
    entries: Vec<ArchiveEntry>,
    lookup: HashMap<String, usize>,
    offsets: Vec<usize>, // Matches entries indices perfectly, used internally for offsets
}

impl LodArchive {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let data = std::fs::read(path.as_ref())?;
        let mut reader = BufReader::new(Cursor::new(&data));

        let magic = try_read_string(&mut reader)?;
        if magic != "LOD" {
            return Err("Invalid LOD file magic".into());
        }

        let version_str = try_read_string(&mut reader)?;
        let version = Version::try_from(version_str.as_str())?;

        log::debug!("LOD Archive: magic={}, version={:?}", magic, version);

        // Read sentinel
        reader.seek(SeekFrom::Start(FILE_INDEX_OFFSET))?;
        let mut buf = [0u8; FILE_HEADER_SIZE];
        reader.read_exact(&mut buf)?;
        let sentinel = FileHeader::try_from(&buf)?;

        let initial_offset = usize::try_from(sentinel.offset)?;
        let num_files = usize::from(sentinel.count);
        if num_files > (data.len() - DIRECTORY) / FILE_HEADER_SIZE
            || !(DIRECTORY..=data.len()).contains(&initial_offset)
        {
            return Err("invalid LOD directory".into());
        }

        let mut entries = Vec::with_capacity(num_files);
        let mut offsets = Vec::with_capacity(num_files);
        let mut lookup = HashMap::with_capacity(num_files);

        for i in 0..num_files {
            reader.read_exact(&mut buf)?;
            let fh = FileHeader::try_from(&buf)?;
            let original_name = fh.name;
            let entry_offset = initial_offset
                .checked_add(usize::try_from(fh.offset)?)
                .ok_or("LOD offset overflow")?;
            let entry_size = fh.size;
            if entry_offset < DIRECTORY + num_files * FILE_HEADER_SIZE
                || entry_offset > data.len()
                || entry_size > data.len() - entry_offset
            {
                return Err(format!(
                    "LOD entry {i} '{original_name}' out of bounds at {entry_offset} size {entry_size}"
                )
                .into());
            }
            if i < 10 {
                let preview = if entry_offset + 16 <= data.len() {
                    format!("{:02x?}", &data[entry_offset..entry_offset + 16])
                } else {
                    "N/A".to_string()
                };
                log::debug!(
                    "LOD Entry [{}]: {:<16} offset=0x{:06x} size={:<8} data={}",
                    i,
                    original_name,
                    entry_offset,
                    entry_size,
                    preview
                );
            }

            entries.push(ArchiveEntry::with_name_tail(
                original_name.clone(),
                entry_size,
                0,
                fh.name_tail,
            ));
            offsets.push(entry_offset);
            // Case-insensitive mapping: preserve the FIRST occurrence in the index.
            // In MM6 saves, sometimes multiple header.bin exist; the first one
            // usually contains the user-provided save name and map info.
            lookup.entry(original_name.to_lowercase()).or_insert(i);
        }

        log::debug!("LOD Archive opened: {} entries", entries.len());

        Ok(Self {
            data,
            version,
            entries,
            lookup,
            offsets,
        })
    }

    /// Optional explicitly case-insensitive lookup (e.g. for fallback).
    pub fn get_file_case_insensitive(&self, name: &str) -> Option<Vec<u8>> {
        let lower = name.to_lowercase();
        if let Some(idx) = self.lookup.get(&lower) {
            return self.read_bytes(*idx);
        }
        None
    }

    fn read_bytes(&self, index: usize) -> Option<Vec<u8>> {
        let offset = self.offsets[index];
        let size = self.entries[index].size;
        let end = offset + size;
        if end > self.data.len() {
            log::error!(
                "LOD entry out of bounds: index={} offset={} size={} data_len={}",
                index,
                offset,
                size,
                self.data.len()
            );
            return None;
        }
        Some(self.data[offset..end].to_vec())
    }
}

impl Archive for LodArchive {
    fn list_files(&self) -> &[ArchiveEntry] {
        &self.entries
    }

    fn get_file_raw(&self, name: &str) -> Option<Vec<u8>> {
        if name.is_empty() {
            log::warn!("Attempted to fetch file with empty name from LOD archive");
            return None;
        }
        let lower = name.to_lowercase();
        let idx = self.lookup.get(&lower)?;
        self.read_bytes(*idx)
    }

    fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        let raw = self.get_file_raw(name)?;
        // We do *not* magically decompress automatically unless metadata explicitly flags it.
        // MM6 LOD doesn't have compression flags in the header. The file format itself handles 8-byte/48-byte.
        // Therefore, we just return the raw bytes. Higher level parsers (like OpenMM-Data) will do `LodData::try_from`.
        Some(raw)
    }

    fn contains(&self, name: &str) -> bool {
        self.lookup.contains_key(&name.to_lowercase())
    }
}

// ── LOD Writer ──────────────────────────────────────────────────────────────

/// Builds a new LOD archive.
/// Allows extracting from existing `LodArchive` and applying overrides.
pub struct LodWriter {
    version: Version,
    entries: Vec<(String, Vec<u8>)>,
}

impl LodWriter {
    pub fn new(version: Version) -> Self {
        Self {
            version,
            entries: Vec::new(),
        }
    }

    pub fn add_file(&mut self, name: &str, data: Vec<u8>) -> &mut Self {
        self.entries.push((name.to_string(), data));
        self
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn Error>> {
        let mut file = File::create(path)?;
        self.write_to(&mut file)
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), Box<dyn Error>> {
        let count = u16::try_from(self.entries.len())?;
        let directory_size = i32::from(count) * FILE_HEADER_SIZE as i32;
        let mut size = directory_size;
        for (_, bytes) in &self.entries {
            size = size
                .checked_add(i32::try_from(bytes.len())?)
                .ok_or("LOD size overflow")?;
        }

        w.write_all(b"LOD\0")?;
        let ver_str = self.version.version_str();
        let ver_bytes = ver_str.as_bytes();
        w.write_all(ver_bytes)?;
        let pad = 252usize.saturating_sub(ver_bytes.len());
        w.write_all(&vec![0u8; pad])?;

        write_file_header(w, "", DIRECTORY as i32, size, i32::from(count))?;
        let mut offset = directory_size;
        for (name, data) in &self.entries {
            let size = i32::try_from(data.len())?;
            write_file_header(w, name, offset, size, 0)?;
            offset += size;
        }

        for (_, data) in &self.entries {
            w.write_all(data)?;
        }

        Ok(())
    }

    /// Open `src` LOD, override named entries, write result to `out`.
    pub fn patch<P, Q>(src: P, out: Q, overrides: &[(&str, Vec<u8>)]) -> Result<(), Box<dyn Error>>
    where
        P: AsRef<Path>,
        Q: AsRef<Path>,
    {
        let bytes = Self::patched_bytes(LodArchive::open(src)?, overrides)?;
        Ok(std::fs::write(out, bytes)?)
    }

    pub(crate) fn patched_bytes(
        mut original: LodArchive,
        overrides: &[(&str, Vec<u8>)],
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        // Resolve names exactly as the reader does. A later duplicate (notably
        // header.bin) may contain unrelated state and must remain untouched.
        let mut members = vec![None; original.entries.len()];
        let mut additions = Vec::new();
        let mut resize = false;
        for &(name, ref bytes) in overrides {
            let key = name.to_lowercase();
            let i = *original.lookup.entry(key).or_insert_with(|| {
                additions.push(name);
                members.push(None);
                members.len() - 1
            });
            members[i] = Some(bytes.as_slice());
            resize |= original.entries.get(i).is_none_or(|e| e.size != bytes.len());
        }
        if !resize {
            // Fixed-size edits preserve every other byte, including padding.
            for (i, payload) in members.into_iter().enumerate() {
                if let Some(bytes) = payload {
                    let start = original.offsets[i];
                    original.data[start..start + bytes.len()].copy_from_slice(bytes);
                }
            }
            return Ok(original.data);
        }

        // Retain original descriptors and recompute only the layout fields.
        let end = DIRECTORY + original.entries.len() * FILE_HEADER_SIZE;
        let mut result = original.data[..end].to_vec();
        for name in additions {
            if name.is_empty() || name.len() > 15 || name.contains('\0') {
                return Err("invalid new LOD member name".into());
            }
            write_file_header(&mut result, name, 0, 0, 0)?;
        }
        result[272..276].copy_from_slice(&(DIRECTORY as u32).to_le_bytes());
        result[284..286].copy_from_slice(&u16::try_from(members.len())?.to_le_bytes());
        // Directory order need not match physical order. Keep gaps, trailing
        // bytes and duplicate descriptors while replacing only named payloads.
        let mut order: Vec<_> = (0..members.len()).collect();
        order.sort_by_key(|&i| original.offsets.get(i).copied().unwrap_or(usize::MAX));
        let mut cursor = end;
        for i in order {
            let bytes = if let Some(&start) = original.offsets.get(i) {
                let stop = start + original.entries[i].size;
                if start >= cursor {
                    result.extend_from_slice(&original.data[cursor..start]);
                }
                cursor = cursor.max(stop);
                members[i].unwrap_or(&original.data[start..stop])
            } else {
                members[i].ok_or("missing new LOD member")?
            };
            let desc = DIRECTORY + i * FILE_HEADER_SIZE;
            let offset = i32::try_from(result.len() - DIRECTORY)?;
            result[desc + 16..desc + 20].copy_from_slice(&offset.to_le_bytes());
            result[desc + 20..desc + 24].copy_from_slice(&i32::try_from(bytes.len())?.to_le_bytes());
            result.extend_from_slice(bytes);
        }
        let size = i32::try_from(result.len() - DIRECTORY)?;
        result[276..280].copy_from_slice(&size.to_le_bytes());
        result.extend_from_slice(&original.data[cursor..]);
        Ok(result)
    }
}

fn write_file_header<W: Write>(
    w: &mut W,
    name: &str,
    offset: i32,
    size: i32,
    count: i32,
) -> Result<(), Box<dyn Error>> {
    let mut name_buf = [0u8; 16];
    let bytes = name.as_bytes();
    let copy_len = bytes.len().min(15);
    name_buf[..copy_len].copy_from_slice(&bytes[..copy_len]);
    w.write_all(&name_buf)?;
    w.write_i32::<LittleEndian>(offset)?;
    w.write_i32::<LittleEndian>(size)?;
    w.write_i32::<LittleEndian>(0)?; // _skip
    w.write_i32::<LittleEndian>(count)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_resizes_without_erasing_native_directory() {
        let src = "../data/mm6/data/new.lod";
        let dst = std::env::temp_dir().join(format!("openmm-resize-{}.lod", std::process::id()));
        let before = LodArchive::open(src).unwrap();
        LodWriter::patch(src, &dst, &[("IMAGE.PCX", vec![42]), ("extra.bin", vec![1, 2])]).unwrap();
        let after = LodArchive::open(&dst).unwrap();
        std::fs::remove_file(dst).unwrap();
        assert!(after.get_file("image.pcx").unwrap() == [42]);
        assert_eq!(after.get_file("extra.bin").unwrap(), [1, 2]);
        assert_eq!(&after.data[..276], &before.data[..276]);
        assert_eq!(&after.data[276..280], &((after.data.len() - 288) as u32).to_le_bytes());
        for (i, e) in before.entries.iter().enumerate() {
            let offset = 288 + i * 32;
            assert_eq!(&before.data[offset..offset + 16], &after.data[offset..offset + 16]);
            if !e.name.eq_ignore_ascii_case("image.pcx") {
                assert!(before.read_bytes(i) == after.read_bytes(i));
            }
        }
    }

    #[test]
    fn native_writer_uses_directory_relative_offsets() {
        let mut writer = LodWriter::new(Version::MM6);
        writer.add_file("a", vec![42]).add_file("b", vec![1, 2]);
        let mut data = vec![];
        writer.write_to(&mut data).unwrap();
        for (pos, value) in [(272, 288_u32), (276, 67), (284, 2), (304, 64), (336, 65)] {
            assert_eq!(data[pos..pos + 4], value.to_le_bytes());
        }
    }

    #[test]
    fn reject_invalid_directory_before_access() {
        let path = std::env::temp_dir().join(format!("openmm-directory-{}.lod", std::process::id()));
        let mut writer = LodWriter::new(Version::MM6);
        writer.add_file("a", vec![1, 2, 3]);
        let mut valid = vec![];
        writer.write_to(&mut valid).unwrap();
        for (offset, value) in [(304, 500_i32), (308, -1), (304, i32::MAX), (284, -1)] {
            let mut bytes = valid.clone();
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
            std::fs::write(&path, bytes).unwrap();
            let result = LodArchive::open(&path);
            std::fs::remove_file(&path).unwrap();
            assert!(result.is_err());
        }
    }
}

#[test]
fn resizing_keeps_unindexed_trailer_outside_the_directory() {
    let mut writer = LodWriter::new(Version::MM6);
    writer.add_file("one", vec![1]);
    let mut data = vec![];
    writer.write_to(&mut data).unwrap();
    data.extend_from_slice(b"tail");
    let path = std::env::temp_dir().join(format!("openmm-trailer-{}.lod", std::process::id()));
    std::fs::write(&path, data).unwrap();
    let archive = LodArchive::open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let bytes = LodWriter::patched_bytes(archive, &[("one", vec![2, 3])]).unwrap();
    assert!(bytes.ends_with(b"tail"));
    assert_eq!(&bytes[276..280], &34u32.to_le_bytes());
}
