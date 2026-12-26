//! Parser for npcnews.txt — regional NPC news lines from the icons LOD.
//!
//! Tab-separated text file with 2 header lines, then one news entry per row.
//! Column layout (0-indexed):
//!   0: #, 1: Map (one-based Games.lod index), 2: Topic, 3: News Text

use csv::ReaderBuilder;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::io::Cursor;

use crate::Assets;
use crate::LodSerialise;

/// One NPC news entry from `npcnews.txt`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcNewsItem {
    /// 1-based entry index.
    pub index: u16,
    /// one-based Games.lod index of the map where this news appears.
    pub map_id: u16,
    /// Topic/subject label.
    pub topic: String,
    /// Full news text shown in the dialogue.
    pub text: String,
}

/// All NPC news entries.
#[derive(Debug, Serialize, Deserialize)]
pub struct NpcNewsTable {
    pub items: Vec<NpcNewsItem>,
}

impl NpcNewsTable {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let raw = assets.get_bytes("icons/npcnews.txt")?;
        Self::try_from(raw.as_slice())
    }

    fn parse(text: &str) -> Result<Self, Box<dyn Error>> {
        let body: String = text.lines().skip(2).collect::<Vec<_>>().join("\n");
        let mut rdr = ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .flexible(true)
            .from_reader(Cursor::new(body.as_bytes()));

        let mut items = Vec::new();
        for result in rdr.records() {
            let rec = result?;

            let index: u16 = match rec.get(0).unwrap_or("").trim().parse() {
                Ok(v) => v,
                Err(_) => continue,
            };
            if index == 0 {
                continue;
            }

            items.push(NpcNewsItem {
                index,
                map_id: rec.get(1).unwrap_or("0").trim().parse().unwrap_or(0),
                topic: rec.get(2).unwrap_or("").trim().to_string(),
                text: rec.get(3).unwrap_or("").trim().to_string(),
            });
        }
        Ok(NpcNewsTable { items })
    }

    fn region(&self, assets: &Assets, map: &str) -> u16 {
        crate::save::travel::map_slot(assets, map)
            .and_then(|i| i.checked_add(1))
            .filter(|&id| self.for_map(id).next().is_some())
            .unwrap_or(1)
    }

    /// NPCs keep the full index even when travelling between regions.
    pub fn conversation(
        &self,
        assets: &Assets,
        map: &str,
        slot: &mut u32,
        pick: impl FnOnce(usize) -> usize,
    ) -> Option<&NpcNewsItem> {
        if *slot == 0 {
            let region = self.region(assets, map);
            let mut rows = self
                .items
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, r)| r.map_id == region && !r.text.is_empty() && !r.topic.is_empty());
            let count = rows.clone().count();
            if count == 0 {
                return None;
            }
            *slot = rows.nth(pick(count))?.0 as u32;
        }
        self.items
            .get(*slot as usize)
            .filter(|r| !r.topic.is_empty() && !r.text.is_empty())
    }

    /// MM6 0x43bc20 searches the Games.lod directory, with region 1 as fallback.
    /// The saved slot is one byte. Resolve it within the original region to
    /// disambiguate rows beyond 255, and reserve zero for an unheard tip.
    pub fn regional<'a>(
        &'a self,
        assets: &Assets,
        map: &str,
        saved: Option<u8>,
        pick: impl FnOnce(usize) -> usize,
    ) -> Option<(u8, &'a NpcNewsItem)> {
        let map_id = self.region(assets, map);
        let mut rows = self
            .items
            .iter()
            .enumerate()
            .filter(|(slot, n)| n.map_id == map_id && *slot as u8 != 0 && !n.text.is_empty());
        let (slot, item) = if let Some(value) = saved {
            rows.find(|(slot, _)| *slot as u8 == value)?
        } else {
            let count = rows.clone().count();
            if count == 0 {
                return None;
            }
            rows.nth(pick(count))?
        };
        Some((slot as u8, item))
    }

    /// Get all news items for a given map ID.
    pub fn for_map(&self, map_id: u16) -> impl Iterator<Item = &NpcNewsItem> {
        self.items.iter().filter(move |n| n.map_id == map_id)
    }
}

impl TryFrom<&[u8]> for NpcNewsTable {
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

impl LodSerialise for NpcNewsTable {
    fn to_bytes(&self) -> Vec<u8> {
        let mut out = String::new();
        // MM6 npcnews.txt header (2 lines)
        out.push_str("MM6 NPC News\r\n");
        out.push_str("#\tMap\tTopic\tText\r\n");

        for n in &self.items {
            out.push_str(&format!("{}\t{}\t{}\t{}\r\n", n.index, n.map_id, n.topic, n.text));
        }
        encoding_rs::WINDOWS_1252.encode(&out).0.into_owned()
    }
}
