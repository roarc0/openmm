//! Native title screens for the two outdoor viewers.
use super::{Page, PreviewRoot};
use crate::system::config::{GameConfig, Profile, WeatherStyle};
use bevy::prelude::*;
use bevy_egui::{
    EguiContexts, EguiPrimaryContextPass, PrimaryEguiContext,
    egui::{self, Color32, Rect, TextureHandle, pos2, vec2},
};
use openmm_data::games::Installation;

pub(super) fn register(app: &mut App) {
    app.add_systems(OnEnter(Page::Title), enter)
        .add_systems(EguiPrimaryContextPass, draw.run_if(in_state(Page::Title)))
        .add_systems(OnExit(Page::Title), |mut commands: Commands| {
            commands.remove_resource::<Menu>()
        });
}

fn enter(mut commands: Commands, mut windows: Query<&mut Window>, cfg: Res<GameConfig>) {
    for mut window in &mut windows {
        window.title = format!("OpenMM • {}", cfg.game.edition().title);
    }
    commands.insert_resource(ClearColor(Color::BLACK));
    commands.spawn((Camera2d, PrimaryEguiContext, DespawnOnExit(Page::Title)));
    commands.init_resource::<Menu>();
}

#[derive(Default, Resource)]
struct Menu {
    art: Option<Art>,
    panel: Option<Panel>,
}
#[derive(Copy, Clone)]
enum Panel {
    Maps,
    Settings,
    Credits,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    archive: String,
    background: String,
    buttons: Vec<LayoutButton>,
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct LayoutButton {
    action: Action,
    position: (u32, u32),
    hover: String,
    pressed: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
enum Action {
    New,
    Load,
    Credits,
    Quit,
}
impl Action {
    fn key(self) -> egui::Key {
        match self {
            Self::New => egui::Key::N,
            Self::Load => egui::Key::L,
            Self::Credits => egui::Key::C,
            Self::Quit => egui::Key::Escape,
        }
    }
}
struct Button {
    action: Action,

    origin: egui::Vec2,
    hover: TextureHandle,
    down: Option<TextureHandle>,
}
struct Art {
    background: TextureHandle,
    buttons: Vec<Button>,
    maps: Vec<(String, String)>,
    credits: String,
}

impl Art {
    fn load(ctx: &egui::Context, src: &Installation) -> Result<Self, Box<dyn std::error::Error>> {
        let path = crate::system::screens_dir(src.game).join("menu.ron");
        let layout: Layout =
            ron::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)?;
        let archive = src.open(&layout.archive)?;
        let load = |name: &str| openmm_data::games::presentation::menu_image(&archive, src.game, name);
        let upload = |pixels: image::RgbaImage| {
            let size = [pixels.width() as usize, pixels.height() as usize];
            ctx.load_texture(
                "title",
                egui::ColorImage::from_rgba_unmultiplied(size, &pixels),
                egui::TextureOptions::LINEAR,
            )
        };
        let mut buttons = Vec::new();
        for b in layout.buttons {
            buttons.push(Button {
                action: b.action,
                origin: vec2(b.position.0 as f32, b.position.1 as f32),
                hover: upload(load(&b.hover)?),
                down: b.pressed.as_deref().map(load).transpose()?.map(upload),
            });
        }
        let catalog = src.maps()?;
        let mut maps = catalog
            .outdoor_files()
            .map(|file| (file.to_owned(), catalog.display_name(file).to_owned()))
            .collect::<Vec<_>>();
        maps.sort();
        Ok(Self {
            background: upload(load(&layout.background)?),
            buttons,
            maps,
            credits: src.credits()?,
        })
    }
}

fn draw(
    mut contexts: EguiContexts,
    mut menu: ResMut<Menu>,
    mut cfg: ResMut<GameConfig>,
    root: Res<PreviewRoot>,
    mut next: ResMut<NextState<Page>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if menu.art.is_none() {
        match Installation::locate(cfg.game, &root.0).and_then(|src| Art::load(ctx, &src)) {
            Ok(art) => menu.art = Some(art),
            Err(error) => {
                error!("Cannot load title screen: {error}");
                exit.write(AppExit::error());
                return;
            }
        }
    }
    let Menu { art, panel } = &mut *menu;
    let art = art.as_ref().unwrap();
    let screen = ctx.content_rect();
    let scale = (screen.width() / 640.).min(screen.height() / 480.);
    let rect = Rect::from_center_size(screen.center(), vec2(640., 480.) * scale);
    let paint = ctx.layer_painter(egui::LayerId::background());
    let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
    paint.image(art.background.id(), rect, uv, Color32::WHITE);
    let key = |k| ctx.input(|i| i.key_pressed(k));
    let mut launch = None;
    if let Some(page) = *panel {
        paint.rect_filled(screen, 0., Color32::from_black_alpha(145));
        let mut close = key(egui::Key::Escape);
        let heading = match page {
            Panel::Maps => "Load outdoor map",
            Panel::Settings => "Outdoor settings",
            Panel::Credits => "Credits",
        };
        egui::Window::new(heading)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .collapsible(false)
            .resizable(false)
            .default_width((rect.width() * 0.62).min(450.))
            .show(ctx, |ui| {
                if matches!(page, Panel::Maps) {
                    ui.label("Outdoor preview only. Saved games are not supported.");
                    ui.separator();
                }
                egui::ScrollArea::vertical()
                    .max_height(rect.height() * 0.58)
                    .show(ui, |ui| match page {
                        Panel::Settings => settings(ui, &mut cfg),
                        Panel::Maps => {
                            for (file, name) in &art.maps {
                                if ui.selectable_label(false, format!("{name}    {file}")).clicked() {
                                    launch = Some(file.clone());
                                }
                            }
                        }
                        Panel::Credits => {
                            ui.vertical_centered(|ui| {
                                for line in art.credits.lines().filter(|s| !s.trim().is_empty()) {
                                    if let Some(role) = line.strip_prefix('_') {
                                        ui.add_space(10.);
                                        ui.colored_label(Color32::GOLD, role);
                                    } else {
                                        ui.label(line);
                                    }
                                }
                            })
                            .inner
                        }
                    });
                ui.separator();
                close |= ui.button("Back").clicked();
            });
        if close {
            *panel = None;
        }
    } else {
        let pointer = ctx.input(|i| i.pointer.clone());

        for button in &art.buttons {
            let bounds = Rect::from_min_size(rect.min + button.origin * scale, button.hover.size_vec2() * scale);
            let hover = pointer.hover_pos().is_some_and(|p| bounds.contains(p));
            if hover {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                let texture = button
                    .down
                    .as_ref()
                    .filter(|_| pointer.primary_down())
                    .unwrap_or(&button.hover);
                paint.image(texture.id(), bounds, uv, Color32::WHITE);
            }
            if (hover && pointer.primary_clicked())
                || key(button.action.key())
                || (button.action == Action::New && key(egui::Key::Enter))
            {
                match button.action {
                    Action::New => launch = Some(cfg.game.edition().first_map.to_owned()),
                    Action::Load => *panel = Some(Panel::Maps),
                    Action::Credits => *panel = Some(Panel::Credits),
                    Action::Quit => {
                        exit.write(AppExit::Success);
                    }
                }
            }
        }
        egui::Area::new("presentation".into())
            .movable(false)
            .fixed_pos(rect.left_bottom() + vec2(12., -42.))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_black_alpha(210))
                    .inner_margin(5.)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(Color32::GOLD, "Preview");
                            if cfg.profile == Profile::Custom {
                                ui.label("Custom");
                            }
                            for profile in [Profile::Classic, Profile::Modern] {
                                if ui
                                    .selectable_label(cfg.profile == profile, format!("{profile:?}"))
                                    .clicked()
                                {
                                    cfg.apply_profile(profile);
                                }
                            }
                            if ui.button("Settings").clicked() {
                                *panel = Some(Panel::Settings);
                            }
                            if cfg.profile != Profile::Classic
                                && ui
                                    .checkbox(&mut cfg.reflective_water, "Reflections")
                                    .on_hover_text("Ripples, shoreline depth and screen-space reflections")
                                    .changed()
                            {
                                cfg.profile = Profile::Custom;
                            }
                        });
                    });
            });
    }
    if let Some(map) = launch {
        cfg.map = Some(map);
        next.set(Page::Outdoor);
    }
}

fn settings(ui: &mut egui::Ui, cfg: &mut GameConfig) {
    ui.label("Changes apply to this session.");
    ui.separator();
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label("Lighting");
        for &mode in GameConfig::LIGHTING_MODES {
            changed |= ui.selectable_value(&mut cfg.lighting, mode.to_string(), mode).changed();
        }
    });
    changed |= ui.checkbox(&mut cfg.fixed_sun, "Keep the sun at noon").changed();
    ui.add_enabled_ui(cfg.dynamic_lighting(), |ui| {
        changed |= ui.checkbox(&mut cfg.visible_sun, "Show sun").changed();
        changed |= ui.checkbox(&mut cfg.shadows, "Sun shadows").changed();
        changed |= ui.checkbox(&mut cfg.flicker, "Flickering lights").changed();
        ui.horizontal_wrapped(|ui| {
            ui.label("Weather style");
            for w in [WeatherStyle::Classic, WeatherStyle::Enhanced] {
                changed |= ui.selectable_value(&mut cfg.weather, w, format!("{w:?}")).changed();
            }
        });
    });
    if changed {
        cfg.profile = Profile::Custom;
    }
    ui.separator();
    if cfg.profile == Profile::Classic {
        ui.label("Classic uses animated water. Select Modern to enable reflections.");
    } else if ui.checkbox(&mut cfg.reflective_water, "Reflective water").changed() {
        cfg.profile = Profile::Custom;
    }
}

#[test]
fn menus_cover_all_actions_and_match_installed_art() {
    use openmm_data::games::{Game, presentation::menu_image};
    for game in [Game::Mm7, Game::Mm8] {
        let path = crate::system::screens_dir(game).join("menu.ron");
        let layout: Layout = ron::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(
            layout.buttons.iter().map(|b| b.action).collect::<Vec<_>>(),
            [Action::New, Action::Load, Action::Credits, Action::Quit]
        );
        let root = game.root();
        if !root.is_dir() {
            continue;
        }
        let archive = Installation::locate(game, &root)
            .unwrap()
            .open(&layout.archive)
            .unwrap();
        assert_eq!(
            menu_image(&archive, game, &layout.background).unwrap().dimensions(),
            (640, 480)
        );
        for b in layout.buttons {
            let size = menu_image(&archive, game, &b.hover).unwrap().dimensions();
            assert!(b.position.0 + size.0 <= 640 && b.position.1 + size.1 <= 480);
            if let Some(key) = b.pressed {
                assert_eq!(menu_image(&archive, game, &key).unwrap().dimensions(), size);
            }
        }
    }
}
