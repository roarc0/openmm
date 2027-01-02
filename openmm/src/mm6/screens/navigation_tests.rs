//! Check the shipped files with the runtime parser, including hidden and video actions.
use super::{
    Screen, ScreenKind,
    runtime::ScreenLayers,
    scripting::{Action, parse_action},
};
use std::{collections::BTreeMap, fs, path::Path};

fn screens() -> BTreeMap<String, Screen> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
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
fn npc_greeting_is_owned_by_dialogue() {
    // SpeakNPC selects the active member’s reaction, including silence for hirelings.
    assert!(screens()["npc_speak"].on_load.is_empty());
}

#[test]
fn shipped_routes_resolve() {
    let all = screens();
    let mut errors = Vec::new();
    for (id, s) in &all {
        for key in s.keys.keys() {
            if crate::mm6::game::controls::parse_key_code(key).is_none() {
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
                Action::Unknown(_) => errors.push(format!("{id}: unknown {raw}")),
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
    use crate::mm6::game::ui::{UiMode::*, overlay::screen_for_mode};
    let all = screens();
    for id in ["chdetails", "ingame_menu_rest", "ingame_menu_map"] {
        assert!(all.contains_key(id), "{id}");
    }
    for mode in [
        World,
        Building,
        NpcDialogue,
        Chest,
        EventPrompt,
        Transition,
        TurnBattle,
        Defeat,
    ] {
        assert!(all.contains_key(screen_for_mode(mode)), "{mode:?}");
    }
}

#[test]
fn journal_routes_open_the_shared_view() {
    use super::scripting::{ScriptContext, execute_actions};
    use crate::mm6::game::ui::journal::Section;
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
    for index in 0..5 {
        let button = journal
            .elements
            .iter()
            .find(|e| e.id() == format!("note_tab_{index}"))
            .unwrap();
        assert_eq!(
            execute_actions(button.on_click(), &ctx),
            [Action::Journal(Section::NoteTab(index))]
        );
    }
    for (key, id) in [("M", "icons/BUTTBK3"), ("T", "icons/BUTTBK4"), ("Q", "icons/BUTTBK1")] {
        let playing = &all["playing"];
        let button = playing.elements.iter().find(|e| e.id() == id).unwrap();
        assert_eq!(playing.keys[key], button.on_click());
    }
}

#[test]
fn character_tab_buttons_switch_children_without_closing_the_sheet() {
    let all = screens();
    let sheet = &all["chdetails"];
    let tabs = ["stats", "inventory", "skills", "awards"];
    for tab in tabs {
        let show = format!(r#"ShowScreen("chdetails_{tab}")"#);
        let actions = sheet
            .elements
            .iter()
            .map(|e| e.on_click())
            .find(|a| a.last() == Some(&show))
            .unwrap();
        assert!(!actions.iter().any(|a| a == r#"HideScreen("chdetails")"#));
        for other in tabs {
            if other != tab {
                assert!(actions.contains(&format!(r#"HideScreen("chdetails_{other}")"#)));
            }
        }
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
    use crate::mm6::game::events::events::building_screen_for_type;
    let all = screens();
    for key in ["1", "2", "3", "4", "Tab"] {
        assert_eq!(all["npc_speak"].keys[key], all["chdetails"].keys[key]);
    }
    for (id, y) in [
        ("service_0", 146.),
        ("service_1", 176.),
        ("amount", 186.),
        ("balance", 220.),
    ] {
        let row = all["bank"]
            .elements
            .iter()
            .find(|e| e.id() == id)
            .unwrap()
            .as_text()
            .unwrap();
        assert_eq!(row.position, (483., y));
        assert_eq!(row.size.0, 148.);
        assert_eq!(row.font, "arrus");
    }
    for kind in [
        "Bank",
        "Tavern",
        "Weapon Shop",
        "Armor Shop",
        "Temple",
        "Guild",
        "Stables",
        "Boats",
        "House",
        "Training",
        "Town Hall",
        "Throne",
        "Jail",
        "The Seer",
        "Circus",
        "General Store",
        "Magic Shop",
        "Dungeon Ent",
    ] {
        let screen = &all[building_screen_for_type(kind)];
        assert_eq!(screen.kind, ScreenKind::Modal);
        assert_eq!(screen.keys["Tab"], ["NextMember()"]);
        for key in ["1", "2", "3", "4"] {
            let expected = if kind == "Bank" {
                format!(r#"AmountDigit("{key}")"#)
            } else {
                all["chdetails"].keys[key][0].clone()
            };
            assert_eq!(screen.keys[key], [expected]);
        }
        for id in ["interior", "panel", "proprietor", "resident_0", "exit"] {
            assert!(screen.elements.iter().any(|e| e.id() == id), "{kind} {id}");
        }
        assert_eq!(screen.keys["Escape"], ["CloseWindow()"]);
    }
}

#[test]
fn legacy_button_states_load_and_save_with_canonical_names() {
    let image: super::ImageElement = ron::from_str(
        r#"(id:"btn", position:(0.,0.), states:{
        "hover_texture":(texture:"old"), "hover":(texture:"current"), "pressed":(texture:"down")
    })"#,
    )
    .unwrap();
    assert_eq!(image.texture_for_state("hover"), Some("current"));
    assert_eq!(image.texture_for_state("clicked"), Some("down"));
    assert!(!ron::to_string(&image).unwrap().contains("hover_texture"));
    let menu = screens().remove("menu").unwrap();
    assert!(
        menu.elements
            .iter()
            .filter_map(|e| e.as_image())
            .any(|i| i.states.get("hover").is_some_and(|s| s.animation.is_some()))
    );
}

#[test]
fn hex_text_colors_preserve_channels() {
    use super::fonts::{WHITE, resolve_text_color};
    assert_eq!(resolve_text_color("#28180c"), [40, 24, 12, 255]);
    assert_eq!(resolve_text_color("#ffff9b80"), [255, 255, 155, 128]);
    assert_eq!(resolve_text_color("#incorrect"), WHITE);
}

#[test]
fn sprite_targets_can_be_scoped_to_one_screen() {
    let marker = super::runtime::RuntimeElement {
        screen_id: "journal".into(),
        index: 0,
        element_id: "book".into(),
    };
    assert!(marker.matches_target("book"));
    assert!(marker.matches_target("journal#book"));
    assert!(!marker.matches_target("calendar#book"));
}

#[test]
fn hit_area_offsets_are_relative_to_the_art_and_scale_with_it() {
    let area: super::HitArea = ron::from_str("(offset:(-3.,-7.),size:(30.,87.))").unwrap();
    let node = area.node((30., 75.)).unwrap();
    use bevy::prelude::Val;
    assert_eq!(node.left, Val::Percent(-10.));
    assert_eq!(node.width, Val::Percent(100.));
    assert!(area.node((0., 75.)).is_none());
}

#[test]
fn menu_hotkeys_match_button_actions() {
    let all = screens();
    for (screen, key, id) in [
        ("menu", "C", "credits"),
        ("menu", "N", "new_game"),
        ("menu", "L", "load_game"),
        ("menu", "A", "advanced"),
        ("menu", "S", "advanced"),
        ("segue", "C", "create_party"),
        ("segue", "Q", "quick_start"),
    ] {
        let s = &all[screen];
        let button = s.elements.iter().find(|e| e.id() == id).unwrap();
        assert_eq!(button.on_click(), s.keys[key]);
    }
}

#[test]
fn loading_tracks_keep_cast_flight_and_impact_exclusive() {
    let loading = screens().remove("loading").unwrap();
    let tracks = loading
        .elements
        .iter()
        .filter_map(|e| e.as_image())
        .filter_map(|img| img.progress.map(|track| (img, track)))
        .collect::<Vec<_>>();
    for step in 0..=21 {
        let visible = tracks
            .iter()
            .filter(|(_, track)| track.includes(step))
            .collect::<Vec<_>>();
        assert_eq!(visible.len(), 1, "step {step}");
        let (img, track) = visible[0];
        let expected = match step {
            0 => "cast",
            1 => "release",
            2..=19 => "fireball",
            20 => "impact",
            _ => "aftermath",
        };
        assert_eq!(img.id, expected);
        if img.id == "fireball" {
            let position = track.position(img.position, step);
            assert_eq!(
                position,
                (
                    (205 + 245 * (step - 1) / 18) as f32,
                    (173 + 10 * (step - 1) / 18) as f32
                )
            );
        }
    }
}

#[test]
fn shop_racks_follow_mm6_rows_and_bank_owns_enter() {
    let screens = screens();
    for (id, count, last) in [
        ("armor_shop", 8, (405., 126.)),
        ("weapon_shop", 6, (410., 30.)),
        ("magic_shop", 12, (415., 306.)),
        ("general_store", 12, (415., 306.)),
    ] {
        let items: Vec<_> = screens[id]
            .elements
            .iter()
            .filter(|e| e.id().starts_with("stock_"))
            .collect();
        assert_eq!(items.len(), count);
        assert_eq!(items.last().unwrap().position(), last);
    }
    let mut layers = ScreenLayers::default();
    for id in ["bank", "npc_speak"] {
        layers.order.push(id.into());
        layers.screens.insert(id.into(), screens[id].clone());
        assert_eq!(layers.binds_key(bevy::prelude::KeyCode::Enter), id == "bank");
    }
}

#[test]
fn shop_grid_expands_to_native_backpack_cells() {
    let screens = screens();
    for id in ["armor_shop", "general_store", "weapon_shop", "magic_shop"] {
        let grid: Vec<_> = screens[id]
            .elements
            .iter()
            .filter(|e| e.id().starts_with("pack_cell_"))
            .collect();
        assert_eq!(grid.len(), 126);
        assert_eq!(grid[125].position(), (431., 272.));
        assert_eq!(grid[125].on_click()[0], r#"ServiceItem("125")"#);
    }
}

#[test]
fn character_rows_bind_to_unique_properties() {
    let all = screens();
    for (screen, last) in [
        ("chdetails_skills", "sheet.skill_30"),
        ("chdetails_awards", "sheet.award_14"),
    ] {
        let rows = &all[screen].elements;
        assert!(rows.iter().filter_map(|e| e.as_text()).any(|t| t.source == last));
        assert_eq!(
            rows.iter()
                .map(|e| e.id())
                .collect::<std::collections::HashSet<_>>()
                .len(),
            rows.len()
        );
    }
}

#[test]
fn active_oval_and_ready_lights_are_separate_native_draws() {
    let all = screens();
    for (i, x) in [22., 135., 248., 360.].into_iter().enumerate() {
        let find = |id: String| {
            all["ingame"]
                .elements
                .iter()
                .find(|e| e.id() == id)
                .unwrap()
                .as_image()
                .unwrap()
        };
        let gem = find(format!("ready_{i}"));
        assert_eq!(gem.position, (x + 56., 378.));
        assert_eq!(gem.size, (7., 10.));
        let oval = find(format!("active_{i}"));
        assert_eq!(oval.position, (x - 6., 376.));
        assert_eq!(oval.size, (69., 91.));
    }
}

#[test]
fn skills_tab_substitutes_the_same_row_for_quotes_and_purchases() {
    use crate::mm6::game::events::skills::Command;
    let all = screens();
    for index in 0..31 {
        let row = all["chdetails_skills"]
            .elements
            .iter()
            .find(|e| e.id() == format!("skill_{index}"))
            .unwrap()
            .as_image()
            .expect("one button across the skill, mastery and rank");
        assert_eq!(row.size, (204., 14.));
        assert_eq!(parse_action(&row.on_hover[0]), Action::Skill(Command::Inspect(index)));
        assert_eq!(parse_action(&row.on_click[0]), Action::Skill(Command::Raise(index)));
    }
}

#[test]
fn game_options_offer_save_load_and_confirm_destructive_choices() {
    let all = screens();
    assert!(!all["playing"].keys.contains_key("F3"));
    let options = &all["ingame_menu_options"];
    for (key, action) in [
        ("S", r#"ShowScreen("menu_save")"#),
        ("L", r#"ShowScreen("menu_load")"#),
        ("N", "ConfirmNewGame()"),
        ("Q", "ConfirmQuit()"),
    ] {
        assert_eq!(options.keys[key][0], action);
        assert!(options.elements.iter().any(|e| e.on_click() == options.keys[key]));
    }
    assert_eq!(all["menu_load"].keys["Escape"], ["CancelLoad()"]);
    let save = &all["menu_save"];
    assert_eq!(save.keys["Escape"], ["CloseWindow()"]);
    assert_eq!(save.keys["Enter"], ["SaveGame()"]);
    for i in 0..7 {
        let row = save.elements.iter().find(|e| e.id() == format!("slot_{i}")).unwrap();
        let hit = save.elements.iter().find(|e| e.id() == format!("select_{i}")).unwrap();
        assert_eq!(hit.on_click(), [format!(r#"SelectSave("{i}")"#)]);
        assert_eq!(row.as_text().unwrap().color, format!("$saveslot[{i}].color"));
    }
}

#[test]
fn jewelry_uses_the_unoutlined_glass_at_the_native_blit_origin() {
    use bevy::prelude::Vec2;
    let all = screens();
    let glass = all["chdetails"]
        .elements
        .iter()
        .find(|e| e.id() == "magnify")
        .unwrap()
        .as_image()
        .unwrap();
    assert_eq!(Vec2::from(glass.position), Vec2::new(603., 299.));
    assert_eq!(Vec2::from(glass.size), Vec2::new(33., 51.));
}

#[test]
fn startup_respects_independent_logo_and_intro_preferences() {
    use super::{
        scripting::{ScriptContext, execute_actions},
        setup::startup_screen,
    };
    let all = screens();
    let vars = Default::default();
    for skip_intro in [false, true] {
        let config_flags = if skip_intro {
            ["skip_intro".to_owned()].into()
        } else {
            Default::default()
        };
        let ctx = ScriptContext {
            vars: &vars,
            config_flags: &config_flags,
        };
        let after_logo = if skip_intro { "menu" } else { "mm6Intro" };
        assert_eq!(startup_screen(true, skip_intro), after_logo);
        assert_eq!(startup_screen(false, skip_intro), "3dologo");
        for (id, next) in [("3dologo", "jvc"), ("jvc", after_logo), ("mm6Intro", "menu")] {
            let video = all[id].elements[0].as_video().unwrap();
            assert_eq!(video.position, (0., 0.));
            assert_eq!(video.size, (640., 480.), "{id} must cover the full reference canvas");
            assert_eq!(execute_actions(&video.on_end, &ctx), [Action::LoadScreen(next.into())]);
            assert!(video.skippable);
            assert_eq!(
                execute_actions(&video.on_skip, &ctx),
                [Action::LoadScreen("menu".into())]
            );
        }
    }
}

#[test]
#[ignore = "uses the installed MM6 Anims2.vid and icons.lod"]
fn ending_movies_and_results_decode_from_the_installed_archives() {
    use crate::mm6::{assets::GameAssets, game::ui::Ending};
    use openmm_data::assets::SmkDecoder;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let all = screens();
    for (stage, name, frames) in [
        (Ending::start(true), "Comped", 176),
        (Ending::Dome, "End_dome", 109),
        (Ending::FinalSequence, "End_seq1", 866),
        (Ending::Explosion, "Planetxp", 339),
    ] {
        let screen = &all[stage.screen()];
        assert_eq!(screen.kind, ScreenKind::Modal);
        let vid = screen.elements[0].as_video().unwrap();
        assert_eq!(vid.video, name);
        assert!(vid.skippable && !vid.looping);
        assert_eq!(vid.on_end, ["CloseWindow()"]);
        let mut movie = SmkDecoder::new(assets.smk_bytes(name).unwrap()).unwrap();
        assert_eq!((movie.width, movie.height, movie.frame_count), (320, 200, frames));
        assert_eq!(vid.position, (0., 40.));
        assert_eq!(vid.size, (640., 400.));
        assert_eq!(movie.next_frame().unwrap().len(), 320 * 200 * 4);
    }
    for (stage, name) in [(Ending::Victory, "winbg.pcx"), (Ending::Loss, "losebg.pcx")] {
        let screen = &all[stage.screen()];
        let result = screen.elements[0].as_image().unwrap();
        assert_eq!(screen.kind, ScreenKind::Modal);
        assert_eq!(result.on_click, ["CloseWindow()"]);
        assert_eq!(screen.keys["Escape"], result.on_click);
        assert_eq!(result.texture_for_state("default").unwrap(), format!("icons/{name}"));
        let image = assets.lod().icon(name).unwrap();
        assert_eq!((image.width(), image.height()), (640, 480));
        assert_eq!(result.size, (640., 480.));
    }
}

#[test]
fn npc_reply_is_one_unpaged_message() {
    let all = screens();
    let elements = &all["npc_speak"].elements;
    assert!(!elements.iter().any(|e| e.id() == "page"));
    assert!(
        elements
            .iter()
            .filter_map(|e| e.as_text())
            .any(|t| t.source == "npc.greeting" && t.on_click.is_empty())
    );
}

#[test]
fn gamepad_uses_gameplay_actions_and_respects_flight_and_modals() {
    use super::{debug::console::ConsoleState, interaction::screen_keys, runtime::ScreenActions};
    use crate::mm6::game::{
        state::WorldState,
        ui::{UiMode, UiState},
    };
    use GamepadButton::*;
    use bevy::prelude::*;

    let all = screens();
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ScreenLayers>()
        .init_resource::<WorldState>()
        .init_resource::<UiState>()
        .init_resource::<ConsoleState>()
        .add_message::<bevy::input::keyboard::KeyboardInput>()
        .add_message::<ScreenActions>()
        .init_resource::<Time>()
        .add_systems(Update, screen_keys);
    let id = app.world_mut().spawn(Gamepad::default()).id();
    let mut press = |mode: UiMode, screen: &str, flying, console, button| {
        let w = app.world_mut();
        w.resource_mut::<UiState>().mode = mode;
        w.resource_mut::<WorldState>().player.fly_mode = flying;
        w.resource_mut::<ConsoleState>().open = console;
        let mut layers = w.resource_mut::<ScreenLayers>();
        layers.order = vec![screen.into()];
        layers.screens.clear();
        layers.screens.insert(screen.into(), all[screen].clone());
        let mut pad = w.get_mut::<Gamepad>(id).unwrap();
        pad.digital_mut().reset_all();
        pad.digital_mut().press(button);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<ScreenActions>>()
            .drain()
            .flat_map(|m| m.actions)
            .collect::<Vec<_>>()
    };
    for (mode, screen) in [(UiMode::Building, "training"), (UiMode::NpcDialogue, "npc_speak")] {
        assert_eq!(press(mode, screen, false, false, North), ["NextMember()"]);
        assert!(press(mode, screen, false, false, RightTrigger2).is_empty());
    }
    for (mode, screen) in [(UiMode::World, "playing"), (UiMode::TurnBattle, "turnbattle")] {
        assert_eq!(press(mode, screen, false, false, RightTrigger2), ["Attack()"]);
        assert_eq!(press(mode, screen, false, false, LeftTrigger2), ["CastReadySpell()"]);
        assert_eq!(press(mode, screen, true, false, RightTrigger), ["Attack()"]);
        assert_eq!(press(mode, screen, true, false, LeftTrigger), ["CastReadySpell()"]);
        assert_eq!(press(mode, screen, false, false, North), ["NextMember()"]);
        assert_eq!(press(mode, screen, false, false, DPadRight), [r#"Portrait("3")"#]);
        assert!(press(mode, screen, false, true, RightTrigger).is_empty());
    }
    for button in [LeftTrigger2, RightTrigger2, West, East, South] {
        assert!(press(UiMode::World, "playing", true, false, button).is_empty());
    }
    assert_eq!(
        press(UiMode::World, "playing", false, false, LeftThumb),
        [r#"ShowScreen("ingame_menu_options")"#]
    );
    assert!(press(UiMode::World, "spellbook", false, false, RightTrigger).is_empty());
    assert_eq!(
        press(UiMode::TurnBattle, "turnbattle", false, false, South),
        ["PassTurn()"]
    );
    assert_eq!(
        press(UiMode::World, "playing", false, false, Start),
        ["EnterTurnBattle()"]
    );
    assert_eq!(
        press(UiMode::TurnBattle, "turnbattle", false, false, Start),
        ["CloseWindow()"]
    );
}

#[test]
fn gamepad_follows_menu_rows_and_columns_and_wraps() {
    use super::gamepad::navigate;
    use bevy::prelude::*;
    let buttons = [(127., 180.), (350., 180.), (127., 233.), (350., 233.)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| (Entity::from_raw_u32(i as u32).unwrap(), Vec2::new(x, y)))
        .collect::<Vec<_>>();
    let first = buttons[0].0;
    assert_eq!(navigate(&buttons, None, Vec2::ZERO), Some(first));
    assert_eq!(navigate(&buttons, Some(first), Vec2::X), Some(buttons[1].0));
    assert_eq!(navigate(&buttons, Some(first), Vec2::Y), Some(buttons[2].0));
    assert_eq!(navigate(&buttons, Some(first), Vec2::NEG_Y), Some(buttons[2].0));
    assert_eq!(navigate(&[], Some(first), Vec2::Y), None);
}

#[test]
fn gamepad_selects_visible_npc_topics_and_b_closes_only_the_top_screen() {
    use super::{
        ScreenButton, gamepad, interaction,
        runtime::{RuntimeElement, ScreenActions},
    };
    use GamepadButton::*;
    use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*, ui::UiGlobalTransform};

    let all = screens();
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<crate::mm6::game::ui::UiState>()
        .init_resource::<Time>()
        .init_resource::<gamepad::Focus>()
        .init_resource::<ScreenLayers>()
        .add_message::<bevy::input::keyboard::KeyboardInput>()
        .add_message::<ScreenActions>()
        .add_systems(
            Update,
            (
                gamepad::update,
                interaction::resolve_buttons,
                interaction::screen_click,
                interaction::screen_keys,
            )
                .chain(),
        );
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    for screen in ["playing", "npc_speak"] {
        layers.order.push(screen.into());
        layers.screens.insert(screen.into(), all[screen].clone());
    }
    let id = app.world_mut().spawn(Gamepad::default()).id();
    for (i, name) in ["topic_0", "topic_1", "topic_2"].into_iter().enumerate() {
        let index = all["npc_speak"].elements.iter().position(|e| e.id() == name).unwrap();
        app.world_mut().spawn((
            ScreenButton,
            RuntimeElement {
                screen_id: "npc_speak".into(),
                index,
                element_id: name.into(),
            },
            ComputedNode {
                size: Vec2::new(148., 19.),
                ..default()
            },
            UiGlobalTransform::from_xy(550., 160. + 30. * i as f32),
            if i == 1 {
                InheritedVisibility::HIDDEN
            } else {
                InheritedVisibility::VISIBLE
            },
        ));
    }
    let press = |app: &mut App, button| {
        let mut pad = app.world_mut().get_mut::<Gamepad>(id).unwrap();
        pad.digital_mut().reset_all();
        pad.digital_mut().press(button);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<ScreenActions>>()
            .drain()
            .flat_map(|m| m.actions)
            .collect::<Vec<_>>()
    };
    app.update();
    assert!(press(&mut app, DPadDown).is_empty());
    assert_eq!(press(&mut app, South), [r#"NpcTopic("2")"#]);
    assert_eq!(press(&mut app, East), ["CloseWindow()"]);
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    layers.order.push("menu_load".into());
    layers.screens.insert("menu_load".into(), all["menu_load"].clone());
    assert_eq!(press(&mut app, East), ["CancelLoad()"]);
    assert!(app.world().resource::<gamepad::Focus>().target.is_none());
}

#[test]
fn held_combat_keys_repeat_only_in_uninterrupted_real_time() {
    use super::{debug::console::ConsoleState, interaction::screen_keys, runtime::ScreenActions};
    use crate::mm6::game::ui::{UiMode, UiState};
    use bevy::prelude::*;
    let all = screens();
    for id in ["playing", "turnbattle"] {
        assert!(!all[id].keys.contains_key("Space"));
    }
    assert_eq!(all["turnbattle"].keys["B"], ["PassTurn()"]);
    let mut app = App::new();
    app.init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ScreenLayers>()
        .init_resource::<Time>()
        .init_resource::<UiState>()
        .init_resource::<ConsoleState>()
        .add_message::<bevy::input::keyboard::KeyboardInput>()
        .add_message::<ScreenActions>()
        .add_systems(Update, screen_keys);
    let frame = |app: &mut App, ms| {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(ms));
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut()
            .resource_mut::<Messages<ScreenActions>>()
            .drain()
            .flat_map(|m| m.actions)
            .collect::<Vec<_>>()
    };
    for (mode, screen) in [(UiMode::World, "playing"), (UiMode::TurnBattle, "turnbattle")] {
        app.world_mut().resource_mut::<UiState>().mode = mode;
        let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
        layers.order = vec![screen.into()];
        layers.screens.insert(screen.into(), all[screen].clone());
        use crate::system::config::{GameConfig, Profile};
        use KeyCode::*;
        for (profile, attack, cast) in [(Profile::Classic, KeyA, KeyS), (Profile::Modern, KeyQ, KeyE)] {
            let mut cfg = GameConfig::default();
            cfg.input.select(profile);
            app.insert_resource(cfg);
            if profile == Profile::Modern {
                for key in [KeyW, KeyA, KeyS, KeyD, KeyF] {
                    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
                    assert!(frame(&mut app, 1).is_empty());
                }
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyJ);
                assert_eq!(frame(&mut app, 1), ["QuestLog()"]);
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            }
            for (code, action) in [(attack, "Attack()"), (cast, "CastReadySpell()")] {
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(code);
                assert_eq!(frame(&mut app, 1), [action]);
                assert!(frame(&mut app, 10).is_empty());
                assert!(
                    frame(&mut app, 260).is_empty(),
                    "elapsed time alone must not issue an attack"
                );
                let repeat = |app: &mut App| {
                    app.world_mut().write_message(bevy::input::keyboard::KeyboardInput {
                        key_code: code,
                        logical_key: bevy::input::keyboard::Key::Character("a".into()),
                        state: bevy::input::ButtonState::Pressed,
                        text: None,
                        repeat: true,
                        window: Entity::PLACEHOLDER,
                    });
                };
                repeat(&mut app);
                repeat(&mut app);
                let repeated = frame(&mut app, 250);
                assert!(frame(&mut app, 1).is_empty());
                if screen == "playing" {
                    assert_eq!(repeated, [action]);
                } else {
                    assert!(repeated.is_empty());
                }
                app.world_mut().resource_mut::<ConsoleState>().open = true;
                assert!(frame(&mut app, 200).is_empty());
                app.world_mut().resource_mut::<ConsoleState>().open = false;
                repeat(&mut app);
                assert!(frame(&mut app, 200).is_empty());
                app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            }
        }
    }
}

#[test]
fn native_shortcuts_match_hud_and_modal_buttons() {
    let all = screens();
    for (screen, key, button) in [
        ("playing", "5", "follower_0"),
        ("playing", "6", "follower_1"),
        ("playing", "N", "icons/BUTTBK2"),
        ("spellbook", "Space", "ready"),
        ("ingame_menu_rest", "R", "icons/restb4"),
        ("ingame_menu_rest", "D", "icons/restb1"),
        ("ingame_menu_rest", "H", "icons/restb2"),
        ("ingame_menu_rest", "M", "icons/restb3"),
        ("ingame_menu_rest", "Escape", "icons/restexit"),
        ("ingame_menu_options", "R", "resume"),
        ("chdetails", "S", "icons/buttsta1"),
        ("chdetails", "K", "icons/buttski1"),
        ("chdetails", "I", "icons/buttinv1"),
        ("chdetails", "A", "icons/buttawa1"),
    ] {
        let s = &all[screen];
        let actions = s.elements.iter().find(|e| e.id() == button).unwrap().on_click();
        assert_eq!(s.keys[key], actions, "{screen} {key}");
    }
    for id in ["playing", "turnbattle"] {
        assert_eq!(all[id].keys["Z"], [r#"ShowScreen("quickref")"#]);
        for i in 0..4 {
            let key = (i + 1).to_string();
            assert_eq!(all[id].keys[&key], [format!(r#"Portrait("{i}")"#)]);
            assert_eq!(all["makeme"].keys[&key], [format!(r#"SelectMember("member{i}")"#)]);
        }
    }
}

#[test]
#[ignore = "requires the original MM6.exe keyboard and button tables"]
fn installed_mm6_keyboard_bindings() {
    // At 0x41A1E7 argument ten becomes the button's shortcut byte.
    // These are the push-immediate sites of the original English executable.
    let path = std::path::PathBuf::from(openmm_data::get_data_path());
    let exe = openmm_data::utils::find_path_case_insensitive(path.parent().unwrap(), "MM6.exe").unwrap();
    let bytes = fs::read(exe).unwrap();
    let all = screens();
    for (screen, expected, offsets) in [
        (
            "playing",
            "\t1234QNMT56CRZ",
            &[
                0x1872d, 0x18783, 0x187d5, 0x18828, 0x18886, 0x18906, 0x18962, 0x189be, 0x18a1a, 0x18b82, 0x18baa,
                0x18c5f, 0x18cb8, 0x18d11,
            ][..],
        ),
        ("ingame_menu_rest", "RDHM", &[0x1d815, 0x1d861, 0x1d8ad, 0x1d8f8]),
        (
            "ingame_menu_options",
            "RNLSCQ",
            &[0x2bf2f, 0x2bf55, 0x2bf7f, 0x2bfa9, 0x2bfd2, 0x2bffc],
        ),
        ("chdetails", "SKIA", &[0x1fafd, 0x1fb58, 0x1fbb3, 0x1fc11]),
        ("spellbook", "\t", &[0xce94]),
        ("menu", "NLC", &[0x507a8, 0x507fd, 0x50852]),
        ("makeme", "1234", &[0x5227d, 0x522a8, 0x522d8, 0x52306]),
        ("segue", "CQ", &[0x52ece, 0x52efd]),
    ] {
        assert_eq!(expected.len(), offsets.len());
        for (byte, &offset) in expected.bytes().zip(offsets) {
            assert_eq!(bytes[offset..offset + 2], [0x6a, byte], "{screen} at {offset:x}");
            let key = if byte == 9 {
                "Tab".to_owned()
            } else {
                char::from(byte).to_string()
            };
            assert!(all[screen].keys.contains_key(&key), "{screen} missing {key}");
        }
    }
    for (offset, code) in [(0x18a76, b'-'), (0x18acf, b'+'), (0x18afa, b'=')] {
        assert_eq!(bytes[offset..offset + 2], [0x6a, code]);
    }
}

#[test]
fn dungeon_transition_buttons_match_keyboard_and_map_loading_skips_the_intro() {
    let all = screens();
    let panel = &all["transition"];
    assert_eq!(panel.kind, ScreenKind::Modal);
    for (id, key, action) in [
        ("enter", "Enter", Action::ConfirmTransition),
        ("cancel", "Escape", Action::CloseWindow),
    ] {
        let button = panel.elements.iter().find(|e| e.id() == id).unwrap();
        assert_eq!(button.on_click(), panel.keys[key]);
        assert_eq!(parse_action(&panel.keys[key][0]), action);
    }
    let small = &all["map_loading"];
    assert!(small.elements.iter().all(|e| e.as_image().unwrap().progress.is_none()));
    assert_eq!(
        small.elements[0].as_image().unwrap().texture_for_state("default"),
        Some("icons/bardata")
    );
}

#[test]
fn creation_stat_columns_and_load_calendar_stay_separate() {
    let all = screens();
    let text = |screen: &str, id: &str| {
        all[screen]
            .elements
            .iter()
            .filter_map(|element| element.as_text())
            .find(|element| element.id == id)
            .unwrap_or_else(|| panic!("{screen}/{id}"))
    };
    for column in 0..4 {
        for (row, stat) in [
            "might",
            "intellect",
            "personality",
            "endurance",
            "accuracy",
            "speed",
            "luck",
        ]
        .iter()
        .enumerate()
        {
            let label = text("makeme", &format!("{stat}_{column}"));
            let value = text("makeme", &format!("{stat}_{column}_value"));
            assert_eq!(label.position.1, 160. + row as f32 * 16.);
            assert_eq!(label.position.1, value.position.1);
            assert!(label.position.0 + label.size.0 <= value.position.0);
            assert_eq!(value.align, "right");
        }
    }
    let time = text("menu_load", "game_time");
    let date = text("menu_load", "game_date");
    assert_eq!(time.value, "$saveslot.time");
    assert_eq!(date.value, "$saveslot.date");
    assert!(date.position.1 > time.position.1);
}

#[test]
fn character_panels_use_plain_leather_under_the_buttons() {
    let all = screens();
    for name in ["chdetails", "item_target"] {
        let background = all[name]
            .elements
            .iter()
            .filter_map(|element| element.as_image())
            .find(|image| image.position == (8., 8.) && image.size == (460., 344.))
            .unwrap();
        assert_eq!(background.texture_for_state("default"), Some("icons/leather"), "{name}");
    }
}

#[test]
fn character_button_targets_start_at_the_artwork_origin() {
    let all = screens();
    for (index, name) in ["buttsta1", "buttski1", "buttinv1", "buttawa1", "buttexi1"]
        .iter()
        .enumerate()
    {
        let icon = format!("icons/{name}");
        let button = all["chdetails"]
            .elements
            .iter()
            .find(|e| e.id() == icon)
            .unwrap()
            .as_image()
            .unwrap();
        assert_eq!(button.position, (22. + 93. * index as f32, 318.));
        assert_eq!(button.size, (64., 32.));
        assert_eq!(button.texture_for_state("default"), Some(icon.as_str()));
        let hit = button.hit_area.unwrap();
        assert_eq!(hit.offset, (0., 0.));
        assert_eq!(hit.size, (75., 33.));
    }
}

#[test]
fn active_character_tabs_use_highlight_art_and_award_arrows_scroll() {
    let all = screens();
    let image = |tab: &str, id: &str| {
        all[&format!("chdetails_{tab}")]
            .elements
            .iter()
            .find(|e| e.id() == id)
            .unwrap()
            .as_image()
            .unwrap()
    };
    for (tab, art, x) in [
        ("stats", "icons/stat_hot", 22.),
        ("skills", "icons/skil_hot", 115.),
        ("inventory", "icons/equi_hot", 208.),
        ("awards", "icons/awar_hot", 301.),
    ] {
        let indicator = image(tab, "selected_tab");
        assert_eq!(indicator.texture_for_state("default"), Some(art));
        assert_eq!(indicator.position, (x, 318.));
        assert!(indicator.on_click.is_empty());
    }
    for (id, delta) in [("scroll_up", -1), ("scroll_dn", 1)] {
        let arrow = image("awards", id);
        assert_eq!(parse_action(&arrow.on_click[0]), Action::ScrollAwards(delta));
        assert_ne!(arrow.texture_for_state("default"), arrow.texture_for_state("clicked"));
    }
}

#[test]
fn classic_fonts_follow_the_original_draw_calls() {
    let all = screens();
    let label = |screen: &str, id: &str| {
        all[screen]
            .elements
            .iter()
            .find(|e| e.id() == id)
            .unwrap()
            .as_text()
            .unwrap()
    };
    for (screen, id, font, height) in [
        ("makeme", "title", "cchar", 29.),
        ("makeme", "member0.name", "create", 18.),
        ("makeme", "creation_message", "smallnum", 14.),
        ("menu_load", "savefile_0", "smallnum", 14.),
        ("quickref", "ref_1_name", "arrus", 19.),
        ("ingame_menu_calendar", "year_label", "book", 25.),
        ("ingame_menu_rest", "rest_hour_ampm", "create", 18.),
        ("journal", "line0", "autonote", 18.),
        ("ending_victory", "title", "endgame", 20.),
        ("chdetails_skills", "title", "arrus", 19.),
        ("chdetails_skills", "rank_0", "lucida", 17.),
        ("chdetails_awards", "award_0", "arrus", 19.),
        ("event_prompt", "prompt_0", "arrus", 19.),
        ("event_prompt", "reply", "lucida", 17.),
        ("beacon_set", "title", "book2", 30.),
        ("beacon_recall", "name0", "spell", 16.),
        ("spellbook", "name_1", "spell", 16.),
    ] {
        let t = label(screen, id);
        assert_eq!(t.font, font, "{screen} {id}");
        assert_eq!(
            if t.font_size > 0. { t.font_size } else { t.size.1 },
            height,
            "{screen} {id}"
        );
    }
    for id in ["food", "gold"] {
        let t = label("ingame", id);
        assert_eq!(
            (t.font.as_str(), t.position.1, t.color.as_str()),
            ("smallnum", 356., "#ffff00")
        );
    }
}

#[test]
fn classic_footer_uses_native_lucida_bounds() {
    let all = screens();
    let footer = all["ingame"]
        .elements
        .iter()
        .filter_map(|e| e.as_text())
        .find(|t| t.source == "ui.footer")
        .unwrap();
    assert_eq!(footer.font, "lucida");
    assert_eq!(footer.position, (11., 355.));
    assert_eq!(footer.size, (450., 17.));
    assert_eq!(footer.font_size, 0.);
    assert_eq!(footer.align, "center");
}

#[test]
fn chest_keeps_the_hud_map_without_world_controls() {
    let all = screens();
    let chest = &all["chest"];
    assert_eq!(chest.kind, ScreenKind::Modal);
    let board = chest
        .elements
        .iter()
        .find(|e| e.id() == "contents")
        .unwrap()
        .as_image()
        .unwrap();
    assert_eq!(board.position, (8., 8.));
    assert_eq!(board.size, (460., 344.));
    for id in ["minimap_back", "minimap", "icons/MAPDIR2", "icons/COMPASS"] {
        assert!(all["ingame"].elements.iter().any(|e| e.id() == id), "{id}");
        assert!(!all["playing"].elements.iter().any(|e| e.id() == id));
    }
    assert!(!chest.keys.contains_key("A"));
}

#[test]
#[ignore = "uses the installed DSFT and turn sprites"]
fn turn_indicators_use_passive_timed_sprites_at_the_native_bounds() {
    let game = crate::mm6::assets::GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let all = screens();
    let screen = &all["turnbattle"];
    for (binding, group, pos, size, duration) in [
        ("turn.ready", "newhand1", (433., 305.), (24., 43.), 16),
        ("turn.waiting", "newglas1", (434., 306.), (22., 41.), 12),
    ] {
        let marker = screen
            .elements
            .iter()
            .filter_map(|e| e.as_image())
            .find(|img| img.bindings.get("source").is_some_and(|s| s == binding))
            .unwrap();
        assert_eq!(marker.bindings["group"], group);
        assert!(marker.on_click.is_empty());
        assert_eq!((marker.position, marker.size), (pos, size));
        let cycle = game.data().dsft.group(group);
        assert_eq!(cycle.iter().map(|f| f.time).sum::<i16>(), duration);
        for f in cycle {
            let frame = game
                .lod()
                .sprite_with_palette(&f.sprite_name().unwrap(), f.palette_id as u16)
                .unwrap();
            assert_eq!((frame.width() as f32, frame.height() as f32), size);
        }
    }
}

#[test]
fn advanced_is_a_small_lower_left_menu_control() {
    let all = screens();
    let button = all["menu"]
        .elements
        .iter()
        .find(|e| e.id() == "advanced")
        .unwrap()
        .as_image()
        .unwrap();
    assert!(button.position.0 <= 24. && button.position.1 >= 432.);
    assert!(button.size.0 <= 90. && button.size.1 <= 24.);
    assert_eq!(button.on_click, ["Advanced()"]);
}

#[test]
fn chest_allows_portrait_clicks_but_blocks_other_hud_actions() {
    use super::{
        ScreenButton, gamepad, interaction,
        runtime::{RuntimeElement, ScreenActions},
    };
    use bevy::prelude::*;
    let all = screens();
    let mut app = App::new();
    app.init_resource::<gamepad::Focus>()
        .init_resource::<ScreenLayers>()
        .add_message::<ScreenActions>()
        .add_systems(
            Update,
            (interaction::resolve_buttons, interaction::screen_click).chain(),
        );
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    for screen in ["ingame", "chest"] {
        layers.order.push(screen.into());
        layers.screens.insert(screen.into(), all[screen].clone());
    }
    let elements = &all["ingame"].elements;
    let other = elements
        .iter()
        .find(|e| !e.on_click().is_empty() && !e.id().starts_with("member"))
        .unwrap();
    for name in ["member1", other.id()] {
        app.world_mut().spawn((
            ScreenButton,
            bevy::ui::DeprecatedInteraction::Pressed,
            RuntimeElement {
                screen_id: "ingame".into(),
                index: elements.iter().position(|e| e.id() == name).unwrap(),
                element_id: name.into(),
            },
        ));
    }
    app.update();
    let actions = app
        .world_mut()
        .resource_mut::<Messages<ScreenActions>>()
        .drain()
        .flat_map(|m| m.actions)
        .collect::<Vec<_>>();
    assert_eq!(actions, [r#"Portrait("1")"#]);
}

#[test]
fn load_rows_select_beyond_the_end_of_a_short_name() {
    let all = screens();
    let load = &all["menu_load"];
    // MM6.exe 0x44e640..0x44e76c uses a 20 pixel stride and 18 pixel buttons.
    for i in 0..7 {
        let action = format!(r#"SelectSave("{i}")"#);
        let mut buttons = load.elements.iter().filter(|e| e.on_click() == [action.as_str()]);
        let hit = buttons
            .next()
            .unwrap()
            .as_image()
            .expect("text shrinks to the rendered name");
        assert!(buttons.next().is_none(), "one action per click");
        assert_eq!(hit.position, (103., 258. + 20. * i as f32));
        let area = hit.hit_area.unwrap();
        assert_eq!(area.offset, (0., 0.));
        assert_eq!(area.size, (191., 18.));
        let label = load
            .elements
            .iter()
            .find(|e| e.id() == format!("savefile_{i}"))
            .unwrap()
            .as_text()
            .unwrap();
        assert_eq!(label.value, format!("$saveslot[{i}]"));
        assert_eq!(label.color, format!("$saveslot[{i}].color"));
    }
}

#[test]
fn town_hall_selects_portraits_and_keeps_the_speaker_at_the_top() {
    let all = screens();
    let hall = &all["town_hall"];
    for (i, y) in [34., 129.].into_iter().enumerate() {
        let face = hall
            .elements
            .iter()
            .find(|e| e.id() == format!("resident_{i}"))
            .unwrap();
        assert_eq!(face.as_image().unwrap().size, (63., 73.));
        assert_eq!(super::dialogue::portrait_position(2, i), (525., y));
        assert_eq!(face.on_click(), [format!(r#"Resident("{i}")"#)]);
    }
    let speaker = all["npc_speak"].elements.iter().find(|e| e.id() == "portrait").unwrap();
    assert_eq!(speaker.position(), (525., 34.));
    assert_eq!(super::dialogue::portrait_position(4, 1), (486., 129.));
    assert_eq!(super::dialogue::portrait_position(4, 3), (525., 224.));
    assert_eq!(super::dialogue::portrait_position(6, 5), (564., 224.));
}

#[test]
#[ignore = "requires installed VI NPCs, house records, fonts and portraits"]
fn town_hall_portrait_opens_topics_and_returns_to_the_picker() {
    use super::{
        bindings::house_interior,
        dialogue, gamepad, interaction,
        runtime::{RuntimeElement, ScreenActions},
        spellbook,
        ui_assets::UiAssets,
    };
    use crate::mm6::{
        GameState,
        game::{
            actors::npc_dialogue::NpcProfile,
            events::{EventQueue, houses::HouseAction, rest, skills},
            player::party::turns,
            save::{campaign_tests::campaign, slots::SaveManager},
            state::GameTime,
            ui::{
                HouseProfile, UiState, journal::Journal, npc_dialogue::hire, overlay::OverlayPlugin,
                party_creation::CreationAction,
            },
        },
    };
    use bevy::{prelude::*, ui::DeprecatedInteraction as Interaction};
    use openmm_data::evt::GameEvent;

    let mut app = campaign();
    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<GameState>()
        .init_resource::<crate::system::config::GameConfig>()
        .init_resource::<ScreenLayers>()
        .init_resource::<UiAssets>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<Time<Real>>()
        .init_resource::<SaveManager>()
        .init_resource::<Journal>()
        .init_resource::<gamepad::Focus>()
        .add_message::<ScreenActions>()
        .add_message::<rest::Command>()
        .add_message::<skills::Command>()
        .add_message::<turns::Command>()
        .add_message::<spellbook::Command>()
        .add_message::<hire::Command>()
        .add_message::<HouseAction>()
        .add_message::<CreationAction>()
        .add_plugins(OverlayPlugin)
        .add_systems(
            PostUpdate,
            (
                interaction::resolve_buttons,
                interaction::screen_click,
                interaction::process_pending_actions,
                house_interior,
                dialogue::update,
                interaction::dialogue_hint,
            )
                .chain(),
        );
    let w = app.world_mut();
    w.resource_mut::<NextState<GameState>>().set(GameState::Game);
    while w.resource::<GameTime>().hour() != 10 {
        w.resource_mut::<GameTime>().advance_hours(1.);
    }
    w.resource_mut::<EventQueue>()
        .push_single(GameEvent::SpeakInHouse { house_id: 89 });
    let settle = |app: &mut App| {
        for _ in 0..3 {
            app.update();
        }
    };
    let element = |app: &mut App, id: &str| {
        let w = app.world_mut();
        let (entity, _, node, image, vis) = w
            .query::<(Entity, &RuntimeElement, &Node, &ImageNode, &Visibility)>()
            .iter(w)
            .find(|(_, e, ..)| e.element_id == id)
            .unwrap();
        let Val::Percent(y) = node.top else { panic!() };
        (entity, (y * super::REF_H / 100.).round(), image.image.clone(), *vis)
    };
    settle(&mut app);
    assert_eq!(app.world().resource::<HouseProfile>().picker_count(), 2);
    let (_, top, first, _) = element(&mut app, "resident_0");
    let (second, next, face, vis) = element(&mut app, "resident_1");
    assert_eq!((top, next, vis), (34., 129., Visibility::Inherited));
    assert_ne!(first, face);
    assert_eq!(element(&mut app, "resident_name_0").1, 107.);
    assert_eq!(element(&mut app, "resident_name_1").1, 202.);
    assert_eq!(element(&mut app, "resident_2").3, Visibility::Hidden);
    assert_eq!(element(&mut app, "house_owner").3, Visibility::Hidden);
    *app.world_mut().get_mut::<Interaction>(second).unwrap() = Interaction::Hovered;
    app.update();
    let w = app.world();
    assert!(
        w.resource::<UiState>()
            .footer
            .text()
            .ends_with(&w.resource::<HouseProfile>().residents[1].1)
    );
    *app.world_mut().get_mut::<Interaction>(second).unwrap() = Interaction::Pressed;
    settle(&mut app);
    let (_, y, selected, vis) = element(&mut app, "portrait");
    assert_eq!((y, vis), (34., Visibility::Inherited));
    let images = app.world().resource::<Assets<Image>>();
    assert_eq!(images.get(&face).unwrap().data, images.get(&selected).unwrap().data);
    let npc = app.world().resource::<NpcProfile>();
    assert_eq!(npc.id, 291);
    assert!(npc.greeting_text.is_none());
    assert_eq!(npc.topics[1].0, 399);
    let bounty = npc.topics[1].1.clone();
    let (topic, last, _, _) = element(&mut app, "topic_1");
    assert!(element(&mut app, "day_topic").1 < element(&mut app, "topic_0").1);
    assert!(element(&mut app, "topic_0").1 < last);
    *app.world_mut().get_mut::<Interaction>(topic).unwrap() = Interaction::Hovered;
    app.update();
    assert_eq!(app.world().resource::<UiState>().footer.text(), bounty);
    let back = |app: &mut App| {
        app.world_mut().write_message(ScreenActions {
            actions: vec!["CloseWindow()".into()],
        });
        settle(app);
    };
    back(&mut app);
    assert_eq!(app.world().resource::<ScreenLayers>().top_modal_id(), Some("town_hall"));
    assert_eq!(element(&mut app, "resident_1").2, face);
    back(&mut app);

    // In the tavern, the proprietor shares the picker with two residents.
    app.world_mut()
        .resource_mut::<EventQueue>()
        .push_single(GameEvent::SpeakInHouse { house_id: 92 });
    settle(&mut app);
    assert_eq!(app.world().resource::<HouseProfile>().picker_count(), 3);
    assert_eq!(element(&mut app, "service_0").3, Visibility::Hidden);
    let owner = element(&mut app, "resident_0").0;
    *app.world_mut().get_mut::<Interaction>(owner).unwrap() = Interaction::Pressed;
    settle(&mut app);
    assert_eq!(element(&mut app, "service_0").3, Visibility::Inherited);
    assert_eq!(element(&mut app, "resident_1").3, Visibility::Hidden);
    back(&mut app);
    assert_eq!(element(&mut app, "resident_1").3, Visibility::Inherited);
}
