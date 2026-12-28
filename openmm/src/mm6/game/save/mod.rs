//! Bevy-side save integration: ActiveSave resource, state sync, slot helpers.

pub(crate) mod actors;
mod armageddon;
mod chests;
#[cfg(test)]
mod expedition;
#[cfg(test)]
mod goblinwatch;
mod ground;
pub mod load;
mod new_game;
pub mod slots;
pub(crate) mod write;

use crate::mm6::game::{
    actors::projectile::ground::{LiveDrops, SavedDrop},
    events::chest::blast::Blast,
};
use bevy::prelude::*;
use openmm_data::save::file::SaveFile;
use openmm_data::save::header::SaveHeader;
use openmm_data::save::party::SaveParty;
use openmm_data::utils::MapName;
use std::error::Error;
use std::path::PathBuf;

use crate::mm6::game::map::coords::{bevy_position_to_mm6, mm6_position_to_bevy};
pub(crate) use crate::mm6::game::map::coords::{bevy_to_mm6_direction, mm6_to_bevy_yaw};

/// Convert MM6 position [x, y, z] to Bevy Vec3.
fn mm6_to_bevy_position(&[x, y, z]: &[i32; 3]) -> Vec3 {
    Vec3::from(mm6_position_to_bevy(x, y, z))
}

/// Convert Bevy Vec3 back to MM6 position [x, y, z].
pub(crate) fn bevy_to_mm6_position(pos: Vec3) -> [i32; 3] {
    bevy_position_to_mm6(pos.into())
}

#[test]
fn party_feet_roundtrip_through_the_shared_map_axes() {
    for feet in [
        [0, 0, 0],
        [-22_528, 19_200, -640],
        [12_345, -6_789, 4_321],
        [-1, -1, -1],
    ] {
        let pos = mm6_to_bevy_position(&feet);
        assert_eq!(pos, Vec3::new(feet[0] as f32, feet[2] as f32, -(feet[1] as f32)));
        assert_eq!(bevy_to_mm6_position(pos), feet);
        assert_eq!(bevy_to_mm6_position(pos + 0.5 * pos.signum()), feet);
    }
}

const SESSION_ENTRY: &str = "openmm.ron";

/// Minimal native source for checkpoint tests in a checkout without game data.
#[cfg(test)]
fn test_template(dir: &std::path::Path) -> PathBuf {
    use openmm_data::{
        LodWriter, Version,
        save::{header::HEADER_SIZE, party::PARTY_BIN_SIZE},
    };

    std::fs::create_dir(dir).unwrap();
    let source = dir.join("source.mm6");
    let mut header = SaveHeader::parse(&[0; HEADER_SIZE]);
    header.map_name = "oute3.odm".into();
    // NPC 1 needs a nonzero portrait for the save reader to retain the row.
    let mut npcs = vec![0; 400 * 0x3c];
    npcs[0x3c + 4] = 1;
    LodWriter::new(Version::MM6)
        .add_file("header.bin", header.to_bytes().to_vec())
        .add_file("party.bin", vec![0; PARTY_BIN_SIZE])
        .add_file("npcdata.bin", npcs)
        .add_file("d01.dlv", vec![0; 1024])
        .save(&source)
        .unwrap();
    source
}

/// Fields with no native writer yet travel in one extra archive entry.
/// Original saves omit it and initialize the same defaults as a fresh game.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Session {
    actors: actors::History,
    arena: Option<openmm_data::save::party::towns::Arena>,
    armageddon: Option<armageddon::Armageddon>,
    doors: std::collections::BTreeMap<String, Vec<DoorPose>>,
    chests: chests::History,
    drops: std::collections::BTreeMap<String, Vec<SavedDrop>>,
    /// Native copies of live session drops in the source archive. Suppress these
    /// on OpenMM load and replace the same suffix on the next checkpoint.
    native_drop_slots: std::collections::BTreeMap<String, std::ops::Range<usize>>,
    collected: std::collections::BTreeMap<String, std::collections::BTreeSet<usize>>,
    blasts: Vec<Blast>,
    trap_warning: Option<chests::TrapWarning>,
    fresh_maps: bool,
    spawn_seed: Option<u32>,
    native_fog: Option<openmm_data::games::mm6::tables::weather::SavedFog>,
    pub(crate) ambushes: std::collections::BTreeMap<String, Vec<openmm_data::assets::provider::monster::Ambush>>,
    refills: std::collections::BTreeMap<String, actors::Refill>,
    separate_indoor_rosters: bool,
    active: usize,
    variables: crate::mm6::game::state::state::GameVariables,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct DoorPose {
    id: u32,
    state: openmm_data::blv::DoorState,
    elapsed_ms: f32,
}

impl ActiveSave {
    pub(crate) fn classic_fog(
        &self,
        table: &openmm_data::games::mm6::tables::weather::FogChances,
        map: &openmm_data::utils::OdmName,
        minutes: u64,
    ) -> Option<[u32; 2]> {
        table.range(
            map,
            minutes,
            self.session.spawn_seed.unwrap_or_default(),
            self.session.native_fog.as_ref(),
        )
    }

    pub(crate) fn blasts(&self) -> &[Blast] {
        &self.session.blasts
    }
    pub(crate) fn blasts_mut(&mut self) -> &mut Vec<Blast> {
        &mut self.session.blasts
    }

    pub(crate) fn record_doors(&mut self, map: &MapName, doors: &crate::mm6::game::map::indoor::BlvDoors) {
        self.session.doors.insert(
            map.filename(),
            doors
                .doors
                .iter()
                .map(|d| DoorPose {
                    id: d.door_id,
                    state: d.state,
                    elapsed_ms: d.time_since_triggered_ms,
                })
                .collect(),
        );
    }
    pub(crate) fn restore_doors(&self, map: &MapName, doors: &mut crate::mm6::game::map::indoor::BlvDoors) {
        if let Some(saved) = self.session.doors.get(&map.filename()) {
            for (door, pose) in doors.doors.iter_mut().zip(saved) {
                if door.door_id == pose.id && pose.elapsed_ms.is_finite() && pose.elapsed_ms >= 0. {
                    door.state = pose.state;
                    door.time_since_triggered_ms = pose.elapsed_ms;
                }
            }
        }
    }
}

/// Live save state loaded from a `.mm6` archive.
/// Holds parsed header + party data and the converted Bevy-space spawn point.
#[derive(Resource, Clone)]
pub struct ActiveSave {
    session: Session,
    pub path: PathBuf,
    pub header: SaveHeader,
    pub party: SaveParty,
    pub npcs: Vec<openmm_data::save::npc::SavedNpc>,
    /// Spawn position in Bevy coordinates (converted from MM6).
    pub spawn_position: Vec3,
    /// Spawn yaw in Bevy radians.
    pub spawn_yaw: f32,
    /// Consumed on map entry. Even a level beacon at the origin is explicit.
    pub(crate) pending_beacon_pitch: Option<i32>,
    /// Current map parsed from the header.
    pub map_name: MapName,
}

impl ActiveSave {
    /// An explicit slot change supersedes any map crossing queued this frame.
    pub(crate) fn enter(self, commands: &mut Commands) {
        commands.remove_resource::<crate::mm6::prepare::loading::LoadRequest>();
        commands.insert_resource(self);
        commands.set_state(crate::mm6::GameState::Loading);
    }

    /// Open a `.mm6` save file, parse header + party, convert coords to Bevy space.
    pub fn from_file(path: PathBuf) -> Result<Self, Box<dyn Error>> {
        let save_file = SaveFile::open(&path)?;
        let header = save_file.header();
        let party = save_file.party();

        let spawn_position = mm6_to_bevy_position(&party.position);
        let spawn_yaw = mm6_to_bevy_yaw(party.direction);

        // Original DDM/DLV entries may carry map hints in their name tails.
        // Our LOD writer clears those bytes and updates the header explicitly.
        let extra = save_file.get_file_ci(SESSION_ENTRY);
        let map_stem = if extra.is_some() {
            header.map_stem().to_owned()
        } else {
            save_file
                .detect_current_map()
                .ok_or_else(|| format!("could not detect current map from save '{}'", path.display()))?
        };
        let map_name = MapName::try_from(map_stem.as_str())
            .map_err(|e| format!("invalid map '{}' detected from save: {e}", map_stem))?;
        info!("save map: '{}' -> {:?}", map_stem, &map_name);

        let mut native = extra.is_none();
        let mut session: Session = extra
            .map(|data| ron::de::from_bytes(&data))
            .transpose()?
            .unwrap_or_default();
        // Original MM6 copies unknown chunks unchanged. Its newer map,
        // header and party clocks must agree before ignoring our old snapshot.
        // An edited header or party alone is insufficient evidence.
        if let Some(&last) = session.variables.last_visit.values().max()
            && let Ok(ticks) = u64::try_from(header.playing_time)
            && ticks > last
            && party.ticks() == ticks
            && save_file.map_visit_ticks(&map_name) == Some(ticks)
        {
            info!("Using native MM6 state at tick {ticks} instead of the older OpenMM snapshot at {last}");
            session = Session::default();
            native = true;
        }
        if native
            && let MapName::Outdoor(map) = &map_name
            && let Some(delta) = save_file.chunk(&format!("{}.ddm", map.base_name()))
        {
            session.native_fog = openmm_data::games::mm6::tables::weather::SavedFog::from_delta(map, &delta);
        }
        if !session.fresh_maps {
            for file in save_file.list_files() {
                let lower = file.to_ascii_lowercase();
                if let Some(stem) = lower.strip_suffix(".dlv") {
                    let key = format!("{stem}.blv");
                    if let Some(bytes) = save_file.chunk(&file) {
                        session.refills.entry(key.clone()).or_default().import_day(&bytes);
                        if !session.variables.indoor_exploration.contains_key(&key)
                            && let Some(mask) = openmm_data::save::exploration::IndoorExploration::from_delta(&bytes)
                        {
                            session.variables.indoor_exploration.insert(key, mask);
                        }
                    }
                }
                if let Some(stem) = lower.strip_suffix(".ddm")
                    && let Some(bytes) = save_file.chunk(&file)
                {
                    session
                        .refills
                        .entry(format!("{stem}.odm"))
                        .or_default()
                        .import_day(&bytes);
                    if !session.variables.exploration.contains_key(stem)
                        && let Some(mask) = openmm_data::save::exploration::Exploration::from_delta(&bytes)
                    {
                        session.variables.exploration.insert(stem.to_owned(), mask);
                    }
                }
            }
        }
        if session.fresh_maps && !session.separate_indoor_rosters {
            session.actors.migrate_blv_slots();
            // The old generated indices must never suppress placed DLV actors.
            session.variables.dead_actor_ids.retain(|key, _| !key.ends_with(".blv"));
        }
        Ok(Self {
            session,
            path,
            header,
            party,
            npcs: save_file.npcs().unwrap_or_default(),
            spawn_position,
            spawn_yaw,
            pending_beacon_pitch: None,
            map_name,
        })
    }

    /// Sync spawn position from a Bevy transform back to MM6 coordinates.
    pub fn update_from_transform(&mut self, transform: &Transform) {
        let pos = transform.translation;
        self.party.position = bevy_to_mm6_position(pos);

        let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
        self.party.direction = bevy_to_mm6_direction(yaw);

        self.spawn_position = pos;
        self.spawn_yaw = yaw;
    }

    /// Update the map name in both header and local state.
    pub fn update_map(&mut self, map_name: &MapName) {
        if &self.map_name != map_name {
            self.session.armageddon = None;
            self.session.blasts.clear();
            self.session.trap_warning = None;
        }
        self.map_name = map_name.clone();
        self.header.map_name = map_name.filename();
    }
}

/// Try to load a save file and transition to the loading state.
/// Returns true on success, false on error (logged).
pub fn try_load_save(commands: &mut Commands, path: PathBuf) -> bool {
    match ActiveSave::from_file(path) {
        Ok(save) => {
            save.enter(commands);
            true
        }
        Err(e) => {
            error!("Failed to load save: {e}");
            false
        }
    }
}

#[cfg(test)]
pub(crate) mod campaign_tests;
