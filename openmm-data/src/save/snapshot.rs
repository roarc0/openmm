//! Build a complete slot in memory, then publish a validated file without
//! ever opening the input archive or an existing destination for writing.
use super::{SaveFile, SaveHeader, SaveParty, npc::SavedNpc};
use crate::assets::provider::archive::lod::publish;
use std::{error::Error, io::Write, path::Path};

type NativeChunks = Vec<(&'static str, Vec<u8>)>;

const RUNTIME: &str = "openmm.bin";

impl SaveFile {
    /// Optional OpenMM-only state. Original MM6 archives have no such member.
    pub fn runtime_state(&self) -> Option<Vec<u8>> {
        self.lod.member(RUNTIME).map(<[u8]>::to_vec)
    }

    pub fn native_chunks(&self, header: &SaveHeader, party: &SaveParty) -> Result<NativeChunks, Box<dyn Error>> {
        let mut updates = Vec::new();
        // Some editions append extra data to fixed-size structures.
        for (name, mut fields) in [
            ("party.bin", party.to_bytes()),
            ("header.bin", header.to_bytes().to_vec()),
        ] {
            let raw = self.lod.member(name).ok_or("missing native member")?;
            fields.extend_from_slice(raw.get(fields.len()..).ok_or("short native member")?);
            updates.push((name, fields));
        }
        Ok(updates)
    }

    /// Edit native MM6 fields into a new slot. Header time drives party ticks.
    /// Other members, including any OpenMM runtime state, pass through unchanged.
    pub fn edit_native(
        self,
        dest: impl AsRef<Path>,
        edit: impl FnOnce(&mut SaveHeader, &mut SaveParty),
    ) -> Result<(), Box<dyn Error>> {
        let mut header = self.header();
        let mut party = self.party();
        edit(&mut header, &mut party);
        party.set_ticks(header.playing_time.try_into().map_err(|_| "negative save time")?);
        let updates = self.native_chunks(&header, &party)?;
        self.publish(dest.as_ref(), &updates)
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
        let mut updates = self.native_chunks(header, &party)?;
        if !npcs.is_empty() {
            let raw = self.updated_npcs(npcs).ok_or("invalid NPC data")?;
            updates.push(("npcdata.bin", raw));
        }
        let mut edits = borrowed(&updates);
        edits.push((RUNTIME, runtime));
        self.publish_borrowed(dest, &edits)
    }

    pub(super) fn publish(self, dest: &Path, updates: &[(&str, Vec<u8>)]) -> Result<(), Box<dyn Error>> {
        self.publish_borrowed(dest, &borrowed(updates))
    }

    pub(super) fn publish_borrowed(self, dest: &Path, updates: &[(&str, &[u8])]) -> Result<(), Box<dyn Error>> {
        let bytes = self.lod.into_patched(updates)?;
        publish(
            dest,
            false,
            |tmp| {
                let check = Self::open(tmp)?;
                for &(name, expected) in updates {
                    if check.lod.member(name) != Some(expected) {
                        return Err(format!("save verification failed for {name}").into());
                    }
                }
                Ok(())
            },
            |w| Ok(w.write_all(&bytes)?),
        )
    }
}

pub(super) fn borrowed<'a>(updates: &'a [(&str, Vec<u8>)]) -> Vec<(&'a str, &'a [u8])> {
    updates.iter().map(|(name, data)| (*name, data.as_slice())).collect()
}

#[test]
fn edit_native_round_trip_preserves_unknown_data_and_rejects_other_games() {
    use crate::{LodWriter, Version};
    let root = std::env::temp_dir().join(format!("openmm-edit-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let src = root.join("source.mm6");
    let dest = root.join("new.mm6");
    for version in [Version::MM7, Version::MM8, Version::MM6] {
        let mut writer = LodWriter::new(version);
        let mut header = vec![0; super::header::HEADER_SIZE];
        header.push(123);
        let mut party = vec![0; super::party::PARTY_BIN_SIZE];
        party.push(234);
        writer
            .add_file("header.bin", header)
            .add_file("party.bin", party)
            .add_file("HEADER.BIN", vec![3])
            .add_file("other.bin", vec![4]);
        writer.save(&src).unwrap();
        if version != Version::MM6 {
            assert!(SaveFile::open(&src).is_err());
        }
    }
    let open = || SaveFile::open(&src).unwrap();
    assert!(open().edit_native(&dest, |h, _| h.playing_time = -1).is_err());
    open()
        .edit_native(&dest, |h, p| {
            h.playing_time = 12345;
            p.gold = 128;
        })
        .unwrap();
    assert!(open().edit_native(&dest, |_, _| {}).is_err());
    assert_eq!(open().party().gold, 0);
    let save = SaveFile::open(&dest).unwrap();
    assert_eq!(save.party().gold, 128);
    assert_eq!(save.party().ticks(), 12345);
    assert_eq!(save.header().playing_time, 12345);
    assert_eq!(save.archive().member("header.bin").unwrap()[100..], [123]);
    assert_eq!(
        save.archive().member("party.bin").unwrap()[super::party::PARTY_BIN_SIZE..],
        [234]
    );
    assert_eq!(save.archive().member_at(2).unwrap(), [3]);
    assert!(matches!(save.chunk("other.bin"), Some(std::borrow::Cow::Borrowed([4]))));
    assert!(save.runtime_state().is_none());
    std::fs::remove_file(src).unwrap();
    std::fs::remove_file(dest).unwrap();
    std::fs::remove_dir(root).unwrap();
}
