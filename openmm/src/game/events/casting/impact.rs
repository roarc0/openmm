//! Resolve offensive casts against the same visible hostiles as party attacks.
use super::*;
use crate::game::{
    actors::damage::{Enemy, wound},
    player::Player,
};
use bevy::ecs::system::SystemParam;
use openmm_data::assets::spells::{SpellInfo, attack::Attack};

type Victims<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Actor,
        &'static GlobalTransform,
        Option<&'static Enemy>,
    ),
>;

#[derive(SystemParam)]
pub(crate) struct Impact<'w, 's> {
    targets: ParamSet<'w, 's, (HostileTarget<'w, 's>, Victims<'w, 's>)>,
    player: Query<'w, 's, &'static Transform, With<Player>>,
    kills: MessageWriter<'w, KillActorEvent>,
}

impl Impact<'_, '_> {
    pub fn apply(
        &mut self,
        attack: Attack,
        spell: &SpellInfo,
        party: &mut Party,
        save: &mut ActiveSave,
        data: &openmm_data::GameData,
        now: u64,
        rng: &mut SplitMix64,
        reactions: &mut MessageWriter<Reaction>,
    ) -> Option<String> {
        let caster = party.active;
        let c = &save.party.characters[caster];
        let bonus = c.attack_bonus(data.items_table.as_ref()?, data.growth.as_ref()?, true);
        let origin = self.player.single().ok()?.translation;
        let target = if attack.centered_on_party() {
            None
        } else {
            Some(self.targets.p0().nearest()?)
        };
        let mut victims = self.targets.p1();
        let center = if let Some(id) = target {
            victims.get(id).ok()?.2.translation()
        } else {
            origin
        };
        let mut report = spell.name.clone();
        let radius = attack.radius().map(f32::from).unwrap_or_default();
        for (entity, mut actor, tf, enemy) in &mut victims {
            if !actor.hostile || actor.hp <= 0 {
                continue;
            }
            if Some(entity) != target
                && (radius == 0. || center.distance(tf.translation()) > radius + actor.collision_radius)
            {
                continue;
            }
            let damage = attack.damage(
                spell,
                enemy.map_or_else(default, |e| e.0),
                actor.hp,
                bonus,
                party.members[caster].conditions,
                || rng.next_u64(),
            );
            actor.hp = actor.hp.saturating_sub(damage).max(0);
            if actor.hp == 0 {
                self.kills.write(KillActorEvent(entity));
            }
            if Some(entity) == target {
                report = data
                    .text
                    .get(Label::SpellHit)
                    .unwrap_or_default()
                    .replacen("%s", &spell.name, 1)
                    .replacen("%s", &actor.name, 1)
                    .replacen("%lu", &damage.to_string(), 1);
            }
        }
        if !attack.centered_on_party() && radius > 0. && center.distance(origin) <= radius {
            for i in 0..party.members.len() {
                if SaveCharacter::can_receive_healing(party.members[i].conditions) {
                    let amount = attack.splash(|| rng.next_u64());
                    if amount > 0 {
                        reactions.write(wound(party, save, i, amount, now));
                    }
                }
            }
        }
        Some(report)
    }
}
