//! Map-local state overlaid on actors rebuilt from the installed game data.
use super::ActiveSave;
use crate::mm6::game::{
    actors::{Actor, MonsterAiMode},
    map::CurrentMap,
};
use crate::mm6::prepare::loading::LoadRequest;
use bevy::prelude::*;
use openmm_data::assets::monsters::behavior::STAND_GROUND;
use openmm_data::{assets::ddm::effects::ActorEffects, utils::MapName};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

/// Source indices are stable before dead-slot filtering or distance sorting.
/// Generated ODM monsters share their map with a separate DDM actor table.
#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Origin {
    Placed(usize),
    Generated(usize),
    Summoned(usize, usize),
    Ambush(usize, usize),
    Arena(usize),
}
impl Origin {
    pub(crate) fn ddm_id(self) -> i32 {
        match self {
            Self::Placed(i) => i as i32,
            Self::Generated(_) | Self::Summoned(..) | Self::Ambush(..) | Self::Arena(_) => -1,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(super) struct History(BTreeMap<String, MapActors>);
pub(crate) type MapActors = BTreeMap<Origin, Snapshot>;
pub(super) type LiveActors<'w, 's> = Query<
    'w,
    's,
    (
        &'static Origin,
        &'static Actor,
        &'static Transform,
        &'static MonsterAiMode,
    ),
>;

#[derive(Default, Clone, Serialize, Deserialize)]
pub(super) struct Refill {
    pub(super) day: u64,
    pub(super) generation: u32,
    #[serde(default)]
    complete_packs: bool,
}

impl Refill {
    // Native DDM and DLV deltas store the last population day after the refill count.
    // Older OpenMM imports tracked first entry instead. Prefer the native day
    // until we have actually replaced that roster.
    pub(super) fn import_day(&mut self, delta: &[u8]) {
        if self.generation == 0
            && let Some(bytes) = delta.get(4..8)
        {
            self.day = u64::from(u32::from_le_bytes(bytes.try_into().unwrap()));
        }
    }

    fn due(&self, day: u64, interval: u16) -> bool {
        self.day == 0 || (day as u32).wrapping_sub(self.day as u32) >= u32::from(interval)
    }
}

impl ActiveSave {
    pub(crate) fn rebuilt_roster(&self, map: &MapName) -> bool {
        self.session
            .refills
            .get(&map.filename())
            .is_some_and(|r| r.generation != 0)
    }

    pub(crate) fn spawn_plan(&self, map: &MapName, placed: usize) -> openmm_data::provider::monster::SpawnPlan {
        let key = map.filename();
        let legacy_slots = !self.session.refills.get(&key).is_some_and(|r| r.complete_packs)
            && self.session.actors.has_generated(&key);
        openmm_data::provider::monster::SpawnPlan {
            seed: self.spawn_seed(map),
            placed,
            legacy_slots,
        }
    }

    pub(crate) fn arena(&self) -> Option<&openmm_data::save::party::towns::Arena> {
        self.session.arena.as_ref()
    }
    pub(crate) fn start_arena(&mut self, fight: openmm_data::save::party::towns::Arena) {
        self.session.arena = Some(fight);
    }
    pub(crate) fn claim_arena(&mut self, defeated: bool) -> Option<i32> {
        self.session.arena.as_mut()?.claim(&mut self.party, defeated)
    }
    pub(crate) fn camps(&self, map: &str) -> &[openmm_data::assets::provider::monster::Ambush] {
        self.session.ambushes.get(map).map_or(&[], Vec::as_slice)
    }
    pub(crate) fn add_camp(&mut self, map: String, camp: openmm_data::assets::provider::monster::Ambush) {
        self.session.ambushes.entry(map).or_default().push(camp);
    }
    /// 0x48BEBE and 0x46DAC1 compare elapsed whole days with the
    /// MapStats interval. Ordinary visits do not move the deadline.
    pub(crate) fn enter_encounter_map(&mut self, map: &MapName, minutes: u64, interval: u16, crossing: bool) -> bool {
        let key = map.filename();
        if crossing && key == "zarena.blv" {
            self.session.arena = None;
            if let Some(rows) = self.session.actors.0.get_mut(&key) {
                rows.retain(|origin, _| !matches!(origin, Origin::Arena(_)));
            }
        }
        let day = minutes / 1440 + 1;
        let refill = self.session.refills.entry(key.clone()).or_default();
        let imported = !self.session.fresh_maps;
        if refill.day == 0 && !imported {
            refill.complete_packs = !self.session.actors.has_generated(&key);
            refill.day = day;
            return false;
        }
        if !refill.due(day, interval) {
            return false;
        }
        refill.day = day;
        self.session.ambushes.remove(&key);
        if !imported {
            self.session.collected.remove(&key);
            self.session.drops.remove(&key);
        }
        refill.complete_packs = true;
        refill.generation = refill.generation.wrapping_add(1);
        // 0x48BF45 reloads the installation DLV, including its fixed actors.
        // Old imported slots may also contain the previous generated packs.
        if map.is_indoor() || imported {
            self.session.actors.0.remove(&key);
        } else if let Some(rows) = self.session.actors.0.get_mut(&key) {
            rows.retain(|origin, _| !matches!(origin, Origin::Generated(_) | Origin::Ambush(..)));
        }
        true
    }
}
impl ActiveSave {
    pub(crate) fn remove_body(&mut self, map: &MapName, origin: Origin, actor: &Actor, pos: Vec3, mode: MonsterAiMode) {
        let mut row = Snapshot::capture(actor, pos, mode);
        row.removed = true;
        self.session
            .actors
            .0
            .entry(map.to_string())
            .or_default()
            .insert(origin, row);
    }
    /// Only legacy saves need to discard defeated slots. A full record
    /// restores the corpse as a target for Reanimate.
    pub(crate) fn legacy_deaths(
        &self,
        map: &MapName,
        ws: &crate::mm6::game::state::WorldState,
    ) -> Option<openmm_data::assets::provider::actors::MapStateSnapshot> {
        if (map.is_indoor() || self.use_saved_actors()) && self.rebuilt_roster(map) {
            return None;
        }
        let rows = self.actors_on(map);
        let ids = ws.game_vars.dead_actor_ids.get(&map.to_string())?;
        Some(openmm_data::assets::provider::actors::MapStateSnapshot {
            dead_actor_ids: ids
                .iter()
                .filter_map(|&id| u16::try_from(id).ok())
                .filter(|&id| !rows.is_some_and(|r| r.contains_key(&Origin::Placed(usize::from(id)))))
                .collect(),
        })
    }

    pub(crate) fn actors_on(&self, map: &MapName) -> Option<&MapActors> {
        self.session.actors.0.get(&map.to_string())
    }
}

impl History {
    fn has_generated(&self, key: &str) -> bool {
        self.0
            .get(key)
            .is_some_and(|rows| rows.keys().any(|id| matches!(id, Origin::Generated(_))))
    }

    /// Earlier fresh campaigns recorded BLV encounters as Placed, before
    /// DLV actors occupied those slots. Native saves already use DLV slots.
    pub(super) fn migrate_blv_slots(&mut self) {
        for (map, rows) in &mut self.0 {
            if map.ends_with(".blv") {
                *rows = std::mem::take(rows)
                    .into_iter()
                    .map(|(origin, row)| {
                        let origin = match origin {
                            Origin::Placed(i) => Origin::Generated(i),
                            other => other,
                        };
                        (origin, row)
                    })
                    .collect();
            }
        }
    }

    pub(super) fn native_updates(&self) -> impl Iterator<Item = (&str, Vec<openmm_data::save::actors::ActorUpdate>)> {
        self.0.iter().filter_map(|(map, rows)| {
            let updates = Self::slot_updates(rows, None);
            (!updates.is_empty()).then_some((map.as_str(), updates))
        })
    }

    pub(super) fn slot_updates(rows: &MapActors, placed: Option<usize>) -> Vec<openmm_data::save::actors::ActorUpdate> {
        rows.iter()
            .filter_map(|(origin, row)| {
                let slot = match *origin {
                    Origin::Placed(i) => i,
                    Origin::Generated(i) => placed?.checked_add(i)?,
                    _ => return None,
                };
                let [x, y, z] = row.position;
                let feet = [x, -z, y - row.half_height?];
                if !feet.iter().all(|v| (i16::MIN as f32..=i16::MAX as f32).contains(v)) {
                    return None;
                }
                Some(openmm_data::save::actors::ActorUpdate {
                    slot,
                    hp: row.hp,
                    position: feet.map(|v| v.round() as i16),
                    alerted: row.alerted,
                    removed: row.removed,
                    reanimated: row.reanimated,
                    action: row.action_update(),
                })
            })
            .collect()
    }

    #[cfg(test)]
    pub(super) fn maps(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    pub(super) fn record(&mut self, map: &MapName, actors: &LiveActors) {
        // Keep absent slots, including defeated actors and pending lazy spawns.
        let saved = self.0.entry(map.to_string()).or_default();
        for (origin, actor, transform, mode) in actors {
            let row = Snapshot::capture(actor, transform.translation, *mode);
            saved.insert(*origin, row);
        }
    }
}

pub(crate) fn snapshot_outgoing(
    doors: Option<Res<crate::mm6::game::map::indoor::BlvDoors>>,
    request: Option<Res<LoadRequest>>,
    current: Option<Res<CurrentMap>>,
    mut save: ResMut<ActiveSave>,
    actors: LiveActors,
    drops: super::LiveDrops,
) {
    // At crossings the save header already names the destination. An explicit
    // slot load or new game replaces ActiveSave and has no crossing request.
    if let (Some(_), Some(map)) = (request, current) {
        save.session.actors.record(&map.0, &actors);
        save.store_drops(&map.0, &drops);
        if let Some(doors) = doors {
            save.record_doors(&map.0, &doors);
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Snapshot {
    #[serde(default)]
    pub(crate) removed: bool,
    #[serde(default)]
    pending_loot: Option<(openmm_data::save::inventory::rewards::LootItem, bool)>,
    #[serde(default)]
    reanimated: bool,
    #[serde(default)]
    credited: bool,
    hp: i16,
    max_hp: i16,
    position: [f32; 3],
    #[serde(default)]
    half_height: Option<f32>,
    home: [f32; 3],
    guard: [f32; 3],
    target: [f32; 3],
    yaw: f32,
    hostile: bool,
    #[serde(default)]
    alerted: bool,
    #[serde(default)]
    fleeing: bool,
    #[serde(default)]
    stand_ground: bool,
    group: i32,
    aggro: bool,
    wander: f32,
    // Preserve the old timer field for save compatibility.
    fidget: f32,
    attack: f32,
    animation: f32,
    #[serde(default)]
    hit_remaining: f32,
    #[serde(default)]
    knockback: [f32; 3],
    #[serde(default)]
    winding: Option<openmm_data::assets::monsters::combat::Choice>,
    vertical_velocity: f32,
    steer: Option<f32>,
    #[serde(default, skip_serializing_if = "ActorEffects::is_empty")]
    effects: ActorEffects,
}

impl Snapshot {
    fn action_update(&self) -> openmm_data::save::actors::ActionUpdate {
        let ticks = |seconds: f32| (seconds * openmm_data::save::character::RECOVERY_PER_SECOND).round();
        openmm_data::save::actors::ActionUpdate {
            recovery: ticks(self.attack) as u32,
            winding: self.winding,
            remaining: ticks(self.animation) as u16,
            recoil: ticks(self.hit_remaining) as u16,
        }
    }

    fn capture(actor: &Actor, pos: Vec3, mode: MonsterAiMode) -> Self {
        Self {
            removed: false,
            pending_loot: actor.pending_loot,
            reanimated: actor.reanimated,
            credited: actor.credited,
            hp: actor.hp.max(0),
            max_hp: actor.max_hp,
            position: pos.to_array(),
            half_height: Some(actor.sprite_half_height),
            home: actor.initial_position.to_array(),
            guard: actor.guarding_position.to_array(),
            target: actor.wander_target.to_array(),
            yaw: actor.facing_yaw,
            hostile: actor.hostile,
            alerted: actor.at_full_hostility(),
            fleeing: actor.fleeing,
            stand_ground: actor.attributes & STAND_GROUND != 0,
            group: actor.group_id,
            aggro: mode == MonsterAiMode::Aggro,
            wander: actor.wander_timer,
            fidget: 0.,
            attack: actor.attack_timer,
            animation: actor.attack_anim_remaining,
            hit_remaining: actor.hit_remaining,
            knockback: actor.knockback.to_array(),
            winding: actor.winding,
            vertical_velocity: actor.vertical_velocity,
            steer: actor.cached_steer_offset,
            effects: actor.effects.clone(),
        }
    }

    pub(crate) fn restore(&self, actor: &mut Actor, pos: &mut Vec3, mode: &mut MonsterAiMode, monster_id: u16) {
        let Self {
            removed: _,
            pending_loot,
            reanimated,
            credited,
            hp,
            max_hp,
            position,
            half_height: _,
            home,
            guard,
            target,
            yaw,
            hostile,
            alerted,
            fleeing,
            stand_ground,
            group,
            aggro,
            wander,
            fidget: _,
            attack,
            animation,
            hit_remaining,
            knockback,
            winding,
            vertical_velocity,
            steer,
            effects,
        } = self;
        if *hp < 0
            || *max_hp < *hp
            || ![position, home, guard, target]
                .iter()
                .all(|v| Vec3::from_array(**v).is_finite())
        {
            return;
        }
        *pos = Vec3::from_array(*position);
        // Older generated cave lizards used a passive, one-HP fallback.
        // Keep corpses dead and preserve damage on valid snapshots.
        let missing_profile = matches!(monster_id, 31..=33) && *max_hp == 1 && actor.max_hp > 1;
        if !missing_profile {
            actor.max_hp = *max_hp;
        }
        actor.hp = if missing_profile && *hp > 0 { actor.max_hp } else { *hp };
        actor.pending_loot = *pending_loot;
        actor.reanimated = *reanimated;
        actor.credited = *credited || *hp == 0;
        actor.initial_position = Vec3::from_array(*home);
        actor.guarding_position = Vec3::from_array(*guard);
        actor.wander_target = Vec3::from_array(*target);
        actor.facing_yaw = *yaw;
        actor.fleeing = *fleeing;
        if *stand_ground {
            actor.attributes |= STAND_GROUND;
        }
        if missing_profile {
            actor.set_hostile(true);
        } else if *alerted && *hostile {
            actor.alert();
        } else {
            actor.set_hostile(*hostile);
        }
        actor.group_id = *group;
        *mode = if *aggro {
            MonsterAiMode::Aggro
        } else {
            MonsterAiMode::Wander
        };
        actor.wander_timer = *wander;
        actor.attack_timer = *attack;
        actor.attack_anim_remaining = *animation;
        actor.hit_remaining = *hit_remaining;
        let impulse = Vec3::from_array(*knockback);
        if impulse.length_squared() <= 501. * 501. {
            actor.knockback = impulse;
        }
        actor.winding = *winding;
        actor.vertical_velocity = *vertical_velocity;
        actor.cached_steer_offset = *steer;
        actor.effects.clone_from(effects);
    }
}
