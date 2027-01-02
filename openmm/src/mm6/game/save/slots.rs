//! Save slot helpers: directory paths, new-game template, slot naming.

use bevy::prelude::*;
use openmm_data::save::file::{SaveFile, list_saves};

use std::path::{Path, PathBuf};

use crate::mm6::screens::PropertySource;

/// Number of save slots visible at once in the load/save UI.
const VISIBLE_SLOTS: usize = 7;

/// Directory where OpenMM-specific save files are stored.
pub fn local_saves_dir() -> PathBuf {
    PathBuf::from("data/Saves")
}

/// Directory where original MM6 save files are stored.
pub fn original_saves_dir() -> Option<PathBuf> {
    let data_path = PathBuf::from(openmm_data::get_data_path());
    // get_data_path returns the data/ directory. Saves are typically in the root alongside it.
    let root = data_path.parent()?;
    let candidate = root.join("Saves");
    if candidate.is_dir() {
        return Some(candidate);
    }
    let candidate = root.join("saves");
    if candidate.is_dir() {
        return Some(candidate);
    }
    None
}

/// Path to the new-game template LOD (ships with MM6 data).
pub fn new_game_template() -> PathBuf {
    PathBuf::from(openmm_data::get_data_path()).join("new.lod")
}

/// Full path for a named save slot, searching multiple locations.
/// Prioritizes local saves in data/Saves/.
pub fn slot_path(slot: &str) -> PathBuf {
    resolve_slot(slot, &local_saves_dir(), original_saves_dir().as_deref())
}

fn resolve_slot(slot: &str, dir: &Path, original: Option<&Path>) -> PathBuf {
    let local = slot_file(dir, slot);
    if local.is_file() {
        return local;
    }
    original
        .map(|dir| slot_file(dir, slot))
        .filter(|p| p.is_file())
        .unwrap_or(local)
}

/// Look in one directory only so writers can never fall back to an imported slot.
pub(super) fn slot_file(dir: &Path, slot: &str) -> PathBuf {
    let filename = format!("{slot}.mm6");
    let exact = dir.join(&filename);
    if exact.is_file() {
        return exact;
    }
    openmm_data::find_path_case_insensitive(dir, &filename).unwrap_or(exact)
}

#[test]
fn mixed_case_slots_match_the_picker_and_prefer_local_files() {
    let local = std::env::temp_dir().join(format!("openmm-slots-{}", std::process::id()));
    let source = super::test_template(&local);
    let imported = local.join("original");
    let other = super::test_template(&imported);
    let resolve = |name| resolve_slot(name, &local, Some(&imported));
    std::fs::rename(other, imported.join("autosave.mm6")).unwrap();
    let path = local.join("AutoSave.Mm6");
    let preview = openmm_data::assets::pcx::encode_preview(&image::RgbImage::new(150, 112)).unwrap();
    SaveFile::write_patched(&source, &path, &[("image.pcx", preview)]).unwrap();
    std::fs::remove_file(source).unwrap();
    let picker = SaveManager {
        saves: list_saves(&local),
        absolute_selected: Some(0),
        ..default()
    };
    assert_eq!(picker.selected_path().unwrap(), path);
    for name in [picker.saves[0].slot.as_str(), "autosave"] {
        assert!(SaveFile::open(resolve(name)).unwrap().screenshot().is_some());
    }
    std::fs::rename(&path, imported.join("Save001.MM6")).unwrap();
    assert!(SaveFile::open(resolve("save001")).unwrap().screenshot().is_some());
    assert_eq!(resolve("missing"), local.join("missing.mm6"));
    std::fs::remove_dir_all(local).unwrap();
}

#[derive(Resource, Default)]
pub struct SaveManager {
    pub saves: Vec<SaveFile>,
    pub headers: Vec<openmm_data::save::header::SaveHeader>,
    pub offset: usize,
    pub absolute_selected: Option<usize>,
    last_click: Option<f64>,
    times: Vec<Option<u64>>,
    editor: Option<Editor>,
}

impl SaveManager {
    pub fn refresh(&mut self) {
        self.editor = None;
        self.last_click = None;
        self.offset = 0;
        let mut all_saves = list_saves(local_saves_dir());
        if let Some(orig) = original_saves_dir() {
            let orig_saves = list_saves(orig);
            // Append original saves, but avoid duplicates if slot name is same
            for s in orig_saves {
                if !all_saves
                    .iter()
                    .any(|existing| existing.slot.eq_ignore_ascii_case(&s.slot))
                {
                    all_saves.push(s);
                }
            }
        }
        self.saves = all_saves;
        self.absolute_selected = (!self.saves.is_empty()).then_some(0);
        // Original special slots first, newest checkpoints next.
        let rank = |slot: &str| match slot {
            s if s.starts_with("autosave") => 0,
            s if s.starts_with("quiksave") => 1,
            s if s.starts_with("openmm-") => 2,
            _ => 3,
        };
        self.saves.sort_by(|a, b| {
            let group = rank(&a.slot);
            group.cmp(&rank(&b.slot)).then_with(|| {
                if group == 2 {
                    b.slot.cmp(&a.slot)
                } else {
                    a.slot.cmp(&b.slot)
                }
            })
        });
        self.times = self
            .saves
            .iter()
            .map(|s| {
                s.get_file_ci("party.bin")
                    .filter(|data| data.len() >= openmm_data::save::party::PARTY_BIN_SIZE)
                    .map(|bytes| {
                        openmm_data::save::SaveParty::parse(&bytes).ticks() / openmm_data::utils::time::TICKS_PER_MINUTE
                    })
            })
            .collect();
        self.headers = self.saves.iter().map(|s| s.header()).collect();
    }

    pub fn scroll_up(&mut self) {
        if self.offset > 0 {
            self.offset -= 1;
            self.reset_edit();
            self.absolute_selected = None;
            self.last_click = None;
        }
    }

    pub fn scroll_down(&mut self) {
        if self.offset < self.count().saturating_sub(VISIBLE_SLOTS) {
            self.offset += 1;
            self.reset_edit();
            self.absolute_selected = None;
            self.last_click = None;
        }
    }

    pub fn get_slot_text(&self, index: usize) -> String {
        let actual_idx = self.offset + index;
        if let Some(editor) = &self.editor
            && self.absolute_selected == Some(actual_idx)
            && let Some(draft) = &editor.draft
        {
            return format!("{draft}_");
        }
        if let Some(actual_idx) = self.file_index(actual_idx) {
            if self.saves[actual_idx].slot.eq_ignore_ascii_case("autosave") {
                return "Autosave".into();
            }
            let name = self.headers[actual_idx].save_name.clone();
            if name.is_empty() {
                self.saves[actual_idx].slot.clone()
            } else {
                name
            }
        } else if let Some(editor) = &self.editor {
            editor.empty.clone()
        } else {
            String::new()
        }
    }

    pub fn selected_path(&self) -> Option<PathBuf> {
        if self.editor.is_some() {
            return None;
        }
        self.saves.get(self.absolute_selected?).map(|s| s.path.clone())
    }

    pub fn select(&mut self, row: usize, now: f64) -> bool {
        const DOUBLE_CLICK_SECONDS: f64 = 0.4;
        if row >= VISIBLE_SLOTS || self.offset + row >= self.count() {
            return false;
        }
        let index = self.offset + row;
        if self.editor.is_some() {
            if self.absolute_selected != Some(index) {
                self.reset_edit();
            } else {
                // In the original picker a second click edits the existing name.
                self.begin_edit(true);
            }
            self.absolute_selected = Some(index);
            return false;
        }
        let load = self.absolute_selected == Some(index)
            && self
                .last_click
                .is_some_and(|then| (0.0..=DOUBLE_CLICK_SECONDS).contains(&(now - then)));
        self.absolute_selected = Some(index);
        self.last_click = (!load).then_some(now);
        load
    }
}

struct SaveSlotSource {
    slots: [String; VISIBLE_SLOTS],
    selected_preview: Option<String>,
    saving: bool,
    confirming: bool,
    selected_location: String,
    selected_time: (String, String),
    absolute_selected: Option<usize>,
    offset: usize,
}

impl PropertySource for SaveSlotSource {
    fn source_name(&self) -> &str {
        "saveslot"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "prompt" => Some(if self.confirming {
                "Overwrite this save?".into()
            } else {
                String::new()
            }),
            "preview" => Some(
                self.selected_preview
                    .clone()
                    .unwrap_or_else(|| "saveslot:preview:".into()),
            ),
            "location" => Some(self.selected_location.clone()),
            "time" => Some(self.selected_time.0.clone()),
            "date" => Some(self.selected_time.1.clone()),
            _ => {
                // Handle saveslot[idx] and saveslot[idx].color
                let (idx_str, sub) = if let Some((idx_part, sub_part)) = path.split_once('.') {
                    (idx_part, Some(sub_part))
                } else {
                    (path, None)
                };

                let idx: usize = if idx_str.starts_with('[') && idx_str.ends_with(']') {
                    idx_str[1..idx_str.len() - 1].parse().ok()?
                } else {
                    idx_str.parse().ok()?
                };

                if sub == Some("color") {
                    let actual_idx = self.offset + idx;
                    if self.absolute_selected == Some(actual_idx) {
                        return Some(if self.saving { "#ffff63" } else { "yellow" }.into());
                    } else {
                        return Some("white".to_string());
                    }
                }

                self.slots.get(idx).cloned()
            }
        }
    }
}

fn preview_time(minutes: u64) -> (String, String) {
    use openmm_data::utils::time::*;
    let (year, month, day) = date(minutes);
    let weekday = DAY_NAMES[day_of_week(minutes) as usize];
    let month = MONTH_NAMES_FULL[(month - 1) as usize];
    let (hour, suffix) = to_12_hour(hour(minutes));
    (
        format!("{weekday} {hour}:{:02}{suffix}", minute(minutes)),
        format!("{day} {month} {year}"),
    )
}

#[test]
fn load_preview_uses_two_calendar_lines() {
    assert_eq!(
        preview_time(4166519),
        ("Wednesday 9:59am".into(), "10 August 1173".into())
    );
}

pub fn update_save_registry(
    save_manager: Res<SaveManager>,
    game_assets: Res<crate::mm6::assets::GameAssets>,
    mut registry: ResMut<crate::mm6::screens::PropertyRegistry>,
) {
    let slots = std::array::from_fn(|i| save_manager.get_slot_text(i));

    let mut selected_preview = None;
    let mut selected_location = String::new();
    let mut selected_time = (String::new(), String::new());

    if let Some(actual_idx) = save_manager
        .absolute_selected
        .and_then(|idx| save_manager.file_index(idx))
    {
        if let Some(save) = save_manager.saves.get(actual_idx) {
            let header = &save_manager.headers[actual_idx];

            selected_preview = Some(format!("saveslot:preview:{}", save.slot));

            let map_name = &header.map_name;
            let mut resolved_name = None;

            // Try lookup with extension if missing
            for ext in ["", ".odm", ".blv"] {
                let candidate = format!("{}{}", map_name, ext);
                if let Some(info) = game_assets.data().mapstats.get(&candidate) {
                    resolved_name = Some(info.name.clone());
                    break;
                }
            }

            selected_location = resolved_name.unwrap_or_else(|| {
                if header.save_name.is_empty() {
                    header.map_name.clone()
                } else {
                    header.save_name.clone()
                }
            });

            if let Some(&Some(minutes)) = save_manager.times.get(actual_idx) {
                selected_time = preview_time(minutes);
            }
        }
    }

    registry.register(Box::new(SaveSlotSource {
        slots,
        selected_preview,
        saving: save_manager.editor.is_some(),
        confirming: save_manager.editor.as_ref().is_some_and(|e| e.confirming),
        selected_location,
        selected_time,
        absolute_selected: save_manager.absolute_selected,
        offset: save_manager.offset,
    }));
}

#[test]
#[ignore = "requires local MM6 data"]
fn double_click_is_timed_and_preserves_the_discovered_path() {
    let mut slots = SaveManager::default();
    let path = new_game_template();
    slots.saves.push(SaveFile::open(&path).unwrap());
    assert!(!slots.select(0, 0.));
    assert!(!slots.select(0, 1.));
    assert!(slots.select(0, 1.2));
    assert_eq!(slots.selected_path(), Some(path));
    assert!(!slots.select(usize::MAX, 1.3));
}

// MM6.exe 0x44e247–0x44e2b7 scans save000 through save039.
const SLOT_COUNT: usize = 40;

struct Editor {
    entries: [Option<usize>; SLOT_COUNT],
    empty: String,
    draft: Option<String>,
    confirming: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self {
            entries: [None; SLOT_COUNT],
            empty: "Empty".into(),
            draft: None,
            confirming: false,
        }
    }
}

#[derive(Debug)]
pub(crate) struct Destination {
    pub slot: usize,
    pub name: String,
    pub overwrite: bool,
}

impl Destination {
    pub fn stem(&self) -> String {
        format!("openmm-slot-{:03}", self.slot)
    }
}

impl SaveManager {
    pub(crate) fn begin_save(&mut self, text: &openmm_data::global_text::GlobalText) {
        self.refresh();
        let mut editor = Editor::default();
        if let Some(empty) = text.get(openmm_data::global_text::Label::EmptyBeacon) {
            editor.empty = empty.into();
        }
        for (index, save) in self.saves.iter().enumerate() {
            let slot = save.slot.to_ascii_lowercase();
            let local = slot.strip_prefix("openmm-slot-");
            let Some(number) = local.or_else(|| slot.strip_prefix("save")) else {
                continue;
            };
            if number.len() != 3 {
                continue;
            }
            if let Ok(i) = number.parse::<usize>()
                && let Some(entry) = editor.entries.get_mut(i)
                && (local.is_some() || entry.is_none())
            {
                *entry = Some(index);
            }
        }
        self.editor = Some(editor);
        self.absolute_selected = Some(0);
    }

    fn file_index(&self, index: usize) -> Option<usize> {
        match &self.editor {
            Some(editor) => editor.entries.get(index).copied().flatten(),
            None => (index < self.saves.len()).then_some(index),
        }
    }

    fn count(&self) -> usize {
        if self.editor.is_some() {
            SLOT_COUNT
        } else {
            self.saves.len()
        }
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        let Some(last) = self.count().checked_sub(1) else {
            return;
        };
        let next = self
            .absolute_selected
            .map_or(self.offset, |i| i.saturating_add_signed(delta).min(last));
        self.offset = self.offset.clamp((next + 1).saturating_sub(VISIBLE_SLOTS), next);
        self.select(next - self.offset, 0.);
        self.last_click = None;
    }

    fn reset_edit(&mut self) {
        if let Some(editor) = &mut self.editor {
            editor.draft = None;
            editor.confirming = false;
        }
    }

    fn begin_edit(&mut self, repeated_click: bool) -> Option<&mut String> {
        let index = self.absolute_selected?;
        let source = self.file_index(index);
        let editor = self.editor.as_mut()?;
        editor.confirming = false;
        Some(editor.draft.get_or_insert_with(|| match source {
            Some(i) => self.headers[i].save_name.clone(),
            // The original copies the displayed Empty label into the text field.
            None if repeated_click => editor.empty.clone(),
            None => String::new(),
        }))
    }

    fn edit(&mut self, text: Option<&str>) {
        if let Some(text) = text {
            // Enter often contributes a carriage return as well as a key event.
            // That text must not disarm an outstanding overwrite confirmation.
            for c in text.chars().filter(|c| !c.is_control()) {
                let Some(draft) = self.begin_edit(false) else { return };
                if draft.chars().count() < 19 {
                    draft.push(c);
                }
            }
        } else if let Some(draft) = self.begin_edit(false) {
            draft.pop();
        }
    }

    pub(crate) fn confirm(&mut self) -> Option<Destination> {
        let slot = self.absolute_selected?;
        let existing = self.file_index(slot).map(|i| &self.headers[i].save_name);
        let editor = self.editor.as_mut()?;
        if existing.is_some() && !editor.confirming {
            editor.confirming = true;
            return None;
        }
        let name = editor.draft.as_ref().or(existing).map(|s| s.trim()).unwrap_or_default();
        let name = if name.is_empty() {
            format!("Save {:03}", slot + 1)
        } else {
            name.to_owned()
        };
        self.editor = None;
        Some(Destination {
            slot,
            name,
            overwrite: existing.is_some(),
        })
    }
}

/// Read text from the current keyboard layout. Enter and Escape are screen actions.
pub(crate) fn edit_name(
    mut keyboard: MessageReader<bevy::input::keyboard::KeyboardInput>,
    layers: Res<crate::mm6::screens::runtime::ScreenLayers>,
    mut slots: ResMut<SaveManager>,
) {
    for key in keyboard.read() {
        if layers.top_modal_id() != Some("menu_save") || !key.state.is_pressed() {
            continue;
        }
        if key.key_code == KeyCode::Backspace {
            slots.edit(None);
        } else if let Some(text) = &key.text {
            slots.edit(Some(text));
        }
    }
}

#[test]
fn named_slots_edit_scroll_and_never_treat_double_click_as_load() {
    let mut slots = SaveManager {
        editor: Some(Editor::default()),
        absolute_selected: Some(0),
        ..Default::default()
    };
    assert!(!slots.select(0, 1.));
    assert!(!slots.select(0, 1.1));
    slots.edit(Some("t"));
    assert_eq!(slots.get_slot_text(0), "Emptyt_");
    for _ in 0..6 {
        slots.edit(None);
    }
    slots.edit(Some("Road to Goblinwatch!"));
    assert_eq!(slots.get_slot_text(0), "Road to Goblinwatch_");
    slots.edit(None);
    assert_eq!(slots.get_slot_text(0), "Road to Goblinwatc_");
    for _ in 0..50 {
        slots.scroll_down();
    }
    assert_eq!(slots.offset, 33);
    assert!(slots.confirm().is_none());
    slots.select(6, 2.);
    slots.edit(Some("Janice"));
    let destination = slots.confirm().unwrap();
    assert_eq!(destination.name, "Janice");
    assert_eq!(destination.stem(), "openmm-slot-039");
    assert!(!destination.overwrite);
}

#[test]
fn save_confirmation_belongs_to_the_current_name_and_slot() {
    let mut editor = Editor::default();
    editor.entries[0] = Some(0);
    let mut slots = SaveManager {
        editor: Some(editor),
        headers: vec![openmm_data::save::header::SaveHeader {
            save_name: "Castle".into(),
            ..default()
        }],
        absolute_selected: Some(0),
        ..Default::default()
    };
    slots.select(0, 0.1);
    assert_eq!(slots.get_slot_text(0), "Castle_");
    slots.edit(Some("Tower"));
    assert_eq!(slots.get_slot_text(0), "CastleTower_");
    assert!(slots.confirm().is_none());
    slots.move_selection(1);
    slots.move_selection(-1);
    assert!(slots.confirm().is_none());
    slots.edit(Some("\r"));
    let saved = slots.confirm().unwrap();
    assert!(saved.overwrite);
    assert_eq!(saved.name, "Castle");
}

#[test]
fn save_keyboard_selection_tracks_the_seven_visible_rows() {
    let mut slots = SaveManager {
        editor: Some(Editor::default()),
        absolute_selected: Some(0),
        ..default()
    };
    slots.move_selection(-1);
    assert_eq!(slots.absolute_selected, Some(0));
    for _ in 0..50 {
        slots.move_selection(1);
    }
    assert_eq!((slots.offset, slots.absolute_selected), (33, Some(39)));
    for _ in 0..7 {
        slots.move_selection(-1);
    }
    assert_eq!((slots.offset, slots.absolute_selected), (32, Some(32)));
}
