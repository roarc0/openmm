use super::*;
use openmm_data::save::inventory::{
    equipment::{Location, Slot},
    rewards::LootItem,
};

#[test]
#[ignore = "uses the installed MM6 equipment table and item footprints"]
fn worn_wand_ring_and_pack_survive_checkpoint() {
    let mut app = campaign();
    let spawn = app.world().resource::<ActiveSave>().spawn_position;
    app.world_mut().resource_scope(|w, assets: Mut<GameAssets>| {
        let a = assets.assets();
        let db = a.data().items_table.as_ref().unwrap();
        let mut save = w.resource_mut::<ActiveSave>();
        let c = &mut save.party.characters[0];
        for id in c.item_ids().collect::<Vec<_>>() {
            assert!(c.surrender(id));
        }
        for (id, slot) in [(153, Slot::MainHand), (120, Slot::Ring1)] {
            let mut record = [0; 28];
            record[0] = id;
            record[20] = 1;
            if slot == Slot::MainHand {
                record[16] = 7;
            } else {
                record[4] = 1;
                record[8] = 7;
            }
            assert!(c.receive_loot(a, LootItem::Generated(record)));
            assert_eq!(c.equip(c.pack_item(0).unwrap(), db, Some(slot)), Ok(slot));
        }
        assert!(c.receive_item(a, 2));
        assert!(c.receive_item(a, 121));
        assert_eq!(c.wand_spell(db), Some(86));
        assert_eq!(c.spend_charge(db), None);
    });
    let camera = Transform::from_translation(spawn);
    for expected in [6, 5] {
        reload_at(&mut app, &camera, 0.);
        app.world_mut().resource_scope(|w, assets: Mut<GameAssets>| {
            let db = assets.data().items_table.as_ref().unwrap();
            let mut save = w.resource_mut::<ActiveSave>();
            let c = &mut save.party.characters[0];
            assert_eq!(
                c.inspect_item(Location::Worn(Slot::MainHand)).unwrap().charges(),
                expected
            );
            assert_eq!(c.wand_spell(db), Some(86));
            assert_eq!(c.equipped(Slot::Ring1), Some(120));
            assert_eq!(c.gear_bonuses().attributes[0], 7);
            assert_eq!(c.pack_item(0).unwrap().id, 2);
            assert_eq!(c.pack_item_at(14).unwrap().id, 2);
            assert_eq!(c.pack_item(1).unwrap().id, 121);
            assert_eq!(c.item_ids().count(), 4);
            if expected == 6 {
                assert_eq!(c.spend_charge(db), None);
            }
        });
    }
}
