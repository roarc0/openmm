//! Optional checks against original installations. Never write into a game directory.
use super::{Archive, LodArchive, LodWriter};
use std::path::Path;

#[test]
fn patch_resizes_without_erasing_native_directory() {
    let Some(src) = crate::save::test_template() else {
        return;
    };
    let dst = std::env::temp_dir().join(format!("openmm-resize-{}.lod", std::process::id()));
    let before = LodArchive::open(&src).unwrap();
    let original = std::fs::read(&src).unwrap();
    LodWriter::patch(&src, &dst, &[("IMAGE.PCX", vec![42]), ("extra.bin", vec![1, 2])]).unwrap();
    let after = LodArchive::open(&dst).unwrap();
    let edited = std::fs::read(&dst).unwrap();
    std::fs::remove_file(dst).unwrap();
    assert!(after.get_file("image.pcx").unwrap() == [42]);
    assert_eq!(after.get_file("extra.bin").unwrap(), [1, 2]);
    assert_eq!(&edited[..276], &original[..276]);
    assert_eq!(&edited[276..280], &((edited.len() - 288) as u32).to_le_bytes());
    for (i, e) in before.list_files().iter().enumerate() {
        let offset = 288 + i * 32;
        assert_eq!(&original[offset..offset + 16], &edited[offset..offset + 16]);
        if !e.name.eq_ignore_ascii_case("image.pcx") {
            assert!(before.member_at(i) == after.member_at(i));
        }
    }
}

fn check_installation(path: &Path) {
    if !path.is_dir() {
        return;
    }
    let dir = crate::find_path_case_insensitive(path, "data")
        .filter(|p| p.is_dir())
        .unwrap_or_else(|| path.into());
    for entry in std::fs::read_dir(dir).unwrap() {
        let file = entry.unwrap().path();
        if !file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("lod")) {
            continue;
        }
        let archive = LodArchive::open(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        if file.file_name().is_some_and(|n| n.eq_ignore_ascii_case("EnglishD.lod"))
            && archive.version == crate::Version::MM8
            && archive.members().len() == 3450
        {
            assert!(archive.member("hammerhands_character-portrait.wav").is_some());
        }
        for (i, (entry, data)) in archive.members().enumerate() {
            assert_eq!(entry.size, data.len());
            assert!(archive.member(&entry.name).is_some());
            assert_eq!(archive.member_at(i).unwrap().as_ptr(), data.as_ptr());
        }
    }
}

#[test]
fn installed_archives_when_available() {
    check_installation(Path::new(&crate::get_data_path()));
    for (var, folder) in [("OPENMM_PATH_MM7", "mm7"), ("OPENMM_PATH_MM8", "mm8")] {
        let root = std::env::var_os(var)
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../data").join(folder));
        check_installation(&root);
    }
}
