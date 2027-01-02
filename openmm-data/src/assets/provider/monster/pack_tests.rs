//! Installed map rosters, tier identity and save-compatible draw order.
use super::*;
use crate::test_lod;

#[test]
#[ignore = "installed MapStats, DMONLIST, monster stats and DSFT"]
fn native_pack_tiers_use_their_own_stats_and_art() {
    let Some(a) = test_lod() else { return };
    let data = a.data();
    for (map, pool, first, levels, health, palette) in [
        ("oute3.odm", 1, 76, [4, 6, 10], [13, 21, 40], 225),
        ("outb2.odm", 1, 31, [40, 50, 60], [280, 400, 540], 180),
        ("outb1.odm", 2, 52, [25, 30, 40], [137, 180, 280], 201),
    ] {
        for tier in 1..=3 {
            let i = usize::from(tier - 1);
            let group = Summon {
                pool,
                tier,
                count: 2,
                position: [0; 3],
            }
            .resolve(map, &a)
            .unwrap();
            assert_eq!(group.get_actors().len(), 2);
            let stats = data.monsters.by_monlist_id(first + tier - 2).unwrap();
            assert_eq!(stats.level, levels[i]);
            for actor in group.get_actors() {
                assert_eq!(actor.combat.monster_id, stats.id, "{map} tier {tier}");
                assert_eq!(actor.name, stats.display_name);
                assert_eq!(actor.hp, health[i]);
                assert_eq!(actor.palette_id, palette + i as u16);
                assert!(actor.combat.hostile);
            }
        }
    }
}

#[test]
#[ignore = "installed MM6 maps and sprite archives"]
fn native_pack_maps_resolve_every_tier() {
    let a = test_lod().expect("installed MM6 archives");
    let data = a.data();
    let mut maps = 0;
    let mut totals = [0; 3];
    let mut failures = std::collections::BTreeSet::new();
    for file in a.files_in("games").unwrap() {
        let map = file.to_ascii_lowercase();
        let Some(info) = data.mapstats.get(&map) else { continue };
        let mut plan = SpawnPlan {
            seed: Some(224),
            ..Default::default()
        };
        let mut points = Vec::new();
        let roster = if map.ends_with(".odm") {
            plan.placed = crate::ddm::Ddm::load(&a, &map).unwrap().actors.len();
            for s in crate::odm::Odm::load(&a, &map).unwrap().spawn_points {
                if s.spawn_type != 0 {
                    points.push(s.monster_index);
                }
            }
            Monsters::load_seeded(&a, &map, data, plan).unwrap()
        } else if map.ends_with(".blv") {
            let blv = crate::blv::Blv::load(&a, &map).unwrap();
            plan.placed = crate::dlv::Dlv::new(&a, &map, blv.door_count, blv.doors_data_size)
                .unwrap()
                .actors
                .len();
            for s in &blv.spawn_points {
                if s.spawn_type == 3 {
                    points.push(s.monster_index);
                }
            }
            Monsters::load_for_blv_seeded(&blv.spawn_points, &map, data, &a, plan).unwrap()
        } else {
            continue;
        };
        assert!(plan.placed + roster.len() < 500, "{map}");
        assert!(roster.iter().all(|m| m.combat.monster_id != 0 && m.hp > 0), "{map}");
        totals[0] += plan.placed;
        totals[1] += points.len();
        totals[2] += roster.len();
        // A random point expands to a pack, a forced tier adds one member.
        // Count fixed DLV slots separately (the queen in D02).
        let random = points.iter().filter(|&&id| id <= 3).count();
        let counts = (random, points.len() - random, plan.placed, roster.len());
        match map.as_str() {
            "d01.blv" => assert_eq!(counts, (47, 4, 0, 211)),
            "d02.blv" => assert_eq!(counts, (57, 0, 1, 218)),
            "t1.blv" => assert_eq!(counts, (49, 4, 0, 186)),
            _ => {}
        }
        let mut groups = roster.entries().chunk_by(|_, next| next.group_index != 0);
        for &index in &points {
            let group = groups.next().expect("missing rolled encounter");
            let (family, _, slot, forced) = info.monster_for_index(index).unwrap();
            let (lo, hi) = if forced == 0 {
                info.count_range_for_slot(slot)
            } else {
                (1, 1)
            };
            assert!(
                (usize::from(lo)..=usize::from(hi)).contains(&group.len()),
                "{map} {family}"
            );
            assert_eq!(group[0].position(), group[0].spawn_position, "{map}");
            assert!(group[1..].iter().all(|m| m.spawn_angle.is_some()));
            for m in group {
                assert!(forced == 0 || forced == m.variant);
                let desc = &data.monlist.monsters[usize::from(m.combat.monster_id - 1)];
                assert!(
                    desc.internal_name
                        .eq_ignore_ascii_case(&format!("{family}{}", char::from(b'A' + m.variant - 1))),
                    "{map} {family}"
                );
            }
        }
        assert!(groups.next().is_none());
        maps += 1;
        if map == "oute3.odm" {
            assert_eq!(
                [1, 2, 10, 11].map(|id| points.iter().filter(|&&i| i == id).count()),
                [22, 18, 8, 8]
            );
            assert_eq!(info.count_range_for_slot(0), (3, 5));
            assert_eq!(info.difficulty[0], 1);
        }
        points.sort_unstable();
        points.dedup();
        for index in points {
            let (family, _, _, forced) = info.monster_for_index(index).unwrap();
            for tier in 1..=3 {
                if forced != 0 && tier != forced {
                    continue;
                }
                let desc = data.monlist.find_by_name(family, tier).unwrap();
                if variant_from_internal_name(&desc.internal_name) != tier
                    || resolve_sprite_group(&desc.sprite_names[0], &data.dsft, &a).is_none()
                {
                    failures.insert((map.clone(), family, tier));
                }
            }
        }
    }
    assert_eq!(maps, 67);
    // Synthetic state 224 on each map. Includes non-hostile actors.
    assert_eq!(totals, [342, 2615, 8391]);
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
#[ignore = "installed New Sorpigal spawn groups"]
fn native_pack_capacity_rejects_whole_group_before_rolling_members() {
    let Some(a) = test_lod() else { return };
    let point = |index| SpawnPointRef {
        position: [1; 3],
        radius: 32,
        spawn_type: 3,
        monster_index: index,
    };
    let points = [point(1), point(10)];
    // State 224 rolls five goblins. At 495 slots occupied these would reach
    // 500, so the forced King alone fits and takes the very next angle.
    let plan = SpawnPlan {
        seed: Some(224),
        placed: 495,
        ..Default::default()
    };
    let group = Monsters::from_spawn_points(&points, "oute3.odm", a.data(), &a, plan).unwrap();
    assert_eq!(group.len(), 1);
    let mut member = group.entries()[0].clone();
    member.spawn_radius = 128;
    member.spawn_angle = Some(1280);
    assert_eq!(member.position(), [-90, -90, 1]);
    assert_eq!(group.entries()[0].variant, 3);
    assert_eq!(group.entries()[0].position(), point(10).position);
    let group =
        Monsters::from_spawn_points(&points, "oute3.odm", a.data(), &a, SpawnPlan { placed: 494, ..plan }).unwrap();
    assert_eq!(group.len(), 5);
}

#[test]
#[ignore = "installed MM6 maps and actor tables"]
fn native_pack_legacy_earth_slots_keep_following_draws() {
    let Some(a) = test_lod() else { return };
    let point = |monster_index| SpawnPointRef {
        position: [0; 3],
        radius: 64,
        spawn_type: 3,
        monster_index,
    };
    let plan = SpawnPlan {
        seed: Some(224),
        placed: 0,
        legacy_slots: true,
    };
    let points = [point(2), point(10)];
    let old = Monsters::from_spawn_points(&points, "outb1.odm", a.data(), &a, plan).unwrap();
    let mut draws = rolls::Rolls(224);
    let count = draws.count(2, 4);
    for _ in 0..count {
        draws.percent();
    }
    assert_eq!(old.len(), 1);
    assert_eq!(old.entries()[0].spawn_angle, Some(draws.angle()));
    let new = Monsters::from_spawn_points(
        &points,
        "outb1.odm",
        a.data(),
        &a,
        SpawnPlan {
            legacy_slots: false,
            ..plan
        },
    )
    .unwrap();
    assert_eq!(new.len(), count + 1);
    assert!(
        new.entries()[..count]
            .iter()
            .all(|m| (52..=54).contains(&m.combat.monster_id))
    );
}

#[test]
#[ignore = "installed MM6 maps and monster tables"]
fn native_pack_population_sample() {
    let a = test_lod().expect("installed MM6 archives");
    // Include fixed slots and bystanders, just like the native DDM/DLV count.
    for (map, expected) in [
        ("oute3.odm", [198, 215, 229]),
        ("outd3.odm", [379, 399, 419]),
        ("d01.blv", [194, 206, 220]),
        ("d02.blv", [205, 220, 234]),
    ] {
        let indoor = map.ends_with(".blv").then(|| crate::blv::Blv::load(&a, map).unwrap());
        let placed = match &indoor {
            Some(b) => crate::dlv::Dlv::new(&a, map, b.door_count, b.doors_data_size)
                .unwrap()
                .actors
                .len(),
            None => crate::ddm::Ddm::load(&a, map).unwrap().actors.len(),
        };
        let mut totals = Vec::new();
        for seed in 0..128u32 {
            let plan = SpawnPlan {
                seed: Some(seed.wrapping_mul(2654435761)),
                placed,
                ..Default::default()
            };
            let roster = match &indoor {
                Some(b) => Monsters::load_for_blv_seeded(&b.spawn_points, map, a.data(), &a, plan),
                None => Monsters::load_seeded(&a, map, a.data(), plan),
            }
            .unwrap();
            assert!(roster.iter().all(|actor| actor.hostile), "{map}");
            totals.push(placed + roster.len());
        }
        totals.sort_unstable();
        assert_eq!([totals[0], totals[64], totals[127]], expected, "{map}");
    }
}

#[test]
#[ignore = "installed MM6 New Sorpigal markers, stats and palettes"]
fn native_pack_self_guild_balcony_rolls_each_goblin() {
    let assets = test_lod().expect("installed MM6 archives");
    let map = "oute3.odm";
    let odm = crate::odm::Odm::load(&assets, map).unwrap();
    let info = assets.data().mapstats.get(map).unwrap();
    let (_, _, slot, forced) = info.monster_for_index(odm.spawn_points[52].monster_index).unwrap();
    assert_eq!(forced, 0);
    assert_eq!(info.count_range_for_slot(slot), (3, 5));
    let mut odds = [0; 3];
    for roll in 0..100 {
        odds[usize::from(info.spawn_variant(slot, roll) - 1)] += 1;
    }
    assert_eq!(odds, [90, 8, 2]);

    // Replay the entire map stream so earlier groups consume their draws.
    let pack = |seed, marker: usize| {
        let roster = Monsters::load_seeded(&assets, map, assets.data(), Some(seed)).unwrap();
        roster
            .iter()
            .filter(|m| m.spawn_position == odm.spawn_points[marker].position)
            .map(|m| (m.combat.monster_id, m.hp, m.palette_id))
            .collect::<Vec<_>>()
    };
    let goblin = (76, 13, 225);
    let shaman = (77, 21, 226);
    let king = (78, 40, 227);
    assert_eq!(pack(1, 52), [goblin; 3]);
    assert_eq!(pack(1, 20), [goblin, shaman, goblin, goblin]);
    assert_eq!(pack(24, 52), [king, goblin, goblin]);
    assert_eq!(pack(438, 52), [goblin, shaman, goblin, goblin, shaman]);
}
