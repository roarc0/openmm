//! Outdoor map (ODM) plugin: terrain, BSP buildings, decorations, NPCs and monsters.
//!
//! Submodules carve the work into single-responsibility files:
//! - [`boundary`]: detect crossings and choose a resident handoff or a regular load.
//! - [`continent`]: keep nearby terrain visible and isolate dormant gameplay.
//! - [`spawn`]: one-shot world spawning at `OnEnter(Game)` (terrain + BSP + spawn queues).
//! - [`lazy_spawn`]: per-frame, time-budgeted spawning of decorations / NPCs / monsters.
//! - [`spawn_actors`]: NPC and monster entity spawning.
//! - [`texture_swap`]: runtime texture replacement for outdoor BSP faces.

use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::map::is_outdoor;

mod boundary;
mod overland;
pub(crate) use overland::Journey;
pub(crate) mod continent;
pub(crate) use continent::Continent;
mod bsp;
pub mod bsp_water;
pub(crate) mod lazy_spawn;
mod spawn;
mod spawn_actors;
pub mod spawn_terrain;
pub(crate) mod terrain_mips;
mod texture_swap;

pub use boundary::PLAY_WIDTH;
pub use bsp_water::BspWaterMaterial;
pub use lazy_spawn::SpawnProgress;
pub use openmm_data::utils::OdmName;
pub use spawn_terrain::TerrainMaterial;
pub use texture_swap::ApplyTextureOutdoors;
pub(crate) use texture_swap::BspSubMesh;

pub struct OdmPlugin;

impl Plugin for OdmPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpawnProgress>()
            .add_message::<ApplyTextureOutdoors>()
            .add_systems(
                PreUpdate,
                boundary::check_map_boundary
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode)
                    .run_if(is_outdoor),
            )
            .add_systems(
                PreUpdate,
                overland::confirm
                    .run_if(in_state(GameState::Game))
                    .run_if(resource_exists::<crate::mm6::game::ui::HouseProfile>)
                    .run_if(is_outdoor),
            )
            .add_systems(OnEnter(GameState::Game), spawn::spawn_world.run_if(is_outdoor))
            .add_systems(
                Update,
                (lazy_spawn::lazy_spawn, texture_swap::apply_texture_outdoors)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode)
                    .run_if(is_outdoor),
            );
    }
}

#[cfg(test)]
pub(crate) fn cross_for_test(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.run_system_once(boundary::check_map_boundary).unwrap();
}

#[cfg(test)]
pub(crate) fn spawn_for_test(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.run_system_once(spawn::spawn_world).unwrap();
    world.run_system_once(lazy_spawn::lazy_spawn).unwrap();
}
