//! Stationary DDM/DLV objects share their sprite and interaction path with EVT drops.
use super::{DropItem, Flags, Flight, GameAssets, InGame, Payload, Visual};
use crate::mm6::game::{
    map::{
        CurrentMap,
        collision::{BuildingColliders, TerrainHeightMap, support_height},
        coords::mm6_position_to_bevy,
    },
    save::ActiveSave,
};
use bevy::prelude::*;

// MM6 0x44F9EA compacts the live object array before writing its 100-byte
// records at 0x44FA7E. Native placements already have stable DDM/DLV slots.
// Keep slotless pickups in the session only while the map is unloaded or
// in a checkpoint copy. The live entity owns their state during play.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct SavedDrop {
    item: openmm_data::save::inventory::rewards::LootItem,
    sprite: i16,
    #[serde(default)]
    descriptor: u16,
    position: [f32; 3],
    velocity: Option<[f32; 3]>,
    age: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct LiveDrops<'w, 's> {
    assets: Option<Res<'w, GameAssets>>,
    rows: Query<
        'w,
        's,
        (
            &'static DropItem,
            &'static Visual,
            &'static Transform,
            Option<&'static Flight>,
        ),
    >,
}

impl LiveDrops<'_, '_> {
    pub(crate) fn snapshot(&self) -> impl Iterator<Item = SavedDrop> + '_ {
        self.rows
            .iter()
            .filter(|(drop, ..)| drop.slot.is_none())
            .map(|(drop, visual, tf, flight)| SavedDrop {
                item: drop.item,
                sprite: visual.id,
                descriptor: self
                    .assets
                    .as_ref()
                    .and_then(|a| a.data().projectiles.descriptor_index(visual.id))
                    .unwrap_or_default(),
                position: tf.translation.to_array(),
                velocity: flight.map(|f| f.velocity.to_array()),
                age: visual.age,
            })
    }
}

/// 0x420971–0x4209A0 and 0x420077–0x4200A6 use the same launch.
pub(crate) fn throw_item(
    commands: &mut Commands,
    assets: &GameAssets,
    vars: &mut crate::mm6::game::state::state::GameVariables,
    item: openmm_data::save::inventory::rewards::LootItem,
    origin: Vec3,
    direction: Vec3,
) -> bool {
    let Some(info) = assets.data().items_table.as_ref().and_then(|db| db.get(item.id())) else {
        return false;
    };
    let sprite = info.sprite_index as i16;
    let (up, forward) = (184. * std::f32::consts::TAU / 2048.).sin_cos();
    let velocity = (direction.with_y(0.).normalize_or_zero() * forward + Vec3::Y * up) * 200.;
    let drop = SavedDrop {
        item,
        sprite,
        descriptor: 0,
        position: origin.to_array(),
        velocity: Some(velocity.to_array()),
        age: 0.,
    };
    if !drop.restore(commands, assets) {
        return false;
    }
    vars.remove_item(item.id().into(), 1);
    true
}

impl SavedDrop {
    pub(crate) fn native(&self) -> Option<openmm_data::save::inventory::ground::export::DropRecord> {
        use crate::mm6::game::save::bevy_to_mm6_position;
        let [x, y, z] = self.velocity.unwrap_or_default();
        (self.descriptor != 0).then(|| openmm_data::save::inventory::ground::export::DropRecord {
            sprite: self.sprite,
            descriptor: self.descriptor,
            item: self.item,
            position: bevy_to_mm6_position(self.position.into()),
            velocity: [x, -z, y].map(|v| v.round() as i16),
        })
    }

    fn restore(self, commands: &mut Commands, assets: &GameAssets) -> bool {
        let Some(obj) = assets.data().projectiles.get(self.sprite) else {
            return false;
        };
        let mut entity = commands.spawn((
            InGame,
            Transform::from_translation(self.position.into()),
            Visual {
                id: self.sprite,
                incoming: false,
                age: self.age,
            },
            DropItem {
                item: self.item,
                slot: None,
                radius: f32::from(obj.radius),
            },
        ));
        if let Some(velocity) = self.velocity {
            entity.insert(Flight {
                velocity: velocity.into(),
                remaining: f32::INFINITY,
                payload: Payload::Object,
            });
        }
        true
    }
}

pub(super) fn place(
    mut commands: Commands,
    map: Option<Res<CurrentMap>>,
    save: Option<ResMut<ActiveSave>>,
    assets: Res<GameAssets>,
    terrain: Option<Res<TerrainHeightMap>>,
    buildings: Option<Res<BuildingColliders>>,
    existing: Query<&DropItem>,
) {
    let (Some(map), Some(mut save)) = (map, save) else {
        return;
    };
    if !map.is_changed() {
        return;
    }
    // Streaming can temporarily swap CurrentMap while staging a neighbour.
    if existing.iter().any(|drop| drop.slot.is_some()) {
        return;
    }
    for drop in save.take_drops(&map.0) {
        drop.restore(&mut commands, &assets);
    }
    for row in save.ground_items(assets.assets(), &map.0) {
        let Some(obj) = assets.data().projectiles.get(row.sprite) else {
            continue;
        };
        if obj.flags.contains(Flags::NO_PICKUP) {
            continue;
        }
        let [x, y, z] = row.position;
        let mut at = Vec3::from(mm6_position_to_bevy(x, y, z));
        if map.0.is_outdoor()
            && let Some(h) = terrain.as_ref()
        {
            at.y = at.y.max(support_height(&h.heights, buildings.as_deref(), at));
        }
        let radius = f32::from(obj.radius).max(1.);
        at.y += f32::from(obj.height) * 0.5;
        commands.spawn((
            InGame,
            Transform::from_translation(at),
            Visual {
                id: row.sprite,
                incoming: false,
                age: 0.,
            },
            DropItem {
                item: row.item,
                slot: Some(row.slot),
                radius,
            },
        ));
    }
}

#[test]
#[ignore = "uses the installed New Sorpigal delta and sprite descriptors"]
fn staging_does_not_duplicate_stable_pickups() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::new_campaign(&assets).unwrap();
    let map = CurrentMap(save.map_name.clone());
    let mut app = App::new();
    app.insert_resource(map.clone())
        .insert_resource(save)
        .insert_resource(assets)
        .add_systems(Update, place);
    app.update();
    app.insert_resource(map);
    app.update();
    let w = app.world_mut();
    let mut rows = w.query::<(&DropItem, &Transform)>();
    assert_eq!(rows.iter(w).count(), 42);
    let (shoe, tf) = rows.iter(w).find(|(d, _)| d.slot == Some(38)).unwrap();
    assert_eq!(shoe.item.id(), 463);
    assert_eq!(tf.translation.xz(), Vec2::new(-11272., 8968.));
    assert!(
        shoe.hit_distance(tf.translation + Vec3::Y * 100., Vec3::NEG_Y, tf.translation, 200.)
            .is_some()
    );
}

#[test]
#[ignore = "uses the installed Castle Darkmoor events, archives and save template"]
fn darkmoor_drops_survive_checkpoint_and_leave_without_replaying_pickups() {
    use crate::mm6::{
        game::{
            player::party::Party,
            save,
            state::{GameTime, WorldState},
        },
        prepare::loading::LoadRequest,
    };
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::{evt::GameEvent, utils::MapName};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let map = MapName::try_from("cd2.blv").unwrap();
    let dest = MapName::try_from("d01.blv").unwrap();
    save.update_map(&map);
    save.enter_encounter_map(&map, 0, 7, false);
    let mut world = World::new();
    let evt = openmm_data::EvtFile::parse(assets.assets(), "cd2").unwrap();
    for id in [35, 36] {
        for step in &evt.events[&id] {
            if matches!(step.event, GameEvent::SummonObject { .. }) {
                super::summon(&mut world.commands(), &step.event, assets.data(), |_| 0);
            }
        }
    }
    world.flush();
    let ids: Vec<_> = world.query_filtered::<Entity, With<DropItem>>().iter(&world).collect();
    assert_eq!(ids.len(), 2);
    // Give only the resting sword a special bonus, preserving the other as a control.
    use openmm_data::save::inventory::rewards::LootItem;
    let mut record = [0u8; 28];
    record[0] = 1;
    record[12] = 3;
    record[20] = 1;
    world.get_mut::<DropItem>(ids[0]).unwrap().item = LootItem::Generated(record);
    // One sword has landed, one still has its launch velocity.
    let resting = Vec3::new(1.25, 300.5, -14144.);
    world
        .entity_mut(ids[0])
        .remove::<Flight>()
        .insert(Transform::from_translation(resting));
    world.insert_resource(save);
    world.insert_resource(CurrentMap(map.clone()));
    world.insert_resource(assets);
    let checkpoint = world
        .run_system_once(|save: Res<ActiveSave>, map: Res<CurrentMap>, live: LiveDrops| {
            let mut snapshot = save.clone();
            snapshot.store_drops(&map.0, &live);
            snapshot
        })
        .unwrap();
    assert!(world.resource_mut::<ActiveSave>().take_drops(&map).is_empty());
    let dir = std::env::temp_dir().join(format!(
        "openmm-cd2-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let (mut state, mut party, mut clock) = (WorldState::default(), Party::default(), GameTime::default());
    save::load::populate_state_from_save(&checkpoint, &mut state, &mut party, &mut clock);
    // Stand 174 units south of the launch point, looking toward the sword.
    let feet = Transform::from_xyz(551., 1., -13970.);
    let file = save::write::write_checkpoint(&dir, &checkpoint, &state, &party, &clock, &feet, 0.).unwrap();
    let archive = openmm_data::save::SaveFile::open(&file).unwrap();
    assert_eq!(&archive.chunk("cd2.dlv").unwrap()[4..8], &1u32.to_le_bytes());
    assert_eq!(archive.map_visit_ticks(&map), Some(clock.ticks()));
    let native_swords = |world: &World, path: &std::path::Path| {
        let save = openmm_data::save::SaveFile::open(path).unwrap();
        openmm_data::save::inventory::ground::pickups(world.resource::<GameAssets>().assets(), Some(&save), &map)
            .unwrap()
            .into_iter()
            .filter(|row| row.item.id() == 1)
            .collect::<Vec<_>>()
    };
    let swords = native_swords(&world, &file);
    assert_eq!(swords.len(), 2);
    assert!(
        swords
            .iter()
            .any(|s| s.position == [1, 14144, 300] && s.item == LootItem::Generated(record))
    );
    assert_eq!(
        swords.iter().filter(|s| s.item == LootItem::Generated(record)).count(),
        1
    );
    let loaded = ActiveSave::from_file(file.clone()).unwrap();
    let assets = world.resource::<GameAssets>().assets();
    assert!(loaded.ground_items(assets, &map).iter().all(|row| row.item.id() != 1));
    world.insert_resource(loaded);
    for id in ids {
        world.despawn(id);
    }
    world.run_system_once(place).unwrap();
    world.run_system_once(place).unwrap();
    let mut rows = world.query::<(Entity, &DropItem, &Transform, Option<&Flight>)>();
    let swords: Vec<_> = rows.iter(&world).filter(|(_, drop, ..)| drop.slot.is_none()).collect();
    assert_eq!(swords.len(), 2);
    assert!(
        swords
            .iter()
            .any(|(_, _, tf, f)| tf.translation == resting && f.is_none())
    );
    let (taken, _, _, flight) = swords.iter().find(|(_, _, _, f)| f.is_some()).unwrap();
    assert_eq!(flight.unwrap().velocity, Vec3::Y * 10.);
    // Both pickup paths despawn the entity only after the inventory accepts it.
    world.despawn(*taken);
    world.insert_resource(LoadRequest {
        map_name: dest.clone(),
        spawn_position: None,
        spawn_yaw: None,
    });
    world.run_system_once(save::actors::snapshot_outgoing).unwrap();
    let mut after = world.resource::<ActiveSave>().clone();
    assert!(after.take_drops(&dest).is_empty());
    let mut reentry = after.clone();
    let remaining = reentry.take_drops(&map);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].position, resting.to_array());
    assert_eq!(remaining[0].item, LootItem::Generated(record));
    let second =
        save::write::write_checkpoint(&dir, &after, &state, &party, &clock, &Transform::default(), 0.).unwrap();
    let remaining = native_swords(&world, &second);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].position, [1, 14144, 300]);
    assert_eq!(remaining[0].item, LootItem::Generated(record));
    let mut empty = ActiveSave::from_file(second.clone()).unwrap();
    assert_eq!(empty.take_drops(&map).len(), 1);
    let third = save::write::write_checkpoint(&dir, &empty, &state, &party, &clock, &Transform::default(), 0.).unwrap();
    assert!(native_swords(&world, &third).is_empty());
    for path in [file, second, third] {
        std::fs::remove_file(path).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
    assert!(after.enter_encounter_map(&map, 7 * 1440, 7, true));
    assert!(after.take_drops(&map).is_empty());
}
