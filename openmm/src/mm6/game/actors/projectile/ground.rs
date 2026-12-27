//! Stationary DDM/DLV objects share their sprite and interaction path with EVT drops.
use super::{DropItem, Flags, GameAssets, InGame, Visual};
use crate::mm6::game::{
    map::{
        CurrentMap,
        collision::{BuildingColliders, TerrainHeightMap, support_height},
        coords::mm6_position_to_bevy,
    },
    save::ActiveSave,
};
use bevy::prelude::*;

pub(super) fn place(
    mut commands: Commands,
    map: Option<Res<CurrentMap>>,
    save: Option<Res<ActiveSave>>,
    assets: Res<GameAssets>,
    terrain: Option<Res<TerrainHeightMap>>,
    buildings: Option<Res<BuildingColliders>>,
    existing: Query<&DropItem>,
) {
    let (Some(map), Some(save)) = (map, save) else { return };
    if !map.is_changed() {
        return;
    }
    // Streaming can temporarily swap CurrentMap while staging a neighbour.
    if existing.iter().any(|drop| drop.slot.is_some()) {
        return;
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
    assert_eq!(shoe.item, 463);
    assert_eq!(tf.translation.xz(), Vec2::new(-11272., 8968.));
    assert!(
        shoe.hit_distance(tf.translation + Vec3::Y * 100., Vec3::NEG_Y, tf.translation, 200.)
            .is_some()
    );
}
