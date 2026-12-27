//! New containers and lossless edits to existing directory records.
use super::*;
use std::{
    fs,
    io::{BufWriter, Write},
    sync::atomic::{AtomicU64, Ordering},
};

fn validate_name(name: &str, width: usize) -> Result<(), Box<dyn Error>> {
    if name.is_empty() || name.len() >= width || name.contains('\0') {
        return Err(format!("invalid LOD name {name:?}: expected 1–{} bytes without NUL", width - 1).into());
    }
    Ok(())
}

fn fields(dst: &mut [u8], offset: usize, size: usize) -> Result<(), Box<dyn Error>> {
    Le::write_u32(dst, offset.try_into()?);
    Le::write_u32(&mut dst[4..], size.try_into()?);
    Ok(())
}

fn append_record<'a>(directory: &'a mut Vec<u8>, layout: Layout, name: &str) -> &'a mut [u8] {
    let start = directory.len();
    directory.resize(start + layout.stride, 0);
    let row = &mut directory[start..];
    row[..name.len()].copy_from_slice(name.as_bytes());
    row
}

pub struct LodWriter {
    version: Version,
    root: String,
    entries: Vec<(String, Vec<u8>)>,
}

impl LodWriter {
    pub fn new(version: Version) -> Self {
        Self {
            version,
            root: String::new(),
            entries: Vec::new(),
        }
    }

    pub fn with_root(mut self, name: &str) -> Self {
        self.root = name.into();
        self
    }

    /// Duplicate names are permitted. Directory order is insertion order.
    pub fn add_file(&mut self, name: &str, data: Vec<u8>) -> &mut Self {
        self.entries.push((name.into(), data));
        self
    }

    pub fn into_bytes(self) -> Result<Vec<u8>, Box<dyn Error>> {
        let mut bytes = Vec::new();
        self.write_to(&mut bytes)?;
        Ok(bytes)
    }

    /// Write to a sibling temporary file and replace the destination only on success.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn Error>> {
        publish(path.as_ref(), true, |_| Ok(()), |file| self.write_to(file))
    }

    /// Like save, but reject existing destinations, including racing writers.
    pub fn save_new(&self, path: impl AsRef<Path>) -> Result<(), Box<dyn Error>> {
        publish(path.as_ref(), false, |_| Ok(()), |file| self.write_to(file))
    }

    pub fn write_to<W: Write>(&self, w: &mut W) -> Result<(), Box<dyn Error>> {
        let count = u16::try_from(self.entries.len())?;
        let layout = Layout::for_version(self.version);
        let mut offset = self.entries.len() * layout.stride;
        let mut directory = Vec::with_capacity(offset);
        for (name, data) in &self.entries {
            validate_name(name, layout.fields)?;
            let row = append_record(&mut directory, layout, name);
            fields(&mut row[layout.fields..], offset, data.len())?;
            offset = offset.checked_add(data.len()).ok_or("LOD size overflow")?;
        }
        let mut header = [0; DIRECTORY];
        header[..4].copy_from_slice(b"LOD\0");
        let tag = match self.version {
            Version::MM6 if self.root.eq_ignore_ascii_case("maps") => "GameMMVI",
            Version::MM6 => "MMVI",
            Version::MM7 => "MMVII",
            Version::MM8 => "MMVIII",
        };
        header[4..4 + tag.len()].copy_from_slice(tag.as_bytes());
        Le::write_u32(&mut header[164..], 100);
        Le::write_u32(&mut header[172..], 1);
        if !self.root.is_empty() {
            validate_name(&self.root, NAME)?;
        }
        header[ROOT..ROOT + self.root.len()].copy_from_slice(self.root.as_bytes());
        fields(&mut header[272..], DIRECTORY, offset)?;
        Le::write_u16(&mut header[284..], count);
        w.write_all(&header)?;
        w.write_all(&directory)?;
        for (_, data) in &self.entries {
            w.write_all(data)?;
        }
        Ok(())
    }

    pub fn patch(
        src: impl AsRef<Path>,
        out: impl AsRef<Path>,
        overrides: &[(&str, Vec<u8>)],
    ) -> Result<(), Box<dyn Error>> {
        let bytes = Self::patched_bytes(LodArchive::open(src)?, overrides)?;
        publish(out.as_ref(), true, |_| Ok(()), |w| Ok(w.write_all(&bytes)?))
    }

    pub(crate) fn patched_bytes(
        original: LodArchive,
        overrides: &[(&str, Vec<u8>)],
    ) -> Result<Vec<u8>, Box<dyn Error>> {
        let edits: Vec<_> = overrides.iter().map(|(name, data)| (*name, data.as_slice())).collect();
        original.into_patched(&edits)
    }
}

impl LodArchive {
    /// Export edits to a new file without replacing an existing path.
    pub fn export(self, path: impl AsRef<Path>, updates: &[(&str, &[u8])]) -> Result<(), Box<dyn Error>> {
        self.export_verified(path, updates, |_| Ok(()))
    }

    /// Validate the staged file with a format-specific reader before making it visible.
    pub fn export_verified(
        self,
        path: impl AsRef<Path>,
        updates: &[(&str, &[u8])],
        verify: impl FnOnce(&Path) -> Result<(), Box<dyn Error>>,
    ) -> Result<(), Box<dyn Error>> {
        let bytes = self.into_patched(updates)?;
        publish(path.as_ref(), false, verify, |w| Ok(w.write_all(&bytes)?))
    }

    /// Replace the first match or append a new member. The last update to a name wins.
    /// Consumes the source so fixed-size edits can reuse its allocation.
    pub fn into_patched(mut self, updates: &[(&str, &[u8])]) -> Result<Vec<u8>, Box<dyn Error>> {
        if updates.is_empty() {
            return Ok(self.data);
        }
        let mut members = vec![None; self.entries.len()];
        let mut additions = Vec::new();
        for &(name, bytes) in updates {
            let index = if let Some(&i) = self.lookup.get(key(name).as_ref()) {
                i
            } else {
                validate_name(name, self.layout.fields)?;
                let i = members.len();
                u16::try_from(i + 1)?;
                additions.push(name);
                members.push(None);
                self.lookup.insert(name.to_lowercase(), i);
                i
            };
            members[index] = Some(bytes);
        }

        // Aliased payloads must be detached on edit, even for equal-length replacements.
        let mut order: Vec<_> = (0..self.entries.len()).collect();
        order.sort_unstable_by_key(|&i| (self.offsets[i], self.entries[i].size, i));
        let end = self.directory + self.entries.len() * self.layout.stride;
        let mut last = end;
        let mut rebuild = !additions.is_empty();
        for &i in &order {
            let start = self.offsets[i];
            rebuild |= start < last || members[i].is_some_and(|b| b.len() != self.entries[i].size);
            last = last.max(start + self.entries[i].size);
        }
        if !rebuild {
            for (i, payload) in members.into_iter().enumerate() {
                if let Some(bytes) = payload {
                    let start = self.offsets[i];
                    self.data[start..start + bytes.len()].copy_from_slice(bytes);
                }
            }
            return Ok(self.data);
        }

        // Preserve the original root, directory padding, unedited descriptors, gaps and trailer.
        let mut result = Vec::with_capacity(self.data.len());
        result.extend_from_slice(&self.data[..end]);
        for name in additions {
            append_record(&mut result, self.layout, name);
        }
        Le::write_u16(&mut result[284..], members.len().try_into()?);
        let mut cursor = end;
        for i in order.into_iter().chain(self.entries.len()..members.len()) {
            if let Some(&start) = self.offsets.get(i) {
                if start > cursor {
                    result.extend_from_slice(&self.data[cursor..start]);
                }
                cursor = cursor.max(start + self.entries[i].size);
            }
            let bytes = members[i].or_else(|| self.member_at(i)).ok_or("missing LOD payload")?;
            let pos = self.directory + i * self.layout.stride + self.layout.fields;
            let offset = result.len() - self.directory;
            fields(&mut result[pos..], offset, bytes.len())?;
            u32::try_from(offset.checked_add(bytes.len()).ok_or("LOD size overflow")?)?;
            result.extend_from_slice(bytes);
        }
        let root_size = result.len() - self.directory;
        Le::write_u32(&mut result[276..], root_size.try_into()?);
        result.extend_from_slice(&self.data[cursor..]);
        Ok(result)
    }
}

fn publish(
    path: &Path,
    replace: bool,
    verify: impl FnOnce(&Path) -> Result<(), Box<dyn Error>>,
    write: impl FnOnce(&mut BufWriter<fs::File>) -> Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if path.file_name().is_none() {
        return Err("invalid output path".into());
    }
    let temp = path.with_file_name(format!(
        ".openmm-lod-{}-{}.tmp",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut w = BufWriter::new(fs::File::create_new(&temp)?);
    let result = (|| -> Result<(), Box<dyn Error>> {
        write(&mut w)?;
        w.flush()?;
        w.get_ref().sync_all()?;
        drop(w);
        verify(&temp)?;
        if replace {
            fs::rename(&temp, path)?;
        } else {
            fs::hard_link(&temp, path)?;
        }
        Ok(())
    })();
    if !replace || result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
