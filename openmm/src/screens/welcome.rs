//! Advanced preferences also run before the first menu or cinematic.
use super::{fonts::GameFonts, ui_assets::UiAssets};
use crate::{
    GameState,
    assets::GameAssets,
    system::config::{GameConfig, Profile},
};
use bevy::{
    prelude::*,
    ui::{DeprecatedInteraction as Interaction, FocusPolicy},
};
use image::{Rgba, RgbaImage, imageops::overlay};

mod choices;
use crate::game::controls::parse_key_code;
use choices::{Action, Choices, Tab};

#[derive(Component)]
struct Page(RgbaImage);

pub(super) fn register(app: &mut App) {
    app.add_systems(OnEnter(GameState::Welcome), spawn)
        .add_systems(Update, (input, paint).chain().run_if(in_state(GameState::Welcome)))
        .add_systems(OnExit(GameState::Welcome), |mut commands: Commands| {
            commands.remove_resource::<Choices>()
        });
}

pub(super) fn open_from_menu(commands: &mut Commands) {
    commands.insert_resource(super::setup::ReturnToMenu("menu"));
    commands.set_state(GameState::Welcome);
}

#[test]
fn menu_shortcut_returns_to_the_menu_without_replaying_movies() {
    let mut app = App::new();
    app.init_resource::<NextState<GameState>>();
    open_from_menu(&mut app.world_mut().commands());
    app.world_mut().flush();
    assert!(matches!(
        app.world().resource::<NextState<GameState>>(),
        NextState::Pending(GameState::Welcome)
    ));
    assert_eq!(app.world().resource::<super::setup::ReturnToMenu>().0, "menu");
}

fn area([x, y, w, h]: [u32; 4], width: f32, height: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(x as f32 * 100. / width),
        top: percent(y as f32 * 100. / height),
        width: percent(w as f32 * 100. / width),
        height: percent(h as f32 * 100. / height),
        ..default()
    }
}

fn spawn(
    mut commands: Commands,
    mut cfg: ResMut<GameConfig>,
    assets: Res<GameAssets>,
    mut ui: ResMut<UiAssets>,
    mut images: ResMut<Assets<Image>>,
) {
    let suggested = cfg.welcome.take().unwrap_or(cfg.profile);
    let mut choices = Choices::new(&cfg);
    choices.draft.profile = suggested;
    commands.spawn((Camera2d, DespawnOnExit(GameState::Welcome)));
    let title = ui.get_or_load("MM6TITLE.PCX", &assets, &mut images, &cfg);
    let paper = assets
        .lod()
        .icon("TIME_BG")
        .map(|i| i.into_rgba8())
        .unwrap_or_else(|| RgbaImage::from_pixel(360, 300, Rgba([218, 200, 166, 255])));
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.055, 0.033, 0.02)),
            DespawnOnExit(GameState::Welcome),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: vh(100. * 4. / 3.),
                max_width: percent(100),
                aspect_ratio: Some(4. / 3.),
                ..default()
            })
            .with_children(|scene| {
                if let Some(title) = title {
                    scene.spawn((
                        area([0, 0, 640, 480], 640., 480.),
                        ImageNode::new(title).with_color(Color::srgb(0.8, 0.76, 0.72)),
                    ));
                }
                scene.spawn((
                    area([286, 139, 344, 304], 640., 480.),
                    BackgroundColor(Color::srgba(0.06, 0.02, 0., 0.78)),
                ));
                scene
                    .spawn((
                        area([284, 135, 340, 300], 640., 480.),
                        ImageNode::default(),
                        Page(paper),
                    ))
                    .with_children(|page| {
                        for row in &choices.rows {
                            let mut bounds = row.rect;
                            bounds[0] -= 10;
                            let mut node = area(bounds, 340., 300.);
                            if row.tab != Tab::All && row.tab != choices.tab {
                                node.display = Display::None;
                            }
                            page.spawn((row.action, Interaction::None, FocusPolicy::Block, node));
                        }
                    });
            });
        });
    commands.insert_resource(choices);
}

fn paint(
    choices: Res<Choices>,
    fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    mut page: Query<(&Page, &mut ImageNode)>,
    mut buttons: Query<(&Action, &mut Node)>,
) {
    if !choices.is_changed() {
        return;
    }
    let Ok((paper, mut node)) = page.single_mut() else {
        return;
    };
    for (action, mut node) in &mut buttons {
        let display = if choices.visible().any(|row| row.action == *action) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    let mut image = crate::assets::rgba8_to_bevy_image(render(&paper.0, &fonts, &choices));
    image.sampler = bevy::image::ImageSampler::nearest();
    node.image = images.add(image);
}

fn render(paper: &RgbaImage, fonts: &GameFonts, choices: &Choices) -> RgbaImage {
    let mut canvas = paper.clone();
    let ink = [47, 27, 13, 255];
    let red = [122, 26, 10, 255];
    let gold = [255, 228, 148, 255];
    let fill = |canvas: &mut RgbaImage, x, y, w, h, c| overlay(canvas, &RgbaImage::from_pixel(w, h, Rgba(c)), x, y);
    let text = |canvas: &mut RgbaImage, font: &str, s: &str, x: i64, y: i64, center: bool, c| {
        if let Some(font) = fonts.get(font) {
            let (w, h, bytes) = font.render_text(s, c);
            let mut line = RgbaImage::from_raw(w, h, bytes).unwrap();
            // The dark drop shadow on HUD lettering obscures ink on light paper.
            if c != gold {
                for pixel in line.pixels_mut() {
                    if pixel[3] != 255 {
                        pixel[3] = 0;
                    }
                }
            }
            overlay(
                canvas,
                &line,
                if center { x - i64::from(w) / 2 } else { x },
                y - i64::from(h) / 2,
            );
        }
    };
    fill(&mut canvas, 0, 0, 360, 300, [255, 236, 191, 55]);
    fill(&mut canvas, 112, 11, 150, 25, [225, 205, 163, 250]);
    text(&mut canvas, "book", "Advanced", 187, 23, true, red);
    for (inset, c) in [(0, ink), (1, gold), (3, [125, 83, 40, 255])] {
        let i = i64::from(inset);
        for y in [i, 299 - i] {
            fill(&mut canvas, 10 + i, y, 340 - 2 * inset, 1, c);
        }
        for x in [10 + i, 349 - i] {
            fill(&mut canvas, x, i, 1, 300 - 2 * inset, c);
        }
    }
    for y in [64, 224, 246] {
        fill(&mut canvas, 23, y, 314, 1, [95, 53, 21, 145]);
    }
    for row in choices.visible() {
        let action = row.action;
        let [x, y, w, h] = row.rect;
        let (x, y) = (i64::from(x), i64::from(y));
        let mid = y + i64::from(h) / 2;
        let value = choices.status(action);
        let active = action == Action::Page(choices.tab) || choices.selected(action);
        let hover = choices.focus == Some(action);
        if active || hover {
            fill(
                &mut canvas,
                x,
                y,
                w,
                h,
                if hover { [255, 241, 172, 140] } else { [124, 45, 12, 44] },
            );
        }
        let color = if active || hover { red } else { ink };
        match action {
            Action::Page(_) => text(&mut canvas, "arrus", &row.label, x + i64::from(w) / 2, mid, true, color),
            Action::Save | Action::Skip => {
                let save = action == Action::Save;
                fill(&mut canvas, x, y, w, h, ink);
                fill(
                    &mut canvas,
                    x + 1,
                    y + 1,
                    w - 2,
                    h - 2,
                    if hover {
                        [145, 52, 20, 255]
                    } else if save {
                        [92, 29, 14, 255]
                    } else {
                        [73, 51, 31, 255]
                    },
                );
                fill(&mut canvas, x + 2, y + 2, w - 4, 1, [215, 178, 101, 255]);
                text(&mut canvas, "arrus", &row.label, x + i64::from(w) / 2, mid, true, gold);
            }
            _ => {
                text(&mut canvas, "arrus", &row.key, 33, mid, true, red);
                let top = if row.detail.is_empty() { mid } else { mid - 8 };
                text(&mut canvas, "create", &row.label, 50, top, false, color);
                text(
                    &mut canvas,
                    "arrus",
                    &value,
                    298,
                    top,
                    true,
                    if value == "Off" { ink } else { red },
                );
                if !row.detail.is_empty() {
                    text(&mut canvas, "smallnum", &row.detail, 50, mid + 9, false, ink);
                }
            }
        }
    }
    let hint = if choices.error {
        "Save failed. Check file permissions."
    } else if choices.tab == Tab::World && choices.draft.streaming() {
        "Seamless borders. No food or time cost."
    } else if choices.tab == Tab::Controls && !choices.draft.mouse_look {
        "Free cursor. Use the arrows to turn."
    } else if choices.tab == Tab::Controls {
        "F3 toggles look. Caps Lock toggles run."
    } else {
        "Tab changes pages. Enter saves all."
    };
    text(
        &mut canvas,
        "smallnum",
        hint,
        180,
        235,
        true,
        if choices.error { red } else { ink },
    );
    image::imageops::crop_imm(&canvas, 10, 0, 340, 300).to_image()
}
fn input(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
    mut choices: ResMut<Choices>,
    mut cfg: ResMut<GameConfig>,
    mut next: ResMut<NextState<GameState>>,
    pads: Query<&Gamepad>,
) {
    use GamepadButton::*;
    let pressed = |key| pads.iter().any(|pad| pad.just_pressed(key));
    if !buttons.is_empty() {
        choices.focus = buttons.iter().find(|(_, i)| **i != Interaction::None).map(|(a, _)| *a);
    }
    let backward = pressed(DPadLeft) || keys.just_pressed(KeyCode::ArrowLeft);
    if backward || pressed(DPadRight) || keys.any_just_pressed([KeyCode::Tab, KeyCode::ArrowRight]) {
        let tabs = [Tab::World, Tab::Controls, Tab::Developer];
        let index = tabs.iter().position(|t| *t == choices.tab).unwrap();
        choices.tab = tabs[(index + if backward { 2 } else { 1 }) % 3];
        let first = choices.visible().find(|r| r.tab != Tab::All).map(|r| r.action);
        choices.focus = first;
        return;
    }
    let up = pressed(DPadUp) || keys.just_pressed(KeyCode::ArrowUp);
    if up || pressed(DPadDown) || keys.just_pressed(KeyCode::ArrowDown) {
        let actions = choices
            .visible()
            .filter(|r| !matches!(r.action, Action::Page(_)))
            .map(|r| r.action)
            .collect::<Vec<_>>();
        let count = actions.len();
        let i = actions
            .iter()
            .position(|a| Some(*a) == choices.focus)
            .unwrap_or(if up { 0 } else { count - 1 });
        choices.focus = Some(actions[(i + if up { count - 1 } else { 1 }) % count]);
    }
    let action = buttons
        .iter()
        .find_map(|(&a, i)| (*i == Interaction::Pressed).then_some(a))
        .or_else(|| pressed(East).then_some(Action::Skip))
        .or_else(|| {
            if pressed(South) || keys.just_pressed(KeyCode::Space) {
                choices.focus
            } else {
                None
            }
        })
        .or_else(|| {
            choices
                .visible()
                .find(|r| parse_key_code(&r.key).is_some_and(|k| keys.just_pressed(k)))
                .map(|r| r.action)
        });
    match action {
        Some(Action::Skip) => next.set(GameState::Menu),
        Some(Action::Save) => {
            if let Err(e) = cfg.save_choices(&choices.draft) {
                warn!("Could not save Advanced preferences: {e}");
                choices.error = true;
                return;
            }
            let mut draft = choices.draft.clone();
            if draft.profile != cfg.profile {
                draft.apply_profile(draft.profile);
            }
            *cfg = draft;
            next.set(GameState::Menu);
        }
        Some(a) => choices.change(a, &cfg),
        None => {}
    }
}

#[test]
fn classic_controls_can_be_mixed_without_changing_debug_choices() {
    let cfg = GameConfig::default();
    let mut c = Choices::new(&cfg);
    c.change(Action::Classic, &cfg);
    assert!(!c.draft.mouse_look && !c.draft.always_run && !c.draft.crosshair && !c.draft.always_strafe);
    c.change(Action::Look, &cfg);
    c.change(Action::Invert, &cfg);
    c.change(Action::Sensitivity, &cfg);
    assert!(c.draft.mouse_look && c.draft.mouse_sensitivity_y < 0.);
    assert_eq!(c.draft.profile, Profile::Classic);
    c.change(Action::Debug, &cfg);
    assert!(!c.draft.debug_play_area);
    c.change(Action::Custom, &cfg);
    assert_eq!(c.draft.mouse_sensitivity_y, cfg.mouse_sensitivity_y);
    assert!(c.draft.debug);
    assert!(!cfg.debug);
}

#[test]
#[ignore = "uses the installed MM6 title, calendar and fonts"]
fn advanced_page() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fonts = GameFonts::load(&assets);
    let paper = assets.lod().icon("TIME_BG").unwrap().into_rgba8();
    let title = assets.lod().icon("MM6TITLE.PCX").unwrap().into_rgba8();
    assert_eq!(title.dimensions(), (640, 480));
    assert_eq!(paper.dimensions(), (360, 300));
    let mut choices = Choices::new(&GameConfig::default());
    for tab in [Tab::World, Tab::Developer, Tab::Controls] {
        choices.tab = tab;
        choices.focus = None;
        let page = render(&paper, &fonts, &choices);
        assert_eq!(page.dimensions(), (340, 300));
        let mut keys = std::collections::HashSet::new();
        for row in choices.rows.iter().filter(|r| r.tab == Tab::All || r.tab == tab) {
            if !row.key.is_empty() {
                assert!(keys.insert(parse_key_code(&row.key).unwrap()));
            }
            let [x, y, w, h] = row.rect;
            assert!(x >= 10 && x + w <= 350 && y + h <= 300);
            assert!(fonts.measure(&row.detail, "smallnum") <= 290, "{}", row.detail);
            choices.focus = Some(row.action);
            assert!(page != render(&paper, &fonts, &choices), "{:?}", row.action);
        }
    }
}

#[test]
fn advanced_tabs_cancel_without_applying_changes() {
    let cfg = GameConfig::default();
    let mut app = App::new();
    app.insert_resource(Choices::new(&cfg))
        .insert_resource(cfg)
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<NextState<GameState>>()
        .add_systems(Update, input);
    for key in [
        KeyCode::Digit1,
        KeyCode::Tab,
        KeyCode::KeyM,
        KeyCode::Tab,
        KeyCode::KeyB,
        KeyCode::Escape,
    ] {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
    }
    let draft = &app.world().resource::<Choices>().draft;
    assert!(draft.mouse_look && draft.debug_play_area && draft.profile == Profile::Classic);
    let cfg = app.world().resource::<GameConfig>();
    assert!(!cfg.debug_play_area && cfg.profile == Profile::Custom);
    assert!(matches!(
        app.world().resource::<NextState<GameState>>(),
        NextState::Pending(GameState::Menu)
    ));
}
