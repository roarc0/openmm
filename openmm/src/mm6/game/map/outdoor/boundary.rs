//! Detect when the player crosses the play-area boundary and queue an adjacent map load.

use bevy::prelude::*;

use super::overland::Crossing;
use crate::mm6::game::{player::party::Party, state::GameTime};

/// Half-size of the playable area in world units.
const PLAY_BOUNDARY: f32 = openmm_data::odm::ODM_TILE_SCALE * openmm_data::odm::ODM_PLAY_SIZE as f32 / 2.0;
/// Full playable area width (used to translate player position to new map).
pub const PLAY_WIDTH: f32 = openmm_data::odm::ODM_TILE_SCALE * openmm_data::odm::ODM_PLAY_SIZE as f32;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Prompt<'w, 's> {
    ui: ResMut<'w, crate::mm6::game::ui::UiState>,
    cursor: Query<'w, 's, &'static mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    assets: Res<'w, crate::mm6::assets::GameAssets>,
    images: ResMut<'w, Assets<Image>>,
}

pub(super) fn check_map_boundary(
    mut commands: Commands,
    grid: Option<Res<super::Continent>>,
    (party, clock): (Res<Party>, Res<GameTime>),
    cfg: Res<crate::system::config::GameConfig>,
    Crossing {
        world: mut world_state,
        save: mut active_save,
        state: mut game_state,
        request: load_request,
    }: Crossing,
    Prompt {
        mut ui,
        mut cursor,
        assets,
        mut images,
    }: Prompt,
    mut player_query: Query<&mut Transform, With<crate::mm6::game::player::Player>>,
) {
    // Don't trigger boundary crossing if a map transition is already queued
    if load_request.is_some() {
        debug!("check_map_boundary: skipped (LoadRequest exists)");
        return;
    }
    let Ok(mut transform) = player_query.single_mut() else {
        return;
    };
    let openmm_data::utils::MapName::Outdoor(ref odm) = world_state.map.name else {
        debug!(
            "check_map_boundary: skipped (not outdoor map: {:?})",
            world_state.map.name
        );
        return;
    };
    let pos = transform.translation;
    let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);

    // Check which boundary was crossed (Bevy: +X=east, -X=west, -Z=north, +Z=south)
    let (new_odm, new_x, new_z) = if pos.x > PLAY_BOUNDARY {
        // East edge → load eastern map, player appears at western edge
        (odm.go_east(), pos.x - PLAY_WIDTH, pos.z)
    } else if pos.x < -PLAY_BOUNDARY {
        // West edge → load western map, player appears at eastern edge
        (odm.go_west(), pos.x + PLAY_WIDTH, pos.z)
    } else if pos.z < -PLAY_BOUNDARY {
        // North edge (Bevy -Z = MM6 +Y = north)
        (odm.go_north(), pos.x, pos.z + PLAY_WIDTH)
    } else if pos.z > PLAY_BOUNDARY {
        // South edge (Bevy +Z = MM6 -Y = south)
        (odm.go_south(), pos.x, pos.z - PLAY_WIDTH)
    } else {
        return; // Still inside playable area
    };

    let Some(new_odm) = new_odm else {
        return; // No adjacent map (edge of the world grid)
    };

    info!("Map transition: {} → {}", world_state.map.name, new_odm);

    if cfg.streaming() {
        crate::mm6::game::save::write::autosave::departing(
            &mut commands,
            &active_save,
            &world_state,
            &party,
            &clock,
            &openmm_data::utils::MapName::Outdoor(new_odm.clone()),
        );
    }
    if cfg.streaming() && grid.is_some_and(|grid| grid.contains(&new_odm)) {
        let next = Vec3::new(new_x, pos.y, new_z);
        commands.queue(move |world: &mut World| super::Continent::cross(world, new_odm, next, yaw));
        return;
    }
    let mut trip = super::Journey {
        target: new_odm,
        arrival: Vec3::new(new_x, pos.y, new_z),
        yaw,
        days: active_save.party.walking_days(&active_save.npcs),
        confirmed: false,
    };
    if cfg.streaming() {
        // Only a missing or unfinished destination needs the ordinary loader.
        trip.depart(&mut commands, &mut world_state, &mut active_save, &mut game_state);
        return;
    }
    // Back away from the seam before showing the modal. Cancel is free and
    // must not immediately open another prompt at the same coordinates.
    let inset = PLAY_BOUNDARY - 96.;
    transform.translation.x = pos.x.clamp(-inset, inset);
    transform.translation.z = pos.z.clamp(-inset, inset);
    trip.arrival.x = new_x.clamp(-inset, inset);
    trip.arrival.z = new_z.clamp(-inset, inset);
    commands.insert_resource(trip.panel(&world_state, &assets, &mut images));
    ui.footer.dismiss_status();
    crate::mm6::game::ui::set_ui_mode(&mut ui, &mut cursor, crate::mm6::game::ui::UiMode::Transition);
}
