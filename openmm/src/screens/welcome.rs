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

#[derive(Resource)]
struct Choices {
    profile: Profile,
    console: bool,
    water: bool,
    error: bool,
    focus: Option<usize>,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Action {
    Select(Profile),
    Console,
    Water,
    Save,
    Skip,
}

// Page-local bounds in the calendar's original 360 by 300 pixels.
// The painter and pointer targets share the same rectangles.
const ROWS: [(Action, [u32; 4]); 7] = [
    (Action::Select(Profile::Classic), [18, 46, 324, 38]),
    (Action::Select(Profile::Modern), [18, 85, 324, 38]),
    (Action::Select(Profile::Custom), [18, 124, 324, 38]),
    (Action::Water, [18, 172, 324, 26]),
    (Action::Console, [18, 199, 324, 26]),
    (Action::Skip, [20, 252, 144, 31]),
    (Action::Save, [196, 252, 144, 31]),
];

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
    commands.insert_resource(Choices {
        profile: cfg.welcome.take().unwrap_or(cfg.profile),
        console: cfg.console,
        water: cfg.reflective_water,
        error: false,
        focus: None,
    });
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
                        for (action, mut bounds) in ROWS {
                            bounds[0] -= 10;
                            page.spawn((action, Interaction::None, FocusPolicy::Block, area(bounds, 340., 300.)));
                        }
                    });
            });
        });
}

fn paint(
    choices: Res<Choices>,
    fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    mut page: Query<(&Page, &mut ImageNode)>,
) {
    if !choices.is_changed() {
        return;
    }
    let Ok((paper, mut node)) = page.single_mut() else {
        return;
    };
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
    for y in [166, 246] {
        fill(&mut canvas, 23, y, 314, 1, [95, 53, 21, 145]);
    }
    for (i, (action, [x, y, w, h])) in ROWS.into_iter().enumerate() {
        let (x, y) = (i64::from(x), i64::from(y));
        let mid = y + i64::from(h) / 2;
        let active = action == Action::Select(choices.profile);
        let disabled = action == Action::Water && choices.profile == Profile::Classic;
        let hover = choices.focus == Some(i);
        if active || hover {
            fill(
                &mut canvas,
                x,
                y,
                w,
                h,
                if active && !hover {
                    [124, 45, 12, 44]
                } else {
                    [255, 241, 172, 109]
                },
            );
        }
        match action {
            Action::Select(profile) => {
                let (key, title, detail) = match profile {
                    Profile::Classic => ("1", "Classic", "Original lighting, water and skies"),
                    Profile::Modern => ("2", "Modern", "Dynamic lighting and weather"),
                    Profile::Custom => ("3", "Custom", "Keep your current world settings"),
                };
                text(&mut canvas, "arrus", key, 34, mid, true, red);
                text(
                    &mut canvas,
                    "create",
                    title,
                    52,
                    y + 10,
                    false,
                    if active || hover { red } else { ink },
                );
                text(&mut canvas, "smallnum", detail, 53, y + 28, false, ink);
                if active {
                    text(&mut canvas, "arrus", "Selected", 300, y + 11, true, red);
                }
            }
            Action::Console | Action::Water => {
                let (key, title, on) = if action == Action::Water {
                    ("W", "Reflective water", choices.water)
                } else {
                    ("C", "Developer console", choices.console)
                };
                text(&mut canvas, "arrus", key, 34, mid, true, red);
                text(
                    &mut canvas,
                    "arrus",
                    title,
                    52,
                    mid,
                    false,
                    if hover { red } else { ink },
                );
                text(
                    &mut canvas,
                    "arrus",
                    if disabled {
                        "Classic"
                    } else if on {
                        "On"
                    } else {
                        "Off"
                    },
                    300,
                    mid,
                    true,
                    if on && !disabled { red } else { ink },
                );
            }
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
                text(
                    &mut canvas,
                    "arrus",
                    if save { "Save   [Enter]" } else { "Cancel   [Esc]" },
                    x + i64::from(w) / 2,
                    mid,
                    true,
                    gold,
                );
            }
        }
    }
    let hint = if choices.error {
        "Save failed. Check file permissions."
    } else if choices.console {
        "F1 opens the console in game."
    } else {
        "Fine-tune your profile in World settings."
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
        choices.focus = buttons
            .iter()
            .find(|(_, i)| **i != Interaction::None)
            .and_then(|(a, _)| ROWS.iter().position(|(b, _)| a == b));
    }
    let n = ROWS.len();
    if pressed(DPadUp) || pressed(DPadLeft) {
        choices.focus = Some((choices.focus.unwrap_or(0) + n - 1) % n);
    } else if pressed(DPadDown) || pressed(DPadRight) {
        choices.focus = Some((choices.focus.unwrap_or(n - 1) + 1) % n);
    }
    let action = buttons
        .iter()
        .find_map(|(&a, i)| (*i == Interaction::Pressed).then_some(a))
        .or_else(|| pressed(East).then_some(Action::Skip))
        .or_else(|| pressed(South).then(|| ROWS[choices.focus.unwrap_or(0)].0))
        .or_else(|| {
            [
                (KeyCode::Digit1, Action::Select(Profile::Classic)),
                (KeyCode::Digit2, Action::Select(Profile::Modern)),
                (KeyCode::Digit3, Action::Select(Profile::Custom)),
                (KeyCode::KeyW, Action::Water),
                (KeyCode::KeyC, Action::Console),
                (KeyCode::Escape, Action::Skip),
                (KeyCode::Enter, Action::Save),
            ]
            .into_iter()
            .find_map(|(key, a)| keys.just_pressed(key).then_some(a))
        });
    match action {
        Some(Action::Select(profile)) => choices.profile = profile,
        Some(Action::Console) => choices.console = !choices.console,
        Some(Action::Water) if choices.profile != Profile::Classic => choices.water = !choices.water,
        Some(Action::Skip) => next.set(GameState::Menu),
        Some(Action::Save) => {
            if let Err(e) = cfg.save_choices(choices.profile, choices.console, choices.water) {
                warn!("Could not save welcome choices: {e}");
                choices.error = true;
                return;
            }
            if choices.profile != cfg.profile {
                cfg.apply_profile(choices.profile);
            }
            cfg.console = choices.console;
            cfg.reflective_water = choices.water;
            next.set(GameState::Menu);
        }
        _ => {}
    }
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
    for font in ["arrus", "create", "smallnum", "book"] {
        assert!(fonts.get(font).is_some());
    }
    let mut choices = Choices {
        profile: Profile::Modern,
        water: true,
        console: true,
        error: false,
        focus: None,
    };
    let page = render(&paper, &fonts, &choices);
    assert_eq!(page.dimensions(), (340, 300));
    choices.profile = Profile::Classic;
    let classic = render(&paper, &fonts, &choices);
    choices.water = false;
    assert!(classic == render(&paper, &fonts, &choices));
    assert!(page != classic);
    for (i, (_, [x, y, w, h])) in ROWS.into_iter().enumerate() {
        assert!(x >= 10 && x + w <= 350 && y + h <= 300);
        choices.focus = Some(i);
        let focused = render(&paper, &fonts, &choices);
        assert!(focused != classic, "missing focus for row {i}");
    }
}
