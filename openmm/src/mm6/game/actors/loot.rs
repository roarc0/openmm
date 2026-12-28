//! Corpse searches use the same inventory and hireling split as world pickups.
use super::{Actor, MonsterAiMode, combat::ActorDead, damage::CombatProfile};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::reactions::Reaction,
        optional::OptionalWrite,
        player::party::{Party, creation::SplitMix64},
        save::{ActiveSave, actors::Origin},
        sound::effects::Feedback,
        state::WorldState,
    },
    screens::FeedbackSound,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::assets::global_text::Label;

#[derive(SystemParam)]
pub(crate) struct Corpses<'w, 's> {
    bodies: Query<
        'w,
        's,
        (
            &'static mut Actor,
            &'static CombatProfile,
            &'static Origin,
            &'static Transform,
            &'static MonsterAiMode,
        ),
        With<ActorDead>,
    >,
    rng: Local<'s, Option<SplitMix64>>,
    reactions: Option<MessageWriter<'w, Reaction>>,
    pub(crate) sounds: Feedback<'w>,
}

impl Corpses<'_, '_> {
    pub fn search(
        &mut self,
        entity: Entity,
        commands: &mut Commands,
        assets: &GameAssets,
        save: &mut ActiveSave,
        world: &mut WorldState,
        party: &Party,
    ) -> Option<String> {
        let (mut actor, enemy, origin, tf, mode) = self.bodies.get_mut(entity).ok()?;
        let data = assets.data();
        let text = |key| data.text.get(key).unwrap_or_default();
        let mut lines = Vec::new();
        if actor.pending_loot.is_none() {
            let rng = self.rng.get_or_insert_with(SplitMix64::seeded);
            let mut treasure = enemy.0.treasure;
            if actor.reanimated {
                treasure = treasure.without_random_loot();
            }
            let result = treasure.search(assets.assets(), &mut save.party, |n| rng.index(n));
            actor.pending_loot = result.item.map(|item| (item, result.remains));
            if result.gold > 0 {
                let (total, fee) = data
                    .prof_table
                    .as_ref()
                    .map_or((result.gold, 0), |db| save.party.found_gold(result.gold, db));
                let vars = &mut world.game_vars;
                vars.gold = vars.gold.saturating_add(total - fee);
                save.party.gold = vars.gold;
                lines.push(
                    text(if fee > 0 {
                        Label::FoundGoldShared
                    } else {
                        Label::FoundGold
                    })
                    .replacen("%lu", &total.to_string(), 1)
                    .replacen("%lu", &fee.to_string(), 1),
                );
                self.sounds.play(FeedbackSound::GoldChanged);
            }
        }
        let mut remove = true;
        if let Some((item, remains)) = actor.pending_loot {
            let id = item.id();
            let count = save.party.characters.len();
            if let Some(member) = (0..count)
                .map(|i| (party.active + i) % count)
                .find(|&i| save.party.characters[i].receive_loot(assets.assets(), item))
            {
                self.reactions.try_write(Reaction::animation(member, 60));
                world.game_vars.give_item(id.into(), 1);
                world.game_vars.mark_quest_pickup(id);
                actor.pending_loot = None;
                remove = !remains;
                let name = data
                    .items_table
                    .as_ref()
                    .and_then(|db| db.get(id))
                    .map_or("", |i| i.display_name(i.id_rep_st == 0));
                lines.push(text(Label::FoundItem).replacen("%s", name, 1));
                self.sounds.play(FeedbackSound::ItemPickedUp);
            } else {
                // Keep the exact roll on the body while all packs are full.
                remove = false;
                lines.push(text(Label::PartyFull).to_owned());
            }
        }
        if remove {
            save.remove_body(&world.map.name, *origin, &actor, tf.translation, *mode);
            commands.entity(entity).despawn();
        }
        Some(lines.join(" "))
    }
}
