//! Pick an item in the sheet, then revalidate the spell and the original backpack anchor.
use super::casting;
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::{Party, creation::SplitMix64},
        save::ActiveSave,
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::save::inventory::PackItem;
#[derive(Resource, Default)]
pub(crate) struct Selection {
    pub caster: usize,
    pub id: usize,
    pub item: Option<PackItem>,
}
impl Selection {
    pub fn choose(&mut self, item: PackItem) -> casting::Command {
        self.item = Some(item);
        casting::Command::Begin {
            caster: self.caster,
            id: self.id,
        }
    }
}
#[derive(SystemParam)]
pub(crate) struct ItemMagic<'w> {
    state: Option<ResMut<'w, Selection>>,
}
impl ItemMagic<'_> {
    pub fn cast(
        &mut self,
        id: usize,
        level: i16,
        rank: usize,
        party: &mut Party,
        save: &mut ActiveSave,
        assets: &GameAssets,
        close: &mut Vec<String>,
        vars: &mut crate::mm6::game::state::state::GameVariables,
    ) -> bool {
        let Some(state) = self.state.as_deref_mut() else {
            return false;
        };
        let caster = party.active;
        let Some(item) = state.item.take().filter(|_| caster == state.caster && id == state.id) else {
            *state = Selection { caster, id, item: None };
            close.push(r#"ShowScreen("item_target")"#.into());
            return false;
        };
        let mut rng = SplitMix64::seeded();
        let Some(value) =
            save.party.characters[caster].cast_on_item(item, id, level, rank, assets.assets(), |n| rng.index(n))
        else {
            return false;
        };
        vars.gold = vars.gold.saturating_add(value);
        if save.party.characters[caster].pack_item(item.cell).is_none() {
            vars.remove_item(item.id.into(), 1);
        }
        close.push(r#"HideScreen("item_target")"#.into());
        true
    }
}
