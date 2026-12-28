//! Both creation paths begin with a clean campaign and the installed data tables.
use super::{ActiveSave, Session, mm6_to_bevy_position, mm6_to_bevy_yaw, slots};
use crate::mm6::{assets::GameAssets, game::player::party::creation::SplitMix64};
use openmm_data::utils::MapName;

#[test]
#[ignore = "uses the installed MM6 data and new.lod"]
fn quick_start_is_not_the_previous_campaign() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    assert_eq!(save.map_name.to_string(), "oute3.odm");
    assert_eq!(save.header.map_name, "oute3.odm");
    assert_eq!(save.spawn_position, bevy::prelude::Vec3::new(-9728., 160., 11319.));
    assert_eq!(save.spawn_yaw, 0.);
    assert_eq!(save.party.gold, 200);
    assert_eq!(save.party.quest_bits, [81, 181]);
    assert!(save.party.characters[0].item_ids().any(|id| id == 505));
    let andover = save.npcs.iter().find(|npc| npc.id == 1).unwrap();
    assert_eq!(andover.topics, [1, 296, 0]);
    assert_eq!(andover.location, 92);
    assert!(!save.use_saved_actors());
}

impl ActiveSave {
    /// Stable per-map streams preserve generated actor indices across map
    /// transitions. Old saves omit this seed and use the original slot order.
    pub(crate) fn spawn_seed(&self, map: &MapName) -> Option<u32> {
        self.session
            .spawn_seed
            .or_else(|| self.rebuilt_roster(map).then_some(0))
            .map(|seed| {
                let generation = self.session.refills.get(&map.filename()).map_or(0, |r| r.generation);
                map.filename().bytes().fold(seed.wrapping_add(generation), |state, b| {
                    state.wrapping_mul(16777619) ^ u32::from(b.to_ascii_lowercase())
                })
            })
    }

    pub(crate) fn new_campaign(assets: &GameAssets) -> Result<Self, Box<dyn std::error::Error>> {
        let mut save = Self::from_file(slots::new_game_template())?;
        save.session = Session {
            fresh_maps: true,
            spawn_seed: Some(SplitMix64::seeded().next_u64() as u32),
            ..Default::default()
        };
        save.party.start_campaign();
        save.spawn_position = mm6_to_bevy_position(&save.party.position);
        save.spawn_yaw = mm6_to_bevy_yaw(save.party.direction);
        save.update_map(&MapName::try_from("oute3.odm")?);
        save.header.save_name.clear();
        if let Some(table) = &assets.data().street_npcs {
            for npc in &mut save.npcs {
                npc.hired = false;
                if let Some(row) = table.get(npc.id) {
                    npc.location = row.location_id;
                    npc.topics = row.topic_ids().map(|topic| topic as i32);
                }
            }
        }
        Ok(save)
    }

    pub(crate) fn finish_creation(&mut self, assets: &GameAssets, quick: bool) -> Result<(), String> {
        let mut rng = SplitMix64::seeded();
        self.party
            .give_starting_equipment(assets.assets(), quick, |n| rng.index(n))
    }

    pub(crate) fn use_saved_actors(&self) -> bool {
        !self.session.fresh_maps
    }
}

#[test]
#[ignore = "uses the installed native New Sorpigal roster"]
fn native_resave_replaces_stale_openmm_encounters() {
    use openmm_data::save::SaveFile;
    let template = slots::new_game_template();
    let source = SaveFile::open(&template).unwrap();
    let mut header = source.header();
    let mut party = source.party();
    let mut delta = source.get_file_ci("oute3.ddm").unwrap();
    let mut session = Session {
        fresh_maps: true,
        ..Default::default()
    };
    session.variables.last_visit.insert("oute3.odm".into(), 230531);
    header.map_name = "oute3.odm".into();
    header.playing_time = 230834;
    party.set_ticks(230834);
    let at = delta.len() - 56;
    let temp = std::env::temp_dir().join(format!(
        "openmm-native-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    std::fs::create_dir(&temp).unwrap();
    for (name, ticks, native) in [("edited", 230531u64, false), ("resaved", 230834, true)] {
        // Editing the party clock alone must not invalidate an OpenMM session.
        delta[at..at + 8].copy_from_slice(&ticks.to_le_bytes());
        let mut chunks = source.native_chunks(&header, &party).unwrap();
        chunks.push((super::SESSION_ENTRY, ron::to_string(&session).unwrap().into_bytes()));
        chunks.push(("oute3.ddm", delta.clone()));
        let path = temp.join(format!("{name}.mm6"));
        SaveFile::write_patched(&template, &path, &chunks).unwrap();
        let save = ActiveSave::from_file(path.clone()).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(save.use_saved_actors(), native, "{name}");
    }
    std::fs::remove_dir(temp).unwrap();
}
