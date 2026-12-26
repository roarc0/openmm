//! Quick reference columns in the same order as the MM6 routine at 41692e.
use super::{PropertyRegistry, PropertySource, runtime::ScreenLayers};
use crate::{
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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/screens");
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
    if !matches!(layers.top_modal_id(), Some("quickref" | "reputation")) {
        return;
    }
    if !layers.is_changed() && !party.is_changed() && !save.is_changed() && !world.is_changed() {
        return;
    }
    let data = assets.data();
    let text = &data.text;
    let rep = save.party.effective_reputation(&save.npcs, world.game_vars.reputation);
    // 485510 adds the low dwords of four experience totals before signed division.
    let fame = party
        .members
        .iter()
        .fold(0i32, |sum, m| sum.wrapping_add(m.experience as i32))
        / 1000;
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
        col[1] = (i32::from(m.level) + i32::from(c.level_bonus())).to_string();
        col[2] = m.class.name().to_owned();
        col[3] = m.hp.to_string();
        col[4] = m.sp.to_string();
        if let (Some(db), Some(growth)) = (&data.items_table, &data.growth) {
            col[5] = c.armor_class(db, growth).to_string();
            for (row, ranged) in [(6, false), (8, true)] {
                if let Some((lo, hi)) = c.damage_range(db, growth, ranged) {
                    col[row] = format!("{:+}", c.attack_bonus(db, growth, ranged));
                    col[row + 1] = if lo == hi { lo.to_string() } else { format!("{lo}-{hi}") };
                } else {
                    col[row] = "-".into();
                    col[row + 1] = "-".into();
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
