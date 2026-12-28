//! Monster sprite resolution — maps DSFT group names to sprite file roots.
pub mod hive;
#[cfg(test)]
mod pack_tests;
mod rolls;

use crate::Assets;
use crate::assets::GameData;
use std::error::Error;

/// A single resolved monster spawn entry for a map.
/// One entry per group member. Use `position()` for the final coordinates.
#[derive(Clone)]
pub struct Monster {
    pub combat: crate::assets::monsters::combat::Combat,
    /// Display name from mapstats (e.g. "Goblin", "Orc").
    pub name: String,
    /// Group center in MM6 coordinates (NOT yet spread). Caller applies angle × radius.
    pub spawn_position: [i32; 3],
    /// Radius from center for position spreading.
    pub spawn_radius: u16,
    pub spawn_angle: Option<u16>,
    spawn_floor: Option<i32>,
    /// Index within the group (0..group_size). Used by caller to compute spread angle.
    pub group_index: usize,
    /// DSFT-resolved standing sprite root (e.g. "gobl").
    pub standing_sprite: String,
    /// DSFT-resolved walking sprite root (falls back to standing_sprite).
    pub walking_sprite: String,
    /// Sprite root for the attack1 animation (sprite_names[2], lowercased).
    pub attacking_sprite: String,
    /// Sprite root for the dying animation (sprite_names[5], lowercased).
    pub dying_sprite: String,
    /// DSFT palette_id for this variant.
    pub palette_id: u16,
    /// Difficulty variant: 1=A (base), 2=B, 3=C. From mapstats difficulty + RNG seed.
    pub variant: u8,
    /// Height in MM6 units (from dmonlist.bin).
    pub height: u16,
    /// Movement speed in MM6 units/tick (from dmonlist.bin).
    pub move_speed: u16,
    /// True for all ODM spawn monsters (as opposed to DDM placed actors).
    pub hostile: bool,
    /// Collision radius for the actor AI tether.
    pub radius: u16,
    /// Physical body radius from dmonlist.bin (bytes 2-3). Used for attack reach.
    /// Note: `to_hit_radius` (bytes 6-7) is always 0 in MM6 (MM7+ field); use this instead.
    pub body_radius: u16,
    /// Sound IDs from dmonlist.bin: [attack, die, got_hit, fidget].
    pub sound_ids: [u16; 4],
    /// Bytes 6-7 of dmonlist.bin record. Always 0 in MM6 (this is the MM7 Radius2 field).
    /// Kept for completeness; subtract the body radius before testing reach.
    pub to_hit_radius: u16,
    /// Max HP from monsters.txt (initialized at spawn, variant-specific).
    pub hp: i16,
    /// Whether this monster can fly (from monsters.txt can_fly column).
    pub can_fly: bool,
    /// AI behaviour type: "Normal", "Aggress", "Wimp", "Suicidal" (from monsters.txt ai_type).
    pub ai_type: String,
    /// Aggro detection radius in MM6 world units (derived from hostile_type in monsters.txt).
    pub aggro_range: f32,
    /// Attack recovery in seconds (derived from recovery ticks in monsters.txt).
    pub recovery_secs: f32,
}

impl Monster {
    /// 0x455B76 selects 128 outdoors and 64 indoors. Old campaigns and
    /// scripted groups retain their original golden-angle placement.
    pub fn position(&self) -> [i32; 3] {
        // 0x455D9D and 0x455DED use signed 16.16 products. Negative
        // offsets round down, including positions just west of the center.
        if let Some(yaw) = self.spawn_angle {
            let angle = f64::from(yaw) * std::f64::consts::TAU / 2048.;
            let offset = |v: f64| (((v * 65536.).round() as i64 * i64::from(self.spawn_radius)) >> 16) as i32;
            let [x, y, z] = self.spawn_position;
            return [
                x + offset(angle.cos()),
                y + offset(angle.sin()),
                self.spawn_floor.unwrap_or(z),
            ];
        }
        let angle = self.group_index as f32 * 2.399_f32;
        let [x, y, z] = self.spawn_position;
        let r = f32::from(self.spawn_radius);
        [x + (r * angle.cos()) as i32, y + (r * angle.sin()) as i32, z]
    }
}

/// Per-map resolved monster spawn roster. Created once per map load via `Monsters::load()`.
pub struct Monsters {
    entries: Vec<Monster>,
}

/// 0x455B24 rejects the entire group at 500, including placed actors.
pub fn pack_fits(occupied: usize, count: usize) -> bool {
    occupied.saturating_add(count) < 500
}

/// Inputs for one map generation. Existing snapshots address monsters by slot.
#[derive(Clone, Copy, Default)]
pub struct SpawnPlan {
    pub seed: Option<u32>,
    pub placed: usize,
    pub legacy_slots: bool,
}

impl From<Option<u32>> for SpawnPlan {
    fn from(seed: Option<u32>) -> Self {
        Self {
            seed,
            ..Default::default()
        }
    }
}

/// Minimal spawn-point interface shared by ODM and BLV.
pub struct SpawnPointRef {
    pub position: [i32; 3],
    pub radius: u16,
    pub spawn_type: u16,
    pub monster_index: u16,
}

impl Monsters {
    /// Resolve all monster spawns for the given outdoor map.
    ///
    /// Uses pre-loaded `GameData` (MapStats, MonsterList, DSFT) — no per-call LOD reads.
    /// Returns one `Monster` per group member, with `spawn_position` = group center.
    /// Position spreading (angle × radius) is left to the caller.
    pub fn load(assets: &Assets, map_name: &str, game_data: &GameData) -> Result<Self, Box<dyn Error>> {
        Self::load_seeded(assets, map_name, game_data, None)
    }

    pub fn load_seeded(
        assets: &Assets,
        map_name: &str,
        game_data: &GameData,
        plan: impl Into<SpawnPlan>,
    ) -> Result<Self, Box<dyn Error>> {
        let odm = crate::assets::odm::Odm::load(assets, map_name)?;
        let spawn_points: Vec<SpawnPointRef> = odm
            .spawn_points
            .iter()
            .map(|sp| SpawnPointRef {
                position: sp.position,
                radius: sp.radius,
                spawn_type: sp.spawn_type,
                monster_index: sp.monster_index,
            })
            .collect();
        Self::from_spawn_points(&spawn_points, map_name, game_data, assets, plan)
    }

    /// Resolve monster spawns for an indoor (BLV) map from its spawn points.
    pub fn load_for_blv(
        blv_spawn_points: &[crate::assets::blv::BlvSpawnPoint],
        map_name: &str,
        game_data: &GameData,
        assets: &Assets,
    ) -> Result<Self, Box<dyn Error>> {
        Self::load_for_blv_seeded(blv_spawn_points, map_name, game_data, assets, None)
    }

    pub fn load_for_blv_seeded(
        blv_spawn_points: &[crate::assets::blv::BlvSpawnPoint],
        map_name: &str,
        game_data: &GameData,
        assets: &Assets,
        plan: impl Into<SpawnPlan>,
    ) -> Result<Self, Box<dyn Error>> {
        let spawn_points: Vec<SpawnPointRef> = blv_spawn_points
            .iter()
            .map(|sp| SpawnPointRef {
                position: sp.position,
                radius: sp.radius,
                spawn_type: sp.spawn_type,
                monster_index: sp.monster_index,
            })
            .collect();
        Self::from_spawn_points(&spawn_points, map_name, game_data, assets, plan)
    }

    fn from_spawn_points(
        spawn_points: &[SpawnPointRef],
        map_name: &str,
        game_data: &GameData,
        assets: &Assets,
        plan: impl Into<SpawnPlan>,
    ) -> Result<Self, Box<dyn Error>> {
        let map_name_lower = map_name.to_lowercase();
        let cfg = game_data
            .mapstats
            .get(&map_name_lower)
            .ok_or("map not found in mapstats")?;

        let plan = plan.into();
        let mut entries: Vec<Monster> = Vec::new();
        // Reuse the first resolved member of each pool and tier. DSFT and
        // monster statistics are identical for the rest of that tier.
        let mut templates = [[None::<usize>; 3]; 3];
        let mut stream = plan.seed.map(rolls::Rolls);
        let indoor = map_name_lower.ends_with(".blv");
        let radius = if indoor { 64 } else { 128 };
        for sp in spawn_points {
            // 0x455487 (BLV) and 0x469E98 (ODM) use different item markers.
            if (indoor && sp.spawn_type != 3) || (!indoor && sp.spawn_type == 0) {
                continue;
            }

            // Resolve monster type and variant class for this spawn point.
            let Some((mon_name, mapstats_display, slot, forced_variant)) = cfg.monster_for_index(sp.monster_index)
            else {
                continue;
            };

            // Unseeded legacy saves already key deaths and snapshots by slot.
            let legacy = sp.position[0]
                .unsigned_abs()
                .wrapping_mul(sp.position[1].unsigned_abs());
            let group_size = if forced_variant != 0 {
                1
            } else {
                let (min, max) = cfg.count_range_for_slot(slot);
                stream.as_mut().map_or_else(
                    || usize::from(min) + (legacy % (u32::from(max - min) + 1)) as usize,
                    |rng| rng.count(min, max),
                )
            };
            // 0x455B24 rejects the entire pack before drawing variants or angles.
            if !plan.legacy_slots && !pack_fits(plan.placed.saturating_add(entries.len()), group_size) {
                continue;
            }
            let mut next_angle = None;
            for g in 0..group_size {
                let variant = if forced_variant != 0 {
                    forced_variant
                } else {
                    let roll = stream.as_mut().map_or_else(
                        || (legacy.wrapping_add((g as u32).wrapping_mul(2654435761)) % 100) as u8,
                        rolls::Rolls::percent,
                    );
                    if stream.is_some() || !plan.legacy_slots {
                        cfg.spawn_variant(slot, roll)
                    } else {
                        cfg.variant_from_roll(slot, roll)
                    }
                };
                // Older saves rolled a tier but skipped the angle and actor
                // for unresolved earth sprites. Preserve later slots until refill.
                if plan.legacy_slots && mon_name.eq_ignore_ascii_case("ElemEarth") {
                    continue;
                }
                // 0x455B30 starts at the marker. 0x455CF6 writes this
                // member before 0x455D40 draws the NEXT position, even
                // for a singleton or the last member of the pack.
                let spawn_angle = stream.as_mut().and_then(|rng| {
                    let roll = rng.angle();
                    if plan.legacy_slots {
                        Some(roll)
                    } else {
                        next_angle.replace(roll)
                    }
                });
                let spawn_radius = match (stream.is_some(), spawn_angle) {
                    (false, _) => sp.radius,
                    (true, None) => 0,
                    (true, Some(_)) => radius,
                };
                let template = &mut templates[slot][usize::from(variant - 1)];
                if let Some(i) = *template {
                    entries.push(Monster {
                        spawn_position: sp.position,
                        spawn_radius,
                        spawn_angle,
                        spawn_floor: None,
                        group_index: g,
                        radius: if stream.is_some() { 256 } else { sp.radius.max(300) },
                        ..entries[i].clone()
                    });
                    continue;
                }
                let Some((id, desc)) = game_data.monlist.indexed_by_name(mon_name, variant) else {
                    continue;
                };

                // MM6 0x455C79 joins DMONLIST to MONSTERS.TXT by row.
                // Some names differ between tables (DragonCaveA and DragonCave A).
                let Some(entry) = resolve_entry(id, game_data, assets) else {
                    continue;
                };
                let stats = game_data.monsters.by_monlist_id(id);
                let display_name = stats.map_or(mapstats_display, |s| s.display_name.as_str());
                *template = Some(entries.len());
                entries.push(Monster {
                    name: display_name.to_string(),
                    spawn_position: sp.position,
                    spawn_radius,
                    spawn_angle,
                    spawn_floor: None,
                    group_index: g,
                    standing_sprite: entry.standing_sprite,
                    walking_sprite: entry.walking_sprite,
                    attacking_sprite: entry.attacking_sprite,
                    dying_sprite: entry.dying_sprite,
                    palette_id: entry.palette_id,
                    variant,
                    height: desc.height,
                    move_speed: stats.map_or(desc.move_speed, |s| s.speed),
                    combat: entry.combat,
                    hostile: stats.is_some_and(|s| s.hostile_type != 0),
                    radius: if stream.is_some() { 256 } else { sp.radius.max(300) },
                    body_radius: desc.radius,
                    sound_ids: desc.sound_ids,
                    to_hit_radius: desc.to_hit_radius,
                    hp: entry.max_hp.unwrap_or(1),
                    can_fly: entry.can_fly,
                    ai_type: entry.ai_type,
                    aggro_range: entry.aggro_range,
                    recovery_secs: entry.recovery_secs,
                });
            }
        }
        Ok(Monsters { entries })
    }

    /// Keep a generated monster at its original center when the BLV
    /// rejects the offset. This consumes no additional random draws.
    pub fn validate_indoor_positions(&mut self, mut floor: impl FnMut([i32; 3], [i32; 3]) -> Option<i32>) {
        for monster in &mut self.entries {
            if monster.spawn_angle.is_some() {
                monster.spawn_floor = floor(monster.spawn_position, monster.position());
                if monster.spawn_floor.is_none() {
                    monster.spawn_radius = 0;
                }
            }
        }
    }

    pub fn default_empty() -> Self {
        Monsters { entries: Vec::new() }
    }
    pub fn entries(&self) -> &[Monster] {
        &self.entries
    }
    pub fn iter(&self) -> impl Iterator<Item = &Monster> {
        self.entries.iter()
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Resolved sprite data for one monlist entry.
pub struct MonsterEntry {
    pub standing_sprite: String,
    pub walking_sprite: String,
    /// Sprite root for the attack1 animation (sprite_names[2], lowercased).
    pub attacking_sprite: String,
    /// Sprite root for the dying animation (sprite_names[5], lowercased).
    pub dying_sprite: String,
    pub palette_id: u16,
    /// Variant derived from internal_name suffix: 1=A, 2=B, 3=C.
    pub variant: u8,
    pub combat: crate::assets::monsters::combat::Combat,
    pub max_hp: Option<i16>,
    /// Full internal name from dmonlist.bin (e.g. "GoblinA").
    pub internal_name: String,
    pub is_peasant: bool,
    pub is_female: bool,
    /// Melee attack reach in MM6 world units (from dmonlist.bin).
    pub to_hit_radius: u16,
    pub sound_ids: [u16; 4],
    /// Whether this monster can fly (from monsters.txt can_fly column).
    pub can_fly: bool,
    /// AI behaviour type: "Normal", "Aggress", "Wimp", "Suicidal" (from monsters.txt ai_type column).
    pub ai_type: String,
    /// Aggro detection radius in MM6 world units (derived from hostile_type in monsters.txt).
    pub aggro_range: f32,
    /// Attack recovery in seconds (derived from recovery ticks in monsters.txt).
    pub recovery_secs: f32,
}

/// Derive A/B/C variant (1/2/3) from a dmonlist internal_name suffix.
/// "GoblinA" → 1, "GoblinB" → 2, "GoblinC" → 3, anything else → 1.
pub fn variant_from_internal_name(name: &str) -> u8 {
    match name.chars().last() {
        Some('A') | Some('a') => 1,
        Some('B') | Some('b') => 2,
        Some('C') | Some('c') => 3,
        _ => 1,
    }
}

/// Resolve a DSFT group name to a sprite file root and palette_id.
/// `dsft` must be pre-loaded by the caller — this function never allocates it.
pub fn resolve_sprite_group(
    group_name: &str,
    dsft: &crate::assets::dsft::DSFT,
    assets: &Assets,
) -> Option<(String, i16)> {
    if group_name.is_empty() {
        return None;
    }
    for frame in &dsft.frames {
        if let Some(gname) = frame.group_name()
            && gname.eq_ignore_ascii_case(group_name)
        {
            if let Some(sprite_name) = frame.sprite_name() {
                let without_digits = sprite_name.trim_end_matches(|c: char| c.is_ascii_digit());
                let root = if without_digits.len() > 1 {
                    let last = without_digits.as_bytes()[without_digits.len() - 1];
                    if (b'a'..=b'f').contains(&last) {
                        &without_digits[..without_digits.len() - 1]
                    } else {
                        without_digits
                    }
                } else {
                    without_digits
                };
                let test = format!("sprites/{}a0", root.to_lowercase());
                // Single-direction sets (e.g. Air Elemental) have frame A but no direction suffix.
                if assets.lod_contains("sprites", &format!("{}a", root.to_lowercase()))
                    || assets.get_bytes(&test).is_ok()
                {
                    return Some((root.to_lowercase(), frame.palette_id));
                }
                // A single directional frame has no animation letter (ertST0..4).
                if assets.lod_contains("sprites", &format!("{}0", sprite_name.to_ascii_lowercase())) {
                    return Some((sprite_name.to_ascii_lowercase(), frame.palette_id));
                }
                // Single-frame sprite: the DSFT sprite_name IS the file name with no
                // frame/direction suffix (e.g. "arc1diq"). Test it directly.
                if assets.lod_contains("sprites", &root.to_lowercase()) {
                    return Some((root.to_lowercase(), frame.palette_id));
                }
                // Numeric sequences such as the Hive reactor's ReaSta00 have
                // no letter + direction suffix. Preserve the exact DSFT key.
                if assets.lod_contains("sprites", &sprite_name.to_lowercase()) {
                    return Some((sprite_name.to_lowercase(), frame.palette_id));
                }
            }
            break;
        }
    }
    // Fallback: try the group name directly with progressively shorter prefixes
    let root = group_name.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut try_root = root;
    while try_root.len() >= 3 {
        let test = format!("sprites/{}a0", try_root.to_lowercase());
        if assets.get_bytes(&test).is_ok() {
            return Some((try_root.to_lowercase(), 0));
        }
        try_root = &try_root[..try_root.len() - 1];
    }
    None
}

/// Resolve sprite roots and metadata for a monlist entry by 0-based index.
/// Uses pre-loaded `GameData` — no per-call LOD reads.
pub fn resolve_entry(monlist_id: u8, game_data: &GameData, assets: &Assets) -> Option<MonsterEntry> {
    let desc = game_data.monlist.get(monlist_id as usize)?;
    let st_group = &desc.sprite_names[0];
    let wa_group = &desc.sprite_names[1];
    if st_group.is_empty() {
        return None;
    }
    let (standing_sprite, palette_id) = resolve_sprite_group(st_group, &game_data.dsft, assets)?;
    let walking_sprite = resolve_sprite_group(wa_group, &game_data.dsft, assets)
        .map(|(n, _)| n)
        .unwrap_or_else(|| standing_sprite.clone());
    // sprite_names[2] and [5] are DSFT group names, not sprite file roots.
    let at_group = &desc.sprite_names[2];
    let dy_group = &desc.sprite_names[5];
    let attacking_sprite = resolve_sprite_group(at_group, &game_data.dsft, assets)
        .map(|(n, _)| n)
        .unwrap_or_else(|| at_group.to_lowercase());
    let dying_sprite = resolve_sprite_group(dy_group, &game_data.dsft, assets)
        .map(|(n, _)| n)
        .unwrap_or_else(|| dy_group.to_lowercase());
    // Look up per-variant stats from monsters.txt for behavior parameters.
    let stats = game_data.monsters.by_monlist_id(monlist_id);
    let aggro_range = stats
        .map(|s: &crate::assets::monsters::MonsterStats| s.aggro_range())
        .unwrap_or(2560.0);
    let recovery_secs = stats
        .map(|s: &crate::assets::monsters::MonsterStats| s.recovery_secs())
        .unwrap_or(2.0);
    let can_fly = stats.map(|s| s.can_fly).unwrap_or(false);
    let ai_type = stats.map(|s| s.ai_type.clone()).unwrap_or_default();
    Some(MonsterEntry {
        combat: stats.map(|s| s.combat()).unwrap_or_default(),
        max_hp: stats.map(|s| s.hp),
        standing_sprite,
        walking_sprite,
        attacking_sprite,
        dying_sprite,
        palette_id: palette_id as u16,
        variant: variant_from_internal_name(&desc.internal_name),
        internal_name: desc.internal_name.clone(),
        is_peasant: game_data.monlist.is_peasant(monlist_id),
        is_female: game_data.monlist.is_female_peasant(monlist_id),
        to_hit_radius: desc.to_hit_radius,
        sound_ids: desc.sound_ids,
        can_fly,
        ai_type,
        aggro_range,
        recovery_secs,
    })
}

#[cfg(test)]
#[path = "monster_tests.rs"] // relative to provider/
mod tests;

/// A camp encounter is rolled once, then replayed by stable member index.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Ambush {
    pub pool: u8,
    pub center: [i32; 3],
    pub seed: u32,
}
impl Ambush {
    pub fn resolve(&self, map: &str, assets: &Assets) -> Result<crate::assets::Actors, Box<dyn Error>> {
        let point = SpawnPointRef {
            position: self.center,
            radius: 32,
            spawn_type: 3,
            monster_index: u16::from(self.pool),
        };
        let group = Monsters::from_spawn_points(&[point], map, assets.data(), assets, Some(self.seed))?;
        Ok(crate::assets::Actors::from_monsters(&group))
    }
}

/// Inputs retained for replaying an EVT-created group when the party returns.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Summon {
    pub pool: u8,
    pub tier: u8,
    pub count: u8,
    pub position: [i32; 3],
}

impl Summon {
    pub fn resolve(&self, map: &str, assets: &Assets) -> Result<crate::assets::Actors, Box<dyn Error>> {
        if !(1..=3).contains(&self.pool) || !(1..=3).contains(&self.tier) {
            return Err("invalid scripted monster pool or tier".into());
        }
        // MM6.exe 0x43EA10..0x43EA75 constructs a forced MapStats spawn.
        let point = SpawnPointRef {
            position: self.position,
            radius: 32,
            spawn_type: 3,
            monster_index: u16::from(self.pool) + 3 * u16::from(self.tier),
        };
        let mut group = Monsters::from_spawn_points(&[point], map, assets.data(), assets, None)?;
        let template = group.entries.first().ok_or("unresolved scripted monster")?.clone();
        group.entries.resize(usize::from(self.count), template);
        for (index, monster) in group.entries.iter_mut().enumerate() {
            monster.group_index = index;
        }
        Ok(crate::assets::Actors::from_monsters(&group))
    }
}

#[test]
fn original_campaign_summons_resolve() {
    let Some(assets) = crate::test_lod() else { return };
    let mut total = 0;
    for file in assets.files_in("games").unwrap() {
        let name = file.to_lowercase();
        let Some((stem, "odm" | "blv")) = name.rsplit_once('.') else {
            continue;
        };
        let evt = crate::EvtFile::parse(&assets, stem).unwrap();
        for step in evt.events.values().flatten() {
            if let crate::evt::GameEvent::SummonMonsters {
                pool,
                tier,
                count,
                x,
                y,
                z,
            } = step.event
            {
                let group = Summon {
                    pool,
                    tier,
                    count,
                    position: [x, y, z],
                }
                .resolve(&name, &assets)
                .unwrap_or_else(|e| panic!("{name} pool {pool} tier {tier}: {e}"));
                if name == "cd1.blv" && pool == 3 && tier == 3 {
                    assert_eq!(group.get_actors()[0].standing_sprite, "aie1fl");
                }
                assert_eq!(group.get_actors().len(), usize::from(count));
                assert!(
                    group
                        .get_actors()
                        .iter()
                        .all(|actor| actor.position[2] == z && !actor.standing_sprite.is_empty())
                );
                total += 1;
            }
        }
    }
    assert_eq!(total, 272);
}
