//! Indoor map (BLV) plugin — door animation, interaction, and world spawning.
use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::map::is_indoor;

mod doors;
pub(crate) mod effects;
mod interact;
mod occlusion;
mod spawn;
#[cfg(test)]
pub(crate) use spawn::install_geometry;
#[cfg(test)]
pub(crate) use spawn::{build_blv_doors, spawn_indoor_monsters};
mod types;

pub(crate) use doors::door_animation_system;
pub use doors::trigger_door;
pub(crate) use interact::indoor_touch_trigger_system;
pub use occlusion::{OccluderFaceInfo, OccluderFaces};
pub(crate) use spawn::{IndoorLight, monster_params, spawn_indoor_world};
pub use types::{BlvDoors, DoorColliders, TouchTriggerFaces};

pub struct BlvPlugin;

impl Plugin for BlvPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Game), effects::refresh)
            .add_systems(
                PostUpdate,
                effects::apply
                    .run_if(in_state(GameState::Game))
                    .run_if(resource_exists::<effects::Refresh>),
            )
            .add_systems(OnEnter(GameState::Game), spawn_indoor_world.run_if(is_indoor))
            .add_systems(
                Update,
                (indoor_touch_trigger_system, door_animation_system)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode),
            );
    }
}
