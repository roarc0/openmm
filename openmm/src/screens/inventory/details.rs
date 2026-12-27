//! Text bindings shared by the four character tabs.
use crate::{
    assets::GameAssets,
    game::{player::party::Party, save::ActiveSave},
    screens::{
        PropertyRegistry, PropertySource,
        runtime::{RuntimeText, ScreenLayers},
    },
};
use bevy::prelude::*;
use openmm_data::assets::global_text::{GlobalText, Label};

#[derive(Default)]
struct Stat {
    label: String,
    value: String,
}

struct SkillRow {
    name: String,
    rank: String,
    group: usize,
    line: usize,
}

#[derive(Default)]
struct Skills {
    groups: [String; 4],
    level: String,
    empty: String,
    counts: [usize; 4],
    rows: Vec<SkillRow>,
}

impl Skills {
    fn new(text: &GlobalText, skills: &[u8]) -> Self {
        let local = |key| text.get(key).unwrap_or_default().to_owned();
        let mut sheet = Self {
            groups: [Label::Weapons, Label::Armor, Label::Magic, Label::Misc].map(local),
            level: local(Label::Level),
            empty: local(Label::NoneKnown),
            ..default()
        };
        // Keep the learned row index shared by hover, inspection and purchases.
        for (slot, rank, name) in text.learned_skills(skills) {
            let group = match slot {
                0..=7 => 0,
                8..=11 => 1,
                12..=20 => 2,
                _ => 3,
            };
            sheet.rows.push(SkillRow {
                name: name.into(),
                rank: text.skill_rank(rank),
                group,
                line: sheet.counts[group],
            });
            sheet.counts[group] += 1;
        }
        sheet
    }

    fn spacing(&self, group: usize) -> f32 {
        // Keep even a full list inside the frame above the tab buttons.
        let column = group % 2;
        let rows = self.counts[column].max(1) + self.counts[column + 2].max(1);
        14_f32.min((221. / rows as f32).floor())
    }

    fn header_y(&self, group: usize) -> f32 {
        if group < 2 {
            46.
        } else {
            74. + self.spacing(group) * self.counts[group - 2].max(1) as f32
        }
    }

    fn position(&self, text: &mut RuntimeText) {
        let Some((kind, index)) = text.source.strip_prefix("sheet.").and_then(|s| s.split_once('_')) else {
            return;
        };
        let Ok(i) = index.parse::<usize>() else { return };
        let (group, offset) = match kind {
            "group" | "level" => (i, 0.),
            "empty" => (i, 14.),
            "rank" | "skill" => {
                let Some(row) = self.rows.get(i) else { return };
                (row.group, self.spacing(row.group) * (row.line + 1) as f32)
            }
            _ => return,
        };
        let x = if group % 2 == 0 { 23. } else { 247. };
        text.bounds.0 = x + if kind == "rank" || kind == "level" { 134. } else { 0. };
        text.bounds.1 = self.header_y(group) + offset;
    }
}

#[derive(Default)]
struct Lines {
    title: String,
    points: String,
    tab: &'static str,
    stats: Vec<Stat>,
    skills: Skills,
    awards: Vec<String>,
    offset: usize,
}
impl PropertySource for Lines {
    fn source_name(&self) -> &str {
        "sheet"
    }
    fn resolve(&self, key: &str) -> Option<String> {
        if key == "title" {
            return Some(self.title.clone());
        }
        if key == "points" {
            return Some(self.points.clone());
        }
        if let Some(tab) = key.strip_prefix("tab_") {
            return Some(if tab == self.tab { "2" } else { "1" }.into());
        }
        let (section, index) = key.split_once('_')?;
        let i = index.parse::<usize>().ok()?;
        let line = match section {
            "skill" => self.skills.rows.get(i).map(|row| &row.name),
            "rank" => self.skills.rows.get(i).map(|row| &row.rank),
            "group" => self.skills.groups.get(i),
            "level" => Some(&self.skills.level),
            "empty" => (self.skills.counts.get(i) == Some(&0)).then_some(&self.skills.empty),
            "stat" => self.stats.get(i).map(|s| &s.label),
            "value" => self.stats.get(i).map(|s| &s.value),
            "award" => self.awards.get(self.offset.checked_add(i)?),
            _ => return None,
        };
        Some(line.cloned().unwrap_or_default())
    }
}
pub(crate) fn update(
    layers: Res<ScreenLayers>,
    save: Res<ActiveSave>,
    clock: Res<crate::game::state::GameTime>,
    party: Res<Party>,
    assets: Res<GameAssets>,
    mut registry: ResMut<PropertyRegistry>,
    mut scroll: Local<(usize, usize)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut texts: Query<&mut RuntimeText>,
) {
    if layers.input_screen("chdetails").is_none() {
        scroll.1 = 0;
        return;
    }
    let awards = layers.input_screen("chdetails_awards").is_some();
    let delta = if awards {
        (keys.just_pressed(KeyCode::ArrowDown) as isize) - (keys.just_pressed(KeyCode::ArrowUp) as isize)
    } else {
        0
    };
    if delta == 0 && !layers.is_changed() && !party.is_changed() && !save.is_changed() {
        return;
    }
    use openmm_data::save::buffs::PartyBuff;
    let now = clock.total_minutes();
    let m = &party.members[party.active];
    let c = &save.party.characters[party.active];
    let data = assets.data();
    let label = |id| data.text.get(id).unwrap_or_default();
    use Label::*;
    let skills = layers.input_screen("chdetails_skills").is_some();
    let name = data.text.npc_title(&m.name, m.class.name());
    let mut lines = Lines {
        title: if skills {
            format!("{} {}", label(SkillsFor), m.name)
        } else if awards {
            format!("{} {name}", label(AwardsFor))
        } else {
            name
        },
        tab: if skills {
            "skills"
        } else if awards {
            "awards"
        } else if layers.input_screen("chdetails_inventory").is_some() {
            "inventory"
        } else {
            "stats"
        },
        points: format!("{}: {}", label(SkillPoints), m.skill_points),
        ..default()
    };
    if skills {
        lines.skills = Skills::new(&data.text, &m.skills);
        for mut text in &mut texts {
            lines.skills.position(&mut text);
        }
    }
    if lines.tab == "stats" {
        let mut stat = |key, value| {
            lines.stats.push(Stat {
                label: label(key).to_owned(),
                value,
            })
        };
        let current = party.current_attributes(&save, party.active, now);
        let gear = c.gear_bonuses();
        for (i, key) in [Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck]
            .into_iter()
            .enumerate()
        {
            stat(key, format!("{} / {}", current[i], m.base_attrs[i]));
        }
        stat(HitPoints, format!("{} / {}", m.hp, m.max_hp));
        stat(SpellPoints, format!("{} / {}", m.sp, m.max_sp));
        let level = i32::from(m.level) + i32::from(c.level_bonus()) + i32::from(gear.level);
        stat(Level, format!("{level} / {}", m.level));
        stat(Experience, m.experience.to_string());
        stat(SkillPoints, m.skill_points.to_string());
        let spell = data
            .spells_table
            .as_ref()
            .and_then(|db| db.get(c.ready_spell() as u16))
            .map_or(label(NoneKnown), |s| s.name.as_str());
        stat(QuickSpell, spell.into());
        for (i, key) in [Fire, Electricity, Cold, Poison, Magic].into_iter().enumerate() {
            let base = i32::from(m.resistances[i]);
            let current = base
                + i32::from(m.resistance_bonuses[i])
                + i32::from(gear.resistances[i])
                + i32::from(
                    save.party
                        .buff(PartyBuff::PROTECTIONS[i], now)
                        .map_or(0, |buff| buff.power),
                );
            stat(key, format!("{current} / {base}"));
        }
        stat(Condition, data.text.condition(m.conditions).into());
        let year = clock.calendar_date().0 as i32;
        let age = year.saturating_sub(c.birth_year);
        let actual = c
            .evt_bonus(openmm_data::enums::EvtVariable::AGE_BONUS, year)
            .unwrap_or(age);
        stat(Age, format!("{actual} / {age}"));
        if let (Some(items), Some(growth)) = (&data.items_table, &data.growth) {
            let combat = c.empowered(now);
            stat(
                ArmorClass,
                format!(
                    "{} / {}",
                    combat.armor_class(items, growth),
                    c.armor_class(items, growth)
                ),
            );
            for (key, ranged) in [(Attack, false), (Shoot, true)] {
                stat(key, format!("{:+}", combat.attack_bonus(items, growth, ranged)));
                stat(
                    Damage,
                    match combat.damage_range(items, growth, ranged) {
                        None => "N/A".into(),
                        Some((lo, hi)) if lo == hi => lo.to_string(),
                        Some((lo, hi)) => format!("{lo} - {hi}"),
                    },
                );
            }
        }
        for i in [12, 18] {
            let row = &mut lines.stats[i];
            row.label = format!("{}: {}", row.label, row.value);
        }
    }
    if awards && let Some(table) = &data.awards_table {
        lines.awards = table
            .awards
            .iter()
            .filter(|a| c.has_award(a.id) && !a.text.is_empty())
            .map(|a| save.party.award_text(a))
            .collect();
    }
    if scroll.0 != party.active || !awards {
        *scroll = (party.active, 0)
    }
    const ROWS: usize = 15;
    scroll.1 = scroll
        .1
        .saturating_add_signed(delta)
        .min(lines.awards.len().saturating_sub(ROWS));
    lines.offset = scroll.1;
    registry.register(Box::new(lines));
}

#[test]
#[ignore = "requires installed MM6 skill labels"]
fn character_sheet_groups_follow_learned_order_and_fit_the_frame() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let text = &assets.data().text;
    let mut ranks = [0; 31];
    for slot in [1, 8, 10, 16] {
        ranks[slot] = 1;
    }
    let skills = Skills::new(text, &ranks);
    assert_eq!(skills.counts, [1, 2, 1, 0]);
    assert_eq!((skills.header_y(2), skills.header_y(3)), (88., 102.));
    let lines = Lines {
        skills,
        tab: "skills",
        ..default()
    };
    assert_eq!(lines.resolve("tab_skills").as_deref(), Some("2"));
    assert_eq!(lines.resolve("tab_stats").as_deref(), Some("1"));
    assert_eq!(lines.resolve("empty_3").as_deref(), Some("None"));
    assert_eq!(lines.resolve("skill_3").as_deref(), Some("Spirit Magic"));
    let full = Skills::new(text, &[1; 31]);
    for row in &full.rows {
        let bottom = full.header_y(row.group) + full.spacing(row.group) * (row.line + 1) as f32 + 17.;
        assert!(bottom <= 313., "{}", row.name);
    }
}
