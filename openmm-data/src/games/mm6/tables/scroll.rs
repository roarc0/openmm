//! Parser for `scroll.txt` — in-game scroll item text strings from the icons LOD.
//!
//! TSV file with 1 header line, then one entry per row.
//! Columns: Item#, message text, dungeon #, Notes

use serde::{Deserialize, Serialize};
use std::error::Error;

use crate::Assets;
use crate::LodSerialise;

/// One scroll text entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollEntry {
    /// Item ID (matches the scroll item table).
    pub id: u16,
    pub text: String,
    /// Dungeon tag (e.g. "D1", "T6"). Empty if unused.
    pub dungeon: String,
    /// Designer notes.
    pub notes: String,
}

/// All scroll text definitions.
#[derive(Debug, Serialize, Deserialize)]
pub struct ScrollTable {
    pub entries: Vec<ScrollEntry>,
}

impl ScrollTable {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let raw = assets.get_bytes("icons/scroll.txt")?;
        Self::try_from(raw.as_slice())
    }

    // A quoted field may contain LF, while CRLF separates records. In
    // particular, the first physical line of item 543 has no readable text.
    fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        let mut entries = Vec::new();
        let mut table = csv::ReaderBuilder::new()
            .delimiter(b'\t')
            .flexible(true)
            .from_reader(text.as_bytes());
        for record in table.records() {
            let row = record?;
            let Some(id) = row.get(0).and_then(|s| s.trim().parse::<u16>().ok()) else {
                continue;
            };
            entries.push(ScrollEntry {
                id,
                text: row.get(1).unwrap_or_default().to_owned(),
                dungeon: row.get(2).unwrap_or_default().trim().to_owned(),
                notes: row.get(3).unwrap_or_default().to_owned(),
            });
        }
        Ok(Self { entries })
    }

    pub fn message(&self, item: &crate::assets::items::ItemInfo) -> Option<&str> {
        if !item.equip_stat.eq_ignore_ascii_case("Mscroll") {
            return None;
        }
        let text = self.get(item.id)?.text.trim();
        (!text.is_empty()).then_some(text)
    }

    /// Look up a scroll by item ID.
    pub fn get(&self, id: u16) -> Option<&ScrollEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

impl TryFrom<&[u8]> for ScrollTable {
    type Error = Box<dyn Error>;

    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let data = match crate::assets::lod_data::LodData::try_from(data) {
            Ok(d) => d.data,
            Err(_) => data.to_vec(),
        };
        let text = encoding_rs::WINDOWS_1252.decode_without_bom_handling(&data).0;
        Self::parse(&text)
    }
}

impl LodSerialise for ScrollTable {
    fn to_bytes(&self) -> Vec<u8> {
        let mut out = csv::WriterBuilder::new()
            .delimiter(b'\t')
            .terminator(csv::Terminator::CRLF)
            .from_writer(Vec::new());
        out.write_record(["Item#", "message text", " dungeon #", "Notes"])
            .unwrap();
        for row in &self.entries {
            out.write_record([&row.id.to_string(), &row.text, &row.dungeon, &row.notes])
                .unwrap();
        }
        let text = String::from_utf8(out.into_inner().unwrap()).unwrap();
        encoding_rs::WINDOWS_1252.encode(&text).0.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::get_data_path;

    fn load() -> Option<ScrollTable> {
        let assets = crate::Assets::new(get_data_path()).ok()?;
        ScrollTable::load(&assets).ok()
    }

    #[test]
    fn entry_500_exists() {
        let Some(table) = load() else { return };
        let e = table.get(500).expect("scroll 500 missing");
        assert!(!e.text.is_empty(), "scroll 500 text should not be empty");
    }

    #[test]
    fn entry_501_dungeon_is_t6() {
        let Some(table) = load() else { return };
        let e = table.get(501).expect("scroll 501 missing");
        assert_eq!(e.dungeon, "T6");
    }
}

#[test]
fn quoted_scroll_fields_preserve_line_breaks_and_windows_punctuation() {
    let table =
        ScrollTable::try_from(&b"Item#\tmessage text\tdungeon\tNotes\r\n1\t\"a\x92b\nc\"\tD\t\"\"\r\n"[..]).unwrap();
    assert_eq!(table.get(1).unwrap().text, "a’b\nc");
    assert_eq!(
        ScrollTable::try_from(table.to_bytes().as_slice())
            .unwrap()
            .get(1)
            .unwrap()
            .text,
        "a’b\nc"
    );
}

#[test]
#[ignore = "uses the installed MM6 scrolls and items"]
fn goblinwatch_code_is_a_complete_message() {
    let Some(a) = crate::test_lod() else { return };
    let table = a.data().scroll_table.as_ref().unwrap();
    let items = a.data().items_table.as_ref().unwrap();
    let row = table.get(543).unwrap();
    assert_eq!(row.dungeon, "D1");
    let message = table.message(items.get(543).unwrap()).unwrap();
    for letter in 'A'..='P' {
        assert!(
            message
                .lines()
                .any(|line| line.trim_start().starts_with(&format!("{letter}."))),
            "{letter}"
        );
    }
    assert_eq!(table.entries.len(), 82);
    let copy = ScrollTable::try_from(table.to_bytes().as_slice()).unwrap();
    for row in &table.entries {
        assert_eq!(copy.get(row.id).unwrap().text, row.text);
    }
}
