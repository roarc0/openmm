//! Rebuild a seeded map population for paired native save comparisons.
use super::{ACTOR_SIZE_MM6, ActorUpdate, Ddm, Dlv, LodData, SaveFile, apply_updates};
use crate::assets::{ddm::DdmActor, provider::monster::Monster};
use std::{collections::BTreeMap, error::Error};

pub struct Population<'a> {
    pub placed: &'a [DdmActor],
    /// Rolled monsters in spawn order, with resolved feet and sector.
    pub encounters: Vec<(&'a Monster, [i32; 3], i16)>,
    pub updates: Vec<ActorUpdate>,
    pub refill_day: u32,
    pub visit_ticks: u64,
}

impl SaveFile {
    pub fn population_chunk(&self, map: &str, population: Population<'_>) -> Result<(String, Vec<u8>), Box<dyn Error>> {
        let (stem, ext) = map.rsplit_once('.').ok_or("missing map extension")?;
        let name = match ext {
            "odm" => format!("{stem}.ddm"),
            "blv" => format!("{stem}.dlv"),
            _ => return Err("unsupported map".into()),
        };
        let raw = self.lod.member(&name).ok_or("missing native map")?;
        let mut delta = LodData::try_from(raw)?;
        let offset = if ext == "blv" {
            Dlv::ACTOR_COUNT_OFFSET
        } else {
            Ddm::outdoor_actor_offset(&delta.data).ok_or("invalid outdoor layout")?
        };
        population.install(&mut delta.data, offset, self)?;
        let packed = delta.pack_like(raw)?;
        Ok((name, packed))
    }
}

impl Population<'_> {
    fn install(self, data: &mut Vec<u8>, offset: usize, source: &SaveFile) -> Result<(), Box<dyn Error>> {
        let start = offset + 4;
        let old = u32::from_le_bytes(data.get(offset..start).ok_or("missing count")?.try_into()?) as usize;
        let count = self.placed.len() + self.encounters.len();
        if old > 500 || count > 500 || self.refill_day == 0 {
            return Err("invalid native population".into());
        }
        let end = start + old * ACTOR_SIZE_MM6;
        let templates = data.get(start..end).ok_or("short actor table")?;
        if data.len() < end + 4 + 56 {
            return Err("missing map trailer".into());
        }
        let mut records = Vec::with_capacity(count * ACTOR_SIZE_MM6);
        let mut definitions = BTreeMap::new();
        index(&mut definitions, templates);
        // Rare tiers can be absent from this particular roll.
        if self
            .encounters
            .iter()
            .any(|(m, _, _)| !definitions.contains_key(&m.combat.monster_id))
        {
            for name in source.list_files() {
                let name = name.to_ascii_lowercase();
                if !name.ends_with(".ddm") && !name.ends_with(".dlv") {
                    continue;
                }
                let Some(bytes) = source.chunk(&name) else { continue };
                let base = if name.ends_with(".dlv") {
                    Dlv::ACTOR_COUNT_OFFSET
                } else {
                    let Some(base) = Ddm::outdoor_actor_offset(&bytes) else {
                        continue;
                    };
                    base
                };
                let Some(n) = bytes.get(base..base + 4) else { continue };
                let n = u32::from_le_bytes(n.try_into()?) as usize;
                if n <= 500
                    && let Some(rows) = bytes.get(base + 4..base + 4 + n * ACTOR_SIZE_MM6)
                {
                    index(&mut definitions, rows);
                }
            }
        }
        for (i, actor) in self.placed.iter().enumerate() {
            let mut row = actor.to_bytes();
            if let Some(native) = templates
                .as_chunks::<ACTOR_SIZE_MM6>()
                .0
                .get(i)
                .filter(|a| a[52] == row[52])
            {
                row[172..196].copy_from_slice(&native[172..196]);
            }
            records.extend_from_slice(&row);
        }
        for (monster, pos, room) in self.encounters {
            let id = u8::try_from(monster.combat.monster_id)?;
            // Only reuse matching generated definitions, never quest actors,
            // process pointers, AI state, inventory, effects or schedules.
            let definition = definitions
                .get(&u16::from(id))
                .ok_or_else(|| format!("no native definition for monster {id}"))?;
            let mut row = [0; ACTOR_SIZE_MM6];
            let n = definition[..32].iter().position(|&b| b == 0).unwrap_or(31);
            row[..n].copy_from_slice(&definition[..n]);
            row[40..42].copy_from_slice(&monster.hp.to_le_bytes());
            row[52..108].copy_from_slice(&definition[52..108]);
            row[112..126].copy_from_slice(&definition[112..126]);
            row[172..196].copy_from_slice(&definition[172..196]);
            for (i, coord) in pos.into_iter().enumerate() {
                let v = i16::try_from(coord)?.to_le_bytes();
                row[126 + 2 * i..128 + 2 * i].copy_from_slice(&v);
                row[146 + 2 * i..148 + 2 * i].copy_from_slice(&v);
            }
            row[142..144].copy_from_slice(&room.to_le_bytes());
            row[158..160].copy_from_slice(&monster.radius.to_le_bytes());
            records.extend_from_slice(&row);
        }
        apply_updates(&mut records, &self.updates).ok_or("invalid population slot")?;
        data.splice(start..end, records);
        data[offset..start].copy_from_slice(&(count as u32).to_le_bytes());
        data[4..8].copy_from_slice(&self.refill_day.to_le_bytes());
        let trailer = data.len() - 56;
        data[trailer..trailer + 8].copy_from_slice(&self.visit_ticks.to_le_bytes());
        Ok(())
    }
}

fn index(definitions: &mut BTreeMap<u16, Vec<u8>>, bytes: &[u8]) {
    for row in bytes.as_chunks::<ACTOR_SIZE_MM6>().0 {
        let id = u16::from(row[52]);
        if id != 0 && row[118..120] == id.to_le_bytes() {
            definitions.entry(id).or_insert_with(|| row.to_vec());
        }
    }
}

#[test]
fn definitions_exclude_placed_and_partial_rows() {
    let mut bytes = vec![0; ACTOR_SIZE_MM6 * 3 - 1];
    bytes[52] = 15;
    bytes[ACTOR_SIZE_MM6 + 52] = 76;
    bytes[ACTOR_SIZE_MM6 + 118] = 76;
    bytes[ACTOR_SIZE_MM6 * 2 + 52] = 77;
    bytes[ACTOR_SIZE_MM6 * 2 + 118] = 77;
    let mut defs = BTreeMap::new();
    index(&mut defs, &bytes);
    assert_eq!(defs.keys().copied().collect::<Vec<_>>(), [76]);
}
