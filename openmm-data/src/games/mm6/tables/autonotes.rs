//! Parser for `autonote.txt` — in-game autonote (auto-journal) entries from the icons LOD.
//!
//! TSV file with 1 header line, then one entry per row.
//! Columns: Note bit, Autonote Text, Category

use serde::{Deserialize, Serialize};
use std::error::Error;

use crate::Assets;
use crate::LodSerialise;

/// One autonote entry from `autonote.txt`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Autonote {
    /// 1-based bit index.
    pub id: u16,
    pub text: String,
    /// Category tag (e.g. "Stat", "Award", "misc").
    pub category: String,
}

/// All autonote definitions.
#[derive(Debug, Serialize, Deserialize)]
pub struct AutonotesTable {
    pub entries: Vec<Autonote>,
}

impl AutonotesTable {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        // MM6.exe 0x46848B uses the singular table, including liquid notes 117–128.
        let raw = if assets.lod_contains("icons", "autonote.txt") {
            assets.get_bytes("icons/autonote.txt")?
        } else {
            assets.get_bytes("icons/autonotes.txt")?
        };
        Self::try_from(raw.as_slice())
    }

    fn parse(text: &str) -> Self {
        let mut entries = Vec::new();
        for line in text.lines().skip(1) {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            let fields: Vec<&str> = line.splitn(3, '\t').collect();
            let id: u16 = match fields.first().and_then(|s| s.trim().parse().ok()) {
                Some(v) => v,
                None => continue,
            };
            let text_val = fields
                .get(1)
                .map(|s| s.trim().trim_matches('"').to_string())
                .unwrap_or_default();
            if text_val.is_empty() {
                continue;
            }
            let category = fields.get(2).map(|s| s.trim().to_string()).unwrap_or_default();
            entries.push(Autonote {
                id,
                text: text_val,
                category,
            });
        }
        Self { entries }
    }

    /// Look up an entry by its 1-based bit ID.
    pub fn get(&self, id: u16) -> Option<&Autonote> {
        self.entries.iter().find(|e| e.id == id)
    }
}

impl TryFrom<&[u8]> for AutonotesTable {
    type Error = Box<dyn Error>;

    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let data = match crate::assets::lod_data::LodData::try_from(data) {
            Ok(d) => d.data,
            Err(_) => data.to_vec(),
        };
        let text = String::from_utf8_lossy(&data);
        Ok(Self::parse(&text))
    }
}

impl LodSerialise for AutonotesTable {
    fn to_bytes(&self) -> Vec<u8> {
        let mut out = String::from("Note bit\tAutonote Text\tCategory\r\n");
        for e in &self.entries {
            out.push_str(&format!("{}\t{}\t{}\r\n", e.id, e.text, e.category));
        }
        out.into_bytes()
    }
}

/// Native book order differs from both the text categories and numeric ID order.
/// MM6.exe 0x40D78E indexes a 5 × 48 table of little-endian IDs at 0x4BC1F8.
#[derive(Default)]
pub struct NoteTabs([Vec<u16>; 5]);

impl NoteTabs {
    pub(super) fn load(exe: &[u8], table: Option<&AutonotesTable>) -> Self {
        if let Some(rows) = Self::read(exe) {
            return rows;
        }
        // Keep the journal usable with a data-only installation.
        let mut tabs = Self::default();
        if let Some(table) = table {
            for entry in &table.entries {
                let slot = match entry.category.to_ascii_lowercase().as_str() {
                    "potion" => 0,
                    "stat" => 1,
                    "obelisk" => 2,
                    "seer" => 3,
                    _ => 4,
                };
                tabs.0[slot].push(entry.id);
            }
        }
        tabs
    }

    fn read(exe: &[u8]) -> Option<Self> {
        let bytes = exe.get(0xbc1f8..0xbc1f8 + 5 * 96)?;
        let mut tabs = Self::default();
        let mut seen = [false; 129];
        for (row, chunk) in tabs.0.iter_mut().zip(bytes.as_chunks::<96>().0) {
            for &pair in chunk.as_chunks::<2>().0 {
                let id = u16::from_le_bytes(pair);
                if id == 0 {
                    break;
                }
                if std::mem::replace(seen.get_mut(id as usize)?, true) {
                    return None;
                }
                row.push(id);
            }
            if row.is_empty() {
                return None;
            }
        }
        Some(tabs)
    }

    pub fn ids(&self, tab: usize) -> &[u16] {
        self.0.get(tab).map_or(&[], Vec::as_slice)
    }
}

#[test]
#[ignore = "requires installed MM6.exe"]
fn original_autonote_tab_order() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let tabs = &assets.data().note_tabs;
    assert_eq!([0, 1, 2, 3, 4].map(|index| tabs.ids(index).len()), [25, 48, 15, 9, 23]);
    assert_eq!([0, 1, 2, 3, 4].map(|index| tabs.ids(index)[0]), [54, 1, 79, 108, 97]);
    assert_eq!(&tabs.ids(1)[45..], &[94, 95, 96]);
    assert_eq!(&tabs.ids(4)[10..12], &[107, 117]);
    assert!(tabs.ids(5).is_empty());
    let notes = assets.data().autonotes_table.as_ref().unwrap();
    for id in 117..=128 {
        assert!(notes.get(id).is_some(), "missing liquid note {id}");
    }
    for id in [94, 95] {
        assert!(notes.get(id).unwrap().text.contains("Snergle"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_data_path;

    fn load() -> Option<AutonotesTable> {
        let assets = crate::Assets::new(get_data_path()).ok()?;
        AutonotesTable::load(&assets).ok()
    }

    #[test]
    fn first_entry_is_new_sorpigal_fountain() {
        let Some(table) = load() else { return };
        let e = table.get(1).expect("entry 1 missing");
        assert!(e.text.contains("New Sorpigal"), "unexpected: {}", e.text);
    }
}
