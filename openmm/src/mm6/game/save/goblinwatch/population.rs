//! Give the native executable the same visited-map encounter rolls as OpenMM.
use super::*;
use crate::mm6::game::map::collision::{build_outdoor_colliders, probe_ground_height};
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
                game: a.data(),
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
                    let [x, y, height] = m.position();
                    let z = probe_ground_height(&odm.height_map, Some(&walls), x as f32, -(y as f32));
                    (m, [x, y, height.max(z.round() as i32)], 0)
                })
                .collect(),
        )
    } else {
        let blv = Blv::load(a.assets(), &key)?;
        let dlv = Dlv::new(a.assets(), &key, blv.door_count, blv.doors_data_size)?;
        let mut roster = Monsters::load_for_blv_seeded(
            &blv.spawn_points,
            &key,
            a.data(),
            a.assets(),
            save.spawn_plan(map, dlv.actors.len()),
        )?;
        roster.validate_indoor_positions(|center, point| blv.spawn_floor(center, point));
        publish(
            &dlv.actors,
            roster
                .iter()
                .map(|m| {
                    let [x, y, z] = m.position();
                    let room = blv.spawn_sector(m.spawn_position).unwrap_or(0);
                    (m, [x, y, z], room as i16)
                })
                .collect(),
        )
    }
}

#[test]
#[ignore = "uses the installed MM6 maps and native save template"]
fn route_population_replaces_stale_roll_and_retains_map_tail() {
    use openmm_data::assets::lod_data::LodData;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.session.spawn_seed = Some(1234);
    let source = SaveFile::open(&save.path).unwrap();
    let map = "oute3.odm".parse().unwrap();
    let ticks = 230135;
    let (name, packed) = build(&assets, &save, &source, &map, ticks).unwrap();
    let native = LodData::try_from(packed.as_slice()).unwrap().data;
    let original = source.chunk(&name).unwrap();
    let actors = Ddm::parse_from_data(&native).unwrap();
    let old_count = Ddm::parse_from_data(&original).unwrap().len();
    assert_eq!(actors.len(), 207);
    // Slot 69 leads its group. Its XY must match the marker.
    assert_eq!(actors[69].position, [-21344, -784, 160]);
    assert_eq!(actors[69].tether_distance, 256);
    // The decoder exposes zero-based dmonlist indices. MM6 stores one-based IDs.
    assert_eq!((actors[69].monlist_id, native[1948 + 69 * 548 + 52]), (75, 76));
    assert_eq!((actors[111].monlist_id, native[1948 + 111 * 548 + 52]), (135, 136));
    assert_eq!(&native[4..8], &1u32.to_le_bytes());
    assert_eq!(&native[native.len() - 56..native.len() - 48], &ticks.to_le_bytes());
    assert_eq!(
        &native[1948 + actors.len() * 548..native.len() - 56],
        &original[1948 + old_count * 548..original.len() - 56]
    );

    let check_fresh = |actor: &openmm_data::ddm::DdmActor| {
        let index = actor.monlist_id;
        let stats = assets.data().monsters.by_monlist_id(index).unwrap();
        let desc = assets.data().monlist.get(usize::from(index)).unwrap();
        assert_eq!(actor.monster_id_type, i16::from(index) + 1);
        assert_eq!(actor.name, stats.display_name);
        assert_eq!(
            (actor.hp, actor.common_props.level, actor.move_speed),
            (stats.hp, stats.level, stats.speed)
        );
        assert_eq!(
            (actor.radius, actor.height, actor.sound_ids),
            (desc.radius, desc.height, desc.sound_ids)
        );
        assert_ne!(actor.sprite_ids[0], 0);
        assert_eq!(actor.initial_position, actor.position);
        assert_eq!((actor.npc_id, actor.carried_item), (0, 0));
    };
    check_fresh(&actors[69]);

    let dungeon = "d01.blv".parse().unwrap();
    let (_, packed) = build(&assets, &save, &source, &dungeon, ticks).unwrap();
    let native = LodData::try_from(packed.as_slice()).unwrap();
    let actors = Dlv::parse_actors(&native.data).unwrap();
    check_fresh(actors.iter().find(|a| a.monster_id_type > 0).unwrap());
}
