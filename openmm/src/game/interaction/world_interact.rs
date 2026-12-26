use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::game::events::EventQueue;
use crate::game::events::MapEvents;
use crate::game::map::indoor::OccluderFaces;
use crate::game::map::spatial_index::EntitySpatialIndex;
use crate::game::player::PlayerCamera;
use crate::game::player::party::turns::Command as Turn;
use crate::game::sprites::loading::SpriteSheet;

use super::clickable;
use super::raycast::{billboard_hit_test, point_in_polygon, ray_plane_intersect, resolve_event_name};
use super::{
    DecorationInfo, DecorationTrigger, MAX_INTERACT_RANGE, MonsterInteractable, NpcInteractable, check_interact_input,
    facing_rotation,
};
use crate::game::player::Player;
use crate::game::ui::UiState;
use crate::system::config::GameConfig;

use bevy::ecs::system::SystemParam;

#[derive(SystemParam)]
pub(crate) struct WorldInteractParams<'w, 's> {
    pub camera_query: Query<'w, 's, (&'static GlobalTransform, &'static Camera), With<PlayerCamera>>,
    pub decorations: Query<
        'w,
        's,
        (
            &'static DecorationInfo,
            &'static GlobalTransform,
            Option<&'static SpriteSheet>,
        ),
    >,
    pub living: Query<'w, 's, &'static crate::game::actors::Actor, Without<crate::game::actors::combat::ActorDead>>,
    pub npcs: Query<'w, 's, (&'static NpcInteractable, &'static GlobalTransform, &'static SpriteSheet)>,
    pub monsters: Query<
        'w,
        's,
        (
            Entity,
            &'static MonsterInteractable,
            &'static GlobalTransform,
            &'static SpriteSheet,
        ),
    >,
    pub clickable_faces: Option<Res<'w, clickable::Faces>>,
    pub occluder_faces: Option<ResMut<'w, OccluderFaces>>,
    pub map_events: Option<Res<'w, MapEvents>>,
    pub spatial: Res<'w, EntitySpatialIndex>,
    pub event_queue: ResMut<'w, EventQueue>,
    pub attacks: Option<bevy::ecs::message::MessageWriter<'w, Turn>>,
    pub ui: ResMut<'w, UiState>,
    pub cfg: Res<'w, GameConfig>,
    pub time: Res<'w, Time>,
}

/// Detect click/interact on the nearest interactable in the world (decoration, NPC, or BSP face)
/// and push exactly one event. By finding the global nearest hit before pushing, this guarantees
/// only one UI can open per interaction — no stacking of events from overlapping targets.
pub(crate) fn world_interact_system(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    mut params: WorldInteractParams,
    mut corpses: crate::game::actors::loot::Corpses,
    drops: Query<(Entity, &crate::game::actors::projectile::DropItem, &GlobalTransform)>,
    mut commands: Commands,
    mut save: ResMut<crate::game::save::ActiveSave>,
    mut world: ResMut<crate::game::state::WorldState>,
    party: Res<crate::game::player::party::Party>,
    assets: Res<crate::assets::GameAssets>,
) {
    let Ok((cam_global, _)) = params.camera_query.single() else {
        return;
    };
    let (key, click, gamepad) = check_interact_input(&keys, &mouse, &gamepads);
    if !key && !click && !gamepad {
        return;
    }
    let cursor_grabbed = cursor_query
        .single()
        .map(|c| !matches!(c.grab_mode, CursorGrabMode::None))
        .unwrap_or(true);
    if click && !cursor_grabbed {
        return;
    }

    let origin = cam_global.translation();
    let dir = cam_global.forward().as_vec3();
    let occluder_t = params
        .occluder_faces
        .as_mut()
        .map(|of| of.min_hit_t_max(origin, dir, params.cfg.draw_distance))
        .unwrap_or(f32::MAX);

    // Find the single nearest hit across all interactable types.
    enum Hit {
        Item(Entity, u16),
        Face(u16, Option<String>, Vec3),
        /// Carries (event_id, billboard_index, display_name)
        Decoration(u16, Option<u16>, usize, Option<String>, Vec3),
        Npc(i16, String),
        Monster(Entity, String),
    }
    let mut nearest: Option<(f32, Hit)> = None;

    // One pick for BLV and BSP faces. MM6 0x420880 rejects packed depth >= 512.
    // The target face can also be the occluder, so allow a small plane tolerance.
    if let Some(faces) = params.clickable_faces.as_ref() {
        for face in &faces.faces {
            if let Some(t) = ray_plane_intersect(origin, dir, face.normal, face.plane_dist) {
                if t >= MAX_INTERACT_RANGE || t > occluder_t + 0.01 {
                    continue;
                }
                let hit = origin + dir * t;
                if point_in_polygon(hit, &face.vertices, face.normal) && nearest.as_ref().is_none_or(|n| t < n.0) {
                    let name = resolve_event_name(face.event_id, &params.map_events);
                    nearest = Some((t, Hit::Face(face.event_id, name, face.center())));
                }
            }
        }
    }

    // Spatially gated pass over billboard entities. The spatial index already
    // narrows the candidate list to entities whose cell overlaps the interact
    // range, so the heavy matrix + polygon + mask work here only runs for a
    // handful of nearby entities instead of every `WorldEntity` on the map.
    for entity in params
        .spatial
        .query_radius(origin.x, origin.z, params.cfg.draw_distance)
    {
        if let Ok((info, g_tf, sheet_opt)) = params.decorations.get(entity) {
            if info.hidden {
                continue;
            }
            let center = g_tf.translation();
            if origin.distance_squared(center) > params.cfg.draw_distance * params.cfg.draw_distance {
                continue;
            }
            let (half_w, half_h, mask) = if let Some(sheet) = sheet_opt {
                let Some(&(sw, sh)) = sheet.state_dimensions.get(sheet.current_state) else {
                    continue;
                };
                (sw / 2.0, sh / 2.0, sheet.current_mask.as_deref())
            } else {
                if info.half_w == 0.0 && info.half_h == 0.0 {
                    continue;
                }
                (info.half_w, info.half_h, info.mask.as_deref())
            };
            if let Some(t) = billboard_hit_test(
                origin,
                dir,
                center,
                facing_rotation(origin, dir, center),
                half_w,
                half_h,
                mask,
            ) && t < occluder_t
                && t < params.cfg.draw_distance
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                let name = resolve_event_name(info.event_id, &params.map_events).or_else(|| info.display_name.clone());
                nearest = Some((
                    t,
                    Hit::Decoration(info.event_id, info.global_event, info.billboard_index, name, center),
                ));
            }
            continue;
        }

        if let Ok((info, g_tf, sheet)) = params.npcs.get(entity) {
            let center = g_tf.translation();
            if origin.distance_squared(center) > MAX_INTERACT_RANGE * MAX_INTERACT_RANGE {
                continue;
            }
            let Some((center, sw, sh)) = sheet.display_bounds(center) else {
                continue;
            };
            if let Some(t) = billboard_hit_test(
                origin,
                dir,
                center,
                facing_rotation(origin, dir, center),
                sw / 2.0,
                sh / 2.0,
                sheet.current_mask.as_deref(),
            ) && t < occluder_t
                && t < MAX_INTERACT_RANGE
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                let hit = match params.living.get(entity) {
                    Ok(actor) if !actor.hostile && actor.hp > 0 => Hit::Npc(info.npc_id, info.name.clone()),
                    _ => Hit::Monster(entity, info.name.clone()),
                };
                nearest = Some((t, hit));
            }
            continue;
        }

        if let Ok((_, info, g_tf, sheet)) = params.monsters.get(entity) {
            let center = g_tf.translation();
            if origin.distance_squared(center) > MAX_INTERACT_RANGE * MAX_INTERACT_RANGE {
                continue;
            }
            let Some((center, sw, sh)) = sheet.display_bounds(center) else {
                continue;
            };
            if let Some(t) = billboard_hit_test(
                origin,
                dir,
                center,
                facing_rotation(origin, dir, center),
                sw / 2.0,
                sh / 2.0,
                sheet.current_mask.as_deref(),
            ) && t < occluder_t
                && t < MAX_INTERACT_RANGE
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                nearest = Some((t, Hit::Monster(entity, info.name.clone())));
            }
        }
    }

    for (entity, item, tf) in &drops {
        if let Some(t) = item.hit_distance(origin, dir, tf.translation(), MAX_INTERACT_RANGE.min(occluder_t))
            && nearest.as_ref().is_none_or(|n| t < n.0)
        {
            nearest = Some((t, Hit::Item(entity, item.item)));
        }
    }
    let now = params.time.elapsed_secs_f64();
    match nearest {
        Some((_, Hit::Item(entity, id))) => {
            if crate::game::events::scripting::progress::give(
                &mut save,
                &mut world.game_vars,
                &party,
                &assets,
                id.into(),
            ) {
                commands.entity(entity).despawn();
            }
        }
        Some((dist, Hit::Face(event_id, name, center))) => {
            if let Some(name) = name {
                params.ui.footer.set_status(&name, 2.0, now);
            }
            if dist < MAX_INTERACT_RANGE {
                if event_id > 0 {
                    info!("World interact: hit BSP face event_id={} at dist={:.0}", event_id, dist);
                    if let Some(me) = params.map_events.as_ref()
                        && let Some(evt) = me.evt.as_ref()
                    {
                        params.event_queue.push_interaction(event_id, None, evt, center);
                    }
                } else {
                    params.ui.footer.set_status_colored("Nothing here", "yellow", 2.0, now);
                }
            }
        }
        Some((dist, Hit::Decoration(event_id, global, billboard_idx, name, center))) => {
            if let Some(name) = name {
                params.ui.footer.set_status(&name, 2.0, now);
            }
            if dist < MAX_INTERACT_RANGE
                && let Some(me) = params.map_events.as_ref()
            {
                if let Some(id) = global {
                    if let Some(evt) = &me.global {
                        params
                            .event_queue
                            .push_interaction(id, Some(billboard_idx), evt, center);
                    }
                } else if let Some(evt) = &me.evt {
                    params.event_queue.push_interaction(event_id, None, evt, center);
                }
            }
        }
        Some((dist, Hit::Npc(npc_id, name))) => {
            params.ui.footer.set_status(&name, 2.0, now);
            if dist < MAX_INTERACT_RANGE {
                let npc_id_i32 = npc_id as i32;
                params
                    .event_queue
                    .push_single(openmm_data::evt::GameEvent::SpeakNPC { npc_id: npc_id_i32 });
            }
        }
        Some((dist, Hit::Monster(entity, name))) => {
            params.ui.footer.set_status(&name, 2.0, now);
            if let Some(message) = corpses.search(entity, &mut commands, &assets, &mut save, &mut world, &party) {
                if !message.is_empty() {
                    params.ui.footer.set_status(&message, 2., now);
                }
            } else if dist < MAX_INTERACT_RANGE
                && let Some(mut ke) = params.attacks
            {
                ke.write(Turn::Attack(Some(entity)));
            }
        }
        None => {}
    }
}

/// Fire EVT events when the player enters a decoration's trigger radius.
/// Only fires on the rising edge (entering range), not while staying in range.
pub(crate) fn decoration_proximity_system(
    player_query: Query<&Transform, With<Player>>,
    mut triggers: Query<
        (&GlobalTransform, &mut DecorationTrigger),
        Without<crate::game::events::scripting::decorations::Hidden>,
    >,
    map_events: Option<Res<MapEvents>>,
    mut event_queue: ResMut<EventQueue>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };
    let player_pos = player_tf.translation;

    for (g_tf, mut trigger) in triggers.iter_mut() {
        let dist_sq = g_tf.translation().distance_squared(player_pos);
        let radius_sq = trigger.trigger_radius * trigger.trigger_radius;
        let in_range = dist_sq <= radius_sq;
        if in_range && !trigger.was_in_range {
            // Rising edge: player just entered the trigger radius
            if let Some(me) = map_events.as_ref()
                && let Some(evt) = me.evt.as_ref()
                && trigger.event_id > 0
            {
                event_queue.push_all(trigger.event_id, evt);
            }
        }
        trigger.was_in_range = in_range;
    }
}
