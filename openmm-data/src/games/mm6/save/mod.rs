//! MM6 native save-file parsers (header, party, character, clock).
//!
//! Each sub-module owns one binary chunk from a `.mm6` LOD save archive
//! and provides parse + round-trip serialization.

pub mod actors;
pub mod buffs;
pub mod character;
pub mod clock;
mod event_stats;
pub mod exploration;
pub mod file;
pub mod header;
pub mod inventory;
pub mod npc;
pub mod party;
pub mod rest;
mod snapshot;
pub mod travel;

// Convenience re-exports for common types.
pub use file::{SaveFile, list_saves};
pub use header::SaveHeader;
pub use party::SaveParty;

// Keep exact expectations for both reference templates. Quick Start can
// replace new.lod with a different named save, even on the same installation.
#[cfg(test)]
fn unnamed_template(save: &SaveFile) -> bool {
    save.get_file("header.bin").unwrap()[0] == 0
}

#[cfg(test)]
fn is_newsorpi(save: &SaveFile) -> bool {
    save.get_file("header.bin").unwrap().starts_with(b"NEWSORPI\0")
}

#[cfg(test)]
mod snapshot_tests {
    use super::*;
    #[test]
    fn native_snapshot_roundtrip() {
        let Some(path) = super::test_template() else { return };
        let src = path.as_path();
        let save = SaveFile::open(src).unwrap();
        let original = std::fs::read(src).unwrap();
        let mut h = save.header();
        let mut p = save.party();
        let mut npcs = save.npcs().unwrap();
        let npc = npcs.iter_mut().find(|npc| npc.id == 1).unwrap();
        npc.topics = [0, 296, 0];
        npc.location = 0;
        h.save_name = "Roundtrip".into();
        h.playing_time = 660225;
        p.gold = 123;
        p.characters[0].sync_conditions(5, 2579);
        let dir = std::env::temp_dir().join(format!("openmm-native-snapshot-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let out = dir.join("slot.mm6");
        SaveFile::open(src)
            .unwrap()
            .write_snapshot(&out, &h, &p, &npcs, b"state")
            .unwrap();
        let reloaded = SaveFile::open(&out).unwrap();
        assert!(
            SaveFile::open(src)
                .unwrap()
                .write_snapshot(&out, &save.header(), &save.party(), &[], b"")
                .is_err()
        );
        assert_eq!(SaveFile::open(&out).unwrap().party().gold, 123);
        std::fs::remove_file(out).unwrap();
        std::fs::remove_dir(dir).unwrap();
        assert!(original == std::fs::read(src).unwrap());
        let party = reloaded.party();
        assert_eq!(party.ticks(), 660225);
        assert_eq!(
            (
                party.year,
                party.month,
                party.week,
                party.day,
                party.hour,
                party.minute,
                party.second
            ),
            (1165, 0, 0, 1, 18, 59, 0)
        );
        assert_eq!(party.characters[0].condition_mask(), 5);
        assert_eq!(reloaded.header().playing_time, 660225);
        let npc = reloaded.npcs().unwrap().into_iter().find(|npc| npc.id == 1).unwrap();
        assert_eq!(npc.topics, [0, 296, 0]);
        assert_eq!(npc.location, 0);
        assert_eq!(reloaded.runtime_state().unwrap(), b"state");
        for name in save.list_files() {
            if !matches!(name.to_lowercase().as_str(), "party.bin" | "header.bin" | "npcdata.bin") {
                assert!(save.get_file(&name) == reloaded.get_file(&name), "{name}");
            }
        }
    }
}

#[cfg(test)]
pub(crate) fn test_template() -> Option<std::path::PathBuf> {
    let path = crate::find_path_case_insensitive(std::path::Path::new(&crate::get_data_path()), "new.lod")?;
    path.is_file().then_some(path)
}

#[cfg(test)]
pub(crate) fn test_save() -> Option<SaveFile> {
    Some(SaveFile::open(test_template()?).expect("open installed new.lod"))
}
