//! Build a complete slot in memory, then publish a validated file without
//! ever opening the input archive or an existing destination for writing.
use super::{SaveFile, SaveHeader, SaveParty, npc::SavedNpc};
use crate::assets::{Archive, LodWriter};
use std::{
    error::Error,
    fs,
    io::Write,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

type NativeChunks = Vec<(&'static str, Vec<u8>)>;

const RUNTIME: &str = "openmm.bin";
static NEXT: AtomicU64 = AtomicU64::new(0);

impl SaveFile {
    /// Optional OpenMM-only state. Original MM6 archives have no such member.
    pub fn runtime_state(&self) -> Option<Vec<u8>> {
        self.lod.get_file_raw(RUNTIME)
    }

    pub fn native_chunks(&self, header: &SaveHeader, party: &SaveParty) -> Result<NativeChunks, Box<dyn Error>> {
        let mut updates = Vec::new();
        // Some editions append extra data to fixed-size structures.
        for (name, fields) in [
            ("party.bin", party.to_bytes()),
            ("header.bin", header.to_bytes().to_vec()),
        ] {
            let mut raw = self.lod.get_file_raw(name).ok_or("missing native member")?;
            raw.get_mut(..fields.len())
                .ok_or("short native member")?
                .copy_from_slice(&fields);
            updates.push((name, raw));
        }
        Ok(updates)
    }

    pub fn write_snapshot(
        self,
        dest: &Path,
        header: &SaveHeader,
        party: &SaveParty,
        npcs: &[SavedNpc],
        runtime: &[u8],
    ) -> Result<(), Box<dyn Error>> {
        if header.playing_time < 0 {
            return Err("negative save time".into());
        }
        let mut party = party.clone();
        party.set_ticks(header.playing_time as u64);
        let mut updates = vec![(RUNTIME, runtime.to_vec())];
        updates.extend(self.native_chunks(header, &party)?);
        if !npcs.is_empty() {
            let raw = self.updated_npcs(npcs).ok_or("invalid NPC data")?;
            updates.push(("npcdata.bin", raw));
        }
        self.publish(dest, &updates)
    }

    pub(super) fn publish(self, dest: &Path, updates: &[(&str, Vec<u8>)]) -> Result<(), Box<dyn Error>> {
        let bytes = LodWriter::patched_bytes(self.lod, updates)?;
        let tmp = dest.with_file_name(format!(
            ".openmm-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = fs::File::create_new(&tmp)?;
        let result = (|| -> Result<(), Box<dyn Error>> {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            let check = Self::open(&tmp)?;
            for (name, expected) in updates {
                if check.lod.get_file_raw(name).as_ref() != Some(expected) {
                    return Err(format!("save verification failed for {name}").into());
                }
            }
            // Same-directory hard links publish atomically and fail if the
            // destination already exists, including races and symlinks.
            fs::hard_link(&tmp, dest)?;
            Ok(())
        })();
        if let Err(e) = fs::remove_file(&tmp) {
            log::warn!("Failed to clean up {}: {e}", tmp.display());
        }
        result
    }
}
