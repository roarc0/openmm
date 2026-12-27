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
        let doll = rect((dx, dy, 640 - dx, 366 - dy));
        let (_, mx, my) = self.config.magnifier;
        let help = if bag {
            "Click an item to move it   ·   Right-click to equip or remove"
        } else {
            ""
        };
        let Some(p) = ctx.pointer_hover_pos() else {
            self.drag = None;
            return (false, help.into());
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
        if doll.contains(p) {
            self.layers(i, |image, x, y, slot| {
                if let Some(slot) = slot
                    && (!self.detail || slot == Slot::Ring)
                    && let (Ok(x), Ok(y)) = ((pos.x as i64 - x).try_into(), (pos.y as i64 - y).try_into())
                    && image.get_pixel_checked(x, y).is_some_and(|p| p.0[3] != 0)
                {
                    target = self.packs[i].worn(slot);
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
            return (false, help.into());
        }
        if rect((mx, my, 35, 53)).contains(p) {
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
            self.cancel();
            if let Some(index) = target {
                return self.toggle(i, index);
            }
        }
        if up {
            let drag = self.drag.take();
            if let Some(index) = self.held.or(drag) {
                if target == Some(index)
                    && (self.held.is_some() || matches!(self.packs[i].0[index].location, Location::Worn(_)))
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
                if doll.contains(p) && matches!(self.packs[i].0[index].location, Location::Grid(_)) {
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
            if moving {
                return (false, format!("{}   ·   Click to place   ·   Esc cancels", item.name));
            }
            return (
                false,
                format!("{}   ·   {}   ·   {} gold", item.name, item.skill, item.value),
            );
        }
        (false, help.into())
    }

    fn toggle(&mut self, i: usize, index: usize) -> (bool, String) {
        let entry = &self.packs[i].0[index];
        let name = &self.items[&entry.id].name;
        let Some(slot) = entry.slot else {
            return (false, format!("{name} cannot be equipped"));
        };
        let equip = matches!(entry.location, Location::Grid(_));
        if !self.packs[i].toggle(index) {
            return (false, "No room in the backpack or slot".into());
        }
        if slot == Slot::Ring && equip {
            self.detail = true;
        }
        (true, format!("{} {name}", if equip { "Equipped" } else { "Removed" }))
    }
}
