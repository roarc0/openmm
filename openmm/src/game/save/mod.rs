//! Bevy-side save integration: ActiveSave resource, state sync, slot helpers.

pub mod load;
pub mod slots;
mod write;
pub(super) use write::{SaveDirectory, quicksave};

use bevy::prelude::*;
use openmm_data::save::file::SaveFile;
use openmm_data::save::header::SaveHeader;
use openmm_data::save::party::SaveParty;
use openmm_data::utils::MapName;
use std::error::Error;
use std::path::PathBuf;

/// MM6 direction range: 0-2047 maps to a full circle (TAU radians).
const MM6_DIRECTION_RANGE: f32 = 2048.0;

/// Convert MM6 position [x, y, z] to Bevy Vec3.
/// MM6: X right, Y forward, Z up. Bevy: X right, Y up, Z = -Y_mm6.
fn mm6_to_bevy_position(mm6: &[i32; 3]) -> Vec3 {
    Vec3::new(mm6[0] as f32, mm6[2] as f32, -(mm6[1] as f32))
}

/// Convert Bevy Vec3 back to MM6 position [x, y, z].
fn bevy_to_mm6_position(pos: Vec3) -> [i32; 3] {
    [pos.x.round() as i32, (-pos.z).round() as i32, pos.y.round() as i32]
}

/// Convert MM6 direction (0=east, 512=north, counterclockwise) to Bevy yaw.
/// Bevy rotation_y: 0 = -Z (north), positive = counterclockwise from above.
fn mm6_to_bevy_yaw(mm6_dir: i32) -> f32 {
    (mm6_dir as f32) * std::f32::consts::TAU / MM6_DIRECTION_RANGE - std::f32::consts::FRAC_PI_2
}

/// Convert Bevy yaw back to MM6 direction (0-2047).
fn bevy_to_mm6_direction(yaw: f32) -> i32 {
    let raw = ((yaw + std::f32::consts::FRAC_PI_2) * MM6_DIRECTION_RANGE / std::f32::consts::TAU).round() as i32;
    raw.rem_euclid(MM6_DIRECTION_RANGE as i32)
}

/// Live save state loaded from a `.mm6` archive.
/// Holds parsed header + party data and the converted Bevy-space spawn point.
#[derive(Resource)]
pub struct ActiveSave {
    pub path: PathBuf,
    pub header: SaveHeader,
    pub party: SaveParty,
    pub npcs: Vec<openmm_data::save::npc::SavedNpc>,
    /// Spawn position in Bevy coordinates (converted from MM6).
    pub spawn_position: Vec3,
    /// Spawn yaw in Bevy radians.
    pub spawn_yaw: f32,
    /// Current map parsed from the header.
    pub map_name: MapName,
    runtime: Option<write::Runtime>,
}

impl ActiveSave {
    /// Open a `.mm6` save file, parse header + party, convert coords to Bevy space.
    pub fn from_file(path: PathBuf) -> Result<Self, Box<dyn Error>> {
        let save_file = SaveFile::open(&path)?;
        let header = save_file.header();
        let party = save_file.party();

        let spawn_position = mm6_to_bevy_position(&party.position);
        let spawn_yaw = mm6_to_bevy_yaw(party.direction);

        let map_stem = save_file
            .detect_current_map()
            .ok_or_else(|| format!("could not detect current map from save '{}'", path.display()))?;
        let map_name = MapName::try_from(map_stem.as_str())
            .map_err(|e| format!("invalid map '{}' detected from save: {e}", map_stem))?;
        info!("save map: '{}' -> {:?}", map_stem, &map_name);

        Ok(Self {
            path,
            header,
            party,
            npcs: save_file.npcs().unwrap_or_default(),
            runtime: save_file
                .runtime_state()
                .map(|bytes| write::decode_runtime(&bytes))
                .transpose()?,
            spawn_position,
            spawn_yaw,
            map_name,
        })
    }

    pub fn is_snapshot(&self) -> bool {
        self.runtime.is_some()
    }

    pub fn pitch(&self) -> f32 {
        self.party.look_angle as f32 * std::f32::consts::TAU / MM6_DIRECTION_RANGE
    }

    /// Update the map name in both header and local state.
    pub fn update_map(&mut self, map_name: &MapName) {
        // The live world already owns the restored variables. A transition
        // now uses the new map's spawn rules, including a zero entry point.
        self.runtime = None;
        self.party.look_angle = 0;
        self.map_name = map_name.clone();
        self.header.map_name = map_name.filename();
    }
}

/// Try to load a save file and transition to the loading state.
/// Returns true on success, false on error (logged).
pub fn try_load_save(commands: &mut Commands, path: PathBuf) -> bool {
    match ActiveSave::from_file(path) {
        Ok(save) => {
            commands.insert_resource(save);
            commands.set_state(crate::GameState::Loading);
            true
        }
        Err(e) => {
            error!("Failed to load save: {e}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_orientation_roundtrip() {
        for direction in 0..2048 {
            let rotation = Quat::from_rotation_y(mm6_to_bevy_yaw(direction));
            let (yaw, _, _) = rotation.to_euler(EulerRot::YXZ);
            assert_eq!(bevy_to_mm6_direction(yaw), direction);
        }
    }

    #[test]
    fn native_outdoor_map_roundtrip() {
        let mut active = ActiveSave::from_file(slots::new_game_template()).unwrap();
        let map = MapName::try_from("outc2.odm").unwrap();
        active.update_map(&map);
        assert_eq!(active.header.map_name, "outc2.odm");
        let mut world = crate::game::state::WorldState::default();
        load::populate_state_from_save(&active, &mut world, &mut Default::default(), &mut Default::default());
        assert_eq!((world.map.map_x, world.map.map_y), ('c', '2'));
    }
}

#[test]
fn live_quicksave_and_reload() {
    use crate::game::player::party::Party;
    use crate::game::state::{GameTime, WorldState};
    let active = ActiveSave::from_file(slots::new_game_template()).unwrap();
    let mut world = WorldState::default();
    let mut clock = GameTime::default();
    let mut party = Party::default();
    load::populate_state_from_save(&active, &mut world, &mut party, &mut clock);
    let ticks = active.header.playing_time;
    clock.advance_hours(24.0);
    world.map.name = MapName::try_from("d16.blv").unwrap();
    world.game_vars.gold = 457;
    world.game_vars.map_vars[99] = 75;
    world.game_vars.quest_bits.insert(81);
    world.game_vars.autonotes.insert(128);
    world.game_vars.npc_topics.insert((1, 0), 0);
    world
        .game_vars
        .dead_actor_ids
        .entry("d16.blv".into())
        .or_default()
        .insert(3);
    party.members[0].hp = 13;
    party.members[1].experience = 89999;
    let dir = std::env::temp_dir().join(format!("openmm-live-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("quiksave-test.mm6");
    active
        .save_as(
            &path,
            "Test",
            &world,
            &party,
            &clock,
            write::Pose::from_camera(&Transform::from_xyz(24., 101., -59.), 80., 0.),
        )
        .unwrap();
    let mut saved = ActiveSave::from_file(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
    assert_eq!(saved.party.position, [24, 59, 21]);
    assert_eq!(saved.header.map_name, "d16.blv");
    assert_eq!(saved.header.playing_time, ticks + 368640);
    let mut restored = WorldState::default();
    let mut members = Party::default();
    load::populate_state_from_save(&saved, &mut restored, &mut members, &mut GameTime::default());
    assert_eq!(restored.game_vars.map_vars[99], 75);
    assert_eq!(restored.game_vars.gold, 457);
    assert_eq!(restored.game_vars.npc_topics[&(1, 0)], 0);
    assert!(restored.game_vars.quest_bits.contains(&81));
    assert!(restored.game_vars.autonotes.contains(&128));
    assert!(restored.game_vars.dead_actor_ids["d16.blv"].contains(&3));
    assert_eq!(members.members[0].hp, 13);
    assert_eq!(members.members[1].experience, 89999);
    saved.update_map(&MapName::try_from("oute3").unwrap());
    assert!(!saved.is_snapshot());
}
