//! Rebuild a seeded map population for paired native save comparisons.
use super::{ACTOR_SIZE_MM6, ActorUpdate, Ddm, Dlv, LodData, SaveFile, apply_updates};
use crate::assets::{GameData, ddm::DdmActor, provider::monster::Monster};
use std::{collections::HashMap, error::Error};

pub struct Population<'a> {
    pub game: &'a GameData,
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
        population.install(&mut delta.data, offset)?;
        let packed = delta.pack_like(raw)?;
        Ok((name, packed))
    }
}

impl Population<'_> {
    fn install(self, data: &mut Vec<u8>, offset: usize) -> Result<(), Box<dyn Error>> {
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
        let frames = frame_indices(self.game);
        for (monster, [x, y, z], room) in self.encounters {
            let mut actor = definition(self.game, &frames, monster.combat.monster_id)?;
            actor.hp = monster.hp;
            actor.position = [x.try_into()?, y.try_into()?, z.try_into()?];
            actor.initial_position = actor.position;
            actor.room = room;
            actor.tether_distance = monster.radius;
            records.extend_from_slice(&actor.to_bytes());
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

fn frame_indices(game: &GameData) -> HashMap<String, u16> {
    let table = &game.dsft;
    table
        .groups
        .iter()
        .filter_map(|&id| {
            let name = table.frames.get(usize::from(id))?.group_name()?;
            Some((name.to_ascii_lowercase(), id))
        })
        .collect()
}

// 0x455C79 joins DMONLIST and MONSTERS.TXT by one-based ID. A stock
// new.lod may have only placed actors, with no prior rolls to copy.
fn definition(game: &GameData, frames: &HashMap<String, u16>, id: u16) -> Result<DdmActor, Box<dyn Error>> {
    let index = u8::try_from(id)?.checked_sub(1).ok_or("zero monster ID")?;
    let stats = game
        .monsters
        .by_monlist_id(index)
        .ok_or_else(|| format!("missing monster stats for {id}"))?;
    let desc = game
        .monlist
        .get(usize::from(index))
        .ok_or_else(|| format!("missing monster descriptor for {id}"))?;
    Ok(DdmActor {
        name: stats.display_name.clone(),
        monlist_id: index,
        monster_id_type: id.try_into()?,
        common_props: stats.native_props(index),
        radius: desc.radius,
        height: desc.height,
        // LoadFrames overwrites the initial descriptor speed at 0x44C009.
        move_speed: stats.speed,
        sprite_ids: desc
            .sprite_names
            .each_ref()
            .map(|name| frames.get(name).copied().unwrap_or_default()),
        sound_ids: desc.sound_ids,
        ..Default::default()
    })
}
