//! MM6 actor death routine effects for destroying the Hive reactor.
use super::Summon;

const fn guard(pool: u8, x: i32, y: i32) -> Summon {
    Summon {
        pool,
        tier: 3,
        count: 1,
        position: [x, y, -2256],
    }
}

/// MM6.exe 0x40323D..0x403438. Keep the native call order for saved actor slots.
pub const REINFORCEMENTS: [Summon; 16] = [
    guard(2, 4352, 20096),
    guard(2, 6016, 21504),
    guard(2, 2816, 22016),
    guard(1, 4352, 24704),
    guard(1, 2944, 23552),
    guard(1, 6144, 23424),
    guard(2, 2688, 19840),
    guard(2, 1920, 21760),
    guard(2, 6144, 19840),
    guard(2, 7168, 21760),
    guard(1, 2584, 25728),
    guard(1, 5248, 25728),
    guard(1, 1792, 23168),
    guard(1, 2688, 25216),
    guard(1, 7296, 23040),
    guard(1, 6144, 25088),
];

/// Door IDs and ChangeDoorState actions at 0x40343D..0x40347A.
pub const DOORS: [(u32, u8); 5] = [(28, 0), (30, 1), (51, 0), (52, 0), (53, 1)];

/// 0x403484..0x4034AB writes only X, Y and heading. Zero Z preserves party elevation.
pub const EXIT_POSITION: [i32; 3] = [3328, 25920, 0];
pub const EXIT_DIRECTION: i32 = 512;

#[test]
#[ignore = "uses the installed Hive map, door and monster data"]
fn hive_reactor_targets_resolve() {
    let Some(assets) = crate::test_lod() else { return };
    let map = "hive.blv";
    let blv = crate::blv::Blv::load(&assets, map).unwrap();
    let dlv = crate::dlv::Dlv::new(&assets, map, blv.door_count, blv.doors_data_size).unwrap();
    for (id, _) in DOORS {
        assert!(
            dlv.doors.iter().any(|d| d.door_id == id && !d.vertex_ids.is_empty()),
            "door {id}"
        );
    }
    for spawn in REINFORCEMENTS {
        let group = spawn.resolve(map, &assets).unwrap();
        let actors = group.get_actors();
        assert_eq!(actors.len(), 1);
        assert_eq!(actors[0].position[2], spawn.position[2]);
        assert!(!actors[0].standing_sprite.is_empty());
    }
}
