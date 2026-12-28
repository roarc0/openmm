//! Publish validated local checkpoints without modifying imported archives.
pub(crate) mod autosave;
use super::{ActiveSave, slots};
use crate::mm6::game::{
    player::{Player, PlayerSettings, party::Party},
    state::{GameTime, WorldState},
    ui::UiState,
};
use crate::mm6::screens::ui_assets::UiAssets;
use bevy::{prelude::*, render::view::screenshot::ScreenshotCaptured};
use openmm_data::save::file::SaveFile;
use std::{
    fs,
    path::{Path, PathBuf},
};

type SaveResult<T> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn checkpoint_reloads_live_values_without_overwriting_source() {
    let dir = std::env::temp_dir().join(format!(
        "openmm-checkpoint-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let source = super::test_template(&dir);
    let before = fs::read(&source).unwrap();
    let mut save = ActiveSave::from_file(source.clone()).unwrap();
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut time = GameTime::default();
    super::load::populate_state_from_save(&save, &mut world, &mut party, &mut time);
    world.map.name = openmm_data::utils::MapName::try_from("d01.blv").unwrap();
    world
        .game_vars
        .dead_actor_ids
        .entry("oute3".to_string())
        .or_default()
        .insert(88);
    world.game_vars.map_vars[17] = 2;
    world
        .game_vars
        .indoor_exploration
        .entry("d01.blv".into())
        .or_default()
        .reveal(29);
    world
        .game_vars
        .exploration
        .entry("oute3".into())
        .or_default()
        .visit(45, 70);
    world
        .game_vars
        .indoor_lights
        .entry("oracle".into())
        .or_default()
        .insert(12, false);
    party.active = 2;
    world.game_vars.gold = 654;
    world.game_vars.bank_gold = 123;
    world.game_vars.quest_bits.insert(62);
    world.game_vars.npc_topics.insert((1, 1), 123);
    world.game_vars.npc_locations.insert(1, 111);
    party.members[2].hp = 7;
    party.members[2].conditions = 2;
    save.party.characters[0].recovery_delay = 53;
    let transform =
        Transform::from_xyz(213., 200., -86.).with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
    time.advance_minutes(137);
    world.game_vars.last_store_refill = 123456;
    let file = write_checkpoint(&dir, &save, &world, &party, &time, &transform, 150.).unwrap();
    let other = write_checkpoint(&dir, &save, &world, &party, &time, &transform, 150.).unwrap();
    assert_ne!(other, file);
    let preview = image::RgbImage::from_pixel(150, 112, image::Rgb([251, 42, 99]));
    embed_preview(&file, revision(&file).unwrap(), &preview).unwrap();
    let restored = ActiveSave::from_file(file.clone()).unwrap();
    assert_eq!(restored.header.playing_time, time.ticks() as i64);
    assert_eq!(restored.session.variables.last_store_refill, 123456);
    assert_eq!(SaveFile::open(&file).unwrap().screenshot().unwrap().to_rgb8(), preview);
    assert_eq!(restored.party.position, [213, 86, 50]);
    assert_eq!(restored.party.direction, 1024);
    assert_eq!(restored.party.ticks(), time.ticks());
    assert_eq!(restored.party.characters[0].recovery_delay, 53);
    assert_eq!(restored.party.characters[2].condition_mask(), 2);
    assert_eq!(restored.party.characters[2].hp, 7);
    assert_eq!(restored.party.gold, 654);
    assert_eq!(restored.party.bank_gold, 123);
    assert!(restored.party.quest_bits.contains(&62));
    assert_eq!(restored.map_name, world.map.name);
    let npc = restored.npcs.iter().find(|npc| npc.id == 1).unwrap();
    assert_eq!((npc.location, npc.topics[1]), (111, 123));
    super::load::populate_state_from_save(&restored, &mut world, &mut party, &mut time);
    assert!(world.game_vars.indoor_exploration["d01.blv"].seen(29));
    let delta = SaveFile::open(&file).unwrap().get_file_ci("d01.dlv").unwrap();
    assert_ne!(delta[8 + 29 / 8] & (0x80 >> (29 % 8)), 0);
    assert_eq!(party.active, 2);
    assert_eq!(world.game_vars.map_vars[17], 2);
    assert_eq!(
        world.game_vars.exploration["oute3"].visibility(45, 70),
        openmm_data::save::exploration::Visibility::Clear
    );
    assert_eq!(world.game_vars.last_visit[&world.map.name.to_string()], time.ticks());
    assert!(!world.game_vars.indoor_lights["oracle"][&12]);
    assert!(world.game_vars.dead_actor_ids["oute3"].contains(&88));
    assert_eq!(world.game_vars.bank_gold, 123);
    let mut slot = slots::Destination {
        slot: 2,
        name: "Janice’s Key".into(),
        overwrite: false,
    };
    let feet = player_feet(transform, 150.);
    let named = publish(&dir, save.clone(), &world, &party, &time, feet, Some(&slot)).unwrap();
    assert_eq!(named, dir.join("openmm-slot-002.mm6"));
    assert_eq!(SaveFile::open(&named).unwrap().header().save_name, slot.name);
    let earlier = revision(&named).unwrap();
    slot.name = "Goblinwatch".into();
    assert!(publish(&dir, save.clone(), &world, &party, &time, feet, Some(&slot)).is_err());
    assert_eq!(SaveFile::open(&named).unwrap().header().save_name, "Janice’s Key");
    slot.overwrite = true;
    publish(&dir, save.clone(), &world, &party, &time, feet, Some(&slot)).unwrap();
    assert_eq!(SaveFile::open(&named).unwrap().header().save_name, slot.name);
    let current = fs::read(&named).unwrap();
    embed_preview(&named, earlier, &preview).unwrap();
    assert_eq!(fs::read(&named).unwrap(), current);
    assert!(check_directory(&dir.join("."), Some(&dir)).is_err());
    fs::remove_file(named).unwrap();
    assert_eq!(before, fs::read(&source).unwrap());
    fs::remove_file(source).unwrap();
    fs::remove_file(file).unwrap();
    fs::remove_file(other).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(test)]
mod interruption;

#[cfg(test)]
pub(crate) fn write_checkpoint(
    dir: &Path,
    active: &ActiveSave,
    world: &WorldState,
    party: &Party,
    time: &GameTime,
    transform: &Transform,
    eye_height: f32,
) -> SaveResult<PathBuf> {
    publish(
        dir,
        active.clone(),
        world,
        party,
        time,
        player_feet(*transform, eye_height),
        None,
    )
}

fn player_feet(mut camera: Transform, eye_height: f32) -> Transform {
    camera.translation.y -= eye_height;
    camera
}

fn check_directory(dir: &Path, installed: Option<&Path>) -> SaveResult<()> {
    if let Some(installed) = installed
        && dir.canonicalize()? == installed.canonicalize()?
    {
        return Err("local saves directory points to installed MM6 saves".into());
    }
    Ok(())
}

fn publish(
    dir: &Path,
    mut snapshot: ActiveSave,
    world: &WorldState,
    party: &Party,
    time: &GameTime,
    feet: Transform,
    destination: Option<&slots::Destination>,
) -> SaveResult<PathBuf> {
    snapshot.update_from_transform(&feet);
    let stamp = chrono::Local::now();
    snapshot.header.save_name = destination
        .map(|slot| slot.name.clone())
        .unwrap_or_else(|| stamp.format("OMM %m/%d %H:%M:%S").to_string());
    let name = destination
        .map(slots::Destination::stem)
        .unwrap_or_else(|| stamp.format("openmm-%Y%m%d-%H%M%S-%f").to_string());
    freeze(&mut snapshot, world, party, time);
    commit(dir, snapshot, &name, destination.is_some_and(|slot| slot.overwrite))
}

// Capture the source before a transition changes the clock, party or map.
fn freeze(snapshot: &mut ActiveSave, world: &WorldState, party: &Party, time: &GameTime) {
    snapshot.update_map(&world.map.name);
    let vars = &world.game_vars;
    let data = &mut snapshot.party;
    data.set_ticks(time.ticks());
    data.set_airborne(vars.flying && world.map.name.is_outdoor());
    data.gold = vars.gold;
    data.food = vars.food;
    data.reputation = vars.reputation;
    data.bank_gold = vars.bank_gold;
    data.quest_bits = vars.quest_bits.iter().copied().collect();
    data.autonote_bits = vars.autonotes.iter().copied().collect();
    for (saved, member) in data.characters.iter_mut().zip(&party.members) {
        saved.name.clone_from(&member.name);
        saved.class = member.class.id();
        saved.level = i16::from(member.level);
        saved.hp = i32::from(member.hp);
        saved.sp = i32::from(member.sp);
        saved.experience = member.experience;
        saved.skill_points = member.skill_points;
        saved.base_stats = member.base_attrs;
        saved.stat_bonuses = member.attr_bonuses;
        saved.skills = member.skills;
        saved.resistances = member.resistances;
        saved.resistance_bonuses = member.resistance_bonuses;
        saved.sync_conditions(member.conditions, time.total_minutes());
    }
    snapshot.session.separate_indoor_rosters = true;
    snapshot.session.active = party.active;
    snapshot.session.variables = vars.clone();
    snapshot
        .session
        .variables
        .last_visit
        .insert(world.map.name.to_string(), time.ticks());
}

fn commit(dir: &Path, mut snapshot: ActiveSave, name: &str, overwrite: bool) -> SaveResult<PathBuf> {
    let stamp = chrono::Local::now();
    let mut session = snapshot.session;
    let vars = &session.variables;
    let data = &snapshot.party;
    snapshot.header.playing_time = i64::try_from(data.ticks())?;
    let source = SaveFile::open(&snapshot.path)?;
    let mut chunks = source.native_chunks(&snapshot.header, data)?;
    // A resumed archive can carry a picture of a different map. Keep a valid
    // native PCX if readback never finishes, without inheriting that scene.
    if source.archive().member("image.pcx").is_some() {
        let blank = openmm_data::assets::pcx::encode_preview(&image::RgbImage::new(150, 112))
            .ok_or("invalid preview dimensions")?;
        chunks.push(("image.pcx", blank));
    }
    if !snapshot.npcs.is_empty() {
        for npc in &mut snapshot.npcs {
            if !npc.hired
                && let Some(&loc) = vars.npc_locations.get(&npc.id)
            {
                npc.location = loc;
            }
            for (i, topic) in npc.topics.iter_mut().enumerate() {
                if let Some(&value) = vars.npc_topics.get(&(npc.id, i as u8)) {
                    *topic = value;
                }
            }
        }
        let bytes = source.updated_npcs(&snapshot.npcs).ok_or("invalid NPC data")?;
        chunks.push(("npcdata.bin", bytes));
    }
    fs::create_dir_all(dir)?;
    check_directory(dir, slots::original_saves_dir().as_deref())?;
    let file = dir.join(format!("{name}.mm6"));
    let pending = dir.join(format!(".{name}-{}.tmp", stamp.timestamp_micros()));
    // The data writer creates the staging file exclusively. Only clean up a file we own.
    let mut maps = std::collections::BTreeMap::<&str, openmm_data::save::actors::MapUpdates>::new();
    let ground = session.ground_updates(&source);
    for (map, update) in &ground {
        maps.entry(map).or_default().ground = Some(update);
    }
    chunks.push((super::SESSION_ENTRY, ron::to_string(&session)?.into_bytes()));
    if !session.fresh_maps {
        for (map, mask) in &session.variables.indoor_exploration {
            maps.entry(map).or_default().outlines = Some(mask);
        }
        for (map, actors) in session.actors.native_updates() {
            maps.entry(map).or_default().actors = actors;
        }
        for ((map, id), chest) in &session.chests {
            maps.entry(map).or_default().chests.push((*id, chest));
        }
    }
    source.publish_checkpoint(&pending, &chunks, maps)?;
    let result = (|| -> SaveResult<()> {
        let check = SaveFile::open(&pending)?;
        if chunks
            .iter()
            .any(|(key, bytes)| check.get_file_ci(key).as_ref() != Some(bytes))
            || ActiveSave::from_file(pending.clone())?.map_name != snapshot.map_name
        {
            return Err("checkpoint validation failed".into());
        }
        fs::File::open(&pending)?.sync_all()?;
        // Exclusive publication protects empty slots if another writer races us.
        // Confirmed replacement is atomic and never uses an imported archive path.
        if overwrite && file.exists() {
            if fs::symlink_metadata(&file)?.file_type().is_symlink() {
                return Err("refusing to overwrite a linked save".into());
            }
            SaveFile::open(&file)?;
            #[cfg(test)]
            interruption::stop_before_replace(dir);
            fs::rename(&pending, &file)?;
        } else {
            fs::hard_link(&pending, &file)?;
        }
        Ok(())
    })();
    let _ = fs::remove_file(pending);
    result?;
    Ok(file)
}

// Readback can finish after a second save to the same slot. Atomic
// replacement changes the inode even on filesystems with coarse timestamps.
#[derive(PartialEq, Eq)]
struct Revision {
    modified: std::time::SystemTime,
    length: u64,
    #[cfg(unix)]
    inode: u64,
}

fn revision(path: &Path) -> std::io::Result<Revision> {
    let metadata = fs::symlink_metadata(path)?;
    Ok(Revision {
        modified: metadata.modified()?,
        length: metadata.len(),
        #[cfg(unix)]
        inode: std::os::unix::fs::MetadataExt::ino(&metadata),
    })
}

/// Only update the newly published local checkpoint. If capture or encoding
/// fails, the durable gameplay snapshot remains available without the preview.
fn embed_preview(path: &Path, expected: Revision, preview: &image::RgbImage) -> SaveResult<()> {
    if revision(path)? != expected {
        return Ok(());
    }
    let bytes = openmm_data::assets::pcx::encode_preview(preview).ok_or("invalid preview dimensions")?;
    // An interrupted capture must not reserve this slot's staging name forever.
    let pending = path.with_extension(format!(
        "preview-{}-{}.tmp",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    SaveFile::write_patched(path, &pending, &[("image.pcx", bytes)])?;
    let result = revision(path).and_then(|current| {
        if current == expected {
            fs::rename(&pending, path)?;
        }
        Ok(())
    });
    let _ = fs::remove_file(pending);
    Ok(result?)
}

/// Capture only the world rectangle, excluding the party HUD and controls.
/// Publishing the archive independently keeps the save usable without GPU readback.
fn thumbnail(path: PathBuf) -> impl FnMut(On<ScreenshotCaptured>, ResMut<UiAssets>) {
    let mut expected = revision(&path).ok();
    move |captured, mut assets| {
        let Some(expected) = expected.take() else {
            return;
        };
        let Ok(frame) = captured.image.clone().try_into_dynamic() else {
            return;
        };
        let (w, h) = (frame.width(), frame.height());
        let view = frame.crop_imm(w * 8 / 640, h * 8 / 480, w * 460 / 640, h * 344 / 480);
        let preview = view.resize_exact(150, 112, image::imageops::FilterType::Triangle);
        if let Err(err) = embed_preview(&path, expected, &preview.to_rgb8()) {
            warn!("Could not encode save preview: {err}");
        } else if let Some(slot) = path.file_stem().and_then(|name| name.to_str()) {
            assets.invalidate_save_preview(slot);
        }
    }
}

pub(crate) fn checkpoint(
    In(destination): In<slots::Destination>,
    doors: Option<Res<crate::mm6::game::map::indoor::BlvDoors>>,
    mut commands: Commands,
    mut save: ResMut<ActiveSave>,
    current: Res<crate::mm6::game::map::CurrentMap>,
    actors: super::actors::LiveActors,
    drops: super::LiveDrops,
    world: Res<WorldState>,
    party: Res<Party>,
    clock: Res<GameTime>,
    player: Single<&Transform, With<Player>>,
    camera: Query<&Transform, With<crate::mm6::game::player::PlayerCamera>>,
    settings: Res<PlayerSettings>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
) {
    if let Ok(camera) = camera.single() {
        let (_, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        save.party.look_angle = crate::mm6::game::map::coords::bevy_to_mm6_pitch(pitch);
    }
    save.session.actors.record(&current.0, &actors);
    if let Some(doors) = doors {
        save.record_doors(&current.0, &doors);
    }
    let mut snapshot = save.clone();
    snapshot.store_drops(&current.0, &drops);
    let text = match publish(
        &slots::local_saves_dir(),
        snapshot,
        &world,
        &party,
        &clock,
        player_feet(**player, settings.eye_height),
        Some(&destination),
    ) {
        Ok(path) => {
            info!("Saved {}", path.display());
            commands
                .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                .observe(thumbnail(path));
            "Game saved"
        }
        Err(err) => {
            error!("Failed to save: {err}");
            "Could not save game"
        }
    };
    ui.footer.set_status(text, 3., time.elapsed_secs_f64());
}
