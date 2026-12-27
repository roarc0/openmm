//! Mirror dynamic indoor pickups into native deltas without spawning both copies.
use super::{ActiveSave, LiveDrops, MapName, SaveFile, SavedDrop, Session};
use openmm_data::save::inventory::ground::export::GroundUpdate;
use std::collections::BTreeMap;

impl ActiveSave {
    pub(in crate::mm6::game) fn store_drops(&mut self, map: &MapName, live: &LiveDrops) {
        let drops: Vec<_> = live.snapshot().collect();
        if !drops.is_empty() {
            self.session.drops.insert(map.filename(), drops);
        }
    }

    pub(crate) fn take_drops(&mut self, map: &MapName) -> Vec<SavedDrop> {
        self.session.drops.remove(&map.filename()).unwrap_or_default()
    }

    pub(crate) fn ground_items(
        &self,
        assets: &openmm_data::Assets,
        map: &MapName,
    ) -> Vec<openmm_data::save::inventory::ground::Pickup> {
        let source = self
            .use_saved_actors()
            .then(|| SaveFile::open(&self.path).ok())
            .flatten();
        let taken = self.session.collected.get(&map.filename());
        let mut rows = openmm_data::save::inventory::ground::pickups(assets, source.as_ref(), map).unwrap_or_default();
        let mirrored = source
            .as_ref()
            .and_then(|_| self.session.native_drop_slots.get(&map.filename()));
        rows.retain(|r| {
            !taken.is_some_and(|set| set.contains(&r.slot)) && !mirrored.is_some_and(|range| range.contains(&r.slot))
        });
        rows
    }

    pub(crate) fn collect_ground_item(&mut self, map: &MapName, slot: usize) {
        self.session.collected.entry(map.filename()).or_default().insert(slot);
    }
}

impl Session {
    pub(super) fn ground_updates(&mut self, source: &SaveFile) -> BTreeMap<String, GroundUpdate> {
        let mut updates = BTreeMap::new();
        let previous = std::mem::take(&mut self.native_drop_slots);
        let affected: std::collections::BTreeSet<_> = previous
            .keys()
            .chain(self.drops.keys())
            .chain(self.collected.keys())
            .collect();
        for map in affected {
            let rows: Vec<_> = self
                .drops
                .get(map)
                .into_iter()
                .flatten()
                .filter_map(|drop| drop.native())
                .collect();
            // Fresh games use Games.lod placements, whose slot numbers can differ
            // from the roster in new.lod. Only clear source slots on native imports.
            let removed: Vec<_> = self
                .collected
                .get(map)
                .filter(|_| !self.fresh_maps)
                .into_iter()
                .flatten()
                .copied()
                .collect();
            if rows.is_empty() && removed.is_empty() && !previous.contains_key(map) {
                continue;
            }
            if let Some(mut update) = GroundUpdate::prepare(source, map, previous.get(map).cloned(), rows, removed) {
                update.visit_ticks = self.variables.last_visit.get(map).copied();
                if self.fresh_maps {
                    update.refill_day = self
                        .refills
                        .get(map)
                        .and_then(|r| u32::try_from(r.day).ok())
                        .filter(|d| *d > 0);
                }
                let slots = update.slots();
                if !slots.is_empty() {
                    self.native_drop_slots.insert(map.clone(), slots);
                }
                updates.insert(map.clone(), update);
            }
        }
        updates
    }
}
