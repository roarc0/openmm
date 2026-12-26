//! Check the shipped files with the runtime parser, including hidden and video actions.
use super::{
    Screen, ScreenKind,
    runtime::ScreenLayers,
    scripting::{Action, parse_action},
};
use std::{collections::BTreeMap, fs, path::Path};

fn screens() -> BTreeMap<String, Screen> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/screens");
    let mut screens = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "ron") {
            continue;
        }
        let id = path.file_stem().unwrap().to_str().unwrap();
        let screen = super::loader::load_screen_in(path.parent().unwrap(), id).unwrap();
        assert_eq!(path.file_stem().unwrap().to_str().unwrap(), screen.id);
        assert!(screens.insert(screen.id.clone(), screen).is_none());
    }
    assert!(screens.contains_key("ingame"));
    screens
}

#[test]
fn shipped_routes_resolve() {
    let all = screens();
    let mut errors = Vec::new();
    for (id, s) in &all {
        for key in s.keys.keys() {
            if crate::game::controls::parse_key_code(key).is_none() {
                errors.push(format!("{id}: unknown key {key}"));
            }
        }
        let actions = s
            .on_load
            .iter()
            .chain(&s.on_close)
            .chain(s.keys.values().flatten())
            .chain(s.elements.iter().flat_map(|e| {
                e.on_click()
                    .iter()
                    .chain(e.on_hover())
                    .chain(e.as_video().into_iter().flat_map(|v| &v.on_end))
            }));
        for raw in actions {
            match parse_action(raw) {
                Action::ShowScreen(name) | Action::LoadScreen(name) | Action::HideScreen(name)
                    if !all.contains_key(&name) =>
                {
                    errors.push(format!("{id}: {raw}"))
                }
                Action::Unknown(_) if id != "makeme" => errors.push(format!("{id}: unknown {raw}")),
                _ => {}
            }
        }
    }
    errors.sort();
    errors.dedup();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
fn only_top_modal_can_handle_keys() {
    let mut layers = ScreenLayers::default();
    for id in ["hud", "dialog", "options"] {
        let mut screen = Screen::new(id);
        if id != "hud" {
            screen.kind = ScreenKind::Modal;
        }
        layers.order.push(id.into());
        layers.screens.insert(id.into(), screen);
    }
    assert_eq!(
        layers.keyboard_targets().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        ["options"]
    );
}

#[test]
fn overlay_modes_have_real_screens() {
    use crate::game::ui::{UiMode::*, overlay::screen_for_mode};
    let all = screens();
    for mode in [
        World,
        Building,
        NpcDialogue,
        Chest,
        Inventory,
        Stats,
        Rest,
        Map,
        TurnBattle,
    ] {
        assert!(all.contains_key(screen_for_mode(mode)), "{mode:?}");
    }
}

#[test]
fn journal_routes_open_the_shared_view() {
    use super::scripting::{ScriptContext, execute_actions};
    use crate::game::ui::journal::Section;
    let all = screens();
    let journal = &all["journal"];
    assert_eq!(journal.kind, ScreenKind::Modal);
    let ctx = ScriptContext {
        vars: &Default::default(),
        config_flags: &Default::default(),
    };
    for (screen, id, section) in [
        ("playing", "icons/BUTTBK1", Section::Quests),
        ("playing", "icons/BUTTBK2", Section::Notes),
    ] {
        let button = all[screen].elements.iter().find(|e| e.id() == id).unwrap();
        assert_eq!(
            execute_actions(button.on_click(), &ctx),
            [Action::Journal(section), Action::ShowScreen(journal.id.clone())]
        );
    }
    for (key, id) in [("M", "icons/BUTTBK3"), ("T", "icons/BUTTBK4"), ("Q", "icons/BUTTBK1")] {
        let playing = &all["playing"];
        let button = playing.elements.iter().find(|e| e.id() == id).unwrap();
        assert_eq!(playing.keys[key], button.on_click());
    }
}

#[test]
fn modal_children_receive_input_but_covered_layers_do_not() {
    let mut layers = ScreenLayers::default();
    let mut all = screens();
    for id in ["ingame", "playing", "chdetails", "chdetails_stats"] {
        layers.order.push(id.into());
        layers.screens.insert(id.into(), all.remove(id).unwrap());
    }
    assert!(layers.input_screen("playing").is_none());
    assert!(layers.input_screen("ingame").is_none());
    assert!(layers.input_screen("chdetails").is_some());
    assert!(layers.input_screen("chdetails_stats").is_some());
}

#[test]
fn building_variants_share_the_live_panel() {
    use crate::game::events::events::building_screen_for_type;
    let all = screens();
    for kind in ["Bank", "Tavern", "Weapon Shop", "Temple", "Guild", "Stables", "House"] {
        let screen = &all[building_screen_for_type(kind)];
        assert_eq!(screen.kind, ScreenKind::Modal);
        assert!(screen.elements.iter().any(|e| e.id() == "interior"), "{kind}");
        assert_eq!(screen.keys["Escape"], ["CloseWindow()"]);
    }
}
