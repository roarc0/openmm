use super::*;

#[test]
fn original_scripts_keep_every_record_in_source_order() {
    let Some(assets) = crate::test_lod() else { return };
    let mut maps = vec!["global".to_owned()];
    for name in assets.files_in("games").unwrap() {
        let lower = name.to_ascii_lowercase();
        if let Some((stem, "odm" | "blv")) = lower.rsplit_once('.') {
            maps.push(stem.to_owned());
        }
    }
    let mut counts = [0; 256];
    let mut groups = 0;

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
                assert_eq!(
                    encode_command(&step.event),
                    raw[4..],
                    "{map} event {id} step {}: {:?}",
                    step.step,
                    step.event
                );
            }
        }
    }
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
    let Some(assets) = crate::test_lod() else { return };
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
            jump_step: 23,
            ..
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
    let assets =
        crate::Assets::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("missing-test-data")).unwrap();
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
    assert!(check_skill(0xc8, 1, 8));
    assert!(check_skill(0xc8, 2, 8));
    assert!(!check_skill(0xc8, 3, 8));
}

// Independent wire layout from the MM6 catalog. Rebuild opcode and operands from
// typed fields only so swapped offsets, truncation and wrong variants cannot hide
// behind correct record counts or a copy of the input.
fn encode_command(event: &GameEvent) -> Vec<u8> {
    use GameEvent::*;
    macro_rules! fields {
        ($op:expr, $($field:expr),+ $(,)?) => {{
            let mut out = vec![$op];
            $(out.extend(($field).to_le_bytes());)+
            out
        }};
    }
    fn named(mut out: Vec<u8>, name: &str) -> Vec<u8> {
        let (bytes, _, errors) = encoding_rs::WINDOWS_1252.encode(name);
        assert!(!errors);
        out.extend_from_slice(&bytes);
        out.push(0);
        out
    }
    match event {
        Exit => vec![1, 0],
        SpeakInHouse { house_id } => fields!(2, house_id),
        PlaySoundAt { sound_id, x, y } => fields!(3, sound_id, x, y),
        Hint { str_id, .. } => fields!(4, str_id),
        LocationName { str_id, .. } => fields!(5, str_id),
        MoveToMap {
            x,
            y,
            z,
            direction,
            pitch,
            vertical_speed,
            house_id,
            icon,
            map_name,
        } => named(
            fields!(6, x, y, z, direction, pitch, vertical_speed, house_id, icon),
            map_name,
        ),
        OpenChest { id } => fields!(7, id),
        ShowFace { player, expression } => fields!(8, player, u8::try_from(*expression).unwrap()),
        ReceiveDamage {
            player,
            damage_type,
            amount,
        } => fields!(9, player, damage_type, amount),
        SetSnow { effect, on } => fields!(10, effect, on),
        SetTexture { face_id, texture_name } => named(fields!(11, face_id), texture_name),
        SetTextureOutdoors {
            model,
            facet,
            texture_name,
        } => named(fields!(12, model, facet), texture_name),
        SetSprite {
            decoration_id,
            visibility,
            sprite_name,
        } => named(fields!(13, decoration_id, visibility), sprite_name),
        Compare { var, value, jump_step } => fields!(14, var.0, value, jump_step),
        ChangeDoorState { door_id, action } => fields!(15, door_id, *action as u8),
        Add { var, value } => fields!(16, var.0, value),
        Subtract { var, value } => fields!(17, var.0, value),
        Set { var, value } => fields!(18, var.0, value),
        SummonMonsters {
            pool,
            tier,
            count,
            x,
            y,
            z,
        } => fields!(19, pool, tier, count, x, y, z),
        Cmd14 { value, flag } => fields!(20, value, flag),
        CastSpell {
            spell_id,
            skill_mastery,
            skill_level,
            from_x,
            from_y,
            from_z,
            to_x,
            to_y,
            to_z,
        } => fields!(
            21,
            u8::try_from(*spell_id).unwrap(),
            u8::try_from(*skill_mastery).unwrap(),
            u8::try_from(*skill_level).unwrap(),
            from_x,
            from_y,
            from_z,
            to_x,
            to_y,
            to_z
        ),
        SpeakNPC { npc_id } => fields!(22, npc_id),
        SetFacesBit { face_id, bit, on } => fields!(23, face_id, bit, on),
        SetFacetBitOutdoors { model, facet, mask, on } => fields!(24, model, facet, mask, on),
        RandomGoTo { steps } => {
            let mut out = vec![25];
            out.extend(steps);
            assert!(out.len() <= 7);
            out.resize(7, 0);
            out
        }
        InputString {
            question,
            answers,
            jump_step,
            ..
        } => fields!(26, question, answers[0], answers[1], jump_step),
        Cmd1B { first, second } => fields!(27, first, second),
        Cmd1C { value } => fields!(28, value),
        StatusText { str_id, .. } => fields!(29, str_id),
        ShowMessage { str_id, .. } => fields!(30, str_id),
        OnTimer(t) | OnLongTimer(t) => {
            let op = if matches!(event, OnTimer(_)) { 31 } else { 38 };
            fields!(
                op,
                t.year,
                t.month,
                t.week,
                t.hour,
                t.minute,
                t.second,
                t.interval_half_minutes,
                t.reserved
            )
        }
        ToggleIndoorLight { light_id, on } => fields!(32, light_id, on),
        PressAnyKey => vec![33, 0],
        SummonObject {
            object_type,
            x,
            y,
            z,
            speed,
            count,
            random_angle,
        } => fields!(34, object_type, x, y, z, speed, count, random_angle),
        ForPartyMember { player } => fields!(35, player),
        Jmp { target_step } => fields!(36, target_step),
        OnMapReload => vec![37, 0],
        SetNPCTopic {
            npc_id,
            topic_index,
            event_id,
        } => fields!(39, npc_id, topic_index, event_id),
        MoveNPC { npc_id, map_id } => fields!(40, npc_id, map_id),
        GiveItem {
            strength,
            item_type,
            item_id,
        } => fields!(41, strength, item_type, item_id),
        ChangeEvent { new_event_id } => fields!(42, new_event_id),
        CheckSkill {
            skill_id,
            mastery,
            skill_level,
            jump_step,
        } => fields!(43, skill_id, mastery, skill_level, jump_step),
        _ => panic!("unexpected MM6 command: {event:?}"),
    }
}

#[test]
fn timer_operands_preserve_flags_interval_and_reserved_word() {
    // The installed scripts have zero padding, so also exercise nonzero bytes.
    let bytes = [2, 3, 4, 17, 58, 59, 0x34, 0x12, 0xcd, 0xab];
    let timer = EvtTimer::parse(&bytes).unwrap();
    assert_eq!(timer.interval_half_minutes, 0x1234);
    assert_eq!(timer.reserved, 0xabcd);
    assert!(EvtTimer::parse(&bytes[..9]).is_none());
    for event in [GameEvent::OnTimer(timer), GameEvent::OnLongTimer(timer)] {
        assert_eq!(encode_command(&event)[1..], bytes);
    }
}

#[test]
#[ignore = "requires installed VI global and map scripts"]
fn installed_reaction_commands() {
    let assets = crate::test_lod().expect("MM6 installation required");
    let mut maps = vec!["global".to_owned()];
    for name in assets.files_in("games").unwrap() {
        if let Some((stem, "odm" | "blv")) = name.to_ascii_lowercase().rsplit_once('.') {
            maps.push(stem.to_owned());
        }
    }
    let mut tally = std::collections::BTreeMap::new();
    for map in &maps {
        for step in EvtFile::parse(&assets, map).unwrap().events.values().flatten() {
            let key = match step.event {
                GameEvent::ShowFace { player, expression } => ("face", player, expression),
                GameEvent::CharacterAnimation { player, anim_id } => ("animation", player, i32::from(anim_id)),
                _ => continue,
            };
            *tally.entry(key).or_insert(0usize) += 1;
        }
    }
    assert_eq!(maps.len(), 68);
    // Count actual EVT instructions separately from engine-generated animations.
    let mut targets = [0; 7];
    let mut groups = std::collections::BTreeSet::new();
    for ((kind, player, expression), count) in tally {
        assert_eq!(kind, "face");
        targets[usize::from(player)] += count;
        let group = u8::try_from(expression).unwrap();
        assert!(assets.data().interface.frame(group, 0).is_some());
        groups.insert(group);
    }
    assert_eq!(targets, [0, 0, 0, 0, 15, 15, 17]);
    assert_eq!(groups.len(), 15);
}
