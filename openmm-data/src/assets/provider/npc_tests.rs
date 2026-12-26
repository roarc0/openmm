use super::*;
use crate::assets::test_lod;

#[test]
fn street_npc_table_parse_synthetic() {
    // 2 header rows, then 2 NPC entries (tab-separated, 8+ cols)
    let data = b"# header row 1\nid\tname\tpic\tstate\tfame\trep\tmap\tprof\n\
        1\tJohn Smith\t42\t0\t0\t0\t0\t52\n\
        2\tJane Doe\t81\t0\t0\t0\t0\t53\n";
    let table = StreetNpcs::parse(data).unwrap();
    assert_eq!(table.npcs.len(), 2);

    let e1 = table.get(1).unwrap();
    assert_eq!(e1.name, "John Smith");
    assert_eq!(e1.portrait, 42);
    assert_eq!(e1.profession_id, 52);

    assert_eq!(table.portrait_name(1), Some("NPC042".to_string()));
    assert_eq!(table.npc_name(1), Some("John Smith"));
    assert_eq!(table.npc_name(2), Some("Jane Doe"));
}

#[test]
fn street_npc_table_get_invalid_id_returns_none() {
    let data = b"h1\nh2\n1\tFoo\t10\t0\t0\t0\t0\t52\n";
    let table = StreetNpcs::parse(data).unwrap();
    assert!(table.get(0).is_none()); // id must be > 0
    assert!(table.get(-1).is_none()); // negative id
    assert!(table.get(99).is_none()); // non-existent
}

#[test]
fn street_npc_table_from_lod() {
    let Some(assets) = test_lod() else {
        return;
    };
    let table = StreetNpcs::load(&assets).unwrap();
    assert!(!table.npcs.is_empty(), "npcdata.txt should have entries");
    let npc1 = table.get(1).expect("NPC id 1 should exist");
    assert!(!npc1.name.is_empty(), "NPC 1 should have a name");
    assert!(npc1.portrait > 0, "NPC 1 should have a portrait");
}

#[test]
fn street_npc_table_portrait_name_format() {
    let Some(assets) = test_lod() else {
        return;
    };
    let table = StreetNpcs::load(&assets).unwrap();
    if let Some(name) = table.portrait_name(1) {
        assert!(name.starts_with("NPC"), "portrait name should start with NPC");
        assert_eq!(name.len(), 6, "NPC+3digits = 6 chars");
    }
}

#[test]
fn join_and_news_are_flags_and_location_can_be_negative() {
    let table = StreetNpcs::parse(b"h1\nh2\n1\tFoo\t10\t0\t0\t0\t-1\t52\t1\t0\n").unwrap();
    let entry = table.get(1).unwrap();
    assert_eq!(entry.location_id, -1);
    assert!(entry.can_join && !entry.tells_news);
}

#[test]
fn street_portraits_and_professions_from_installation() {
    let Some(assets) = test_lod() else { return };
    let gd = GameData::load(&assets).unwrap();
    let pools = &gd.street_portraits;
    if crate::utils::find_path_case_insensitive(assets.game_dir().parent().unwrap(), "MM6.exe").is_none() {
        return;
    }
    assert_eq!((pools.male.len(), pools.female.len()), (120, 66));
    assert!(pools.male.contains(&14) && pools.female.contains(&99));
    for id in pools.male.iter().chain(&pools.female) {
        assert!(![9, 202].contains(id));
        assert!(assets.lod().icon(&format!("NPC{id:03}")).is_some());
    }
    for female in [true, false] {
        let npc = GeneratedNpc::for_actor(&gd, "oute3.odm", 3, female);
        let same = GeneratedNpc::for_actor(&gd, "OuTe3.ddm", 3, female);
        assert_eq!(npc.portrait, same.portrait);
        assert_eq!(npc.name, same.name);
        let pool = if female { &pools.female } else { &pools.male };
        assert!(pool.contains(&npc.portrait));
        assert!(
            gd.prof_table
                .as_ref()
                .unwrap()
                .get(npc.profession_id as u16)
                .unwrap()
                .random_chance
                > 0
        );
    }
}
