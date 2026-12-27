use super::*;
#[test]
fn patch_resizes_without_erasing_native_directory() {
    let Some(src) = crate::save::test_template() else {
        return;
    };
    let dst = std::env::temp_dir().join(format!("openmm-resize-{}.lod", std::process::id()));
    let before = LodArchive::open(&src).unwrap();
    LodWriter::patch(&src, &dst, &[("IMAGE.PCX", vec![42]), ("extra.bin", vec![1, 2])]).unwrap();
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
            assert!(before.member_at(i) == after.member_at(i));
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

// Independent of LodWriter so matching reader/writer mistakes cannot mask a wrong layout.
fn fixture(tag: &str, width: usize, fields: usize) -> Vec<u8> {
    let mut bytes = vec![0; 320 + width];
    bytes[..4].copy_from_slice(b"LOD\0");
    bytes[4..4 + tag.len()].copy_from_slice(tag.as_bytes());
    bytes[172] = u8::from(!tag.starts_with("Game"));
    Le::write_u32(&mut bytes[272..], 320);
    Le::write_u32(&mut bytes[276..], width as u32 + 2);
    bytes[284] = 1;
    bytes[300] = 42;
    bytes[320..336].copy_from_slice(b"0123456789abcdef");
    if width == 76 {
        bytes[360] = 123;
    }
    Le::write_u32(&mut bytes[320 + fields..], width as u32);
    Le::write_u32(&mut bytes[324 + fields..], 2);
    bytes.extend_from_slice(b"zztrailer");
    bytes
}

#[test]
fn respects_relative_offsets_and_preserves_opaque_fields() {
    for (tag, version, width, fields) in [
        ("MMVII", Version::MM7, 32, 16),
        ("MMVIII", Version::MM8, 76, 64),
        ("GameMMVIII", Version::MM8, 32, 16),
    ] {
        let bytes = fixture(tag, width, fields);
        let archive = LodArchive::from_bytes(bytes).unwrap();
        assert_eq!(archive.version, version);
        let name = "0123456789ABCDEF";
        assert_eq!(archive.member(name).unwrap(), b"zz");
        let bytes = archive
            .into_patched(&[(name, b"long"), ("more", b"1"), ("MORE", b"2")])
            .unwrap();
        assert_eq!(bytes[300], 42);
        if width == 76 {
            assert_eq!(bytes[360], 123);
        }
        assert!(bytes.ends_with(b"trailer"));
        let archive = LodArchive::from_bytes(bytes).unwrap();
        assert_eq!(archive.members().len(), 2);
        assert_eq!(archive.member(name).unwrap(), b"long");
        assert_eq!(archive.member("more").unwrap(), b"2");
    }
}

#[test]
fn reject_truncated_and_invalid_mm8() {
    let bytes = fixture("MMVIII", 76, 64);
    for end in 0..398 {
        assert!(LodArchive::from_bytes(bytes[..end].to_vec()).is_err());
    }
    for (pos, value) in [(172, 2), (272, u32::MAX), (384, 75), (388, u32::MAX)] {
        let mut bad = bytes.clone();
        Le::write_u32(&mut bad[pos..], value);
        assert!(LodArchive::from_bytes(bad).is_err());
    }
}

#[test]
fn writer_layouts_and_duplicate_names() {
    for (version, tag, width, fields) in [
        (Version::MM6, "GameMMVI", 32, 16),
        (Version::MM7, "MMVII", 32, 16),
        (Version::MM8, "MMVIII", 76, 64),
    ] {
        let mut writer = LodWriter::new(version).with_root("maps");
        writer.add_file("A", vec![1]).add_file("a", vec![2]);
        let bytes = writer.into_bytes().unwrap();
        assert_eq!(&bytes[4..4 + tag.len()], tag.as_bytes());
        assert_eq!(Le::read_u32(&bytes[172..]), 1);
        assert_eq!(Le::read_u32(&bytes[288 + fields..]), 2 * width);
        let ptr = bytes.as_ptr();
        let bytes = LodArchive::from_bytes(bytes)
            .unwrap()
            .into_patched(&[("a", &[3])])
            .unwrap();
        assert_eq!(ptr, bytes.as_ptr());
        let archive = LodArchive::from_bytes(bytes).unwrap();
        assert_eq!(archive.member("A").unwrap(), [3]);
        assert_eq!(archive.member_at(1).unwrap(), [2]);
    }
}

#[test]
fn aliased_entries_are_independent_after_patch() {
    let mut writer = LodWriter::new(Version::MM6);
    writer.add_file("a", vec![1]).add_file("b", vec![2]);
    let mut bytes = writer.into_bytes().unwrap();
    Le::write_u32(&mut bytes[336..], 64);
    let bytes = LodArchive::from_bytes(bytes)
        .unwrap()
        .into_patched(&[("a", &[3])])
        .unwrap();
    let archive = LodArchive::from_bytes(bytes).unwrap();
    assert_eq!(archive.member("a").unwrap(), [3]);
    assert_eq!(archive.member("b").unwrap(), [1]);
}

#[test]
fn invalid_names_and_create_new_never_destroy_destination() {
    let path = std::env::temp_dir().join(format!("openmm-create-{}.lod", std::process::id()));
    let writer = LodWriter::new(Version::MM6);
    writer.save_new(&path).unwrap();
    let original = std::fs::read(&path).unwrap();
    assert!(writer.with_root("changed").save_new(&path).is_err());
    for name in ["", "bad\0name", "0123456789abcdef", "éééééééé"] {
        assert!(LodWriter::new(Version::MM6).add_file(name, vec![]).save(&path).is_err());
    }
    assert_eq!(std::fs::read(&path).unwrap(), original);
    std::fs::remove_file(path).unwrap();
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
    for var in ["OPENMM_PATH_MM7", "OPENMM_PATH_MM8"] {
        if let Some(root) = std::env::var_os(var) {
            check_installation(Path::new(&root));
        }
    }
}
