//! Reflow the resolved gameplay layers before spawning. The same elements own
//! drawing, shortcuts, hover hints, gamepad focus and click actions.
mod controls;
mod icons;
pub(super) mod map;
mod party;
mod switch;

pub(super) use icons::icon;
pub(super) use party::style;
pub(super) use switch::refresh;

use super::{Screen, ScreenElement, runtime::RuntimeElement};
use bevy::{ecs::system::SystemParam, prelude::*, ui::UiGlobalTransform};

/// The backing shares the label's visibility and fitted width, so it only
/// appears while an interaction hint or timed status message is visible.
pub(super) fn message_style(entity: &mut EntityCommands) {
    let shade = Color::srgba(0.035, 0.024, 0.016, 0.80);
    entity.insert((BackgroundColor(shade), Outline::new(Val::Px(6.), Val::ZERO, shade)));
}

pub(super) fn arrange(screen: &mut Screen) {
    match screen.id.as_str() {
        "ingame" => {
            let extra: Screen = ron::from_str(include_str!("../../../../assets/mm6/modern/hud.ron"))
                .expect("bundled modern HUD layout");
            screen.elements.retain_mut(|element| match element {
                ScreenElement::Image(img) => match img.id.as_str() {
                    "BORDER3" | "BORDER4" | "BORDER5" | "FOOTER" | "icons/BORDER6" | "icons/Border1.pcx"
                    | "icons/Border2.pcx" | "icons/TAP1" | "minimap_back" | "icons/COMPASS" => false,
                    "minimap" => {
                        img.position = (532., 14.);
                        img.crop_w = 94.;
                        img.crop_h = 110.;
                        img.on_click.push(r#"ShowScreen("ingame_menu_map")"#.into());
                        img.on_hover.push(r#"evt:Hint("Maps")"#.into());
                        true
                    }
                    "icons/MAPDIR2" => {
                        img.position = (575.5, 65.5);
                        true
                    }
                    _ => {
                        party::place(img);
                        controls::place(img);
                        true
                    }
                },
                ScreenElement::Text(label) => {
                    let (position, size) = match label.id.as_str() {
                        "footer" => ((90., 380.), (460., 19.)),
                        "food" => ((590., 430.), (43., 17.)),
                        "gold" => ((590., 453.), (43., 17.)),
                        _ => return true,
                    };
                    if matches!(label.id.as_str(), "food" | "gold") {
                        label.align = "left".into();
                        label.color = "white".into();
                    }
                    label.font = "lucida".into();
                    label.font_size = 16.;
                    label.position = position;
                    label.size = size;
                    label.fit_width = true;
                    true
                }
                _ => true,
            });
            screen.elements.extend(extra.elements);
        }
        "playing" => {
            // The live map and clock replace their book-spine shortcuts.
            screen
                .elements
                .retain(|el| !matches!(el.id(), "icons/BUTTBK3" | "icons/BUTTBK4"));
            for element in &mut screen.elements {
                if let ScreenElement::Image(img) = element {
                    controls::place(img);
                }
            }
        }
        _ => {}
    }
}

/// The camera now extends behind the HUD. Use actual visible bounds so
/// hidden followers and the space between buttons still allow world input.
#[derive(SystemParam)]
pub(crate) struct HudPointer<'w, 's> {
    nodes: Query<
        'w,
        's,
        (
            &'static RuntimeElement,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
    >,
}

impl HudPointer<'_, '_> {
    pub(crate) fn contains(&self, window: &Window) -> bool {
        let Some(p) = window.physical_cursor_position() else {
            return false;
        };
        self.nodes.iter().any(|(el, node, tf, visible)| {
            visible.get()
                && matches!(el.screen_id.as_str(), "ingame" | "playing")
                && !matches!(el.element_id.as_str(), "footer" | "location")
                && Rect::from_center_size(tf.translation, node.size).contains(p)
        })
    }
}

#[cfg(test)]
mod tests;
