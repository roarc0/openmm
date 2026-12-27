//! Screen file loading and texture utilities shared by editor and runtime.

use std::fs;
use std::path::{Path, PathBuf};

use bevy::prelude::*;

use super::Screen;
use super::ui_assets::UiAssets;
use crate::mm6::assets::GameAssets;
use crate::system::config::GameConfig;

/// Reference resolution for MM6 UI screens.
pub const REF_W: f32 = 640.0;
pub const REF_H: f32 = 480.0;

/// Color key transparency options.
#[cfg(feature = "editor")]
pub const TRANSPARENCY_OPTIONS: &[&str] = &["", "black", "cyan", "lime", "red", "magenta", "blue"];

fn screens_dir() -> PathBuf {
    std::env::var_os("OPENMM_SCREEN_DIR")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            #[cfg(test)]
            return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
            #[cfg(not(test))]
            crate::system::screens_dir(openmm_data::games::Game::Mm6)
        })
}

#[cfg(feature = "editor")]
pub fn screen_path(id: &str) -> PathBuf {
    screens_dir().join(format!("{}.ron", id))
}

pub fn load_screen(id: &str) -> Result<Screen, String> {
    load_screen_in(&screens_dir(), id)
}

/// A file can reference one complete screen as its starting layout. Saving
/// an edited variant materializes it under its own ID, leaving the base intact.
#[derive(serde::Deserialize)]
enum LayoutRef {
    Template(String),
    Compose { base: String, parts: Vec<String> },
}

pub(super) fn load_screen_in(dir: &Path, id: &str) -> Result<Screen, String> {
    let path = dir.join(format!("{id}.ron"));
    let read = |path: &Path| fs::read_to_string(path).map_err(|e| format!("Read error {}: {e}", path.display()));
    let contents = read(&path)?;
    let decode = |s: &str| -> Result<Screen, String> {
        let mut screen: Screen = ron::from_str(s).map_err(|e| format!("RON parse error {}: {e}", path.display()))?;
        let mut ids = std::collections::HashSet::new();
        for element in std::mem::take(&mut screen.elements) {
            for child in expand_grid(element)? {
                if !ids.insert(child.id().to_owned()) {
                    return Err(format!("Duplicate element {} for {id}", child.id()));
                }
                screen.elements.push(child);
            }
        }
        Ok(screen)
    };
    if let Ok(layout) = ron::from_str::<LayoutRef>(&contents) {
        let (base, parts) = match layout {
            LayoutRef::Template(base) => (base, Vec::new()),
            LayoutRef::Compose { base, parts } => (base, parts),
        };
        if base.is_empty() || !base.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            return Err(format!("Invalid screen template {base:?} for {id}"));
        }
        let source = dir.join(format!("{base}.ron"));
        // Decode as a concrete screen. Nested references and cycles are invalid.
        let mut screen: Screen = decode(&read(&source)?)?;
        for part in parts {
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(format!("Invalid screen part {part:?}"));
            }
            let fragment = dir.join("parts").join(format!("{part}.ron"));
            let extra: Screen = ron::from_str(&read(&fragment)?).map_err(|e| format!("Part {part} for {id}: {e}"))?;
            for template in extra.elements {
                for element in expand_grid(template)? {
                    if screen.elements.iter().any(|e| e.id() == element.id()) {
                        return Err(format!("Duplicate element {} for {id}", element.id()));
                    }
                    screen.elements.push(element);
                }
            }
            screen.feedback_sounds.extend(extra.feedback_sounds);
            screen.keys.extend(extra.keys);
            screen.on_load.extend(extra.on_load);
            screen.on_close.extend(extra.on_close);
        }
        screen.id = id.to_owned();
        return Ok(screen);
    }
    decode(&contents)
}

/// Delete a screen's .ron file by ID.
#[cfg(feature = "editor")]
pub fn delete_screen(id: &str) {
    let path = screen_path(id);
    if path.exists() {
        if let Err(e) = fs::remove_file(&path) {
            bevy::log::warn!("failed to delete old screen file {}: {e}", path.display());
        } else {
            bevy::log::info!("deleted old screen file {}", path.display());
        }
    }
}

#[cfg(feature = "editor")]
pub fn save_screen(screen: &Screen) -> Result<(), String> {
    fs::create_dir_all(screens_dir()).map_err(|e| format!("Create screens directory: {e}"))?;
    let path = screen_path(&screen.id);
    let ron_str = ron::ser::to_string_pretty(screen, ron::ser::PrettyConfig::default())
        .map_err(|e| format!("RON serialize error: {e}"))?;
    fs::write(&path, &ron_str).map_err(|e| format!("Write error {}: {e}", path.display()))?;
    bevy::log::info!("saved screen to {}", path.display());
    Ok(())
}

#[cfg(feature = "editor")]
pub fn list_screens() -> Vec<String> {
    let dir = screens_dir();
    if !dir.exists() {
        return Vec::new();
    }
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.strip_suffix(".ron").map(str::to_string)
        })
        .collect();
    names.sort();
    names
}

/// Resolve image element size: explicit size > texture dimensions > 32x32 fallback.
pub fn resolve_image_size(elem: &super::ImageElement, ui_assets: &UiAssets) -> (f32, f32) {
    let (w, h) = elem.size;
    if w > 0.0 && h > 0.0 {
        return (w, h);
    }
    elem.texture_for_state("default")
        .and_then(|name| ui_assets.dimensions(name))
        .map(|(w, h)| (w as f32, h as f32))
        .unwrap_or((32.0, 32.0))
}

/// Load a texture with optional color-key transparency applied.
pub fn load_texture_with_transparency(
    tex_name: &str,
    transparent_color: &str,
    ui_assets: &mut UiAssets,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) -> Option<Handle<Image>> {
    if tex_name.starts_with("advanced/") || tex_name.starts_with("modern/") {
        return ui_assets.get_or_load(tex_name, game_assets, images, cfg);
    }
    // Handle save file screenshots.
    if let Some(slot_name) = tex_name.strip_prefix("saveslot:preview:") {
        return ui_assets.get_or_load_screenshot(slot_name, images, cfg);
    }

    // Strip `icons/` prefix — UiAssets.get_or_load already prepends it via lod.icon().
    let bare = tex_name
        .strip_prefix("icons/")
        .unwrap_or_else(|| tex_name.split('/').next_back().unwrap_or(tex_name));
    if transparent_color.is_empty() {
        return ui_assets
            .get_or_load(bare, game_assets, images, cfg)
            .or_else(|| ui_assets.get_or_load(tex_name, game_assets, images, cfg));
    }
    let cache_key = format!("{}@t_{}", bare, transparent_color);
    let source = if ui_assets.get_or_load(bare, game_assets, images, cfg).is_some() {
        bare
    } else if ui_assets.get_or_load(tex_name, game_assets, images, cfg).is_some() {
        tex_name
    } else {
        bare
    };
    let tc = transparent_color.to_string();
    ui_assets.get_or_load_transformed(source, &cache_key, game_assets, images, cfg, move |img| {
        // Tight color-key matching — check raw pixel values before filtering.
        // Threshold of 8 accommodates minor palette rounding while rejecting
        // visually distinct colours that the old loose ranges (30/200) caught.
        super::ui_assets::make_transparent_where(img, |r, g, b| match tc.as_str() {
            "black" => r < 8 && g < 8 && b < 8,
            "cyan" => r < 8 && g > 247 && b > 247,
            "lime" => r < 8 && g > 247 && b < 8,
            "red" => r > 247 && g < 8 && b < 8,
            "magenta" => r > 247 && g < 8 && b > 247,
            "blue" => r < 8 && g < 8 && b > 247,
            _ => false,
        });
    })
}

/// Expand a rectangular image grid once at load time. All copies are ordinary
/// editable elements with the cell number substituted in IDs, bindings and actions.
fn expand_grid(element: super::ScreenElement) -> Result<Vec<super::ScreenElement>, String> {
    if let Some(text) = element.as_text()
        && let Some((count, height)) = text.rows
    {
        if count == 0 || height == 0 || count > 1024 || !text.id.contains("{index}") {
            return Err(format!("Invalid rows for {}", text.id));
        }
        return Ok((0..count)
            .map(|i| {
                let mut row = text.clone();
                row.rows = None;
                row.position.0 += (i / height) as f32 * row.size.0;
                row.position.1 += (i % height) as f32 * row.size.1;
                for value in [&mut row.id, &mut row.source, &mut row.value, &mut row.color]
                    .into_iter()
                    .chain(row.on_click.iter_mut())
                    .chain(row.on_hover.iter_mut())
                {
                    *value = value.replace("{index}", &i.to_string());
                }
                super::ScreenElement::Text(row)
            })
            .collect());
    }
    let Some(img) = element.as_image() else {
        return Ok(vec![element]);
    };
    let Some(grid) = img.bindings.get("grid") else {
        return Ok(vec![element]);
    };
    let (cols, rows) = grid
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<usize>().ok()?, h.parse::<usize>().ok()?)))
        .filter(|(w, h)| *w > 0 && *h > 0 && w.saturating_mul(*h) <= 1024)
        .ok_or_else(|| format!("Invalid grid {grid} for {}", img.id))?;
    let mut result = Vec::with_capacity(cols * rows);
    for i in 0..cols * rows {
        let mut cell = img.clone();
        cell.position.0 += (i % cols) as f32 * cell.size.0;
        cell.position.1 += (i / cols) as f32 * cell.size.1;
        cell.bindings.remove("grid");
        for value in std::iter::once(&mut cell.id)
            .chain(cell.bindings.values_mut())
            .chain(cell.on_click.iter_mut())
            .chain(cell.on_hover.iter_mut())
        {
            *value = value.replace("{index}", &i.to_string());
        }
        result.push(super::ScreenElement::Image(cell));
    }
    Ok(result)
}
