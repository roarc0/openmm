//! Each portrait, its animations and both meters share a single slot.
use super::super::ImageElement;
use bevy::prelude::*;

pub(super) fn place(img: &mut ImageElement) {
    let Some(slot) = img.bindings.get("member").and_then(|s| s.parse::<u8>().ok()) else {
        return;
    };
    let x = 182. + 68. * f32::from(slot);
    let Some(source) = img.bindings.get("source") else {
        return;
    };
    let (position, size) = match source.as_str() {
        "party.portrait" => ((x + 10., 411.), (40., 54.)),
        "party.active" => ((x + 6., 406.), (47., 62.)),
        "party.sparkle" => ((x + 7., 407.), (47., 62.)),
        "party.ready" => ((x + 44., 403.), (7., 13.)),
        "party.health" => ((x + 54., 417.), (3., 42.)),
        "party.mana" => ((x + 59., 417.), (3., 42.)),
        _ => return,
    };
    if source == "party.ready" {
        for (state, sprite) in [
            ("default", "modern/ready"),
            ("yellow", "modern/danger"),
            ("red", "modern/combat"),
        ] {
            if let Some(entry) = img.states.get_mut(state) {
                entry.texture = sprite.into();
            }
        }
    }
    img.position = position;
    img.size = size;
}

pub(crate) fn style(entity: &mut EntityCommands, img: &ImageElement) {
    match img.bindings.get("source").map(String::as_str) {
        Some("party.portrait") => {
            entity.insert(Outline::new(Val::Px(2.), Val::ZERO, Color::srgb(0.52, 0.49, 0.45)));
        }
        Some("party.health" | "party.mana") => {
            entity.insert(Outline::new(
                Val::Px(1.),
                Val::ZERO,
                Color::srgba(0.03, 0.02, 0.01, 0.75),
            ));
        }
        _ => {}
    }
}
