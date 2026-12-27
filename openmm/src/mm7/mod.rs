//! Outdoor preview only. Future gameplay systems belong in this module.
use crate::{shared::preview, system::config::GameConfig};
use bevy::prelude::App;

pub(super) fn install(app: &mut App, cfg: GameConfig) {
    let path = cfg.path_mm7.clone();
    preview::install(app, cfg, path);
}
