//! Street residents have map-local identities. Story NPCs keep their EVT topics.
use super::{GameAssets, NpcProfile};
use crate::mm6::game::{events::reactions::Cue, player::party::Party, save::ActiveSave, state::WorldState};
use openmm_data::{
    GeneratedNpc,
    assets::global_text::Label,
    save::party::diplomacy::{Approach, Mood},
    skills::Skill,
};

pub(crate) struct Street {
    resident: i32,
    female: bool,
    column: usize,
    row: usize,
    blocked: bool,
    choices: [Option<String>; 3],
}

impl NpcProfile {
    pub(crate) fn refused(&self) -> bool {
        self.street.as_ref().is_some_and(|s| s.blocked)
    }

    pub(crate) fn meet(
        &mut self,
        npc: &GeneratedNpc,
        assets: &GameAssets,
        save: &ActiveSave,
        world: &mut WorldState,
        party: &Party,
    ) {
        let Some(table) = assets.npcbtb() else { return };
        let personality = self.personality.as_deref().unwrap_or_default().to_ascii_lowercase();
        let column = table
            .npc_types
            .iter()
            .position(|t| t.name.to_ascii_lowercase().contains(&personality))
            .unwrap_or(0);
        let mood = world.game_vars.street_moods.entry(self.id).or_default();
        let reputation = save.party.effective_reputation(&save.npcs, world.game_vars.reputation);
        let (row, talks) = mood.greeting(party.fame(), reputation, npc.reputation);
        if *mood == Mood::New && party.fame() > 0 {
            *mood = Mood::Met;
        }
        self.street = Some(Street {
            resident: npc.reputation,
            female: npc.female,
            column,
            row,
            blocked: !talks,
            choices: Default::default(),
        });
        self.street_reply(assets, save, world, party);
    }

    pub(crate) fn street_reply(&mut self, assets: &GameAssets, save: &ActiveSave, world: &WorldState, party: &Party) {
        let Some(s) = &mut self.street else { return };
        let Some(kind) = assets.npcbtb().and_then(|t| t.npc_types.get(s.column)) else {
            return;
        };
        let speaker = &party.members[party.active];
        let score = save
            .party
            .diplomacy(speaker.skills[Skill::Diplomacy as usize], &save.npcs);
        let price = save.party.bribe_price(score);
        let text = &assets.data().text;
        if s.blocked && s.row != 6 {
            let label = |id| text.get(id).unwrap_or_default();
            s.choices = [
                Some(label(Label::Beg).to_owned()),
                Some(label(Label::Threat).to_owned()),
                Some(format!("{} {} {}", label(Label::Bribe), price, label(Label::Gold))),
            ];
        }
        let Some(line) = kind.messages.get(s.row - 1) else {
            return;
        };
        let male = speaker.portrait.is_male();
        let hour = self.lines.as_ref().map_or(9, |lines| lines.hour);
        let word = |row| text.street_word(row);
        let mut parts = line.split('%');
        let mut out = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let Some((token, tail)) = part.split_at_checked(2) else {
                out.push('%');
                out.push_str(part);
                continue;
            };
            let value = match token {
                "01" => &self.name,
                "02" => &speaker.name,
                "13" => assets
                    .data()
                    .name_pool
                    .as_ref()
                    .and_then(|pool| {
                        let names = if male { &pool.male } else { &pool.female };
                        let initial = speaker.name.chars().next()?;
                        names
                            .iter()
                            .find(|name| name.starts_with(initial) && **name != speaker.name)
                    })
                    .unwrap_or(&speaker.name),
                "03" | "09" => word(if s.female { 384 } else { 383 }),
                "04" => &price.to_string(),
                "05" => word(match hour {
                    5..=10 => 395,
                    11..=19 => 396,
                    _ => 397,
                }),
                "06" => word(if male { 385 } else { 387 }),
                "07" => word(if male { 386 } else { 389 }),
                "08" => assets
                    .data()
                    .awards_table
                    .as_ref()
                    .and_then(|table| {
                        table
                            .awards
                            .iter()
                            .find(|a| {
                                save.party.characters[party.active].has_award(a.id)
                                    && !a.text.is_empty()
                                    && !a.text.contains('%')
                            })
                            .map(|a| a.text.as_str())
                    })
                    .or_else(|| assets.npctext()?.get(56).map(|t| t.text.as_str()))
                    .unwrap_or_default(),
                "10" => word(if male { 388 } else { 389 }),
                "11" => text.reputation(save.party.effective_reputation(&save.npcs, world.game_vars.reputation)),
                "12" => text.reputation(s.resident),
                "14" | "16" => word(if s.female { 391 } else { 390 }),
                "15" => word(393),
                "17" => &(self.cost_per_week.unwrap_or_default() / 100).to_string(),
                _ => {
                    out.push('%');
                    out.push_str(part);
                    continue;
                }
            };
            out.push_str(value);
            out.push_str(tail);
        }
        self.greeting_text = Some(out);
    }

    pub(crate) fn persuade(
        &mut self,
        index: usize,
        assets: &GameAssets,
        save: &mut ActiveSave,
        world: &mut WorldState,
        party: &Party,
    ) -> Option<Cue> {
        let s = self.street.as_mut()?;
        if !s.blocked || !party.capable(party.active) || !s.choices.get(index).is_some_and(Option::is_some) {
            return None;
        }
        let kind = assets.npcbtb()?.npc_types.get(s.column)?;
        // VI 0x4A3E19–0x4A41F1. Only a new attempt gets a reply.
        let (way, row, allowed, accepted, refused) = [
            (Approach::Beg, 19, kind.can_beg, Cue::Begged, Cue::BegRefused),
            (
                Approach::Threat,
                23,
                kind.can_threat,
                Cue::Threatened,
                Cue::ThreatRefused,
            ),
            (Approach::Bribe, 21, kind.can_bribe, Cue::Bribed, Cue::BribeRefused),
        ][index];
        let repeated = way == Approach::Beg && world.game_vars.street_moods.get(&self.id) == Some(&Mood::Begged);
        if repeated || !allowed {
            s.row = if repeated { 3 } else { row + 1 };
            self.street_reply(assets, save, world, party);
            return (!repeated).then_some(refused);
        }
        let score = save.party.diplomacy(
            party.members[party.active].skills[Skill::Diplomacy as usize],
            &save.npcs,
        );
        let vars = &mut world.game_vars;
        let Some(mood) = save.party.persuade(way, score, vars.gold, vars.reputation) else {
            return Some(Cue::InsufficientGold);
        };
        vars.gold = save.party.gold;
        vars.reputation = save.party.reputation;
        vars.street_moods.insert(self.id, mood);
        s.blocked = false;
        s.row = row;
        self.street_reply(assets, save, world, party);
        Some(accepted)
    }
}

impl Street {
    pub(super) fn choice(&self, path: &str) -> Option<String> {
        self.choices
            .get(path.strip_prefix("topic_")?.parse::<usize>().ok()?)?
            .clone()
    }
}

#[test]
#[ignore = "installed MM6 street dialogue and party"]
fn street_dialogue_requotes_bribes_and_remembers_threats() {
    use crate::mm6::screens::PropertySource;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let mut world = WorldState::default();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 10;
        m.conditions = 0;
        m.experience = 0;
        m.skills.fill(0);
    }
    let mut resident = GeneratedNpc::for_actor(assets.data(), "oute3", 0, false);
    resident.reputation = 200;
    let mut profile = NpcProfile {
        personality: Some("Peasant".into()),
        hire_label: Some("Join".into()),
        ..Default::default()
    };
    party.members[0].experience = 999;
    profile.meet(&resident, &assets, &save, &mut world, &party);
    assert!(profile.resolve("topic_2").is_none());
    assert_eq!(profile.persuade(2, &assets, &mut save, &mut world, &party), None);
    party.members[1].experience = 1;
    profile.meet(&resident, &assets, &save, &mut world, &party);
    assert!(profile.refused());
    assert!(profile.resolve("invitation").is_none());
    assert!(profile.resolve("topic_2").unwrap().contains("50"));
    party.active = 1;
    party.members[1].skills[Skill::Diplomacy as usize] = 0x44;
    profile.street_reply(&assets, &save, &world, &party);
    assert!(profile.resolve("topic_2").unwrap().contains("44"));
    world.game_vars.gold = 43;
    world.game_vars.street_moods.insert(profile.id, Mood::Begged);
    assert_eq!(profile.persuade(0, &assets, &mut save, &mut world, &party), None);
    assert!(profile.refused());
    assert_eq!(world.game_vars.reputation, 0);
    assert_eq!(
        profile.persuade(2, &assets, &mut save, &mut world, &party),
        Some(Cue::InsufficientGold)
    );
    assert!(profile.refused());
    assert_eq!(world.game_vars.gold, 43);
    world.game_vars.gold = 44;
    assert_eq!(
        profile.persuade(2, &assets, &mut save, &mut world, &party),
        Some(Cue::Bribed)
    );
    assert_eq!((world.game_vars.gold, world.game_vars.reputation), (0, -8));
    assert!(profile.resolve("invitation").is_some());
    profile.meet(&resident, &assets, &save, &mut world, &party);
    assert!(profile.refused());
    assert!(profile.resolve("topic_2").unwrap().contains("88"));
    assert_eq!(
        profile.persuade(1, &assets, &mut save, &mut world, &party),
        Some(Cue::Threatened)
    );
    assert_eq!(world.game_vars.reputation, -46);
    profile.meet(&resident, &assets, &save, &mut world, &party);
    assert!(!profile.refused());
    world.game_vars = ron::from_str(&ron::to_string(&world.game_vars).unwrap()).unwrap();
    profile.meet(&resident, &assets, &save, &mut world, &party);
    assert!(profile.refused(), "a reloaded map has fresh residents");
    assert!(profile.resolve("topic_2").unwrap().contains("88"));
}

#[test]
#[ignore = "uses installed VI resident personalities"]
fn street_reactions_follow_the_speakers_actual_outcome() {
    use crate::mm6::game::{
        events::{
            EventQueue, GENERATED_NPC_ID_BASE, MapEvents,
            reactions::{Kind, Reaction},
        },
        save::campaign_tests::{campaign, reload},
        sound::effects::{PlayUiSoundEvent, test_hud},
        ui::{UiState, npc_dialogue::hire},
    };
    use bevy::prelude::{Messages, Update};
    let mut app = campaign();
    app.insert_resource(test_hud())
        .add_message::<PlayUiSoundEvent>()
        .add_message::<hire::Command>()
        .add_systems(Update, hire::handle);
    let mut party = app.world_mut().resource_mut::<Party>();
    party.active = 2;
    party.members[2].skills.fill(0);
    party.members[2].experience = 1000;
    let id = GENERATED_NPC_ID_BASE;
    for (index, allowed, gold, expected) in [
        (0, true, 0, 53),
        (0, false, 0, 54),
        (1, true, 0, 55),
        (1, false, 0, 56),
        (2, false, 0, 58),
        (2, false, 1000, 58),
        (2, true, 0, 38),
        (2, true, 50, 57),
    ] {
        let w = app.world_mut();
        let assets = w.resource::<GameAssets>();
        let data = assets.data();
        let table = assets.npcbtb().unwrap();
        let mut resident = GeneratedNpc::for_actor(data, "oute3", 0, false);
        resident.reputation = 200;
        let job = data
            .prof_table
            .as_ref()
            .unwrap()
            .professions
            .iter()
            .find(|job| {
                job.id > 0
                    && !job.personality.is_empty()
                    && table
                        .get(&job.personality)
                        .is_some_and(|k| [k.can_beg, k.can_threat, k.can_bribe][index] == allowed)
            })
            .unwrap();
        resident.profession_id = job.id.into();
        w.resource_mut::<MapEvents>().generated_npcs.insert(id, resident);
        let mut world = w.resource_mut::<WorldState>();
        world.game_vars.gold = gold;
        world.game_vars.reputation = 0;
        world.game_vars.street_moods.clear();
        w.resource_mut::<UiState>().mode = crate::mm6::game::ui::UiMode::World;
        w.resource_mut::<EventQueue>()
            .push_single(openmm_data::evt::GameEvent::SpeakNPC { npc_id: id });
        app.update();
        let w = app.world_mut();
        let greeting = w.resource::<NpcProfile>().greeting_text.clone();
        w.resource_mut::<Messages<Reaction>>().clear();
        w.write_message(hire::Command::Persuade(index));
        if expected == 57 {
            w.write_message(hire::Command::Persuade(index));
        }
        app.update();
        let w = app.world_mut();
        let cues: Vec<_> = w
            .resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|m| m.sound_id)
            .collect();
        let vars = &w.resource::<WorldState>().game_vars;
        if expected == 57 {
            assert_eq!(cues, [200]);
            assert_eq!(vars.gold, 0);
            assert_eq!(w.resource::<ActiveSave>().party.bribe_price(0), 100);
        } else {
            assert!(cues.is_empty());
            assert_eq!(vars.gold, gold);
            assert_eq!(w.resource::<ActiveSave>().party.bribe_price(0), 50);
        }
        if expected == 38 {
            let message = w
                .resource::<GameAssets>()
                .data()
                .text
                .get(Label::Insufficient)
                .unwrap()
                .to_owned();
            let mut ui = w.resource_mut::<UiState>();
            ui.footer.tick(1.99);
            assert!(ui.footer.text() == message);
            ui.footer.tick(2.);
            assert_eq!(ui.footer.text(), "");
            assert!(w.resource::<NpcProfile>().greeting_text == greeting);
        }
        let actual = w
            .resource_mut::<Messages<Reaction>>()
            .drain()
            .map(|r| (r.member, r.kind))
            .collect::<Vec<_>>();
        assert!(
            matches!(actual.as_slice(), [(2, Kind::Animation(id))] if *id == expected),
            "expected {expected}, got {actual:?}"
        );
    }

    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.reputation), (0, -20));
    assert!(vars.street_moods.is_empty());
    assert_eq!(app.world().resource::<ActiveSave>().party.bribe_price(0), 100);
}
