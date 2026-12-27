mod street;
use bevy::prelude::*;

use crate::mm6::assets::GameAssets;
use crate::mm6::game::events::{GENERATED_NPC_ID_BASE, MapEvents};
use crate::mm6::screens::PropertySource;

/// Resource holding an NPC portrait image to display at actual size.
#[derive(Resource)]
pub struct NpcPortrait {
    pub image: Handle<Image>,
}

/// Resource holding the NPC name and all profession data for display under the portrait.
#[derive(Resource, Default)]
pub struct NpcProfile {
    pub id: i32,
    pub(crate) street: Option<street::Street>,
    pub(crate) original_greeting: Option<String>,
    pub(crate) lines: Option<DialogueLines>,
    pub(crate) recruit: Option<openmm_data::save::party::hire::Hireling>,
    pub(crate) hire_label: Option<String>,
    pub(crate) more_label: Option<String>,
    pub(crate) recruiting: bool,
    pub(crate) follower: Option<usize>,
    pub(crate) return_mode: crate::mm6::game::ui::UiMode,
    pub(crate) offer: Option<u16>,
    pub(crate) invitation: Option<String>,
    pub topics: Vec<(u16, String)>,
    pub name: String,
    pub(crate) title: Option<String>,
    pub profession: Option<String>,
    /// Greeting line resolved from npcbtb based on the NPC's current greeting_id.
    pub greeting_text: Option<String>,
    /// Today's topic from proftext (e.g. "Magic Weapons").
    pub day_topic: Option<String>,
    /// Today's dialogue text from proftext.
    pub day_text: Option<String>,
    pub(crate) tells_news: bool,
    pub(crate) news: Option<(String, String)>,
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
    speaker: &crate::mm6::game::player::party::member::PartyMember,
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
    let portrait = NpcPortrait { image };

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
        // 0x419774 tests profession separately from the news flag at 0x4197e6.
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

    let mut profile = NpcProfile {
        lines: Some(DialogueLines {
            first_name: first_name.into(),
            hour,
            cost: prof_entry.map_or(0, |p| p.cost_per_week),
            greeting: greeting_text,
            topic: day_topic,
            advice: day_text,
            join: offer.map(|p| p.join_text.clone()),
            benefit: offer.map(|p| p.in_party_benefit.clone()),
            action: offer.map(|p| p.action_text.clone()),
        }),
        id: npc_id,
        tells_news,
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

        title: prof_entry.map(|p| game_assets.data().text.npc_title(display_name, &p.name)),
        profession: prof_entry.map(|p| p.name.clone()),
        cost_per_week: offer.map(|p| p.cost_per_week),
        personality: prof_entry.map(|p| p.personality.clone()).filter(|s| !s.is_empty()),
        ..default()
    };

    profile.select_speaker(&speaker.name, speaker.portrait.is_male());
    Some((portrait, profile))
}

impl PropertySource for NpcProfile {
    fn source_name(&self) -> &str {
        "npc"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        if self.refused() && (path.starts_with("topic_") || matches!(path, "day_topic" | "news_topic" | "invitation")) {
            return self.street.as_ref()?.choice(path);
        }
        if path == "news_topic" {
            return (self.offer.is_none() && !self.recruiting && self.follower.is_none())
                .then(|| self.news.as_ref().map(|n| n.0.clone()))
                .flatten();
        }
        if self.offer.is_some() && (path.starts_with("topic_") || matches!(path, "day_topic" | "invitation")) {
            return if path == "topic_0" {
                self.invitation.clone()
            } else {
                None
            };
        }
        if path == "invitation" {
            return self.hire_label.clone();
        }
        if self.follower.is_some() && path == "topic_0" {
            return self.action_text.clone();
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
            "name" => Some(self.name.clone()),
            "full_name" => Some(self.title.as_ref().unwrap_or(&self.name).clone()),
            "profession" => self.profession.clone(),
            "greeting" => self.greeting_text.clone(),
            "day_topic" if self.arena_choices() => self.topics.get(3).map(|(_, label)| label.clone()),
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
    pub(crate) fn arena_choices(&self) -> bool {
        self.topics.iter().map(|(id, _)| *id).eq(578..=581)
    }

    pub(crate) fn native_topic(&self, id: u16) -> bool {
        matches!(id, 41 | 45 | 399 | 400) || self.arena_choices()
    }

    pub fn refresh_topics(
        &mut self,
        events: &MapEvents,
        assets: &GameAssets,
        vars: &crate::mm6::game::state::state::GameVariables,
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
                && (self.native_topic(id)
                    || global.events.contains_key(&id)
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

#[derive(Default)]
pub(crate) struct DialogueLines {
    first_name: String,
    hour: u32,
    cost: u32,
    greeting: Option<String>,
    topic: Option<String>,
    advice: Option<String>,
    join: Option<String>,
    benefit: Option<String>,
    action: Option<String>,
}

impl NpcProfile {
    /// Expand original templates again, never the substituted player name or an EVT reply.
    pub(crate) fn select_speaker(&mut self, player: &str, male: bool) {
        let Some(lines) = &self.lines else { return };
        let ctx = super::npc_text::SubstitutionContext {
            npc_name: &lines.first_name,
            hour: lines.hour,
            player,
            male,
            profession: self.profession.as_deref().unwrap_or_default(),
            cost: lines.cost,
        };
        let expand = |line: &Option<String>| {
            line.as_deref()
                .filter(|s| !s.is_empty())
                .map(|s| super::npc_text::substitute_npc_text(s, &ctx))
        };
        let greeting = expand(&lines.greeting);
        let advice = expand(&lines.advice);
        let join = expand(&lines.join);
        let benefit = expand(&lines.benefit);
        if self.greeting_text == self.original_greeting {
            self.greeting_text = greeting.clone();
        } else if self.greeting_text.is_some() {
            if self.greeting_text == self.day_text {
                self.greeting_text = advice.clone();
            } else if self.greeting_text == self.join_text {
                self.greeting_text = join.clone();
            } else if self.greeting_text == self.in_party_benefit {
                self.greeting_text = benefit.clone();
            }
        }
        self.original_greeting = greeting;
        self.day_topic = expand(&lines.topic);
        self.day_text = advice;
        self.join_text = join;
        self.in_party_benefit = benefit;
        self.action_text = expand(&lines.action);
    }
}

#[test]
fn npc_dialogue_rebinds_advice_and_preserves_script_replies() {
    let mut npc = NpcProfile {
        lines: Some(DialogueLines {
            greeting: Some("Hello %02".into()),
            advice: Some("Good day, %06".into()),
            ..default()
        }),
        news: Some(("Rumor".into(), "News".into())),
        ..default()
    };
    npc.select_speaker("%06", true);
    assert_eq!(npc.greeting_text.as_deref(), Some("Hello %06"));
    npc.greeting_text = npc.day_text.clone();
    npc.select_speaker("B", false);
    assert_eq!(npc.greeting_text.as_deref(), Some("Good day, madam"));
    npc.greeting_text = Some("EVT".into());
    npc.select_speaker("C", true);
    assert_eq!(npc.greeting_text.as_deref(), Some("EVT"));
    assert_eq!(npc.resolve("news_topic").as_deref(), Some("Rumor"));
    npc.offer = Some(381);
    assert!(npc.resolve("news_topic").is_none());
}
