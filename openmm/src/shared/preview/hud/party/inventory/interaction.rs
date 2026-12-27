use super::{
    Inventory, Location, STEP, Slot,
    pack::{HEIGHT, WIDTH},
};
use crate::shared::preview::hud::area;
use bevy_egui::egui::{self, Color32, Rect};

impl Inventory {
    pub(in super::super) fn interact(
        &mut self,
        paint: &egui::Painter,
        frame: Rect,
        scale: f32,
        i: usize,
        bag: bool,
    ) -> (bool, String) {
        let ctx = paint.ctx();
        let rect = |r| area(frame.min, scale, r);
        let (gx, gy) = self.config.grid;
        let grid = rect((gx, gy, WIDTH * STEP, HEIGHT * STEP));
        let (_, dx, dy) = self.config.background;
        let active = i < self.config.characters.len();
        let doll = rect((dx, dy, 640 - dx, 366 - dy));
        let (_, mx, my) = self.config.magnifier;
        let Some(p) = ctx.pointer_hover_pos() else {
            self.drag = None;
            return (false, String::new());
        };
        if !bag && !doll.contains(p) {
            return (false, String::new());
        }
        let pos = (p - frame.min) / scale;
        let cell = grid.contains(p).then(|| {
            (
                ((pos.x as u32).saturating_sub(gx) / STEP).min(WIDTH - 1),
                ((pos.y as u32).saturating_sub(gy) / STEP).min(HEIGHT - 1),
            )
        });
        let mut target = cell.and_then(|c| self.packs[i].hit(c));
        if active && doll.contains(p) {
            self.layers(i, |image, x, y, slot| {
                if let Some(slot) = slot
                    && (!self.detail || self.packs[i].0[slot].slot == Some(Slot::Ring))
                    && let (Ok(x), Ok(y)) = ((pos.x as i64 - x).try_into(), (pos.y as i64 - y).try_into())
                    && image.get_pixel_checked(x, y).is_some_and(|p| p.0[3] != 0)
                {
                    target = Some(slot);
                }
            });
        }
        let (down, up, right) = ctx.input(|input| {
            (
                input.pointer.primary_pressed(),
                input.pointer.primary_released(),
                input.pointer.secondary_clicked(),
            )
        });
        if ctx.is_pointer_over_egui() {
            self.drag = None;
            return (false, String::new());
        }
        if active && rect((mx, my, 35, 53)).contains(p) {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            if up {
                self.detail = !self.detail;
                self.cancel();
            }
            return (up, "Toggle ring view".into());
        }
        if down {
            self.drag = target;
        }
        if right {
            let held = self.held;
            self.cancel();
            if active
                && let (Some(a), Some(b)) = (held, target)
                && a != b
            {
                return self.mix(i, a, b);
            }
            if let Some(index) = target {
                return self.toggle(i, index);
            }
        }
        if up {
            let drag = self.drag.take();
            if let Some(index) = self.held.or(drag) {
                if target == Some(index)
                    && (self.held.is_some() || matches!(self.packs[i].0[index].location, Location::Worn(..)))
                {
                    self.cancel();
                    return self.toggle(i, index);
                }
                if let Some(c) = cell
                    && target != Some(index)
                {
                    if self.packs[i].place(index, c) {
                        self.cancel();
                        return (true, "Moved".into());
                    }
                    return (false, "That space is occupied or too small".into());
                }
                if active && doll.contains(p) && matches!(self.packs[i].0[index].location, Location::Grid(_)) {
                    self.cancel();
                    return self.toggle(i, index);
                }
                self.held = Some(index);
            }
        }
        if let Some(index) = self.held.or(self.drag).or(target) {
            let entry = &self.packs[i].0[index];
            let item = &self.items[&entry.id];
            let moving = self.held.is_some() || self.drag.is_some();
            ctx.set_cursor_icon(if moving {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            });
            if let Location::Grid((x, y)) = entry.location {
                let (w, h) = entry.size;
                let paint = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("bag cursor")));
                let highlight = |x, y, color| {
                    paint.rect_stroke(
                        rect((gx + x * STEP, gy + y * STEP, w * STEP, h * STEP)),
                        0.,
                        (1.5, color),
                        egui::StrokeKind::Inside,
                    )
                };
                highlight(x, y, Color32::GOLD);
                if moving
                    && let Some((a, b)) = cell
                    && (a, b) != (x, y)
                {
                    let valid = self.packs[i].fits(index, (a, b));
                    if a + w <= WIDTH && b + h <= HEIGHT {
                        highlight(
                            a,
                            b,
                            if valid {
                                Color32::LIGHT_GREEN
                            } else {
                                Color32::LIGHT_RED
                            },
                        );
                    }
                }
            }
            let label = self.label(i, index);
            if moving {
                let hint = if !active {
                    "Give to party portrait"
                } else if entry.id == self.config.bottle || self.config.recipes.iter().any(|r| r.0 == entry.id) {
                    "Right-click to mix"
                } else if self.config.recipes.iter().any(|r| r.1 == entry.id) {
                    "Right-click portrait to drink"
                } else if self.owners.len() > self.config.characters.len() && active {
                    "Give to shield or equip"
                } else {
                    "Give to portrait or place"
                };
                return (false, format!("{label}  ·  {hint}"));
            }
            return (
                false,
                format!("{}   ·   {}   ·   {} gold", label, item.skill, item.value),
            );
        }
        (false, String::new())
    }

    fn toggle(&mut self, i: usize, index: usize) -> (bool, String) {
        let entry = &self.packs[i].0[index];
        if i >= self.config.characters.len() {
            return (false, "Give items back via the party portrait".into());
        }
        let item = &self.items[&entry.id];
        let name = self.label(i, index);
        let Some(slot) = entry.slot else {
            return self.use_item(i, index);
        };
        let equip = matches!(entry.location, Location::Grid(_));
        if equip && slot != Slot::Ring && !self.owners[i].skills.contains(&item.skill) {
            return (false, format!("Requires {}", item.skill));
        }
        if !self.packs[i].toggle(index) {
            return (false, "No room in the backpack or slot".into());
        }
        if slot == Slot::Ring && equip {
            self.detail = true;
        }
        (true, format!("{} {name}", if equip { "Equipped" } else { "Removed" }))
    }
}
