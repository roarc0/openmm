//! High-level wrapper around an MM6 save LOD archive.
//!
//! Provides typed accessors for save chunks (header, party, clock)
//! and a `write_patched` helper for modifying saves.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use crate::assets::provider::archive::Archive;
use crate::assets::provider::archive::lod::LodArchive;
use image::DynamicImage;

use crate::Assets;
use crate::assets::GameData;
use crate::assets::provider::actors::{Actors, MapStateSnapshot};
use crate::utils::MapName;

use super::clock::SaveClock;
use super::header::SaveHeader;
use super::party::SaveParty;

pub(super) fn delta_name(map: &MapName) -> String {
    let file = map.filename();
    let stem = file.split('.').next().unwrap_or(&file);
    format!("{stem}.{}", if map.is_outdoor() { "ddm" } else { "dlv" })
}

/// An opened MM6 save file (.mm6 LOD archive).
pub struct SaveFile {
    pub(super) lod: LodArchive,
    /// Filename stem (slot name), e.g. `"save000"`, `"autosave"`, `"quiksave"`.
    pub slot: String,
    pub path: PathBuf,
}

impl SaveFile {
    /// Open a .mm6 save file from disk.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let path = path.as_ref().to_path_buf();
        let slot = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let lod = LodArchive::open(&path)?;
        if lod.version != crate::Version::MM6 {
            return Err("MM6 save data required".into());
        }
        // The infallible accessors below rely on these fixed-size native chunks.
        for (name, minimum) in [
            ("header.bin", super::header::HEADER_SIZE),
            ("party.bin", super::party::PARTY_BIN_SIZE),
        ] {
            let entry = lod
                .member(name)
                .ok_or_else(|| format!("{} missing {name}", path.display()))?;
            if entry.len() < minimum {
                return Err(format!(
                    "{}: {name} has {} bytes, expected at least {minimum}",
                    path.display(),
                    entry.len()
                )
                .into());
            }
        }
        Ok(Self { lod, slot, path })
    }

    /// Parse the save header from `header.bin`.
    pub fn header(&self) -> SaveHeader {
        let data = self
            .lod
            .member("header.bin")
            .unwrap_or_else(|| panic!("save '{}' missing header.bin", self.path.display()));
        SaveHeader::parse(data)
    }

    /// Parse the party data from `party.bin`.
    pub fn party(&self) -> SaveParty {
        let data = self
            .lod
            .member("party.bin")
            .unwrap_or_else(|| panic!("save '{}' missing party.bin", self.path.display()));
        SaveParty::parse(data)
    }

    /// Parse the clock data from `clock.bin`.
    pub fn clock(&self) -> SaveClock {
        self.lod
            .member("clock.bin")
            .map(SaveClock::parse)
            .unwrap_or_else(|| SaveClock::parse(&[]))
    }

    /// Decode the save screenshot (`image.pcx`), or `None` if absent/corrupt.
    pub fn screenshot(&self) -> Option<DynamicImage> {
        let data = self.lod.member("image.pcx")?;
        crate::assets::pcx::decode(data)
    }

    /// Raw, unmodified container. Includes unknown chunks and duplicate names.
    pub fn archive(&self) -> &LodArchive {
        &self.lod
    }

    /// Get a case-insensitive member, borrowing uncompressed chunks.
    pub fn chunk(&self, name: &str) -> Option<std::borrow::Cow<'_, [u8]>> {
        Some(crate::assets::lod_data::LodData::decode_or_raw(self.lod.member(name)?).1)
    }

    pub fn get_file(&self, name: &str) -> Option<Vec<u8>> {
        Some(self.chunk(name)?.into_owned())
    }
    pub fn get_file_ci(&self, name: &str) -> Option<Vec<u8>> {
        self.get_file(name)
    }

    /// List all file names in the save archive.
    pub fn list_files(&self) -> Vec<String> {
        self.lod.list_files().iter().map(|e| e.name.clone()).collect()
    }

    /// MM6 writes a 14-dword visit record last in both DLV and DDM
    /// (0x44FB74, 0x44FCB2). Its first two dwords hold the party clock.
    pub fn map_visit_ticks(&self, map: &MapName) -> Option<u64> {
        let name = delta_name(map);
        let data = self.chunk(&name)?;
        let visit = data.last_chunk::<56>()?;
        Some(u64::from_le_bytes(visit[..8].try_into().ok()?))
    }

    /// Load resolved actors for a map from the save's DDM/DLV data.
    /// Handles DDM vs DLV lookup (case-insensitive), decompression, and actor resolution.
    /// Returns `None` if no DDM/DLV exists for this map in the save.
    pub fn actors(
        &self,
        map_name: &str,
        assets: &Assets,
        state: Option<&MapStateSnapshot>,
        game_data: &GameData,
    ) -> Option<Actors> {
        // Strip .odm/.blv/.ddm/.dlv extension if present — callers may pass full filenames.
        let lower = map_name.to_ascii_lowercase();
        let stem = lower
            .rsplit_once('.')
            .filter(|(_, ext)| matches!(*ext, "odm" | "blv" | "ddm" | "dlv"))
            .map_or(lower.as_str(), |(stem, _)| stem);
        let ddm_name = format!("{}.ddm", stem);
        let dlv_name = format!("{}.dlv", stem);
        let (data, is_dlv) = if let Some(d) = self.chunk(&ddm_name) {
            (d, false)
        } else {
            let d = self.chunk(&dlv_name)?;
            (d, true)
        };

        log::info!(
            "loaded {} for '{}' from save '{}' ({} bytes)",
            if is_dlv { "DLV" } else { "DDM" },
            map_name,
            self.slot,
            data.len()
        );

        let raw_actors = if is_dlv {
            crate::assets::dlv::Dlv::parse_actors(&data)
        } else {
            crate::assets::ddm::Ddm::parse_from_data(&data)
        }
        .ok()?;
        let mut actors = Actors::from_raw_actors(assets, stem, &raw_actors, state, game_data).ok()?;
        actors.load_actions(&raw_actors);
        Some(actors)
    }

    /// Prefer the first header's map. Only infer from directory padding when
    /// the header is unusable and exactly one matching delta exists.
    pub fn detect_current_map(&self) -> Option<String> {
        let map = self.header().map_name.to_ascii_lowercase();
        if let Some((stem, "odm" | "blv")) = map.rsplit_once('.')
            && !stem.is_empty()
            && stem.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Some(stem.to_owned());
        }
        let entries = self.lod.list_files();
        let tail = entries
            .iter()
            .find(|e| e.name.eq_ignore_ascii_case("party.bin"))?
            .name_tail;
        let mut candidates = entries.iter().filter(|e| e.name_tail == tail).filter_map(|e| {
            let lower = e.name.to_ascii_lowercase();
            let (stem, "ddm" | "dlv") = lower.rsplit_once('.')? else {
                return None;
            };
            Some(stem.to_owned())
        });
        let first = candidates.next()?;
        candidates.next().is_none().then_some(first)
    }

    /// Write a patched copy of `src` save to `dest`, replacing named entries.
    ///
    /// Refuses to overwrite any existing path. Entries not in `overrides` are copied verbatim from `src`.
    pub fn write_patched<P: AsRef<Path>>(
        src: &Path,
        dest: P,
        overrides: &[(&str, Vec<u8>)],
    ) -> Result<(), Box<dyn Error>> {
        Self::open(src)?.publish(dest.as_ref(), overrides)
    }
}

/// Open all `.mm6` save files from `dir`, sorted by slot name.
///
/// Sort order: autosave first, then quiksave, then alphabetical.
pub fn list_saves<P: AsRef<Path>>(dir: P) -> Vec<SaveFile> {
    let dir = dir.as_ref();
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };

    let mut saves: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("mm6"))
                .unwrap_or(false)
        })
        .map(|e| {
            let stem = e
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            (stem, e.path())
        })
        .collect();

    saves.sort_by(|a, b| save_slot_order(&a.0).cmp(&save_slot_order(&b.0)));

    saves.into_iter().filter_map(|(_, p)| SaveFile::open(&p).ok()).collect()
}

/// Keep the latest timestamped quicksave visible above older slots.
pub fn save_slot_order(slot: &str) -> (u8, std::cmp::Reverse<&str>, &str) {
    use std::cmp::Reverse;
    match slot {
        s if s.starts_with("autosave") => (0, Reverse(""), s),
        s if s.starts_with("quiksave") => (1, Reverse(s), ""),
        s => (2, Reverse(""), s),
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn open_new_lod() {
        let Some(save) = crate::save::test_save() else { return };
        let header = save.header();
        assert_eq!(
            header.map_name,
            if crate::save::is_newsorpi(&save) {
                "outE3.odm"
            } else {
                "oute3.odm"
            }
        );
    }

    #[test]
    fn party_access() {
        let Some(save) = crate::save::test_save() else { return };
        let party = save.party();
        // new.lod default starting gold
        assert!(party.gold > 0, "gold should be positive");
    }

    #[test]
    fn clock_access() {
        let Some(save) = crate::save::test_save() else { return };
        let clock = save.clock();
        let bytes = clock.to_bytes();
        assert_eq!(bytes.len(), super::super::clock::CLOCK_SIZE);
    }

    #[test]
    fn list_files_new_lod() {
        let Some(save) = crate::save::test_save() else { return };
        let files = save.list_files();
        assert!(files.iter().any(|f| f == "header.bin"), "should contain header.bin");
        assert!(files.iter().any(|f| f == "clock.bin"), "should contain clock.bin");
    }

    #[test]
    fn get_file_ci_ddm() {
        let Some(save) = crate::save::test_save() else { return };
        // case-insensitive lookup should find DDM regardless of case
        let lower = save.get_file_ci("oute3.ddm");
        let upper = save.get_file_ci("OUTE3.DDM");
        assert!(lower.is_some(), "lowercase DDM lookup should succeed");
        assert!(upper.is_some(), "uppercase DDM lookup should succeed");
        assert_eq!(lower.unwrap().len(), upper.unwrap().len());
    }
}

#[cfg(test)]
mod native_tests {
    use super::*;
    use crate::utils::time;

    #[test]
    fn patch_only_changes_requested_native_bytes() {
        let Some(path) = crate::save::test_template() else {
            return;
        };
        let src = path.as_path();
        let save = SaveFile::open(src).unwrap();
        let mut expected = fs::read(src).unwrap();
        let mut p = save.party();
        let raw = save.get_file("party.bin").unwrap();
        assert!(p.to_bytes() == raw, "unchanged party must preserve padding");
        let pos = expected.windows(raw.len()).position(|v| v == raw).unwrap();
        if crate::save::is_newsorpi(&save) {
            assert_eq!((raw[0xfd], raw[0x13d], raw[0x14c]), (0x7e, 0xe0, 0xf1));
            assert_eq!(&p.quest_bits[..6], &[1, 2, 3, 4, 5, 6]);
            assert_eq!(&p.autonote_bits[..3], &[1, 2, 3]);
            assert!(p.autonote_bits.contains(&128));
            assert_eq!(
                save.list_files()
                    .iter()
                    .filter(|n| n.eq_ignore_ascii_case("header.bin"))
                    .count(),
                2
            );
        }
        p.quest_bits.retain(|&b| b != 81);
        p.quest_bits.push(82);
        expected[pos + 0x107] = (expected[pos + 0x107] & !0x40) | 0x20;
        let mut h = save.header();
        let original = h.to_bytes();
        let first = expected.windows(original.len()).position(|v| v == original).unwrap();
        h.playing_time += 1;
        expected[first + 40..first + 48].copy_from_slice(&h.playing_time.to_le_bytes());
        let tmp = std::env::temp_dir().join(format!("openmm-native-{}.mm6", std::process::id()));
        SaveFile::write_patched(
            src,
            &tmp,
            &[("PARTY.BIN", p.to_bytes()), ("header.bin", h.to_bytes().to_vec())],
        )
        .unwrap();
        let actual = fs::read(&tmp).unwrap();
        let patched = SaveFile::open(&tmp).unwrap();
        fs::remove_file(tmp).unwrap();
        assert!(actual == expected, "unrelated bytes changed or update missing");
        assert!(patched.party().quest_bits.contains(&82));
        assert_eq!(patched.header().playing_time, h.playing_time);
    }

    #[test]
    fn installed_saves_match_calendar_and_map() {
        let data = PathBuf::from(crate::get_data_path());
        let dir = data.parent().unwrap().join("Saves");
        // Personal slots are optional. The template checks above always run.
        if !dir.exists() {
            return;
        }
        for path in fs::read_dir(dir)
            .unwrap()
            .map(Result::unwrap)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mm6")))
        {
            let save = SaveFile::open(path).unwrap();
            let header = save.header();
            let party = save.party();
            let m = time::save_minutes(header.playing_time);
            assert_eq!(
                time::date(m),
                (party.year as u32, party.month as u32 + 1, party.day as u32 + 1),
                "{}",
                save.slot
            );
            assert_eq!(
                (time::hour(m), time::minute(m)),
                (party.hour as u32, party.minute as u32)
            );
            assert_eq!(
                save.detect_current_map().unwrap(),
                header.map_stem().to_ascii_lowercase()
            );
            assert!(party.to_bytes() == save.get_file("party.bin").unwrap());
            if header.playing_time == 660225 {
                assert!(party.quest_bits.contains(&82));
                assert!(!party.quest_bits.contains(&81));
                assert!(party.characters.iter().flat_map(|c| c.item_ids()).any(|id| id == 505));
            }
        }
    }

    #[test]
    fn reject_missing_and_short_required_members() {
        let path = std::env::temp_dir().join(format!("openmm-short-{}.mm6", std::process::id()));
        let mut writer = crate::assets::LodWriter::new(crate::assets::provider::archive::lod::Version::MM6);
        writer.add_file("header.bin", vec![0; 100]);
        writer.save(&path).unwrap();
        let missing = SaveFile::open(&path);
        writer.add_file("party.bin", vec![0; 64719]);
        writer.save(&path).unwrap();
        let short = SaveFile::open(&path);
        fs::remove_file(path).unwrap();
        assert!(missing.is_err() && short.is_err());
    }

    #[test]
    fn western_names_preserve_padding() {
        let mut character = [0; super::super::character::CHARACTER_SIZE];
        character[1..5].copy_from_slice(&[0x41, 0xe9, 0, 9]);
        let parsed = super::super::character::SaveCharacter::parse(&character);
        assert_eq!(parsed.name, "Aé");
        assert!(parsed.to_bytes() == character);
        let mut raw = [0; 100];
        raw[..4].copy_from_slice(&[0x41, 0xe9, 0, 9]);
        let mut header = SaveHeader::parse(&raw);
        assert_eq!(header.save_name, "Aé");
        assert_eq!(header.to_bytes(), raw);
        header.save_name = "Léa".into();
        assert_eq!(&header.to_bytes()[..4], b"L\xe9a\0");
    }
}

#[test]
fn native_patch_cannot_clobber_existing_slot() {
    let Some(path) = crate::save::test_template() else {
        return;
    };
    let src = path.as_path();
    let dest = std::env::temp_dir().join(format!("openmm-preserve-{}.mm6", std::process::id()));
    std::fs::File::create_new(&dest).unwrap();
    std::fs::write(&dest, b"previous save").unwrap();
    let result = SaveFile::write_patched(src, &dest, &[]);
    let bytes = std::fs::read(&dest).unwrap();
    std::fs::remove_file(dest).unwrap();
    assert!(result.is_err());
    assert!(bytes == b"previous save");
}

#[test]
fn newest_quicksave_is_first_after_autosave() {
    let mut slots = ["quiksave-20261224", "save000", "quiksave-20261226", "autosave"];
    slots.sort_by_key(|s| save_slot_order(s));
    assert_eq!(slots, ["autosave", "quiksave-20261226", "quiksave-20261224", "save000"]);
}

#[test]
fn invalid_patch_leaves_no_visible_or_partial_slot() {
    let Some(src) = crate::save::test_template() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("openmm-reject-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let result = SaveFile::write_patched(&src, dir.join("slot.mm6"), &[("header.bin", vec![0; 99])]);
    assert!(result.is_err());
    std::fs::remove_dir(dir).unwrap();
}
