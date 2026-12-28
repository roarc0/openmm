//! Console tab. Command execution stays in the game update schedule.
use super::{
    BRASS, Color, FOOTER, FOOTER_BUTTON, GOLD, INK, Outcome, Rect, RichText, Stroke, Ui, UiBuilder, button, egui, pos2,
    vec2,
};
use crate::mm6::screens::debug::console::ConsoleState;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use egui::{Align2, FontId, Key, Modifiers};

pub(super) fn draw(
    ui: &mut Ui,
    body: Rect,
    inner: Rect,
    state: &mut ConsoleState,
    diagnostics: &DiagnosticsStore,
    focus_prompt: &mut bool,
) -> Outcome {
    let p = ui.painter().clone();
    let top = body.left_top() + vec2(0., 12.);
    p.text(
        top,
        Align2::LEFT_CENTER,
        "Developer console",
        FontId::proportional(16.),
        INK,
    );
    if let Some(ms) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|d| d.average())
        && ms > 0.
    {
        p.text(
            pos2(body.right(), top.y),
            Align2::RIGHT_CENTER,
            format!("{:.0} FPS   {:.1} ms", 1000. / ms, ms),
            FontId::monospace(13.),
            INK,
        );
    }
    let log = Rect::from_min_max(body.min + vec2(0., 33.), body.max - vec2(0., 38.));
    p.rect_filled(log, 2., Color::from_rgb(44, 30, 24));
    p.rect_stroke(log, 2., Stroke::new(1., BRASS), egui::StrokeKind::Inside);
    let mut child = ui.new_child(UiBuilder::new().max_rect(log.shrink(9.)));
    child.style_mut().override_font_id = Some(FontId::monospace(14.));
    egui::ScrollArea::vertical()
        .id_salt("command-log")
        .stick_to_bottom(true)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            if state.output.is_empty() {
                ui.label(RichText::new("Type help to list commands.").color(GOLD));
            }
            for line in &state.output {
                let color = if line.starts_with("> ") {
                    GOLD
                } else {
                    Color::from_rgb(243, 224, 192)
                };
                ui.add(
                    egui::Label::new(RichText::new(line).color(color))
                        .wrap()
                        .selectable(true),
                );
            }
        });

    let run = Rect::from_min_size(body.max - vec2(72., 29.), vec2(72., 29.));
    let entry = Rect::from_min_max(pos2(body.left(), run.top()), pos2(run.left() - 7., run.bottom()));
    let id = ui.make_persistent_id("command-line");
    if !ui.is_sizing_pass() && (std::mem::take(focus_prompt) || ui.memory(|m| m.focused().is_none())) {
        ui.memory_mut(|m| m.request_focus(id));
    }
    let focused = ui.memory(|m| m.has_focus(id));
    let mut enter = false;
    if focused {
        let key = |k| ui.input_mut(|i| i.consume_key(Modifiers::NONE, k));
        let ctrl = |k| ui.input_mut(|i| i.consume_key(Modifiers::CTRL, k));
        enter = key(Key::Enter);
        let up = key(Key::ArrowUp);
        if up || key(Key::ArrowDown) {
            state.recall(up);
            // Reset the insertion point to the end of the recalled command.
            egui::text_edit::TextEditState::default().store(ui.ctx(), id);
        } else if ctrl(Key::U) || ctrl(Key::K) || ctrl(Key::A) {
            state.input.clear();
        } else if ctrl(Key::W) {
            let end = state.input.trim_end().rfind(' ').map_or(0, |i| i + 1);
            state.input.truncate(end);
        }
    }
    ui.put(
        entry,
        egui::TextEdit::singleline(&mut state.input)
            .id(id)
            .font(FontId::monospace(14.))
            .margin(6)
            .hint_text("Enter a command"),
    );
    if button(ui, run, "Run", true) || enter {
        state.submit();
        ui.memory_mut(|m| m.request_focus(id));
    }
    let bottom = inner.bottom();
    p.hline(inner.x_range(), bottom - FOOTER, Stroke::new(1., BRASS));
    p.text(
        pos2(inner.left(), bottom - FOOTER_BUTTON.y / 2.),
        Align2::LEFT_CENTER,
        "Enter  Run     Up / Down  History     F1  Close",
        FontId::proportional(13.),
        INK,
    );
    let close = Rect::from_min_size(inner.right_bottom() - FOOTER_BUTTON, FOOTER_BUTTON);
    if button(ui, close.translate(vec2(-FOOTER_BUTTON.x - 8., 0.)), "Clear", false) {
        state.output.clear();
        *focus_prompt = true;
    }
    if button(ui, close, "Close", true) {
        Outcome::Close
    } else {
        Outcome::Continue
    }
}
