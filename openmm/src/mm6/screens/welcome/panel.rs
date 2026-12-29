//! Shared Advanced sheet for the title and in-game HUD.
mod terminal;
use super::{
    Action, Advanced, Choice, GameAssets, GameConfig, GameFonts, Profile, egui,
    settings::{AXES, Field, Kind, SECTIONS},
};
use bevy::prelude::{ButtonInput, Gamepad, GamepadButton, KeyCode};
use egui::{Color32 as Color, Rect, RichText, Stroke, Ui, UiBuilder, pos2, vec2};

const INK: Color = Color::from_rgb(51, 29, 17);
const WINE: Color = Color::from_rgb(97, 27, 17);
const GOLD: Color = Color::from_rgb(255, 226, 149);
const BRASS: Color = Color::from_rgb(175, 122, 53);
const PAPER: Color = Color::from_rgb(227, 204, 157);

/// Largest sheet. Smaller windows keep `MARGIN` clear on every side.
const MAX_SIZE: egui::Vec2 = vec2(1040., 720.);
const MARGIN: f32 = 16.;
/// Title band height and the gap between the frame and the content.
const BANNER: f32 = 44.;
const INSET: f32 = 20.;
const ROW: f32 = 32.;
const FONT: f32 = 15.;
/// Height of the footer, measured from the content bottom to its rule.
const FOOTER: f32 = 46.;
const FOOTER_BUTTON: egui::Vec2 = vec2(112., 32.);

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

    /// Tests draw the sheet without installed art.
    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            paper: None,
            title: None,
        }
    }
}

/// Edits apply as they happen, so the sheet only reports when to close.
pub(super) enum Outcome {
    Continue,
    Close,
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
    s.spacing.scroll.bar_width = 9.;
    s.spacing.interact_size.y = 26.;
    s.spacing.item_spacing = vec2(6., 4.);
    s.spacing.button_padding = vec2(8., 4.);
    s.override_font_id = Some(egui::FontId::proportional(FONT));
}

fn control(ui: &mut Ui, rect: Rect, field: &Field, cfg: &mut GameConfig) {
    let current = field.shown(cfg);
    match field.kind {
        Kind::Toggle => {
            let on = current == "true";
            if button(
                ui,
                Rect::from_min_max(pos2(rect.right() - 72., rect.top()), rect.max),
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
            let side = 28.;
            let gap = side + 5.;
            let minus = Rect::from_min_size(rect.min, vec2(side, rect.height()));
            let plus = minus.translate(vec2(rect.width() - side, 0.));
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
    let top = Rect::from_min_size(body.min, vec2(body.width(), BANNER));
    p.rect_filled(top, 0., WINE);
    for (inset, c) in [(1., BRASS), (2., GOLD), (4., BRASS), (7., BRASS)] {
        p.rect_stroke(r.shrink(inset), 2., Stroke::new(1., c), egui::StrokeKind::Inside);
    }
    if let Some(texture) = &art.title {
        p.image(
            texture.id(),
            Rect::from_center_size(top.center(), texture.size_vec2() * 1.4),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color::WHITE,
        );
    }
    for side in [-1., 1.] {
        let y = top.center().y;
        let x = top.center().x + side * 98.;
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

/// Presets and Reset replace many settings, so they wait for a second answer.
fn confirm(ctx: &egui::Context, a: &mut Advanced, choice: Choice, yes: bool, no: bool) {
    let question = match choice {
        Choice::Preset(Profile::Classic) => {
            "Switch to Classic? This changes graphics and mouse look. Input bindings stay the same."
        }
        Choice::Preset(Profile::Modern) => {
            "Switch to Modern? This changes graphics and mouse look. Input bindings stay the same."
        }
        Choice::Preset(Profile::Custom) => "Switch to Custom?",
        Choice::Reset => "Reset every setting except the game folders to Classic?",
    };
    let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let mut answer = (yes || enter).then_some(true).or((no || escape).then_some(false));
    ctx.layer_painter(egui::LayerId::background())
        .rect_filled(ctx.content_rect(), 0., Color::from_black_alpha(160));
    egui::Area::new("advanced-confirm".into())
        .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            style(ui);
            egui::Frame::new()
                .fill(PAPER)
                .stroke(Stroke::new(2., BRASS))
                .inner_margin(INSET)
                .show(ui, |ui| {
                    ui.set_width(420.);
                    ui.label(RichText::new(question).color(INK));
                    ui.add_space(16.);
                    let (row, _) = ui.allocate_exact_size(vec2(420., FOOTER_BUTTON.y), egui::Sense::hover());
                    let ok = Rect::from_min_size(row.right_top() - vec2(FOOTER_BUTTON.x, 0.), FOOTER_BUTTON);
                    let cancel = ok.translate(vec2(-FOOTER_BUTTON.x - 8., 0.));
                    if button(ui, cancel, "Cancel", false) {
                        answer = Some(false);
                    }
                    if button(ui, ok, "Apply", true) {
                        answer = Some(true);
                    }
                });
        });
    match answer {
        Some(true) => a.commit(choice),
        Some(false) => a.confirming = None,
        None => {}
    }
}

pub(super) fn capture(
    ctx: &egui::Context,
    a: &mut Advanced,
    action: Action,
    keys: &ButtonInput<KeyCode>,
    pads: &[&Gamepad],
) {
    if ctx.current_pass_index() == 0 {
        let key = keys
            .get_just_pressed()
            .copied()
            .find(|k| !matches!(k, KeyCode::Unidentified(_) | KeyCode::F1 | KeyCode::F4 | KeyCode::F11));
        let pad = pads.iter().find_map(|p| p.get_just_pressed().next().copied());
        if key.is_some() || pad.is_some() {
            if key != Some(KeyCode::Escape) {
                a.draft.input.bind(action, key, pad.filter(|_| key.is_none()));
            }
            a.capture = None;
            return;
        }
    }
    ctx.layer_painter(egui::LayerId::background())
        .rect_filled(ctx.content_rect(), 0., Color::from_black_alpha(160));
    egui::Area::new("capture-input".into())
        .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
        .show(ctx, |ui| {
            style(ui);
            egui::Frame::new()
                .fill(PAPER)
                .stroke(Stroke::new(2., BRASS))
                .inner_margin(INSET)
                .show(ui, |ui| {
                    ui.set_width(390.);
                    ui.strong(action.label());
                    ui.label("Press a key or controller button. Esc cancels.");
                    ui.label("F1, F4 and F11 are reserved.");
                    ui.label("This replaces the binding for that device and removes it from other actions.");
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            a.capture = None;
                        }
                        if ui.button("Clear both").clicked() {
                            a.draft.input.bind(action, None, None);
                            a.capture = None;
                        }
                    });
                });
        });
}

fn binding_label(cfg: &GameConfig, action: Action) -> String {
    let keys = cfg
        .input
        .keys(action)
        .iter()
        .map(|k| {
            format!("{k:?}")
                .trim_start_matches("Key")
                .trim_start_matches("Digit")
                .to_owned()
        })
        .collect::<Vec<_>>()
        .join("/");
    let pads = cfg
        .input
        .buttons(action)
        .iter()
        .map(|p| match p {
            GamepadButton::RightTrigger => "RB".into(),
            GamepadButton::LeftTrigger => "LB".into(),
            GamepadButton::RightTrigger2 => "RT".into(),
            GamepadButton::LeftTrigger2 => "LT".into(),
            _ => format!("{p:?}"),
        })
        .collect::<Vec<_>>()
        .join("/");
    format!(
        "{}   ·   {}",
        if keys.is_empty() { "—" } else { &keys },
        if pads.is_empty() { "—" } else { &pads }
    )
}

pub(super) fn draw(
    ctx: &egui::Context,
    a: &mut Advanced,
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
    let size = (screen.size() - egui::Vec2::splat(2. * MARGIN)).min(MAX_SIZE);
    let rect = Rect::from_center_size(screen.center(), size);
    let text_focus = ctx.memory(|m| m.focused().is_some());
    let popup = ctx.any_popup_open();
    let mut outcome = Outcome::Continue;
    if let Some(choice) = a.confirming {
        confirm(ctx, a, choice, pressed(South), pressed(East));
        return outcome;
    }
    if pressed(East) || (!popup && ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
        return Outcome::Close;
    }
    if !a.console_selected()
        && (pressed(Start) || (!popup && !text_focus && ctx.input(|i| i.key_pressed(egui::Key::Enter))))
    {
        outcome = Outcome::Close;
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
        a.choose(Choice::Preset(match a.draft.profile {
            Profile::Classic => Profile::Modern,
            Profile::Modern => Profile::Custom,
            Profile::Custom => Profile::Classic,
        }));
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
            let inner = r.shrink(INSET);
            let left = inner.left();
            let top = r.top() + 5. + BANNER + 14.;
            let right = inner.right();
            let bottom = inner.bottom();
            let sidebar = (inner.width() * 0.23).clamp(130., 220.);
            let split = left + sidebar + 18.;
            let search = Rect::from_min_size(pos2(left, top), vec2(sidebar, 30.));
            let finding = ui.put(
                search,
                egui::TextEdit::singleline(&mut a.search).hint_text("Find a setting"),
            );
            if finding.gained_focus() && a.console_selected() {
                a.section = 1;
                a.focus_prompt = false;
            }
            let tabs = top + 40.;
            let step = ((bottom - FOOTER - 8. - tabs) / pages as f32).min(44.);
            for (i, (name, _)) in SECTIONS.iter().enumerate() {
                let slot = Rect::from_min_size(pos2(left, tabs + step * i as f32), vec2(sidebar, step - 5.));
                if button(ui, slot, name, a.section == i && a.search.is_empty()) {
                    a.section = i;
                    a.search.clear();
                    a.focus = None;
                }
            }
            if let Some((state, diagnostics)) = console.as_mut() {
                let slot = Rect::from_min_size(
                    pos2(left, tabs + step * SECTIONS.len() as f32),
                    vec2(sidebar, step - 5.),
                );
                if button(ui, slot, "Console", a.console_selected()) {
                    a.select_console();
                }
                if a.console_selected() {
                    let body = Rect::from_min_max(pos2(split, top), pos2(right, bottom - FOOTER - 8.));
                    outcome = terminal::draw(ui, body, inner, state, diagnostics, &mut a.focus_prompt);
                    return;
                }
            }
            let presets = split + 90.;
            ui.painter().text(
                pos2(split, top + 15.),
                egui::Align2::LEFT_CENTER,
                "Game preset",
                egui::FontId::proportional(FONT),
                INK,
            );
            let w = (right - presets - 16.) / 3.;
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
                    Rect::from_min_size(pos2(presets + i as f32 * (w + 8.), top), vec2(w, 30.)),
                    label,
                    a.draft.profile == preset,
                ) {
                    a.choose(Choice::Preset(preset));
                }
            }
            let query = a.search.trim().to_lowercase();
            let fields: Vec<_> = SECTIONS
                .iter()
                .enumerate()
                .filter(|(i, _)| !query.is_empty() || *i == a.section)
                .flat_map(|(_, (_, fields))| *fields)
                .chain(
                    AXES.iter()
                        .filter(|_| a.draft.input.profile == Profile::Custom && (a.section == 1 || !query.is_empty())),
                )
                .filter(|f| f.key.contains(&query) || f.label.to_lowercase().contains(&query))
                .collect();
            let bindings: Vec<_> = Action::ALL
                .iter()
                .copied()
                .filter(|action| {
                    if query.is_empty() {
                        a.section == 1
                    } else {
                        action.label().to_lowercase().contains(&query)
                    }
                })
                .collect();
            let n = fields.len() + bindings.len();
            let mut moved = pressed(LeftTrigger) || pressed(RightTrigger);
            if n != 0
                && (pressed(DPadUp) || pressed(DPadDown) || pressed(DPadLeft) || pressed(DPadRight) || pressed(South))
            {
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
                    if let Some(field) = fields.get(index) {
                        field.edit(&mut a.draft, None, if pressed(DPadLeft) { -1 } else { 1 });
                    } else if pressed(South) && a.draft.input.profile == Profile::Custom {
                        a.capture = Some(bindings[index - fields.len()]);
                    }
                }
            }
            let list = Rect::from_min_max(pos2(split, top + 40.), pos2(right, bottom - FOOTER - 6.));
            let mut child = ui.new_child(UiBuilder::new().max_rect(list));
            egui::ScrollArea::vertical()
                .id_salt(("options", a.section, &query))
                .auto_shrink([false, false])
                .show(&mut child, |ui| {
                    if n == 0 {
                        ui.label("No matching settings");
                    }
                    for (i, field) in fields.iter().enumerate() {
                        ui.push_id(field.key, |ui| {
                            let (row, response) =
                                ui.allocate_exact_size(vec2(ui.available_width(), ROW), egui::Sense::hover());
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
                            let bounds = Rect::from_min_max(
                                pos2(row.right() - (row.width() * 0.46).min(260.), row.top() + 3.),
                                row.max - vec2(12., 3.),
                            );
                            // Keep long labels clear of the control on narrow windows.
                            let label = ui
                                .painter()
                                .with_clip_rect(Rect::from_min_max(row.min, pos2(bounds.left() - 8., row.bottom())))
                                .text(
                                    row.left_center() + vec2(8., 0.),
                                    egui::Align2::LEFT_CENTER,
                                    field.label,
                                    egui::FontId::proportional(FONT),
                                    INK,
                                );
                            ui.interact(label, ui.id().with("hint"), egui::Sense::hover())
                                .on_hover_text(field.key);
                            if field.key == "mouse_sensitivity_y" && bounds.left() - label.right() > 80. {
                                let invert = Rect::from_min_size(
                                    pos2(bounds.left() - 74., bounds.top()),
                                    vec2(68., bounds.height()),
                                );
                                if button(ui, invert, "Invert", a.draft.mouse_sensitivity_y.is_sign_negative()) {
                                    a.draft.mouse_sensitivity_y = -a.draft.mouse_sensitivity_y;
                                }
                            }
                            control(ui, bounds, field, &mut a.draft);
                        });
                    }
                    if !bindings.is_empty() {
                        let custom = a.draft.input.profile == Profile::Custom;
                        ui.strong("Gameplay bindings    ·    Keyboard / controller");
                        ui.label(if custom {
                            "Select an action to change its key or button."
                        } else {
                            "Choose Custom under Input profile to edit bindings."
                        });
                        for (i, action) in bindings.into_iter().enumerate() {
                            let focused = a.focus == Some(fields.len() + i);
                            let (row, response) =
                                ui.allocate_exact_size(vec2(ui.available_width(), ROW), egui::Sense::hover());
                            if focused && moved {
                                response.scroll_to_me(None);
                            }
                            let bounds =
                                Rect::from_min_max(pos2(row.center().x, row.top() + 2.), row.max - vec2(12., 2.));
                            if focused || response.hovered() {
                                ui.painter().rect_filled(row, 1., Color::from_white_alpha(92));
                            }
                            ui.painter()
                                .with_clip_rect(Rect::from_min_max(row.min, pos2(bounds.left() - 4., row.bottom())))
                                .text(
                                    row.left_center() + vec2(8., 0.),
                                    egui::Align2::LEFT_CENTER,
                                    action.label(),
                                    egui::FontId::proportional(FONT),
                                    INK,
                                );
                            let label = binding_label(&a.draft, action);
                            if custom {
                                if button(ui, bounds, &label, focused) {
                                    a.capture = Some(action);
                                }
                            } else {
                                ui.painter().text(
                                    bounds.center(),
                                    egui::Align2::CENTER_CENTER,
                                    label,
                                    egui::FontId::proportional(FONT),
                                    WINE,
                                );
                            }
                        }
                    }
                });
            ui.painter()
                .hline(inner.x_range(), bottom - FOOTER, Stroke::new(1., BRASS));
            let hint = if a.pad {
                "LB/RB  Page    X  Profile    Start / B  Done"
            } else if a.section == 2 {
                "Changes apply at once. Open world needs a map reload."
            } else {
                "Changes apply and save at once. Some need a restart."
            };
            let done = Rect::from_min_size(inner.right_bottom() - FOOTER_BUTTON, FOOTER_BUTTON);
            let reset = done.translate(vec2(-FOOTER_BUTTON.x - 8., 0.));
            ui.painter()
                .with_clip_rect(Rect::from_min_max(
                    pos2(left, bottom - FOOTER),
                    pos2(reset.left() - 10., bottom),
                ))
                .text(
                    pos2(left, done.center().y),
                    egui::Align2::LEFT_CENTER,
                    a.error.as_deref().unwrap_or(hint),
                    egui::FontId::proportional(13.),
                    if a.error.is_some() { WINE } else { INK },
                );
            if button(ui, reset, "Reset", false) {
                a.choose(Choice::Reset);
            }
            if button(ui, done, "Done", true) {
                outcome = Outcome::Close;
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
    sheet.textures = Some(Textures::empty());
    let mut console = ConsoleState::default();
    let diagnostics = bevy::diagnostic::DiagnosticsStore::default();
    for events in [vec![], vec![], vec![egui::Event::Text("pos".into())]] {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |_| {
            draw(&ctx, &mut sheet, &[], Some((&mut console, &diagnostics)));
        });
        output.textures_delta.clear();
    }
    assert_eq!(console.input, "pos");
}
