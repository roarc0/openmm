//! Quick reference columns in the same order as the MM6 routine at 41692e.
use super::{PropertyRegistry, PropertySource, runtime::ScreenLayers};
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::Party,
        save::ActiveSave,
        state::{GameTime, WorldState},
    },
};
use bevy::prelude::*;

#[test]
fn shipped_reference_has_all_four_columns_and_summary() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    for id in ["quickref", "reputation"] {
        let screen = super::loader::load_screen_in(&dir, id).unwrap();
        let texts = screen.elements.iter().filter_map(|e| e.as_text()).collect::<Vec<_>>();
        assert_eq!(texts.len(), 72);
        assert!(texts.iter().all(|t| t.source.starts_with("reference.")));
        assert!(
            texts
                .iter()
                .any(|t| t.source == "reference.4_12" && t.position == (373., 287.))
        );
    }
}

struct Reference {
    columns: [[String; 14]; 5],
    reputation: String,
    fame: String,
}

impl PropertySource for Reference {
    fn source_name(&self) -> &str {
        "reference"
    }
    fn resolve(&self, key: &str) -> Option<String> {
        match key {
            "reputation" => Some(self.reputation.clone()),
            "fame" => Some(self.fame.clone()),
            _ => {
                let (column, row) = key.split_once('_')?;
                let row = if row == "name" {
                    0
                } else {
                    row.parse::<usize>().ok()?.checked_add(1)?
                };
                self.columns.get(column.parse::<usize>().ok()?)?.get(row).cloned()
            }
        }
    }
}

pub(super) fn update(
    layers: Res<ScreenLayers>,
    save: Res<ActiveSave>,
    clock: Res<GameTime>,
    world: Res<WorldState>,
    party: Res<Party>,
    assets: Res<GameAssets>,
    mut registry: ResMut<PropertyRegistry>,
) {
    if layers.top_modal_id() == Some("ingame_menu_calendar") {
        if layers.is_changed() || clock.is_changed() {
            let minutes = clock.total_minutes();
            registry.register(Box::new(assets.data().text.calendar(minutes)));
        }
        return;
    }
    if !matches!(layers.top_modal_id(), Some("quickref" | "reputation")) {
        return;
    }
    if !layers.is_changed() && !party.is_changed() && !save.is_changed() && !world.is_changed() {
        return;
    }
    let data = assets.data();
    let text = &data.text;
    let rep = save.party.effective_reputation(&save.npcs, world.game_vars.reputation);
    let fame = party.fame();
    let mut panel = Reference {
        columns: Default::default(),
        reputation: format!("{}: {}", text.reference_label(14), text.reputation(rep)),
        fame: format!("{}: {fame}", text.reference_label(15)),
    };
    panel.columns[0] = std::array::from_fn(|i| text.reference_label(i).to_owned());
    for (i, m) in party.members.iter().enumerate() {
        let c = save.party.characters[i].empowered(clock.total_minutes());
        let col = &mut panel.columns[i + 1];
        col[0] = m.name.clone();
        col[1] = (i32::from(m.level) + i32::from(c.level_bonus()) + i32::from(c.gear_bonuses().level)).to_string();
        col[2] = m.class.name().to_owned();
        col[3] = m.hp.to_string();
        col[4] = m.sp.to_string();
        if let (Some(db), Some(growth)) = (&data.items_table, &data.growth) {
            let skills = save.party.combat_skills(&save.npcs);
            col[5] = c.armor_class(db, growth, skills).to_string();
            for (row, ranged) in [(6, false), (8, true)] {
                col[row] = format!("{:+}", c.attack_bonus(db, growth, skills, ranged));
                if let Some((lo, hi)) = c.damage_range(db, growth, skills, ranged) {
                    col[row + 1] = if lo == hi {
                        lo.to_string()
                    } else {
                        format!("{lo} - {hi}")
                    };
                } else {
                    col[row + 1] = "N/A".into();
                }
            }
        }
        col[10] = m.skills[..30].iter().filter(|&&s| s != 0).count().to_string();
        col[11] = m.skill_points.to_string();
        col[12] = text.condition(m.conditions).to_owned();
        col[13] = data
            .spells_table
            .as_ref()
            .and_then(|db| db.get(c.ready_spell() as u16))
            .map_or_else(|| text.reference_label(16).to_owned(), |s| s.short_name.clone());
    }
    registry.register(Box::new(panel));
}

impl PropertySource for openmm_data::assets::global_text::CalendarPage {
    fn source_name(&self) -> &str {
        "calendar"
    }

    fn resolve(&self, key: &str) -> Option<String> {
        let value: &str = match key {
            "icon" => self.icon,
            "title" => &self.title,
            "time_label" => &self.time_label,
            "day_label" => &self.day_label,
            "month_label" => &self.month_label,
            "year_label" => &self.year_label,
            "moon_label" => &self.moon_label,
            "location_label" => &self.location_label,
            "time" => &self.time,
            "day" => &self.day,
            "month" => &self.month,
            "year" => &self.year,
            "moon" => &self.moon,
            _ => return None,
        };
        Some(value.to_owned())
    }
}

#[test]
#[ignore = "uses the installed calendar strings and moon icons"]
fn calendar_tracks_date_daylight_and_phase() {
    use openmm_data::utils::time::*;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let calendar = |day, hour| assets.data().text.calendar(day * MINS_PER_DAY + hour * 60u64);
    let morning = calendar(0u64, 9u64);
    assert_eq!(morning.title, "Time in Enroth");
    assert_eq!(morning.time, "9:00 am - Day");
    assert_eq!(morning.day, "1 - Monday");
    assert_eq!(morning.month, "1 - January");
    assert_eq!(morning.moon, "New");
    for (hour, period) in [
        (4u64, "Night"),
        (5, "Dawn"),
        (6, "Day"),
        (19, "Day"),
        (20, "Dusk"),
        (21, "Night"),
    ] {
        assert!(calendar(1u64, hour).time.ends_with(period));
    }
    for (day, phase) in [
        (3u64, "Quarter"),
        (7, "Half"),
        (10, "Three Quarter"),
        (14, "Full"),
        (28, "New"),
    ] {
        let page = calendar(day, 0u64);
        assert_eq!(page.moon, phase);
        assert!(assets.lod().icon(page.icon).is_some());
    }
}
