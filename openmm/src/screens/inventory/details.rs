//! Text bindings shared by the four character tabs.
use crate::{
    assets::GameAssets,
    game::{player::party::Party, save::ActiveSave},
    screens::{PropertyRegistry, PropertySource, runtime::ScreenLayers},
};
use bevy::prelude::*;
#[derive(Default)]
struct Lines {
    title: String,
    stats: Vec<String>,
    skills: Vec<String>,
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
        let (section, index) = key.split_once('_')?;
        let i = index.parse::<usize>().ok()?;
        let line = match section {
            "skill" => self.skills.get(i),
            "stat" => self.stats.get(i),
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
    use openmm_data::save::buffs::{PartyBuff, Personal};
    let now = clock.total_minutes();
    let m = &party.members[party.active];
    let c = &save.party.characters[party.active];
    let data = assets.data();
    let label = |id| data.text.get(id).unwrap_or_default();
    let mut lines = Lines {
        title: format!("{}     {}", m.name, m.class.name()),
        ..default()
    };
    use openmm_data::assets::global_text::Label::*;
    for (i, key) in [Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck]
        .into_iter()
        .enumerate()
    {
        lines.stats.push(format!(
            "{}    {} / {}",
            label(key),
            data.growth
                .as_ref()
                .map_or(i32::from(m.base_attrs[i]), |g| g.conditioned_base(
                    m.base_attrs[i],
                    i,
                    m.conditions
                ))
                + i32::from(m.attr_bonuses[i])
                + i32::from(c.personal(Personal::STATS[i], now).unwrap_or_default()),
            m.base_attrs[i]
        ));
    }
    for (key, value) in [
        (HitPoints, format!("{} / {}", m.hp, m.max_hp)),
        (SpellPoints, format!("{} / {}", m.sp, m.max_sp)),
        (Level, (i32::from(m.level) + i32::from(c.level_bonus())).to_string()),
        (Experience, m.experience.to_string()),
        (SkillPoints, m.skill_points.to_string()),
        (
            QuickSpell,
            data.spells_table
                .as_ref()
                .and_then(|db| db.get(c.ready_spell() as u16))
                .map(|s| s.name.clone())
                .unwrap_or_default(),
        ),
    ] {
        lines.stats.push(format!("{}    {value}", label(key)));
    }
    for (i, key) in [Fire, Electricity, Cold, Poison, Magic].into_iter().enumerate() {
        lines.stats.push(format!(
            "{}    {}",
            label(key),
            i32::from(m.resistances[i])
                + i32::from(m.resistance_bonuses[i])
                + i32::from(
                    save.party
                        .buff(PartyBuff::PROTECTIONS[i], now)
                        .map_or(0, |buff| buff.power)
                )
        ));
    }
    if layers.input_screen("chdetails_skills").is_some() {
        lines
            .title
            .push_str(&format!("     {}   {}", label(SkillPoints), m.skill_points));
    }
    for (_, rank, name) in data.text.learned_skills(&m.skills) {
        lines.skills.push(format!("{name}    {}", data.text.skill_rank(rank)));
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
