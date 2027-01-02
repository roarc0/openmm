//! Exercise the handoff from creation to a town visit and a fresh process.
use super::*;
use crate::mm6::game::{
    player::party::{member::Attribute, portrait::PortraitId},
    ui::party_creation::{CreationAction::*, creation_app},
};

const NAMES: [&str; 4] = ["Ryn", "Tali", "Kora", "Vex"];

fn check_party(w: &World) {
    let party = w.resource::<Party>();
    for (i, m) in party.members.iter().enumerate() {
        assert_eq!(m.name, NAMES[i]);
        assert_eq!(m.portrait, PortraitId::ALL[[1, 10, 8, 6][i]]);
        assert_eq!(m.class.id(), [9, 12, 3, 6][i]);
        assert_eq!(
            m.base_attrs,
            [
                [25, 7, 14, 11, 9, 11, 7],
                [24, 14, 7, 11, 11, 14, 7],
                [7, 9, 25, 11, 7, 11, 14],
                [20, 14, 9, 11, 14, 7, 11]
            ][i]
        );
        let mut skills = [0; 31];
        for index in [[1, 8, 10, 16], [1, 5, 13, 29], [6, 16, 17, 18], [2, 12, 14, 15]][i] {
            skills[index] = 1;
        }
        assert_eq!(m.skills, skills);
        assert_eq!(
            w.resource::<ActiveSave>().party.characters[i]
                .item_ids()
                .any(|id| id == 505),
            i == 0
        );
    }
}

#[test]
#[ignore = "requires installed MM6 creation, town and save data"]
fn custom_party_survives_town_and_cold_restart() {
    use std::{env, process::Command};
    const SLOT: &str = "OPENMM_TEST_CUSTOM_TOWN_SLOT";
    if let Some(path) = env::var_os(SLOT) {
        let save = ActiveSave::from_file(path.into()).unwrap();
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let mut w = start(save, assets);
        check_party(&w);
        assert_eq!(w.resource::<Party>().active, 2);
        assert_eq!(w.resource::<ActiveSave>().party.cursor_item(), Some(489));
        assert_eq!(speak(&mut w), 4);
        return;
    }

    let mut app = creation_app();
    app.world_mut().write_message(Begin);
    app.update();
    for (i, name) in NAMES.into_iter().enumerate() {
        let w = app.world_mut();
        let [a, b] = [[1, 7], [0, 8], [1, 4], [1, 4]][i];
        let stat = if i == 2 {
            Attribute::Personality
        } else {
            Attribute::Might
        };
        for action in [
            Portrait(i, if i == 0 { 1 } else { -1 }),
            Skill(a),
            Skill(b),
            Attribute(stat, Some(i)),
        ] {
            w.write_message(action);
        }
        for _ in 0..[11, 15, 11, 13][i] {
            w.write_message(Adjust(1));
        }
        app.update();
        // Name entry itself is outside the checkpoint test.
        app.world_mut().resource_mut::<Party>().members[i].name = name.into();
    }
    app.world_mut().write_message(Confirm);
    app.update();
    let mut w = start(
        app.world_mut().remove_resource().unwrap(),
        app.world_mut().remove_resource().unwrap(),
    );
    check_party(&w);
    assert_eq!(w.resource::<GameTime>().ticks(), 0x21c00);
    assert!(!owns(&w, 489));
    let door = walk::to_town(&mut w);
    assert_eq!(speak_at(&mut w, door), 3);
    topic(&mut w, 3, 4);
    w.resource_mut::<Party>().active = 2;
    let dir = env::temp_dir().join(format!(
        "openmm-custom-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_micros()
    ));
    let file = checkpoint(&mut w, &dir);
    let _copies = Copies(vec![file.clone()]);
    let test = concat!(module_path!(), "::custom_party_survives_town_and_cold_restart")
        .split_once("::")
        .unwrap()
        .1;
    let result = Command::new(env::current_exe().unwrap())
        .args(["--exact", test, "--ignored", "--nocapture"])
        .env(SLOT, file)
        .output()
        .unwrap();
    assert!(
        result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
