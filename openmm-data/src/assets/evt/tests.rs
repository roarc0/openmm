use super::*;

#[test]
fn original_scripts_keep_every_record_in_source_order() {
    let assets = crate::assets::test_lod().unwrap();
    let mut maps = vec!["global".to_owned()];
    for name in assets.files_in("games").unwrap() {
        let lower = name.to_ascii_lowercase();
        if let Some((stem, "odm" | "blv")) = lower.rsplit_once('.') {
            maps.push(stem.to_owned());
        }
    }
    let mut counts = [0; 256];
    let mut groups = 0;
    let mut unknown = vec![];
    for map in &maps {
        let parsed = EvtFile::parse(&assets, map).unwrap();
        let data = assets.get_decompressed(format!("icons/{map}.evt")).unwrap();
        let mut records = data.as_slice();
        let mut labels = HashMap::<u16, Vec<&[u8]>>::new();
        while !records.is_empty() {
            let (row, rest) = records.split_at(1 + records[0] as usize);
            labels
                .entry(u16::from_le_bytes([row[1], row[2]]))
                .or_default()
                .push(row);
            counts[row[4] as usize] += 1;
            records = rest;
        }
        groups += labels.len();
        assert_eq!(parsed.events.len(), labels.len(), "{map}");
        for (id, steps) in labels {
            let event = &parsed.events[&id];
            assert_eq!(event.len(), steps.len(), "{map} {id}");
            for (step, raw) in event.iter().zip(steps) {
                assert_eq!(step.step, raw[3], "{map} {id}");
                if let GameEvent::Unhandled { opcode, ref params, .. } = step.event {
                    assert_eq!(opcode, raw[4]);
                    assert_eq!(params, &raw[5..]);
                    unknown.push(opcode);
                }
            }
        }
    }
    unknown.sort();
    assert_eq!(unknown, [20, 20, 20, 20, 20, 20, 20, 27, 28]);
    assert_eq!(
        (
            maps.len(),
            groups,
            counts.iter().sum::<usize>(),
            counts.iter().filter(|&&n| n > 0).count()
        ),
        (68, 2860, 14477, 43)
    );
}

#[test]
fn original_operands() {
    let assets = crate::assets::test_lod().unwrap();
    macro_rules! check {
        ($map:literal, $id:literal, $step:literal, $pattern:pat $(if $guard:expr)?) => {{
            let file = EvtFile::parse(&assets, $map).unwrap();
            let steps = &file.events[&$id];
            assert!(
                steps.iter().any(|s| s.step == $step && matches!(&s.event, $pattern $(if $guard)?)),
                "{} event {} step {}: {:?}", $map, $id, $step, steps
            );
        }};
    }
    use GameEvent::*;
    check!(
        "cd1",
        18,
        1,
        SummonMonsters {
            pool: 3,
            tier: 3,
            count: 5,
            x: -2194,
            y: 4048,
            z: 225
        }
    );
    check!(
        "cd1",
        70,
        0,
        OnTimer(EvtTimer {
            interval_half_minutes: 20,
            hour: 0,
            ..
        })
    );
    check!(
        "cd1",
        70,
        1,
        CastSpell {
            spell_id: 6,
            skill_mastery: 0,
            skill_level: 10,
            from_x: 2995,
            from_y: 9373,
            from_z: -840,
            to_x: 2000,
            to_y: 9373,
            to_z: -840
        }
    );
    check!(
        "cd1",
        69,
        3,
        InputString {
            question: 14,
            answers: [15, 16],
            jump_step: 23
        }
    );
    check!("cd1",59,2,SetSprite{decoration_id:394,visibility:1,sprite_name} if sprite_name=="crysdisc");
    check!(
        "cd2",
        35,
        1,
        SummonObject {
            object_type: 2081,
            speed: 1000,
            count: 1,
            random_angle: 0,
            ..
        }
    );
    check!(
        "t7",
        1,
        1,
        CheckSkill {
            skill_id: 26,
            mastery: 0,
            skill_level: 8,
            jump_step: 4
        }
    );
    check!(
        "t7",
        1,
        2,
        ReceiveDamage {
            player: 4,
            damage_type: 2,
            amount: 50
        }
    );
    check!(
        "outc3",
        220,
        2,
        SetFacetBitOutdoors {
            model: 4,
            facet: -1,
            mask: 0x2000,
            on: 0
        }
    );
    check!(
        "outc3",
        220,
        5,
        SetFacetBitOutdoors {
            model: 4,
            facet: -1,
            mask: 0x2000,
            on: 1
        }
    );
    check!("outc1", 211, 2, SetSnow { effect: 0, on: 1 });
    check!("outd3", 203, 0, SetSnow { effect: 1, on: 0 });
    check!(
        "d05",
        25,
        5,
        ShowFace {
            player: 4,
            expression: 52
        }
    );
    check!("d05",10,1,RandomGoTo{steps} if steps==&[15,20,15,11,7,3]);
    check!("global", 411, 3, ChangeEvent { new_event_id: 410 });
    check!("d04", 57, 0, OnLongTimer(EvtTimer { hour: 12, .. }));
    check!(
        "oute3",
        220,
        0,
        PlaySoundAt {
            sound_id: 26,
            x: -14600,
            y: 13500
        }
    );
    check!("outb1",90,4,MoveToMap{pitch:0,vertical_speed:0,house_id:197,icon:5,map_name,..} if map_name=="T7.Blv");
}

#[test]
fn malformed_records_and_string_indices() {
    assert_eq!(decode_strings(b"A\0\0\x85\0B"), ["A", "", "…", "B"]);
    let assets = crate::assets::test_lod().unwrap();
    for bad in [&[0][..], &[10, 1, 0, 0, 1], &[5, 1, 0, 1, 8, 2], &[4, 1, 0, 0, 7]] {
        let mut bytes = vec![5, 1, 0, 0, 1, 0];
        bytes.extend_from_slice(bad);
        let error = EvtFile::decode(&assets, "bad", &[], &bytes).err().unwrap();
        assert!(error.to_string().contains("bad.evt at 6"));
    }
}

#[test]
fn t7_perception_uses_rank_not_mastery_bits() {
    assert!(!check_skill(0x87, 0, 8));
    assert!(check_skill(8, 0, 8));
    assert!(check_skill(0x88, 0, 8));
    assert!(check_skill(0x48, 1, 8));
    assert!(!check_skill(0x88, 1, 8));
}
