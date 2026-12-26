//! Translate live Bevy state to a fresh local save without changing the source slot.
use super::{ActiveSave, MM6_DIRECTION_RANGE, bevy_to_mm6_direction, bevy_to_mm6_position, slots};
use crate::game::{
    player::{Player, PlayerCamera, PlayerSettings, party::Party},
    state::{GameTime, WorldState, state::GameVariables},
    ui::UiState,
};
use bevy::prelude::*;
use openmm_data::save::SaveFile;
use std::{error::Error, path::Path};

#[derive(Resource)]
pub(in crate::game) struct SaveDirectory(std::path::PathBuf);

impl Default for SaveDirectory {
    fn default() -> Self {
        Self(slots::local_saves_dir())
    }
}

pub(super) struct Runtime {
    pub vars: GameVariables,
    pub active: usize,
}

/// The optional RON member keeps script state with no native serializer yet.
/// Map locals are a separate slice because serde's array support stops at 32.
pub(super) fn decode_runtime(bytes: &[u8]) -> Result<Runtime, Box<dyn Error>> {
    let (version, active, locals, mut vars): (u8, usize, Vec<i32>, GameVariables) = ron::de::from_bytes(bytes)?;
    if version != 1 {
        return Err("unsupported OpenMM save version".into());
    }
    vars.map_vars = locals.try_into().map_err(|_| "invalid map variable count")?;
    if active >= 4 {
        return Err("invalid active member".into());
    }
    Ok(Runtime { vars, active })
}

pub(super) struct Pose {
    feet: Vec3,
    yaw: f32,
    pitch: f32,
}

impl Pose {
    pub(super) fn from_camera(transform: &Transform, eye_height: f32, pitch: f32) -> Self {
        Self {
            feet: transform.translation - Vec3::Y * eye_height,
            yaw: transform.rotation.to_euler(EulerRot::YXZ).0,
            pitch,
        }
    }
}

impl ActiveSave {
    pub(super) fn save_as(
        &self,
        path: &Path,
        name: &str,
        world: &WorldState,
        party: &Party,
        clock: &GameTime,
        pose: Pose,
    ) -> Result<(), Box<dyn Error>> {
        let mut header = self.header.clone();
        header.map_name = world.map.name.filename();
        header.save_name = name.to_owned();
        header.playing_time = clock.playing_time().ok_or("time outside MM6 calendar")?;
        let mut saved = self.party.clone();
        let vars = &world.game_vars;
        saved.position = bevy_to_mm6_position(pose.feet);
        saved.direction = bevy_to_mm6_direction(pose.yaw);
        saved.look_angle = (pose.pitch * MM6_DIRECTION_RANGE / std::f32::consts::TAU).round() as i32;
        saved.gold = vars.gold;
        saved.food = vars.food;
        saved.reputation = vars.reputation;
        saved.bank_gold = vars.bank_gold;
        saved.quest_bits = vars.quest_bits.iter().copied().collect();
        saved.autonote_bits = vars.autonotes.iter().copied().collect();
        for (c, m) in saved.characters.iter_mut().zip(&party.members) {
            c.name.clone_from(&m.name);
            c.class = m.class.id();
            c.level = m.level.into();
            c.hp = m.hp.into();
            c.sp = m.sp.into();
            c.skill_points = m.skill_points;
            c.experience = m.experience;
            c.skills = m.skills;
            c.base_stats = m.base_attrs;
            c.stat_bonuses = m.attr_bonuses;
            c.resistances = m.resistances;
            c.resistance_bonuses = m.resistance_bonuses;
            c.set_conditions(m.conditions, header.playing_time);
        }
        let mut npcs = self.npcs.clone();
        for npc in &mut npcs {
            if !npc.hired
                && let Some(&house) = vars.npc_locations.get(&npc.id)
            {
                npc.location = house;
            }
            for (slot, topic) in npc.topics.iter_mut().enumerate() {
                if let Some(&id) = vars.npc_topics.get(&(npc.id, slot as u8)) {
                    *topic = id;
                }
            }
        }
        let extra = ron::ser::to_string(&(1u8, party.active, vars.map_vars.as_slice(), vars))?;
        SaveFile::open(&self.path)?.write_snapshot(path, &header, &saved, &npcs, extra.as_bytes())
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(in crate::game) struct LiveSession<'w, 's> {
    player: Query<'w, 's, &'static Transform, With<Player>>,
    camera: Query<'w, 's, &'static Transform, With<PlayerCamera>>,
    settings: Res<'w, PlayerSettings>,
    active: Res<'w, ActiveSave>,
    world: Res<'w, WorldState>,
    party: Res<'w, Party>,
    clock: Res<'w, GameTime>,
}

pub(in crate::game) fn quicksave(
    dir: Res<SaveDirectory>,
    keys: Res<ButtonInput<KeyCode>>,
    session: LiveSession,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
    transition: Option<Res<crate::prepare::loading::LoadRequest>>,
) {
    if !keys.just_pressed(KeyCode::F5) || transition.is_some() {
        return;
    }
    let (Ok(transform), Ok(camera)) = (session.player.single(), session.camera.single()) else {
        return;
    };
    let now = chrono::Local::now();
    let dir = &dir.0;
    let path = dir.join(format!("quiksave-{}.mm6", now.format("%Y%m%d-%H%M%S-%3f")));
    let name = now.format("Quick %m%d %H:%M:%S").to_string();
    let pitch = camera.rotation.to_euler(EulerRot::YXZ).1;
    let result = std::fs::create_dir_all(dir)
        .map_err(Box::<dyn Error>::from)
        .and_then(|()| {
            session.active.save_as(
                &path,
                &name,
                &session.world,
                &session.party,
                &session.clock,
                Pose::from_camera(transform, session.settings.eye_height, pitch),
            )
        });
    match result {
        Ok(()) => {
            info!("Saved {}", path.display());
            ui.footer.set_status("Game saved", 3., time.elapsed_secs_f64());
        }
        Err(e) => {
            error!("Cannot save {}: {e}", path.display());
            ui.footer.set_status("Save failed", 4., time.elapsed_secs_f64());
        }
    }
}

#[test]
fn f5_publishes_a_loadable_slot_only_in_world_mode() {
    use crate::game::ui::{UiMode, game_input_active};
    let dir = std::env::temp_dir().join(format!("openmm-f5-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut app = App::new();
    let active = ActiveSave::from_file(slots::new_game_template()).unwrap();
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut clock = GameTime::default();
    super::load::populate_state_from_save(&active, &mut world, &mut party, &mut clock);
    party.active = 2;
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::F5);
    app.insert_resource(active)
        .insert_resource(world)
        .insert_resource(party)
        .insert_resource(clock)
        .insert_resource(keys)
        .init_resource::<PlayerSettings>()
        .init_resource::<UiState>()
        .init_resource::<Time>()
        .insert_resource(SaveDirectory(dir.clone()))
        .add_systems(PostUpdate, quicksave.run_if(game_input_active));
    app.world_mut().spawn((Player, Transform::from_xyz(23., 140., -58.)));
    app.world_mut()
        .spawn((PlayerCamera, Transform::from_rotation(Quat::from_rotation_x(0.25))));
    app.world_mut().resource_mut::<UiState>().mode = UiMode::Chest;
    app.update();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
    let saves = openmm_data::save::list_saves(&dir);
    assert_eq!(saves.len(), 1);
    let path = &saves[0].path;
    let reloaded = ActiveSave::from_file(path.clone()).unwrap();
    assert!((reloaded.pitch() - 0.25).abs() < 0.002);
    assert_eq!(reloaded.party.position[0], 23);
    let mut restored = Party::default();
    let mut world = WorldState::default();
    let mut clock = GameTime::default();
    super::load::populate_state_from_save(&reloaded, &mut world, &mut restored, &mut clock);
    assert_eq!(restored.active, 2);

    // Re-saving a loaded OpenMM slot must replace, not append, its extension.
    let next = dir.join("second.mm6");
    world.game_vars.gold = 991;
    world.game_vars.map_vars[0] = 42;
    restored.active = 1;
    reloaded
        .save_as(
            &next,
            "Second",
            &world,
            &restored,
            &clock,
            Pose::from_camera(&Transform::IDENTITY, 0., 0.),
        )
        .unwrap();
    let second = ActiveSave::from_file(next.clone()).unwrap();
    super::load::populate_state_from_save(&second, &mut world, &mut restored, &mut clock);
    assert_eq!(restored.active, 1);
    assert_eq!(world.game_vars.gold, 991);
    assert_eq!(world.game_vars.map_vars[0], 42);
    assert_eq!(second.header.playing_time, reloaded.header.playing_time);
    assert_eq!(
        ActiveSave::from_file(path.clone()).unwrap().header.save_name,
        reloaded.header.save_name
    );
    std::fs::remove_file(next).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

/// Supply a directory of native slots to check additional editions. Writes
/// are always isolated, even when the input directory is the installation.
#[test]
#[ignore = "set OPENMM_TEST_SAVE_DIR to a directory of native .mm6 fixtures"]
fn native_slot_corpus() {
    let root = std::env::var_os("OPENMM_TEST_SAVE_DIR").unwrap();
    let dir = std::env::temp_dir().join(format!("openmm-corpus-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut count = 0;
    for entry in std::fs::read_dir(root).unwrap() {
        let src = entry.unwrap().path();
        if !src.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mm6")) {
            continue;
        }
        let active = ActiveSave::from_file(src.clone()).unwrap();
        let mut world = WorldState::default();
        let mut party = Party::default();
        let mut clock = GameTime::default();
        super::load::populate_state_from_save(&active, &mut world, &mut party, &mut clock);
        let path = dir.join("slot.mm6");
        let transform = Transform::from_translation(active.spawn_position + Vec3::Y * 80.)
            .with_rotation(Quat::from_rotation_y(active.spawn_yaw));
        active
            .save_as(
                &path,
                "Test",
                &world,
                &party,
                &clock,
                Pose::from_camera(&transform, 80., active.pitch()),
            )
            .unwrap();
        let check = ActiveSave::from_file(path.clone()).unwrap();
        let before = SaveFile::open(&src).unwrap();
        let after = SaveFile::open(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(check.map_name, active.map_name, "{src:?}");
        assert_eq!(check.header.playing_time, active.header.playing_time, "{src:?}");
        for name in before.list_files() {
            if name.eq_ignore_ascii_case("header.bin") || name.eq_ignore_ascii_case("openmm.bin") {
                continue;
            }
            let a = before.get_file(&name).unwrap();
            let b = after.get_file(&name).unwrap();
            assert_eq!(a.len(), b.len(), "{src:?} {name}");
            let changes: Vec<_> = a
                .iter()
                .zip(&b)
                .enumerate()
                .filter(|(_, pair)| pair.0 != pair.1)
                .take(12)
                .collect();
            assert!(changes.is_empty(), "{src:?} {name}: {changes:?}");
        }
        count += 1;
    }
    std::fs::remove_dir(dir).unwrap();
    assert!(count > 0);
}
