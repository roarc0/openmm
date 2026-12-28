use super::*;

#[test]
fn interrupted_preview_never_shows_the_previous_checkpoint() {
    let dir = std::env::temp_dir().join(format!(
        "openmm-preview-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let source = super::super::test_template(&dir);
    let original = fs::read(&source).unwrap();
    let save = ActiveSave::from_file(source.clone()).unwrap();
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut time = GameTime::default();
    super::super::load::populate_state_from_save(&save, &mut world, &mut party, &mut time);
    let mut slot = slots::Destination {
        slot: 1,
        name: "Journey".into(),
        overwrite: false,
    };
    let feet = Transform::default();
    world.game_vars.gold = 100;
    let path = publish(&dir, save, &world, &party, &time, feet, Some(&slot)).unwrap();
    let first = image::RgbImage::from_pixel(150, 112, image::Rgb([20, 40, 60]));
    embed_preview(&path, revision(&path).unwrap(), &first).unwrap();
    assert_eq!(SaveFile::open(&path).unwrap().screenshot().unwrap().to_rgb8(), first);

    // Resume from the pictured slot and replace it before the next capture arrives.
    let resumed = ActiveSave::from_file(path.clone()).unwrap();
    assert_eq!(resumed.party.gold, 100);
    world.game_vars.gold = 200;
    world.map.name = openmm_data::utils::MapName::try_from("d01.blv").unwrap();
    slot.overwrite = true;
    publish(&dir, resumed, &world, &party, &time, feet, Some(&slot)).unwrap();
    let latest = ActiveSave::from_file(path.clone()).unwrap();
    assert_eq!(latest.party.gold, 200);
    assert_eq!(latest.map_name, world.map.name);
    let screenshot = || SaveFile::open(&path).unwrap().screenshot().unwrap().to_rgb8();
    assert_eq!(screenshot().get_pixel(0, 0), &image::Rgb([0; 3]));

    // A previous process may have stopped while staging its preview.
    let abandoned = path.with_extension("preview.tmp");
    fs::write(&abandoned, b"unfinished").unwrap();
    let second = image::RgbImage::from_pixel(150, 112, image::Rgb([70, 80, 90]));
    embed_preview(&path, revision(&path).unwrap(), &second).unwrap();
    assert_eq!(screenshot(), second);
    assert_eq!(fs::read(abandoned).unwrap(), b"unfinished");
    assert_eq!(fs::read(source).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}

const INTERRUPT_DIR: &str = "OPENMM_TEST_INTERRUPT_REPLACEMENT";

pub(super) fn stop_before_replace(dir: &Path) {
    if std::env::var_os(INTERRUPT_DIR).as_deref() == Some(dir.as_os_str()) {
        // Leave the validated staging file behind without unwinding the writer.
        std::process::exit(77);
    }
}

#[test]
fn interrupted_replacement_reloads_the_last_complete_slot() {
    let child = std::env::var_os(INTERRUPT_DIR);
    let dir = child.as_ref().map(PathBuf::from).unwrap_or_else(|| {
        std::env::temp_dir().join(format!(
            "openmm-interrupt-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros()
        ))
    });
    let source = if child.is_some() {
        dir.join("source.mm6")
    } else {
        super::super::test_template(&dir)
    };
    let original = fs::read(&source).unwrap();
    let save = ActiveSave::from_file(source.clone()).unwrap();
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut time = GameTime::default();
    super::super::load::populate_state_from_save(&save, &mut world, &mut party, &mut time);
    let mut slot = slots::Destination {
        slot: 2,
        name: "Journey".into(),
        overwrite: child.is_some(),
    };
    let feet = Transform::default();
    world.game_vars.gold = if child.is_some() { 200 } else { 100 };
    party.members[0].hp = if child.is_some() { 8 } else { 5 };
    let path = publish(&dir, save.clone(), &world, &party, &time, feet, Some(&slot)).unwrap();
    assert!(child.is_none(), "child published the replacement");
    let before = fs::read(&path).unwrap();
    let test = concat!(
        module_path!(),
        "::interrupted_replacement_reloads_the_last_complete_slot"
    )
    .split_once("::")
    .unwrap()
    .1;
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test])
        .env(INTERRUPT_DIR, &dir)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(77), "{output:?}");

    let stats = |file| {
        let party = ActiveSave::from_file(file).unwrap().party;
        (party.gold, party.characters[0].hp)
    };
    let pending = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|ext| ext == "tmp"))
        .unwrap();
    assert_eq!(stats(pending), (200, 8));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(stats(path.clone()), (100, 5));
    // Only the source and confirmed slot appear, even with a valid pending archive.
    assert_eq!(openmm_data::save::file::list_saves(&dir).len(), 2);

    slot.overwrite = true;
    world.game_vars.gold = 300;
    publish(&dir, save, &world, &party, &time, feet, Some(&slot)).unwrap();
    assert_eq!(stats(path), (300, 5));
    assert_eq!(fs::read(source).unwrap(), original);
    fs::remove_dir_all(dir).unwrap();
}
