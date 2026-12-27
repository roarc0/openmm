//! Per-map actor roster: pre-resolved DDM actors (NPCs and named monsters).
//!
//! `Actors::new(lod, map_name, state)` loads and resolves all DDM actors for the map.
//! Each `Actor` carries pre-resolved sprite roots and NPC identity so openmm needs
//! no direct LOD queries during spawn.

use crate::Assets;
use crate::assets::ddm::{MonsterSchedule, SpellBuff};
use crate::assets::{AIState, GameData};
use std::error::Error;

/// Stub for future map-state persistence. When populated, actors whose index
/// is in `dead_actor_ids` are excluded from the returned roster.
pub struct MapStateSnapshot {
    pub dead_actor_ids: Vec<u16>,
}

/// Live counters in a native MM6 save. Installation deltas describe spawn
/// defaults and must not be interpreted as suspended combat.
#[derive(Clone, Copy, Debug)]
pub struct SavedAction {
    pub state: AIState,
    pub remaining: u16,
    pub recovery: u32,
}

impl SavedAction {
    pub(crate) fn read(raw: &crate::assets::ddm::DdmActor) -> Option<Self> {
        let state = AIState::from_u16(raw.ai_state)?;
        let remaining = u32::from(raw.current_action_length).saturating_sub(raw.current_action_step);
        Some(Self {
            state,
            remaining: remaining as u16,
            recovery: raw.common_props.attack_recovery.max(0) as u32,
        })
    }
}

/// A fully resolved actor from the map's DDM file.
pub struct Actor {
    pub combat: crate::assets::monsters::combat::Combat,
    /// Slot in the source map, unaffected by filtering dead or missing actors.
    pub source_index: usize,
    pub saved_action: Option<SavedAction>,
    pub street_label: Option<String>,
    pub generated_npc: Option<super::npc::GeneratedNpc>,
    pub position: [i32; 3],
    pub standing_sprite: String,
    pub walking_sprite: String,
    /// Sprite root for the attack1 animation (from MonsterEntry.attacking_sprite).
    pub attacking_sprite: String,
    /// Sprite root for the dying animation (from MonsterEntry.dying_sprite).
    pub dying_sprite: String,
    pub palette_id: u16,
    /// Variant: 1=A (base), 2=B, 3=C. Derived from dmonlist internal_name suffix (e.g. "GoblinB" → 2).
    /// actors sharing the same standing_sprite root. Never 0 after construction.
    pub variant: u8,
    pub name: String,
    pub portrait_name: Option<String>, // NPC only, e.g. "NPC042"
    pub profession_id: Option<u8>,     // NPC only
    pub radius: u16,
    pub height: u16,
    pub move_speed: u16,
    pub hp: i16,
    pub max_hp: i16,
    pub tether_distance: u16,
    npc_id: i16,
    pub monlist_id: u8,
    pub is_peasant: bool,
    pub is_female: bool,
    /// Melee attack reach in MM6 world units (from dmonlist.bin).
    pub to_hit_radius: u16,
    /// Sound IDs from DDM: [attack, die, got_hit, fidget].
    pub sound_ids: [u16; 4],
    /// Actor attribute bitflags (DDM Bits field). Controls behavior (flee, NPC flags, etc.).
    pub attributes: u32,
    pub fleeing: bool,
    /// Range-attack type indicator from DDM (0 = melee only).
    pub range_attack: i16,
    /// Secondary monster type ID from DDM (Id2).
    pub monster_id_type: i16,
    /// Faction group ID for diplomacy (0 = none).
    pub group: i32,
    /// Ally faction ID (0 = none).
    pub ally: i32,
    /// Active spell buffs (14 slots). Typically zero in freshly saved maps.
    pub spell_buffs: [SpellBuff; 14],
    /// Time-based AI schedules (8 slots: position + action + time of day).
    pub schedules: [MonsterSchedule; 8],
    /// Whether this monster can fly (from monsters.txt can_fly column).
    pub can_fly: bool,
    /// AI behaviour type: "Normal", "Aggress", "Wimp", "Suicidal" (from monsters.txt ai_type).
    pub ai_type: String,
    /// Detection radius from the placed actor or generated monster profile.
    pub aggro_range: f32,
    /// Attack recovery in seconds (derived from recovery ticks in monsters.txt).
    pub recovery_secs: f32,
}

impl Actor {
    pub fn is_npc(&self) -> bool {
        self.is_peasant || self.npc_id > 0
    }
    pub fn is_monster(&self) -> bool {
        !self.is_npc()
    }
    pub fn npc_id(&self) -> i16 {
        self.npc_id
    }
}

/// Per-map roster of pre-resolved DDM actors. Created once per map load.
pub struct Actors {
    actors: Vec<Actor>,
}

impl Actors {
    /// Load and fully resolve all actors for the given map.
    /// Uses pre-loaded `GameData` — no per-call LOD reads for sprites or NPC tables.
    /// Actors at indices in `state.dead_actor_ids` are excluded.
    pub fn new(
        assets: &Assets,
        map_name: &str,
        state: Option<&MapStateSnapshot>,
        game_data: &GameData,
    ) -> Result<Self, Box<dyn Error>> {
        let ddm = crate::assets::ddm::Ddm::load(assets, map_name)?;
        Self::from_raw_actors(assets, map_name, &ddm.actors, state, game_data)
    }

    /// The save and original map must use the same actor resolution rules.
    pub fn from_raw_actors(
        assets: &Assets,
        map_name: &str,
        raw_actors: &[crate::assets::ddm::DdmActor],
        state: Option<&MapStateSnapshot>,
        game_data: &GameData,
    ) -> Result<Self, Box<dyn Error>> {
        let street_npcs = game_data.street_npcs.as_ref();

        let dead_ids: &[u16] = state.map(|s| s.dead_actor_ids.as_slice()).unwrap_or(&[]);

        let mut actors = Vec::with_capacity(raw_actors.len());

        for (idx, raw) in raw_actors.iter().enumerate() {
            let ai_state = AIState::from_u16(raw.ai_state);
            if ai_state == Some(AIState::Removed) || dead_ids.contains(&(idx as u16)) {
                continue;
            }
            // Zero HP can mean uninitialized on a fresh map.
            let is_dead = matches!(ai_state, Some(AIState::Dead | AIState::Dying));

            let Some(entry) = super::monster::resolve_entry(raw.monlist_id, game_data, assets) else {
                log::warn!(
                    "Actor '{}' monlist_id={} has no DSFT sprite — skipping",
                    raw.name,
                    raw.monlist_id
                );
                continue;
            };

            // Peasant NPC_ID values are flags, not NPCData row numbers.
            let generated_npc = (entry.is_peasant && raw.npc_id > 0)
                .then(|| super::npc::GeneratedNpc::for_actor(game_data, map_name, idx, entry.is_female));
            let (portrait_name, profession_id, name) = if let Some(npc) = &generated_npc {
                (
                    (npc.portrait != 0).then(|| format!("NPC{:03}", npc.portrait)),
                    Some(npc.profession_id as u8),
                    npc.name.clone(),
                )
            } else if raw.npc_id > 0 {
                let portrait = street_npcs.and_then(|t| t.portrait_name(raw.npc_id as i32));
                let prof = street_npcs
                    .and_then(|t| t.get(raw.npc_id as i32))
                    .map(|e| e.profession_id as u8);
                let name = street_npcs
                    .and_then(|t| t.npc_name(raw.npc_id as i32))
                    .unwrap_or(&raw.name)
                    .to_string();
                (portrait, prof, name)
            } else {
                (None, None, raw.name.clone())
            };

            // A saved map can carry hostility different from the template.
            let hostility = raw.common_props.hostile_type;
            let mut combat = entry.combat;
            combat.hostile = hostility != 0;
            combat.treasure = combat.treasure.placed(raw);
            let full_hp = i16::try_from(raw.common_props.full_hp)
                .ok()
                .filter(|hp| *hp > 0)
                .or(entry.max_hp)
                .unwrap_or(1);
            let hp = if is_dead {
                0
            } else if raw.hp > 0 {
                raw.hp
            } else {
                full_hp
            };

            actors.push(Actor {
                saved_action: None,
                combat,
                source_index: idx,
                street_label: generated_npc.as_ref().map(|_| raw.name.clone()),
                generated_npc,
                position: [raw.position[0] as i32, raw.position[1] as i32, raw.position[2] as i32],
                standing_sprite: entry.standing_sprite,
                walking_sprite: entry.walking_sprite,
                attacking_sprite: entry.attacking_sprite,
                dying_sprite: entry.dying_sprite,
                palette_id: entry.palette_id,
                variant: entry.variant,
                name,
                portrait_name,
                profession_id,
                radius: raw.radius,
                height: raw.height,
                move_speed: raw.move_speed,
                hp,
                max_hp: full_hp.max(hp),
                tether_distance: raw.tether_distance,
                npc_id: raw.npc_id,
                monlist_id: raw.monlist_id,
                is_peasant: entry.is_peasant,
                is_female: entry.is_female,
                to_hit_radius: entry.to_hit_radius,
                sound_ids: raw.sound_ids,
                attributes: raw.attributes,
                fleeing: ai_state == Some(AIState::Fleeing),
                range_attack: raw.range_attack,
                monster_id_type: raw.monster_id_type,
                group: raw.group,
                ally: raw.ally,
                spell_buffs: raw.spell_buffs,
                schedules: raw.schedules,
                aggro_range: crate::assets::monsters::MonsterStatsTable::aggro_range_for_hostile_type(hostility),
                recovery_secs: entry.recovery_secs,
                can_fly: entry.can_fly,
                ai_type: entry.ai_type.clone(),
            });
        }

        Ok(Actors { actors })
    }

    pub fn from_monsters(monsters: &crate::assets::provider::monster::Monsters) -> Self {
        let mut actors = Vec::with_capacity(monsters.len());
        for m in monsters.iter() {
            actors.push(Actor {
                saved_action: None,
                combat: m.combat,
                source_index: actors.len(),
                street_label: None,
                generated_npc: None,
                position: m.position(),
                standing_sprite: m.standing_sprite.clone(),
                walking_sprite: m.walking_sprite.clone(),
                attacking_sprite: m.attacking_sprite.clone(),
                dying_sprite: m.dying_sprite.clone(),
                palette_id: m.palette_id,
                variant: m.variant,
                name: m.name.clone(),
                portrait_name: None,
                profession_id: None,
                radius: m.body_radius,
                height: m.height,
                move_speed: m.move_speed,
                hp: m.hp,
                max_hp: m.hp,
                tether_distance: m.radius.saturating_mul(2),
                npc_id: 0,
                monlist_id: 0, // not strictly needed for spawn-point conversion
                is_peasant: false,
                is_female: false,
                to_hit_radius: m.body_radius,
                sound_ids: m.sound_ids,
                attributes: 0,
                fleeing: false,
                range_attack: 0,
                monster_id_type: 0,
                group: 0,
                ally: 0,
                spell_buffs: [Default::default(); 14],
                schedules: [Default::default(); 8],
                aggro_range: m.aggro_range,
                recovery_secs: m.recovery_secs,
                can_fly: m.can_fly,
                ai_type: m.ai_type.clone(),
            });
        }
        Actors { actors }
    }

    pub(crate) fn load_actions(&mut self, rows: &[crate::assets::ddm::DdmActor]) {
        for actor in &mut self.actors {
            if actor.hp > 0
                && let Some(row) = rows.get(actor.source_index)
            {
                actor.combat.restore_attacks(&row.common_props);
                actor.saved_action = SavedAction::read(row);
            }
        }
    }

    /// Generated packs follow the fixed DLV slots. Removed actors leave holes.
    pub fn retain_fixed_slots(&mut self, count: usize) {
        self.actors.retain(|a| a.source_index < count);
    }

    pub fn get_actors(&self) -> &[Actor] {
        &self.actors
    }

    pub fn get_npcs(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| a.is_npc())
    }

    pub fn get_monsters(&self) -> impl Iterator<Item = &Actor> {
        self.actors.iter().filter(|a| a.is_monster())
    }
}

#[cfg(test)]
#[path = "actors_tests.rs"]
mod tests;
