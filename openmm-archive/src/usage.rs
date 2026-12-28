//! Optional, append-only evidence for local resource audits.
use std::{
    collections::HashSet,
    fs::OpenOptions,
    io::Write,
    path::Path,
    sync::{Mutex, OnceLock},
};

static OUTPUT: OnceLock<Option<Mutex<Output>>> = OnceLock::new();
struct Output {
    file: std::fs::File,
    seen: HashSet<String>,
}

pub fn record(key: impl FnOnce() -> Option<String>) {
    let output = OUTPUT.get_or_init(|| {
        let path = std::env::var_os("OPENMM_RESOURCE_TRACE")?;
        match OpenOptions::new().create(true).append(true).open(path) {
            Ok(file) => Some(Mutex::new(Output {
                file,
                seen: HashSet::new(),
            })),
            Err(err) => {
                eprintln!("Cannot open resource trace: {err}");
                None
            }
        }
    });
    let Some(output) = output else { return };
    let Some(mut line) = key() else { return };
    let mut output = output.lock().unwrap();
    if output.seen.contains(&line) {
        return;
    }
    line.push('\n');
    if let Err(err) = output.file.write_all(line.as_bytes()) {
        eprintln!("Cannot write resource trace: {err}");
        return;
    }
    line.pop();
    output.seen.insert(line);
}

pub fn member_key(archive: &str, index: usize, entry: &crate::ArchiveEntry) -> String {
    format!(
        "read\t{}\t{index}\t{}\t{}",
        archive.to_lowercase().escape_default(),
        entry.size,
        entry.name.escape_default()
    )
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Source(Option<String>);
impl Source {
    pub fn new(path: &Path) -> Self {
        Self(
            path.file_name()
                .and_then(|s| s.to_str())
                .filter(|s| matches!(s.to_lowercase().rsplit('.').next(), Some("lod" | "snd" | "vid")))
                .map(str::to_owned),
        )
    }

    pub fn read(&self, index: usize, entry: &crate::ArchiveEntry) {
        if let Some(name) = &self.0 {
            record(|| Some(member_key(name, index, entry)));
        }
    }
}

#[test]
fn trace_identity_preserves_duplicates_and_archive_boundaries() {
    let entry = crate::ArchiveEntry::new("x".into(), 2, 0);
    let key = member_key("A.LOD", 0, &entry);
    assert_eq!(key, member_key("a.lod", 0, &entry));
    assert_ne!(key, member_key("a.lod", 1, &entry));
    assert_ne!(key, member_key("b.lod", 0, &entry));
}
