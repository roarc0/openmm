//! Give the native executable the same visited-map encounter rolls as OpenMM.
use super::*;
use crate::mm6::{
    game::map::collision::{MAX_STEP_UP, build_indoor_colliders, build_outdoor_colliders, probe_ground_height},
    prepare::{build_indoor::extract_blv_collision, loading::indoor::valid_spawn},
};
use openmm_data::{
    assets::Monsters,
    blv::Blv,
    ddm::Ddm,
    dlv::Dlv,
    odm::Odm,
    save::{actors::Population, file::SaveFile},
};
use std::{error::Error, path::Path};

pub(super) fn export(w: &World, save: &ActiveSave, src: &Path, dest: &Path) -> Result<(), Box<dyn Error>> {
    let file = SaveFile::open(src)?;
    let world = w.resource::<WorldState>();
    let active = world.map.name.filename();
    let maps = world
        .game_vars
        .last_visit
        .keys()
        .chain(save.session.actors.maps())
        .chain([&active])
        .collect::<std::collections::BTreeSet<_>>();
    let chunks = maps
        .into_iter()
        .map(|key| {
            let ticks = if key == &active {
                w.resource::<GameTime>().ticks()
            } else {
                world
                    .game_vars
                    .last_visit
                    .get(key)
                    .copied()
                    .unwrap_or(w.resource::<GameTime>().ticks())
            };
            build(w.resource(), save, &file, &key.parse()?, ticks)
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    let overrides = chunks
        .iter()
        .map(|(name, data)| (name.as_str(), data.clone()))
        .collect::<Vec<_>>();
    SaveFile::write_patched(src, dest, &overrides)
}

fn build(
    a: &GameAssets,
    save: &ActiveSave,
    file: &SaveFile,
    map: &openmm_data::utils::MapName,
    ticks: u64,
) -> Result<(String, Vec<u8>), Box<dyn Error>> {
    let key = map.filename();
    let day = save
        .session
        .refills
        .get(&key)
        .map(|r| r.day)
        .filter(|day| *day > 0)
        .unwrap_or(GameTime::from_ticks(ticks).total_minutes() / 1440 + 1);
    let publish = |placed: &[openmm_data::ddm::DdmActor], encounters: Vec<_>| {
        let updates = save
            .actors_on(map)
            .map(|rows| actors::History::slot_updates(rows, Some(placed.len())))
            .unwrap_or_default();
        file.population_chunk(
            &key,
            Population {
                placed,
                encounters,
                updates,
                refill_day: u32::try_from(day)?,
                visit_ticks: ticks,
            },
        )
    };
    if map.is_outdoor() {
        let odm = Odm::load(a.assets(), &key)?;
        let placed = Ddm::load(a.assets(), &key)?.actors;
        let walls = build_outdoor_colliders(&odm.bsp_models);
        let roster = Monsters::load_seeded(a.assets(), &key, a.data(), save.spawn_plan(map, placed.len()))?;
        publish(
            &placed,
            roster
                .iter()
                .map(|m| {
                    let [x, y, _] = m.position();
                    let z = probe_ground_height(&odm.height_map, Some(&walls), x as f32, -(y as f32));
                    (m, [x, y, z.round() as i32], 0)
                })
                .collect(),
        )
    } else {
        let blv = Blv::load(a.assets(), &key)?;
        let mut dlv = Dlv::new(a.assets(), &key, blv.door_count, blv.doors_data_size)?;
        blv.initialize_doors(&mut dlv.doors);
        let doors = Blv::door_face_set(&dlv.doors, &blv.faces);
        let (walls, floors, ceilings) = extract_blv_collision(&blv, &doors);
        let scene = build_indoor_colliders(walls, floors, ceilings);
        let sector = |face: usize| blv.faces.get(face).map(|f| f.sector_id);
        let mut roster = Monsters::load_for_blv_seeded(
            &blv.spawn_points,
            &key,
            a.data(),
            a.assets(),
            save.spawn_plan(map, dlv.actors.len()),
        )?;
        roster.validate_indoor_positions(|center, point| valid_spawn(&scene, sector, center, point));
        publish(
            &dlv.actors,
            roster
                .iter()
                .map(|m| {
                    let [x, y, z] = m.position();
                    let room = scene
                        .floor_contact(x as f32, -(y as f32), z as f32, MAX_STEP_UP)
                        .and_then(|(_, face)| sector(face?))
                        .unwrap_or(0);
                    (m, [x, y, z], room as i16)
                })
                .collect(),
        )
    }
}
