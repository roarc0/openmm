//! Shared Advanced sheet for the title and in-game HUD.
mod terminal;
use super::{
    Advanced, GameAssets, GameConfig, GameFonts, Profile, egui,
    settings::{Field, Kind, SECTIONS},
};
use bevy::prelude::{Gamepad, GamepadButton};
use egui::{Color32 as Color, Rect, RichText, Stroke, Ui, UiBuilder, pos2, vec2};

const INK: Color = Color::from_rgb(51, 29, 17);
const WINE: Color = Color::from_rgb(97, 27, 17);
const GOLD: Color = Color::from_rgb(255, 226, 149);
const BRASS: Color = Color::from_rgb(175, 122, 53);
const PAPER: Color = Color::from_rgb(227, 204, 157);

pub(super) struct Textures {
    paper: Option<egui::TextureHandle>,
    title: Option<egui::TextureHandle>,
}
impl Textures {
    pub fn new(ctx: &egui::Context, assets: &GameAssets, fonts: &GameFonts) -> Self {
        let load = |name: &str, w, h, pixels: &[u8]| {
            ctx.load_texture(
                name,
                egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], pixels),
                egui::TextureOptions::LINEAR,
            )
        };
        Self {
            paper: assets
                .lod()
                .icon("TIME_BG")
                .map(|image| load("parchment", image.width(), image.height(), &image.into_rgba8())),
            title: fonts.get("book").map(|font| {
                let (w, h, bytes) = font.render_text("Advanced", GOLD.to_array());
                load("advanced-title", w, h, &bytes)
            }),
        }
    }
}

pub(super) enum Outcome {
    Continue,
    Save,
    Cancel,
}

fn button(ui: &mut Ui, rect: Rect, label: &str, active: bool) -> bool {
    let hover = ui.rect_contains_pointer(rect);
    let fill = if hover {
        Color::from_rgb(140, 54, 24)
    } else if active {
        WINE
    } else {
        Color::from_rgba_unmultiplied(234, 209, 161, 185)
    };
    let title = RichText::new(label)
        .strong()
        .color(if active || hover { GOLD } else { INK });
    ui.put(
        rect,
        egui::Button::new(title)
            .fill(fill)
            .stroke(Stroke::new(1., if active { BRASS } else { INK }))
            .corner_radius(2),
    )
    .clicked()
}

fn style(ui: &mut Ui) {
    let s = ui.style_mut();
    s.visuals = egui::Visuals::light();
    s.visuals.override_text_color = Some(INK);
    s.visuals.extreme_bg_color = Color::from_rgb(247, 230, 193);
    s.visuals.selection.bg_fill = BRASS;
    s.visuals.window_fill = PAPER;
    s.visuals.widgets.inactive.weak_bg_fill = Color::from_rgb(223, 193, 137);
    s.visuals.widgets.hovered.weak_bg_fill = GOLD;
    s.visuals.widgets.active.weak_bg_fill = BRASS;
    s.visuals.widgets.open.weak_bg_fill = GOLD;
    s.spacing.scroll = egui::style::ScrollStyle::solid();
    s.spacing.scroll.bar_width = 7.;
    s.spacing.interact_size.y = 21.;
    s.spacing.item_spacing = vec2(4., 3.);
    s.override_font_id = Some(egui::FontId::proportional(14.));
}

fn control(ui: &mut Ui, rect: Rect, field: &Field, cfg: &mut GameConfig) {
    if let Some(reason) = field.locked(cfg) {
        ui.painter().text(
            rect.right_center(),
            egui::Align2::RIGHT_CENTER,
            reason,
            egui::FontId::proportional(12.),
            WINE,
        );
        return;
    }
    let current = (field.get)(cfg);
    match field.kind {
        Kind::Toggle => {
            let on = current == "true";
            if button(
                ui,
                Rect::from_min_max(pos2(rect.right() - 62., rect.top()), rect.max),
                if on { "On" } else { "Off" },
                on,
            ) {
                field.edit(cfg, None, 1);
            }
        }
        Kind::Number(min, max, step) => {
            let mut n = current.parse::<f64>().unwrap_or_default();
            let integer = matches!(field.key, "width" | "height" | "fps_cap");
            let decimals = if integer { 0 } else { 4 };
            let gap = 27.;
            let minus = Rect::from_min_size(rect.min, vec2(23., rect.height()));
            let plus = minus.translate(vec2(rect.width() - 23., 0.));
            if button(ui, minus, "−", false) {
                field.edit(cfg, None, -1);
            }
            if button(ui, plus, "+", false) {
                field.edit(cfg, None, 1);
            }
            let drag = egui::DragValue::new(&mut n)
                .speed(if integer { 1. } else { step / 5. })
                .range(min..=max)
                .max_decimals(decimals)
                .clamp_existing_to_range(false);
            if ui
                .put(rect.shrink2(vec2(gap, 0.)), drag)
                .on_hover_text("Drag to adjust or click to type")
                .changed()
            {
                if integer {
                    n = n.round();
                }
                field.edit(cfg, Some(&n.to_string()), 0);
            }
        }
        Kind::Select(values) => {
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            egui::ComboBox::from_id_salt(field.key)
                .width(rect.width())
                .selected_text(&current)
                .show_ui(&mut child, |ui| {
                    for (i, &item) in values.iter().enumerate() {
                        if ui.selectable_label(current == item, item).clicked() {
                            let old = values.iter().position(|v| *v == current).unwrap_or_default();
                            field.edit(cfg, None, i as i32 - old as i32);
                        }
                    }
                });
        }
        Kind::Text => {
            let mut value = current;
            let hint = if field.key == "aspect_ratio" {
                "Auto (e.g. 16:9)"
            } else {
                "Default"
            };
            if ui
                .put(rect, egui::TextEdit::singleline(&mut value).hint_text(hint))
                .changed()
            {
                field.edit(cfg, Some(&value), 0);
            }
        }
    }
}

fn background(ui: &mut Ui, r: Rect, art: &Textures) {
    let p = ui.painter();
    p.rect_filled(r.translate(vec2(4., 6.)), 4., Color::from_black_alpha(155));
    p.rect_filled(r, 3., INK);
    let body = r.shrink(5.);
    p.rect_filled(body, 0., PAPER);
    if let Some(texture) = &art.paper {
        p.image(
            texture.id(),
            body,
            Rect::from_min_max(pos2(0.035, 0.15), pos2(0.965, 0.98)),
            Color::from_white_alpha(150),
        );
    }
    let top = Rect::from_min_size(body.min, vec2(body.width(), 37.));
    p.rect_filled(top, 0., WINE);
    for (inset, c) in [(1., BRASS), (2., GOLD), (4., BRASS), (7., BRASS)] {
        p.rect_stroke(r.shrink(inset), 2., Stroke::new(1., c), egui::StrokeKind::Inside);
    }
    if let Some(texture) = &art.title {
        p.image(
            texture.id(),
            Rect::from_center_size(top.center(), texture.size_vec2() * 1.25),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color::WHITE,
        );
    }
    for side in [-1., 1.] {
        let y = top.center().y;
        let x = top.center().x + side * 87.;
        p.line_segment(
            [pos2(x, y), pos2(top.center().x + side * (top.width() / 2. - 22.), y)],
            Stroke::new(1., BRASS),
        );
        p.add(egui::Shape::convex_polygon(
            vec![pos2(x - 4., y), pos2(x, y - 4.), pos2(x + 4., y), pos2(x, y + 4.)],
            GOLD,
            Stroke::NONE,
        ));
    }
}

pub(super) fn draw(
    ctx: &egui::Context,
    a: &mut Advanced,
    original: &GameConfig,
    pads: &[&Gamepad],
    mut console: Option<(
        &mut crate::mm6::screens::debug::console::ConsoleState,
        &bevy::diagnostic::DiagnosticsStore,
    )>,
) -> Outcome {
    use GamepadButton::*;
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let pages = SECTIONS.len() + usize::from(console.is_some());
    let screen = ctx.content_rect();
    let size = vec2((screen.width() - 18.).min(780.), (screen.height() - 18.).min(510.));
    let rect = Rect::from_center_size(screen.center(), size);
    let text_focus = ctx.memory(|m| m.focused().is_some());
    let popup = ctx.any_popup_open();
    let mut outcome = Outcome::Continue;
    if pressed(East) || (!popup && ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
        return Outcome::Cancel;
    }
    if !a.console_selected()
        && (pressed(Start) || (!popup && !text_focus && ctx.input(|i| i.key_pressed(egui::Key::Enter))))
    {
        outcome = Outcome::Save;
    }
    if pressed(LeftTrigger) || pressed(RightTrigger) {
        let n = pages;
        a.section = (a.section + if pressed(LeftTrigger) { n - 1 } else { 1 }) % n;
        a.search.clear();
        a.focus = Some(0);
        a.focus_prompt = a.console_selected();
        a.pad = true;
    }
    if !a.console_selected() && pressed(West) {
        a.preset(
            match a.draft.profile {
                Profile::Classic => Profile::Modern,
                Profile::Modern => Profile::Custom,
                Profile::Custom => Profile::Classic,
            },
            original,
        );
        a.pad = true;
    }
    if ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
        a.pad = false;
        a.focus = None;
    }
    ctx.layer_painter(egui::LayerId::background())
        .rect_filled(screen, 0., Color::from_black_alpha(120));
    egui::Area::new("advanced-panel".into())
        .fixed_pos(rect.min)
        .default_size(size)
        .movable(false)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            style(ui);
            let r = Rect::from_min_size(ui.min_rect().min, size);
            background(ui, r, a.textures.as_ref().unwrap());
            let inner = r.shrink(17.);
            let left = inner.left();
            let top = r.top() + 51.;
            let right = inner.right();
            let bottom = inner.bottom();
            let sidebar = inner.width() * 0.235;
            let split = left + sidebar + 14.;
            let search = Rect::from_min_size(pos2(left, top), vec2(sidebar, 26.));
            let finding = ui.put(
                search,
                egui::TextEdit::singleline(&mut a.search).hint_text("Find a setting"),
            );
            if finding.gained_focus() && a.console_selected() {
                a.section = 1;
                a.focus_prompt = false;
            }
            let step = ((inner.height() - 119.) / pages as f32).min(39.);
            for (i, (name, _)) in SECTIONS.iter().enumerate() {
                let slot = Rect::from_min_size(pos2(left, top + 36. + step * i as f32), vec2(sidebar, step - 4.));
                if button(ui, slot, name, a.section == i && a.search.is_empty()) {
                    a.section = i;
                    a.search.clear();
                    a.focus = None;
                }
            }
            if let Some((state, diagnostics)) = console.as_mut() {
                let slot = Rect::from_min_size(
                    pos2(left, top + 36. + step * SECTIONS.len() as f32),
                    vec2(sidebar, step - 4.),
                );
                if button(ui, slot, "Console", a.console_selected()) {
                    a.select_console();
                }
                if a.console_selected() {
                    let body = Rect::from_min_max(pos2(split, top), pos2(right, bottom - 46.));
                    outcome = terminal::draw(ui, body, inner, state, diagnostics, &mut a.focus_prompt);
                    return;
                }
            }
            let w = (right - split - 10.) / 3.;
            for (i, (label, preset)) in [
                ("Classic", Profile::Classic),
                ("Modern", Profile::Modern),
                ("Custom", Profile::Custom),
            ]
            .into_iter()
            .enumerate()
            {
                if button(
                    ui,
                    Rect::from_min_size(pos2(split + i as f32 * (w + 5.), top), vec2(w, 26.)),
                    label,
                    a.draft.profile == preset,
                ) {
                    a.preset(preset, original);
                }
            }
            let query = a.search.trim().to_lowercase();
            let fields: Vec<_> = SECTIONS
                .iter()
                .enumerate()
                .filter(|(i, _)| !query.is_empty() || *i == a.section)
                .flat_map(|(_, (_, fields))| *fields)
                .filter(|f| f.key.contains(&query) || f.label.to_lowercase().contains(&query))
                .collect();
            let mut moved = pressed(LeftTrigger) || pressed(RightTrigger);
            if !fields.is_empty()
                && (pressed(DPadUp) || pressed(DPadDown) || pressed(DPadLeft) || pressed(DPadRight) || pressed(South))
            {
                let n = fields.len();
                let index = a.focus.map_or(0, |f| {
                    (f + if pressed(DPadUp) {
                        n - 1
                    } else if pressed(DPadDown) {
                        1
                    } else {
                        0
                    }) % n
                });
                a.focus = Some(index);
                a.pad = true;
                moved = true;
                if pressed(DPadLeft) || pressed(DPadRight) || pressed(South) {
                    fields[index].edit(&mut a.draft, None, if pressed(DPadLeft) { -1 } else { 1 });
                }
            }
            let list = Rect::from_min_max(pos2(split, top + 34.), pos2(right, bottom - 45.));
            let mut child = ui.new_child(UiBuilder::new().max_rect(list));
            egui::ScrollArea::vertical()
                .id_salt(("options", a.section, &query))
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    if fields.is_empty() {
                        ui.label("No matching settings");
                    }
                    for (i, field) in fields.iter().enumerate() {
                        ui.push_id(field.key, |ui| {
                            let (row, response) =
                                ui.allocate_exact_size(vec2(ui.available_width(), 25.), egui::Sense::hover());
                            let focused = a.focus == Some(i);
                            if focused && moved {
                                response.scroll_to_me(None);
                            }
                            if focused || response.hovered() {
                                ui.painter().rect_filled(row, 1., Color::from_white_alpha(92));
                            }
                            ui.painter().hline(
                                row.x_range(),
                                row.bottom(),
                                Stroke::new(1., Color::from_black_alpha(36)),
                            );
                            let label = ui.painter().text(
                                row.left_center() + vec2(5., 0.),
                                egui::Align2::LEFT_CENTER,
                                field.label,
                                egui::FontId::proportional(14.),
                                INK,
                            );
                            ui.interact(label, ui.id().with("hint"), egui::Sense::hover())
                                .on_hover_text(field.key);
                            let bounds = Rect::from_min_max(
                                pos2(row.right() - (row.width() * 0.46).min(202.), row.top() + 2.),
                                row.max - vec2(3., 2.),
                            );
                            if field.key == "mouse_sensitivity_y" && bounds.left() - label.right() > 69. {
                                let invert = Rect::from_min_size(
                                    pos2(bounds.left() - 65., bounds.top()),
                                    vec2(60., bounds.height()),
                                );
                                if button(ui, invert, "Invert", a.draft.mouse_sensitivity_y.is_sign_negative()) {
                                    a.draft.mouse_sensitivity_y = -a.draft.mouse_sensitivity_y;
                                }
                            }
                            control(ui, bounds, field, &mut a.draft);
                        });
                    }
                });
            ui.painter()
                .hline(inner.x_range(), bottom - 38., Stroke::new(1., BRASS));
            let hint = if a.pad {
                "LB/RB  Page    X  Profile    Start  Save    B  Back"
            } else if a.section == 2 {
                "Changing weather selects Custom."
            } else {
                "Some settings take effect after restart."
            };
            ui.painter().text(
                pos2(left, bottom - 14.),
                egui::Align2::LEFT_CENTER,
                a.error.as_deref().unwrap_or(hint),
                egui::FontId::proportional(12.),
                if a.error.is_some() { WINE } else { INK },
            );
            let save = Rect::from_min_size(pos2(right - 99., bottom - 27.), vec2(99., 27.));
            if button(ui, save.translate(vec2(-106., 0.)), "Cancel", false) {
                outcome = Outcome::Cancel;
            }
            if button(ui, save, "Save", true) {
                outcome = Outcome::Save;
            }
        });
    outcome
}

#[test]
fn opening_console_accepts_typing_without_a_click() {
    use crate::mm6::screens::debug::console::ConsoleState;
    let ctx = egui::Context::default();
    let cfg = GameConfig::default();
    let mut sheet = Advanced::new(&cfg);
    sheet.select_console();
    sheet.textures = Some(Textures {
        paper: None,
        title: None,
    });
    let mut console = ConsoleState::default();
    let diagnostics = bevy::diagnostic::DiagnosticsStore::default();
    for events in [vec![], vec![], vec![egui::Event::Text("pos".into())]] {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |_| {
            draw(&ctx, &mut sheet, &cfg, &[], Some((&mut console, &diagnostics)));
        });
        output.textures_delta.clear();
    }
    assert_eq!(console.input, "pos");
}
