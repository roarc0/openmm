//! Each campaign owns a separate map of opened chests. Explicit EVT IDs
//! select native slots directly, including zero.
use super::{ActiveSave, MapName, SaveFile, SaveParty};
use crate::mm6::game::player::party::creation::SplitMix64;
use openmm_data::{Assets, save::inventory::chest::Chest};
use std::collections::BTreeMap;

pub(super) type History = BTreeMap<(String, u8), Chest>;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct TrapWarning {
    member: usize,
    remaining: std::time::Duration,
}

impl ActiveSave {
    pub(crate) fn trigger_trap(&mut self, blast: super::Blast, member: usize) {
        self.session.blasts.push(blast);
        // 41E928 preserves the original speaker if a warning is already pending.
        self.session.trap_warning.get_or_insert(TrapWarning {
            member,
            remaining: std::time::Duration::from_secs(2),
        });
    }

    pub(crate) fn has_trap_warning(&self) -> bool {
        self.session.trap_warning.is_some()
    }

    pub(crate) fn advance_trap_warning(&mut self, delta: std::time::Duration) -> Option<usize> {
        let pending = self.session.trap_warning.as_mut()?;
        pending.remaining = pending.remaining.saturating_sub(delta);
        if pending.remaining.is_zero() {
            return self.session.trap_warning.take().map(|w| w.member);
        }
        None
    }

    pub(crate) fn chest(&mut self, assets: &Assets, map: &MapName, id: u8) -> Option<(&mut Chest, &mut SaveParty)> {
        use std::collections::btree_map::Entry;
        let row = match self.session.chests.entry((map.filename(), id)) {
            Entry::Occupied(o) => o.into_mut(),
            Entry::Vacant(slot) => {
                // New campaigns are based on games.lod, even when new.lod
                // happens to contain deltas from an existing playthrough.
                let source = if self.session.fresh_maps {
                    None
                } else {
                    Some(SaveFile::open(&self.path).ok()?)
                };
                let mut rng = SplitMix64::seeded();
                slot.insert(Chest::load(assets, &mut self.party, source.as_ref(), map, id, |n| {
                    rng.index(n)
                })?)
            }
        };
        Some((row, &mut self.party))
    }

    pub(crate) fn examine_chest(
        &mut self,
        map: &MapName,
        id: u8,
        cell: usize,
        member: usize,
        items: &openmm_data::assets::items::ItemsTable,
    ) -> Option<openmm_data::save::inventory::equipment::InspectedItem> {
        self.session
            .chests
            .get_mut(&(map.filename(), id))?
            .examine(cell, member, &self.party, items, &self.npcs)
    }

    pub(crate) fn loaded_chest(&self, map: &MapName, id: u8) -> Option<&Chest> {
        self.session.chests.get(&(map.filename(), id))
    }
}

#[test]
#[ignore = "uses the installed MM6 maps and initial save"]
fn opened_chests_remain_map_local_and_keep_their_contents_on_reload() {
    use crate::mm6::{
        assets::GameAssets,
        game::{
            player::party::Party,
            state::{GameTime, WorldState},
        },
    };
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let source = std::fs::read(&save.path).unwrap();
    let outdoor = MapName::try_from("oute3.odm").unwrap();
    let indoor = MapName::try_from("d01.blv").unwrap();
    let a = assets.assets();
    let (chest, party) = save.chest(a, &indoor, 1).unwrap();
    chest.flags &= !1;
    let (at, _) = chest.items().find(|&(_, id)| id == 543).unwrap();
    assert!(chest.take(a, at, &mut party.characters[0]).is_some());
    let remaining: Vec<_> = chest.items().collect();
    let outdoor_loot: Vec<_> = save.chest(a, &outdoor, 1).unwrap().0.items().collect();
    assert!(save.chest(a, &outdoor, 20).is_none());
    let mut world = WorldState::default();
    let mut party = Party::default();
    let mut clock = GameTime::default();
    super::load::populate_state_from_save(&save, &mut world, &mut party, &mut clock);
    let dir = std::env::temp_dir().join(format!(
        "openmm-chest-{}-{}",
        std::process::id(),
        chrono::Local::now().timestamp_nanos_opt().unwrap()
    ));
    let file = super::write::write_checkpoint(
        &dir,
        &save,
        &world,
        &party,
        &clock,
        &bevy::prelude::Transform::default(),
        0.,
    )
    .unwrap();
    let mut restored = ActiveSave::from_file(file.clone()).unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
    assert_eq!(std::fs::read(&save.path).unwrap(), source);
    assert_eq!(
        restored.loaded_chest(&outdoor, 1).unwrap().items().collect::<Vec<_>>(),
        outdoor_loot
    );
    let (chest, party) = restored.chest(a, &indoor, 1).unwrap();
    assert_eq!(chest.flags & 1, 0);
    assert_eq!(chest.items().collect::<Vec<_>>(), remaining);
    assert!(party.characters[0].item_ids().any(|id| id == 543));
}
