//! Actor systems: AI, combat, and per-actor physics.
//!
//! These run on every entity carrying an [`crate::mm6::game::actors::Actor`]
//! component, regardless of whether it spawned from an outdoor (ODM) or
//! indoor (BLV) map. Submodules are kept thin so each one owns one concern:
//!
//! - [`combat`]: melee attack timing, kill events, dying-to-dead transitions.
//! - [`physics`]: per-actor ground snapping and passability checks.
//! - [`ai`]: wander/aggro state machine + obstacle steering.

use bevy::prelude::*;

pub mod actor;
mod aggression;
pub mod ai;
pub mod combat;
pub(crate) mod damage;
mod defeat;
pub(crate) use defeat::Phase as DefeatPhase;
#[cfg(test)]
mod encounter_tests;
pub(crate) mod loot;
pub mod npc_dialogue;
pub mod npc_text;
pub mod physics;
pub(crate) mod projectile;
mod splat;
mod strike;
pub(crate) use strike::available as combat_active;
pub(crate) mod target;
mod timing;
mod trace;
pub(crate) mod trap;

pub use actor::{Actor, ActorParams, MonsterAiType, collision_radius_from_sprite_width};
pub use ai::MonsterAiMode;
pub use combat::KillActorEvent;

pub struct ActorsPlugin;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            combat::ActorCombatPlugin,
            projectile::ProjectilePlugin,
            defeat::DefeatPlugin,
            physics::ActorPhysicsPlugin,
            ai::MonsterAiPlugin,
        ));
    }
}
