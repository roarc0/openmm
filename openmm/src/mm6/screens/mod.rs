//! Shared screen format, loading, and texture utilities.
//! Used by both the editor and the screen runtime.

pub(crate) mod bindings;
mod chest;
pub mod debug;
mod dialogue;
mod elements;
pub(crate) mod fonts;
mod format;
pub(crate) mod gamepad;
mod hud_effects;
mod indoor_map;
pub(crate) mod inspection;
mod interaction;
mod inventory;
mod item_tint;
mod loader;
pub(crate) mod map_book;
pub(crate) mod modern_hud;
mod options;
mod portrait_meters;
mod portrait_status;
mod prologue;
pub(crate) mod property_source;
mod reference;
mod reveal;
pub(crate) mod runtime;
pub(crate) mod scripting;
mod setup;
pub(crate) mod spellbook;
pub mod ui_assets;
mod video;
mod welcome;
mod wizard_eye;

pub use format::*;
pub use loader::*;
pub use property_source::{PropertyRegistry, PropertySource, interpolate};

// Pixel-perfect hit testing still relies on the UI focus system and FocusPolicy.
#[derive(bevy::prelude::Component)]
#[require(
    bevy::ui::DeprecatedInteraction,
    bevy::ui::FocusPolicy::Block,
    interaction::ButtonState
)]
struct ScreenButton;

#[cfg(test)]
pub(crate) mod ending_tests;
#[cfg(test)]
mod navigation_tests;
