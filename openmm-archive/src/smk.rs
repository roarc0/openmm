use std::{
    collections::HashMap,
    error::Error,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::Mutex,
};

use crate::{Archive, ArchiveEntry};

const ENTRY_NAME_LEN: usize = 40;
const ENTRY_LEN: usize = ENTRY_NAME_LEN + 4; // name + u32 offset

/// An archive format used for Smacker videos (historically .vid).
pub struct SmkArchive {
    source: crate::usage::Source,
    file: Mutex<File>,
    entries: Vec<ArchiveEntry>,
    lookup: HashMap<String, usize>,
    offsets: Vec<usize>,
}

impl SmkArchive {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        // A VID can be hundreds of MiB. Keep the directory and an open file
        // so lookups still refer to the indexed archive if the path changes.
        let mut file = File::open(&path)?;
        let len = file.metadata()?.len();
        let mut count = [0; 4];
        file.read_exact(&mut count)?;
        let num_files = u32::from_le_bytes(count) as usize;
        let table_len = num_files.checked_mul(ENTRY_LEN).ok_or("SMK table overflow")?;
        let table_end = 4 + table_len as u64;
        if table_end > len {
            return Err("SMK table truncated".into());
        }
        let mut directory = vec![0; table_len];
        file.read_exact(&mut directory)?;

        let mut entries = Vec::with_capacity(num_files);
        let mut lookup = HashMap::with_capacity(num_files);
        let mut offsets = Vec::with_capacity(num_files);

        for (i, record) in directory.as_chunks::<ENTRY_LEN>().0.iter().enumerate() {
            let (name_bytes, raw_offset) = record.split_at(ENTRY_NAME_LEN);
            let null = name_bytes.iter().position(|&b| b == 0).unwrap_or(ENTRY_NAME_LEN);
            let name = String::from_utf8_lossy(&name_bytes[..null]).into_owned();
            let offset = u32::from_le_bytes(raw_offset.try_into()?) as usize;
            if (offset as u64) < table_end || offset as u64 > len || offsets.last().is_some_and(|&prev| prev > offset) {
                return Err(format!("Invalid SMK offset at entry {i}").into());
            }
            lookup.insert(name.to_lowercase(), i);
            entries.push(ArchiveEntry {
                name,
                size: 0,
                decompressed_size: 0,
                name_tail: [0; 4],
            });
            offsets.push(offset);
        }

        for (i, entry) in entries.iter_mut().enumerate() {
            let end = offsets.get(i + 1).map_or(len, |&next| next as u64);
            entry.size = usize::try_from(end - offsets[i] as u64)?;
        }

        Ok(Self {
            source: crate::usage::Source::new(path.as_ref()),
            file: Mutex::new(file),
            entries,
            lookup,
            offsets,
        })
    }
}

impl Archive for SmkArchive {
    fn list_files(&self) -> &[ArchiveEntry] {
        &self.entries
    }

    fn get_file_raw(&self, name: &str) -> Option<Vec<u8>> {
        let &idx = self.lookup.get(&name.to_lowercase())?;
        let mut data = vec![0; self.entries[idx].size];
        // Serialize seek and read together. Decoding happens outside the lock.
        let mut file = self.file.lock().ok()?;
        if let Err(err) = file
            .seek(SeekFrom::Start(self.offsets[idx] as u64))
            .and_then(|_| file.read_exact(&mut data))
        {
            log::error!("Failed to read VID entry '{name}': {err}");
            return None;
        }
        drop(file);
        self.source.read(idx, &self.entries[idx]);
        if !data.is_empty() && !data.starts_with(b"SMK") {
            log::warn!("SMK magic mismatch for '{name}'");
        }
        Some(data)
    }

    fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        self.get_file_raw(name)
    }

    fn contains(&self, name: &str) -> bool {
        self.lookup.contains_key(&name.to_lowercase())
    }
}

// ── SmkWriter ───────────────────────────────────────────────────────────────

#[derive(Default)]
pub struct SmkWriter {
    entries: Vec<(String, Vec<u8>)>,
}

impl SmkWriter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, name: &str, data: Vec<u8>) {
        self.entries.push((name.to_string(), data));
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn Error>> {
        let mut buf = Vec::new();

        let count = self.entries.len() as u32;
        buf.extend_from_slice(&count.to_le_bytes());

        let mut offset = 4 + count as usize * (40 + 4);

        for (name, data) in &self.entries {
            let mut name_buf = [0u8; 40];
            let name_bytes = name.as_bytes();
            let n = name_bytes.len().min(39);
            name_buf[..n].copy_from_slice(&name_bytes[..n]);
            buf.extend_from_slice(&name_buf);
            buf.extend_from_slice(&(offset as u32).to_le_bytes());
            offset += data.len();
        }

        for (_, data) in &self.entries {
            buf.extend_from_slice(data);
        }

        fs::write(path, buf)?;
        Ok(())
    }
}

#[test]
fn indexed_videos_support_concurrent_reads_and_report_truncation() {
    let path = std::env::temp_dir().join(format!("openmm-vid-{}.vid", std::process::id()));
    let mut writer = SmkWriter::new();
    writer.add("Intro", b"SMK2a".to_vec());
    writer.add("empty", Vec::new());
    writer.add("Outro", b"SMK4end".to_vec());
    writer.save(&path).unwrap();
    let archive = SmkArchive::open(&path).unwrap();
    assert_eq!(archive.get_file("empty"), Some(vec![]));
    assert_eq!(archive.get_file("missing"), None);
    std::thread::scope(|scope| {
        for (name, data) in [("INTRO", b"SMK2a".as_slice()), ("outro", b"SMK4end")] {
            let archive = &archive;
            scope.spawn(move || {
                for _ in 0..32 {
                    assert_eq!(archive.get_file(name).as_deref(), Some(data));
                }
            });
        }
    });
    let mut bytes = fs::read(&path).unwrap();
    bytes.pop();
    fs::write(&path, &bytes).unwrap();
    assert!(archive.get_file("Outro").is_none());
    drop(archive);
    bytes[44..48].copy_from_slice(&u32::MAX.to_le_bytes());
    fs::write(&path, &bytes).unwrap();
    assert!(SmkArchive::open(&path).is_err());
    fs::write(&path, u32::MAX.to_le_bytes()).unwrap();
    assert!(SmkArchive::open(&path).is_err());
    fs::remove_file(path).unwrap();
}
