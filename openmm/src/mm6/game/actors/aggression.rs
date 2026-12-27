//! Propagate a single hit or death once. Responders still acquire targets through AI.
use super::{Actor, damage::CombatProfile};
use crate::mm6::game::state::GameTime;
use bevy::prelude::*;
use openmm_data::assets::monsters::behavior::PURSUIT;

impl Actor {
    pub(crate) fn at_full_hostility(&self) -> bool {
        self.hostile && self.aggro_range == PURSUIT
    }
    pub(crate) fn alert(&mut self) {
        self.hostile = true;
        self.aggro_range = PURSUIT;
    }
}

#[derive(Event)]
pub(super) struct Alert(pub Entity);

fn feet(actor: &Actor, transform: &Transform) -> IVec3 {
    (transform.translation - Vec3::Y * actor.sprite_half_height).as_ivec3()
}

pub(super) fn rally(
    event: On<Alert>,
    mut actors: Query<(Entity, &mut Actor, &Transform, &CombatProfile)>,
    clock: Res<GameTime>,
) {
    let Ok((_, source, tf, profile)) = actors.get(event.0) else {
        return;
    };
    let Some(victim) = profile.0.faction else { return };
    let origin = feet(source, tf);
    for (id, mut actor, tf, profile) in &mut actors {
        if id == event.0 || actor.hp <= 0 || actor.at_full_hostility() || actor.effects.incapacitated(clock.ticks()) {
            continue;
        }
        let Some(faction) = profile.0.faction else { continue };
        if faction.responds_to(victim, (feet(&actor, tf) - origin).abs().as_uvec3().to_array()) {
            actor.alert();
        }
    }
}
