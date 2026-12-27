//! Rebuild every LOD in a data directory in memory and compare raw members in order.
//! cargo run -p openmm-data --example lod_roundtrip -- [directory]
use openmm_data::{LodArchive, LodWriter, get_data_path};
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

fn compare(path: &Path) -> Result<usize, Box<dyn Error>> {
    let source = LodArchive::open(path)?;
    let mut writer = LodWriter::new(source.version).with_root(source.root_name()?);
    for (entry, bytes) in source.members() {
        writer.add_file(&entry.name, bytes.to_vec());
    }
    let copy = LodArchive::from_bytes(writer.into_bytes()?)?;
    if source.version != copy.version
        || source.root_name()? != copy.root_name()?
        || source.members().len() != copy.members().len()
    {
        return Err("archive metadata mismatch".into());
    }
    for (i, ((a, before), (b, after))) in source.members().zip(copy.members()).enumerate() {
        if a.name != b.name || before != after {
            return Err(format!("member {i} ({}) differs", a.name).into());
        }
    }
    Ok(source.members().len())
}

fn main() -> Result<(), Box<dyn Error>> {
    let dir = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| get_data_path().into());
    let mut total = 0;
    let mut archives = 0;
    for entry in fs::read_dir(&dir)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("lod")) {
            let count = compare(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            println!("{}  {count} members", path.display());
            total += count;
            archives += 1;
        }
    }
    if archives == 0 {
        return Err(format!("No LOD files in {}", dir.display()).into());
    }
    println!("Verified {total} members in {archives} archives");
    Ok(())
}
