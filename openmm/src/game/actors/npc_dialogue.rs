use bevy::prelude::*;

use crate::assets::GameAssets;
use crate::game::events::{GENERATED_NPC_ID_BASE, MapEvents};
use crate::screens::PropertySource;

/// Resource holding an NPC portrait image to display at actual size.
#[derive(Resource)]
pub struct NpcPortrait {
    pub image: Handle<Image>,
    /// Natural pixel size of the portrait.
    pub size: Vec2,
}

/// Resource holding the NPC name and all profession data for display under the portrait.
#[derive(Resource, Default)]
pub struct NpcProfile {
    pub id: i32,
    pub(crate) recruit: Option<openmm_data::save::party::hire::Hireling>,
    pub(crate) hire_label: Option<String>,
    pub(crate) more_label: Option<String>,
    pub(crate) recruiting: bool,
    pub(crate) follower: Option<usize>,
    pub(crate) offer: Option<u16>,
    pub(crate) candidates: Vec<String>,
    pub(crate) invitation: Option<String>,
    pub topics: Vec<(u16, String)>,
    pub lines: Vec<String>,
    pub page: usize,
    pub name: String,
    pub profession: Option<String>,
    /// Greeting line resolved from npcbtb based on the NPC's current greeting_id.
    pub greeting_text: Option<String>,
    /// Today's topic from proftext (e.g. "Magic Weapons").
    pub day_topic: Option<String>,
    /// Today's dialogue text from proftext.
    pub day_text: Option<String>,
    pub join_text: Option<String>,
    pub in_party_benefit: Option<String>,
    pub cost_per_week: Option<u32>,
    pub personality: Option<String>,
    pub action_text: Option<String>,
}

/// Resolve and load all data needed to display an NPC dialogue.
///
/// Returns `(NpcPortrait, NpcProfile)` ready to insert as resources, or `None` for an unknown identity. Handles both generated street NPCs and quest NPCs.
///
/// `day_of_week`: 0 = Sunday … 6 = Saturday (proftext index).
/// `npc_greetings`: from `world_state.game_vars.npc_greetings`.
pub fn prepare_npc_dialogue(
    npc_id: i32,
    map_events: &Option<bevy::ecs::system::Res<'_, MapEvents>>,
    game_assets: &GameAssets,
    images: &mut Assets<Image>,
    day_of_week: u32,
    hour: u32,
    npc_greetings: &std::collections::HashMap<i32, i32>,
    speaker: &crate::game::player::party::member::PartyMember,
) -> Option<(NpcPortrait, NpcProfile)> {
    let events = map_events.as_ref()?;
    let (portrait_id, display_name, job, can_join, tells_news) = if npc_id >= GENERATED_NPC_ID_BASE {
        let npc = events.generated_npcs.get(&npc_id)?;
        (npc.portrait, &npc.name, npc.profession_id, true, true)
    } else {
        let npc = events.npc_table.as_ref()?.get(npc_id)?;
        (npc.portrait, &npc.name, npc.profession_id, npc.can_join, npc.tells_news)
    };
    let profession_id = u16::try_from(job).ok().filter(|&id| id > 0);
    let prof_entry = profession_id.and_then(|id| game_assets.data().prof_table.as_ref()?.get(id));
    let offer = prof_entry.filter(|_| can_join);

    // Keep dialogue usable with LOD-only installs, without substituting a stranger's face.
    let image = (portrait_id != 0)
        .then(|| game_assets.load_icon(&format!("NPC{portrait_id:03}"), images))
        .flatten()
        .unwrap_or_default();
    let size = images.get(&image).map_or(Vec2::ZERO, |img| img.size().as_vec2());
    let portrait = NpcPortrait { image, size };

    // Greeting text from npcbtb: look up greeting_id, match personality code to NPC type column.
    // Default to greeting 1 (generic peasant greeting) when no EVT override exists.
    let greeting_text = (|| -> Option<String> {
        let greeting_id = npc_greetings.get(&npc_id).copied().unwrap_or(1) as usize;
        if greeting_id == 0 {
            return None;
        }
        let personality = prof_entry.map(|p| p.personality.as_str()).unwrap_or("");
        let btb = game_assets.npcbtb()?;
        let npc_type_idx = if personality.is_empty() {
            0
        } else {
            btb.npc_types
                .iter()
                .position(|t| t.name.to_ascii_uppercase().contains(&personality.to_ascii_uppercase()))
                .unwrap_or(0)
        };
        let text = btb.message(npc_type_idx, greeting_id)?;
        if text.is_empty() { None } else { Some(text.to_string()) }
    })();

    // Day-of-week dialogue from proftext (0=Sunday … 6=Saturday).
    let (day_topic, day_text) = (|| -> Option<(String, String)> {
        if !tells_news {
            return None;
        }
        let pid = profession_id?;
        let day = game_assets.proftext()?.get(pid)?.day(day_of_week as usize)?;
        let topic = if day.topic.is_empty() {
            None
        } else {
            Some(day.topic.clone())
        }?;
        let text = if day.text.is_empty() {
            None
        } else {
            Some(day.text.clone())
        }?;
        Some((topic, text))
    })()
    .map_or((None, None), |(t, d)| (Some(t), Some(d)));

    // A generated name is already one complete entry, including names like Mary Jo.
    let first_name = if npc_id >= GENERATED_NPC_ID_BASE {
        display_name.as_str()
    } else {
        display_name.split_whitespace().next().unwrap_or_default()
    };

    let ctx = super::npc_text::SubstitutionContext {
        npc_name: first_name,
        hour,
        player: &speaker.name,
        male: speaker.portrait.is_male(),
        profession: prof_entry.map_or("", |p| &p.name),
        cost: prof_entry.map_or(0, |p| p.cost_per_week),
    };
    let expand = |text: &str| super::npc_text::substitute_npc_text(text, &ctx);
    let profile = NpcProfile {
        id: npc_id,
        name: display_name.clone(),
        recruit: offer.map(|p| openmm_data::save::party::hire::Hireling {
            name: display_name.clone(),
            portrait: portrait_id,
            profession: p.id,
        }),
        hire_label: offer
            .and_then(|_| {
                game_assets
                    .data()
                    .text
                    .get(openmm_data::assets::global_text::Label::Join)
            })
            .map(str::to_owned),

        profession: prof_entry.map(|p| p.name.clone()),
        greeting_text: greeting_text.as_deref().map(expand),
        day_topic: day_topic.as_deref().map(expand),
        day_text: day_text.as_deref().map(expand),
        join_text: offer.map(|p| expand(&p.join_text)).filter(|s| !s.is_empty()),
        in_party_benefit: offer.map(|p| expand(&p.in_party_benefit)).filter(|s| !s.is_empty()),
        cost_per_week: offer.map(|p| p.cost_per_week),
        personality: prof_entry.map(|p| p.personality.clone()).filter(|s| !s.is_empty()),
        action_text: offer.map(|p| expand(&p.action_text)).filter(|s| !s.is_empty()),
        ..default()
    };

    Some((portrait, profile))
}

impl PropertySource for NpcProfile {
    fn source_name(&self) -> &str {
        "npc"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        if self.offer.is_some() {
            if let Some(i) = path.strip_prefix("topic_").and_then(|i| i.parse::<usize>().ok()) {
                return self.candidates.get(i).cloned();
            }
            if path == "day_topic" {
                return self.candidates.get(3).cloned();
            }
            if path == "invitation" {
                return self.invitation.clone();
            }
        }
        if path == "invitation" {
            return self.hire_label.clone();
        }
        if self.recruiting {
            if path == "topic_0" {
                return self.more_label.clone();
            }
            if path.starts_with("topic_") || path == "day_topic" {
                return None;
            }
        }
        match path {
            key if key.starts_with("topic_") => self
                .topics
                .get(key.strip_prefix("topic_")?.parse::<usize>().ok()?)
                .map(|(_, label)| label.clone()),
            key if key.starts_with("line_") => self
                .lines
                .get(self.page * Self::ROWS + key.strip_prefix("line_")?.parse::<usize>().ok()?)
                .cloned(),
            "more" => (self.lines.len() > Self::ROWS)
                .then(|| format!("{} / {}", self.page + 1, self.lines.len().div_ceil(Self::ROWS))),
            "name" => Some(self.name.clone()),
            "full_name" => {
                if let Some(ref prof) = self.profession {
                    Some(format!("{} the {}", self.name, prof))
                } else {
                    Some(self.name.clone())
                }
            }
            "profession" => self.profession.clone(),
            "greeting" => self.greeting_text.clone(),
            "day_topic" => self.day_topic.clone(),
            "day_text" => self.day_text.clone(),
            "cost_per_week" => self.cost_per_week.map(|c| c.to_string()),
            "join_text" => self.join_text.clone(),
            "in_party_benefit" => self.in_party_benefit.clone(),
            "personality" => self.personality.clone(),
            "action_text" => self.action_text.clone(),
            _ => None,
        }
    }
}

impl NpcProfile {
    pub const ROWS: usize = 6;
    pub fn refresh_topics(
        &mut self,
        events: &MapEvents,
        assets: &GameAssets,
        vars: &crate::game::state::state::GameVariables,
    ) {
        self.topics.clear();
        let Some(npc) = events.npc_table.as_ref().and_then(|table| table.get(self.id)) else {
            return;
        };
        let Some(global) = events.global.as_ref() else {
            return;
        };
        for (slot, base) in npc.topic_ids().into_iter().enumerate() {
            let value = vars
                .npc_topics
                .get(&(self.id, slot as u8))
                .copied()
                .unwrap_or(base as i32);
            if let Ok(id) = u16::try_from(value)
                && id != 0
                && (global.events.contains_key(&id)
                    || assets
                        .data()
                        .houses
                        .as_ref()
                        .is_some_and(|db| db.services.offer(id).is_some()))
                && let Some(topic) = assets.npctopic().and_then(|labels| labels.get(id))
            {
                self.topics.push((id, topic.topic.clone()));
            }
        }
    }
}
