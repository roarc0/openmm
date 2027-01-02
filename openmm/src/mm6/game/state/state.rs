use bevy::prelude::*;

use crate::mm6::game::map::outdoor::OdmName;
use crate::mm6::screens::PropertySource;
use openmm_data::utils::MapName;

/// Centralized live runtime state for the game world.
/// The single source of truth for player state and current map.
///
/// In-game time is owned by [`super::time::GameTime`], not here.
#[derive(Resource, Default)]
pub struct WorldState {
    pub player: PlayerRuntimeState,
    pub map: MapRuntimeState,
    pub debug: DebugRuntimeState,
    pub game_vars: GameVariables,
}

/// Game variables storage — quest flags, map locals, gold, food, etc.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct GameVariables {
    pub(crate) indoor_exploration:
        std::collections::BTreeMap<String, openmm_data::save::exploration::IndoorExploration>,
    pub(crate) exploration: std::collections::BTreeMap<String, openmm_data::save::exploration::Exploration>,
    pub(crate) last_visit: std::collections::HashMap<String, u64>,
    pub(crate) summons: std::collections::HashMap<String, Vec<openmm_data::assets::provider::monster::Summon>>,
    pub(crate) map_effects: std::collections::HashMap<String, crate::mm6::game::map::indoor::effects::Changes>,
    /// Inactive maps only. The current map keeps the original checkpoint field.
    pub(crate) visited_locals: std::collections::BTreeMap<String, MapLocals>,
    #[serde(with = "locals")]
    pub map_vars: [i32; 100],
    /// Global quest bits (set/cleared by event scripts).
    #[serde(skip)]
    pub quest_bits: std::collections::HashSet<i32>,
    /// Store 47's native refill field overlaps the first guild deadline.
    pub(crate) last_store_refill: u64,
    /// Party gold.
    #[serde(skip)]
    pub gold: i32,
    #[serde(skip)]
    pub bank_gold: i32,
    /// Party food rations.
    #[serde(skip)]
    pub food: i32,
    /// Party reputation (signed — negative is good, positive is bad in MM6).
    #[serde(skip)]
    pub reputation: i32,
    /// Auto-notes (journal entries).
    #[serde(skip)]
    pub autonotes: std::collections::HashSet<i32>,
    /// Whether the party is currently flying (EvtVariable 0xDE).
    #[serde(skip)]
    pub flying: bool,
    /// Number of hired NPCs in party (EvtVariable 0xD6).
    pub npcs_in_party: i32,
    /// Slot identities. Generated street IDs are local to the source map.
    pub hires: [Option<(String, i32)>; 2],
    /// Total circus prize accumulated (EvtVariable 0xE0).
    pub total_circus_prize: i32,
    /// NPC topic overrides: (npc_id, slot) → event_id (set by SetNPCTopic).
    #[serde(skip)]
    pub npc_topics: std::collections::HashMap<(i32, u8), i32>,
    /// Party item counts: item_id → count. Backing store for CheckItemsCount / RemoveItems.
    #[serde(skip)]
    pub items: std::collections::HashMap<i32, i32>,
    /// VI 0x46927E initializes mood when the map generates its residents.
    #[serde(skip)]
    pub street_moods: std::collections::HashMap<i32, openmm_data::save::party::diplomacy::Mood>,
    /// NPC greeting overrides: npc_id → greeting_id (set by SetNPCGreeting).
    pub npc_greetings: std::collections::HashMap<i32, i32>,
    /// NPC location overrides: npc_id → map_id (set by MoveNPC).
    #[serde(skip)]
    pub npc_locations: std::collections::HashMap<i32, i32>,
    /// NPC group news overrides: npc_group → news_id (set by SetNPCGroupNews).
    pub npc_group_news: std::collections::HashMap<i32, i32>,
    /// Chest flag bitmasks: chest_id → flags (set by ToggleChestFlag).
    pub chest_flags: std::collections::HashMap<i32, i32>,
    /// Decoration indices that have been stopped (set by StopAnimation).
    pub stopped_decorations: std::collections::HashSet<i32>,
    /// Actor group overrides: actor_id → group_id (set by SetActorGroup / ChangeGroup).
    pub actor_groups: std::collections::HashMap<i32, i32>,
    /// Actor ally-group overrides: group_id → ally_group_id (set by ChangeGroupAlly).
    pub actor_ally_groups: std::collections::HashMap<i32, i32>,
    pub(crate) decorations: std::collections::HashMap<
        String,
        std::collections::HashMap<usize, crate::mm6::game::events::scripting::decorations::Change>,
    >,
    /// Actor flag overrides: ddm_id → bitflags (set by ToggleActorFlag). Mirrors ActorAttributes bits.
    pub actor_flags: std::collections::HashMap<i32, u32>,
    /// Kill counts by faction group: group_id → killed count (incremented when actor HP → 0).
    pub killed_groups: std::collections::HashMap<i32, u32>,
    /// Dead actor DDM IDs per map: map_name_string → set of ddm_id.
    /// Map-local EVT light overrides by original BLV slot.
    pub indoor_lights: std::collections::HashMap<String, std::collections::HashMap<usize, bool>>,
    /// Actors in this set are excluded from spawn on map (re)load.
    pub dead_actor_ids: std::collections::HashMap<String, std::collections::HashSet<i32>>,
}

pub struct PlayerRuntimeState {
    pub position: Vec3,
    pub yaw: f32,
    pub fly_mode: bool,
    pub is_running: bool,
}

impl Default for PlayerRuntimeState {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            yaw: 0.0,
            fly_mode: false,
            is_running: true,
        }
    }
}

#[derive(Clone)]
pub struct MapRuntimeState {
    pub display_name: Option<String>,
    pub name: MapName,
    pub map_x: char,
    pub map_y: char,
}

pub struct DebugRuntimeState {
    pub show_events: bool,
    /// Event/collider/decoration wireframes — expensive gizmo draws, off by default.
    pub show_wireframes: bool,
}

impl Default for DebugRuntimeState {
    fn default() -> Self {
        Self {
            show_events: true,
            show_wireframes: false,
        }
    }
}

impl Default for MapRuntimeState {
    fn default() -> Self {
        Self {
            name: MapName::Outdoor(OdmName::default()),
            display_name: None,
            map_x: 'e',
            map_y: '3',
        }
    }
}

impl Default for GameVariables {
    fn default() -> Self {
        Self {
            visited_locals: Default::default(),
            indoor_exploration: Default::default(),
            exploration: Default::default(),
            map_vars: [0; 100],
            quest_bits: std::collections::HashSet::new(),
            bank_gold: 0,
            last_store_refill: 0,
            gold: 200, // Starting gold in MM6
            food: 7,
            reputation: 0,
            autonotes: std::collections::HashSet::new(),
            flying: false,
            npcs_in_party: 0,
            hires: Default::default(),
            total_circus_prize: 0,
            npc_topics: std::collections::HashMap::new(),
            items: std::collections::HashMap::new(),
            street_moods: Default::default(),
            npc_greetings: std::collections::HashMap::new(),
            npc_locations: std::collections::HashMap::new(),
            npc_group_news: std::collections::HashMap::new(),
            chest_flags: std::collections::HashMap::new(),
            stopped_decorations: std::collections::HashSet::new(),
            actor_groups: std::collections::HashMap::new(),
            actor_ally_groups: std::collections::HashMap::new(),
            decorations: std::collections::HashMap::new(),
            map_effects: Default::default(),
            last_visit: Default::default(),
            summons: Default::default(),
            actor_flags: std::collections::HashMap::new(),
            killed_groups: std::collections::HashMap::new(),
            indoor_lights: Default::default(),
            dead_actor_ids: std::collections::HashMap::new(),
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct MapLocals(#[serde(with = "locals")] [i32; 100]);

impl GameVariables {
    pub(crate) fn cross_map(&mut self, source: &MapName, destination: &MapName) {
        if source == destination {
            return;
        }
        self.flying = false;
        self.street_moods.clear();
        self.visited_locals.insert(source.filename(), MapLocals(self.map_vars));
        self.map_vars = self
            .visited_locals
            .remove(&destination.filename())
            .map_or([0; 100], |row| row.0);
    }

    pub fn set_qbit(&mut self, bit: i32) {
        if self.quest_bits.insert(bit) {
            info!("[QBit {:4}] set", bit);
        }
    }

    pub fn clear_qbit(&mut self, bit: i32) {
        if self.quest_bits.remove(&bit) {
            info!("[QBit {:4}] cleared", bit);
        }
    }

    /// Fixed NPCs can be both a quest follower and an occupied paid slot.
    /// Generated followers have no NPCData row.
    pub(crate) fn sync_followers(&mut self, save: &crate::mm6::game::save::ActiveSave) {
        let mut count = save.npcs.iter().filter(|row| row.hired).count();
        for (i, key) in self.hires.iter().enumerate() {
            if save.party.hireling(i).is_some()
                && !key
                    .as_ref()
                    .is_some_and(|(_, id)| save.npcs.iter().any(|row| row.id == *id && row.hired))
            {
                count += 1;
            }
        }
        self.npcs_in_party = count as i32;
    }

    pub fn has_qbit(&self, bit: i32) -> bool {
        self.quest_bits.contains(&bit)
    }

    pub fn add_autonote(&mut self, note: i32) {
        if self.autonotes.insert(note) {
            info!("[Note {:4}] added", note);
        }
    }

    pub fn remove_autonote(&mut self, note: i32) {
        if self.autonotes.remove(&note) {
            info!("[Note {:4}] removed", note);
        }
    }

    pub fn has_autonote(&self, note: i32) -> bool {
        self.autonotes.contains(&note)
    }

    /// MM6.exe 0x421750, 0x421835 and 0x421932 flag both proofs on
    /// corpse search. 0x420825 and 0x45BD37 do the same for world pickups.
    /// G62 and G16 clear the bits on delivery. Merely loading or moving a
    /// previously acquired item must not reissue the quest flag.
    pub(crate) fn mark_quest_pickup(&mut self, item_id: u16) {
        match item_id {
            506 => self.set_qbit(184),
            455 => self.set_qbit(185),
            _ => {}
        }
    }

    pub fn give_item(&mut self, item_id: i32, count: i32) {
        let entry = self.items.entry(item_id).or_insert(0);
        *entry += count;
        info!("[Item {:4}] count now {}", item_id, *entry);
    }

    pub fn remove_item(&mut self, item_id: i32, count: i32) {
        let entry = self.items.entry(item_id).or_insert(0);
        *entry = (*entry - count).max(0);
        info!("[Item {:4}] count now {}", item_id, *entry);
    }

    pub fn item_count(&self, item_id: i32) -> i32 {
        self.items.get(&item_id).copied().unwrap_or(0)
    }
}

#[test]
fn street_mood_lasts_only_for_the_current_map_visit() {
    use openmm_data::save::party::diplomacy::Mood;
    let mut vars = GameVariables::default();
    let town = MapName::try_from("oute3.odm").unwrap();
    vars.street_moods.insert(5000, Mood::Bribed);
    vars.cross_map(&town, &town);
    assert_eq!(vars.street_moods.get(&5000), Some(&Mood::Bribed));
    vars.cross_map(&town, &MapName::try_from("d01.blv").unwrap());
    assert!(vars.street_moods.is_empty());
    let old: GameVariables = ron::from_str(r#"(street_moods:{("town",5000):Bribed},total_circus_prize:5)"#).unwrap();
    assert!(old.street_moods.is_empty());
    assert_eq!(old.total_circus_prize, 5);
}

pub struct WorldStatePlugin;

impl Plugin for WorldStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldState>();
    }
}

impl PropertySource for WorldState {
    fn source_name(&self) -> &str {
        "player"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "gold" => Some(self.game_vars.gold.to_string()),
            "food" => Some(self.game_vars.food.to_string()),
            "reputation" => Some(self.game_vars.reputation.to_string()),
            "flying" => Some(self.game_vars.flying.to_string()),
            "npcs_in_party" => Some(self.game_vars.npcs_in_party.to_string()),
            "circus_prize" => Some(self.game_vars.total_circus_prize.to_string()),
            "map_name" => self.map.display_name.clone().or_else(|| {
                Some(match &self.map.name {
                    MapName::Outdoor(odm) => odm.base_name(),
                    MapName::Indoor(name) => name.clone(),
                })
            }),
            "map_x" => Some(self.map.map_x.to_string()),
            "map_y" => Some(self.map.map_y.to_string()),
            "player_x" => Some((self.player.position.x as i32).to_string()),
            "player_y" => Some((self.player.position.y as i32).to_string()),
            "player_z" => Some((self.player.position.z as i32).to_string()),
            _ => None,
        }
    }
}

/// Serde's built-in array implementations stop at 32 entries.
mod locals {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub(super) fn serialize<S: Serializer>(values: &[i32; 100], serializer: S) -> Result<S::Ok, S::Error> {
        values.as_slice().serialize(serializer)
    }
    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<[i32; 100], D::Error> {
        Vec::<i32>::deserialize(deserializer)?
            .try_into()
            .map_err(|_| serde::de::Error::custom("expected 100 map variables"))
    }
}
