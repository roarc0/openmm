//! Fixed NPC records and deterministic street identities for MM6.
#[path = "mm6_street_portraits.rs"]
mod portraits;
pub use portraits::StreetPortraits;

use std::collections::HashMap;
use std::error::Error;
use std::io::Cursor;

use csv::ReaderBuilder;

use crate::Assets;
use crate::assets::GameData;

/// A name+portrait+profession for a dynamically generated street NPC (peasant).
#[derive(Debug, Clone)]
pub struct GeneratedNpc {
    pub name: String,
    /// Direct portrait number (e.g. 42 → "NPC042").
    pub portrait: u32,
    /// Profession ID from npcprof.txt (e.g. 56 = Farmer). 0 if unknown.
    pub profession_id: u32,
    pub reputation: i32,
    pub female: bool,
}

impl GeneratedNpc {
    /// Resolve once from the original map slot, before filtering or distance sorting.
    pub fn for_actor(data: &GameData, map: &str, slot: usize, female: bool) -> Self {
        let stem = map.split('.').next().unwrap_or(map).to_ascii_lowercase();
        let key = format!("{stem}/{slot}");
        // Independent, repeatable draws. Keep the same results across platforms.
        let draw = |label: &str, count: usize| {
            let hash = key
                .bytes()
                .chain(label.bytes())
                .fold(2166136261u32, |h, byte| (h ^ u32::from(byte)).wrapping_mul(16777619));
            hash as usize % count
        };
        let pool = if female {
            &data.street_portraits.female
        } else {
            &data.street_portraits.male
        };
        let portrait = if pool.is_empty() {
            0
        } else {
            pool[draw("portrait", pool.len())]
        };
        let name = data
            .name_pool
            .as_ref()
            .and_then(|names| {
                let names = if female { &names.female } else { &names.male };
                (!names.is_empty()).then(|| names[draw("name", names.len())].clone())
            })
            .unwrap_or_else(|| "Peasant".into());
        let profession_id = data
            .prof_table
            .as_ref()
            .and_then(|table| {
                let total: usize = table.professions.iter().map(|p| p.random_chance as usize).sum();
                if total == 0 {
                    return None;
                }
                let mut roll = draw("profession", total);
                for p in &table.professions {
                    let weight = p.random_chance as usize;
                    if roll < weight {
                        return Some(u32::from(p.id));
                    }
                    roll -= weight;
                }
                None
            })
            .unwrap_or_default();
        Self {
            name,
            portrait,
            profession_id,
            female,
            reputation: match draw("reputation", 100) {
                0..=58 => 0,
                59..=88 => 200,
                89..=93 => -300,
                94..=96 => 400,
                _ => -600,
            },
        }
    }
}

/// Metadata for one street NPC from npcdata.txt.
#[derive(Debug, Clone)]
pub struct NpcEntry {
    pub id: u32,
    pub name: String,
    /// Index for the portrait image: portrait=81 → "NPC081".
    pub portrait: u32,
    /// NPC status (col 3): 0=active, 1=dead, etc.
    pub state: u32,
    /// Fame score (col 4).
    pub fame: i32,
    /// Reputation score (col 5).
    pub reputation: i32,
    /// 2D map location ID (col 6).
    pub location_id: i32,
    /// Profession index (into npcprof.txt) (col 7).
    pub profession_id: u32,
    /// Whether this NPC may offer to join. Costs come from npcprof.txt.
    pub can_join: bool,
    /// Offers news (col 9).
    pub tells_news: bool,
    /// Event script IDs A/B/C (cols 10-12).
    pub event_a: u32,
    pub event_b: u32,
    pub event_c: u32,
}

impl NpcEntry {
    /// SetNPCTopic addresses these columns with zero-based slot indices.
    pub fn topic_ids(&self) -> [u32; 3] {
        [self.event_a, self.event_b, self.event_c]
    }
}

/// The complete NPC data table parsed from `npcdata.txt`.
/// Keyed by NPC id (1-based).
#[derive(Debug, Default, Clone)]
pub struct StreetNpcs {
    pub npcs: HashMap<u32, NpcEntry>,
}

impl StreetNpcs {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        Self::parse(&assets.get_decompressed("icons/npcdata.txt")?)
    }

    pub fn parse(data: &[u8]) -> Result<Self, Box<dyn Error>> {
        let text = encoding_rs::WINDOWS_1252.decode_without_bom_handling(data).0;
        let mut npcs = HashMap::new();

        // Skip the two header rows
        let body: String = text.lines().skip(2).collect::<Vec<_>>().join("\n");
        let mut rdr = ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .flexible(true)
            .from_reader(Cursor::new(body.as_bytes()));

        for result in rdr.records() {
            let rec = result?;

            let id: u32 = match rec.get(0).unwrap_or("").trim().parse() {
                Ok(v) if v > 0 => v,
                _ => continue,
            };
            let name = rec.get(1).unwrap_or("").trim().to_string();

            npcs.insert(
                id,
                NpcEntry {
                    id,
                    name,
                    portrait: rec.get(2).unwrap_or("0").trim().parse().unwrap_or(0),
                    state: rec.get(3).unwrap_or("0").trim().parse().unwrap_or(0),
                    fame: rec.get(4).unwrap_or("0").trim().parse().unwrap_or(0),
                    reputation: rec.get(5).unwrap_or("0").trim().parse().unwrap_or(0),
                    location_id: rec.get(6).unwrap_or("0").trim().parse().unwrap_or(0),
                    profession_id: rec.get(7).unwrap_or("0").trim().parse().unwrap_or(0),
                    can_join: rec.get(8).is_some_and(|s| s.trim() == "1"),
                    tells_news: rec.get(9).is_some_and(|s| s.trim() == "1"),
                    event_a: rec.get(10).unwrap_or("0").trim().parse().unwrap_or(0),
                    event_b: rec.get(11).unwrap_or("0").trim().parse().unwrap_or(0),
                    event_c: rec.get(12).unwrap_or("0").trim().parse().unwrap_or(0),
                },
            );
        }

        Ok(Self { npcs })
    }

    /// Look up an entry by NPC id.
    pub fn get(&self, npc_id: i32) -> Option<&NpcEntry> {
        if npc_id <= 0 {
            return None;
        }
        self.npcs.get(&(npc_id as u32))
    }

    /// Returns the portrait image name for a given NPC id (e.g. "NPC081").
    pub fn portrait_name(&self, npc_id: i32) -> Option<String> {
        let entry = self.get(npc_id)?;
        if entry.portrait == 0 {
            return None;
        }
        Some(format!("NPC{:03}", entry.portrait))
    }

    /// Returns the display name for a given NPC id.
    pub fn npc_name(&self, npc_id: i32) -> Option<&str> {
        self.get(npc_id).map(|e| e.name.as_str())
    }
}

#[cfg(test)]
#[path = "npc_tests.rs"]
mod tests;
