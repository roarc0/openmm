use bevy::prelude::*;

use crate::mm6::game::events::EventQueue;
use crate::mm6::game::events::MapEvents;
use crate::mm6::game::map::indoor::OccluderFaces;
use crate::mm6::game::map::spatial_index::EntitySpatialIndex;
use crate::mm6::game::player::PlayerCamera;
use crate::mm6::game::player::party::turns::Command as Turn;
use crate::mm6::game::sprites::loading::SpriteSheet;

use super::clickable;
use super::raycast::{billboard_hit_test, resolve_event_name};
use super::{
    DecorationInfo, DecorationTrigger, MAX_INTERACT_RANGE, MonsterInteractable, NpcInteractable, check_interact_input,
    facing_rotation,
};
use crate::mm6::game::player::Player;
use crate::mm6::game::ui::UiState;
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
    pub living:
        Query<'w, 's, &'static crate::mm6::game::actors::Actor, Without<crate::mm6::game::actors::combat::ActorDead>>,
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

// MM6 0x45B8A0 scans a 100-pixel strip across the full height of the
// 460-pixel world view. Probe visible candidate points instead of reading
// the GPU depth buffer back to the CPU.
fn in_search_strip(ndc: Vec3) -> bool {
    ndc.x.abs() <= 100. / 460. && ndc.y.abs() <= 1. && (0.0..=1.0).contains(&ndc.z)
}

/// The dying animation shares a padded canvas with the standing frames.
/// Scan opaque runs from the feet up, including the ends of each run so
/// partial cover and the edge of the search strip can expose a body.
fn search_body(
    mask: &super::AlphaMask,
    center: Vec3,
    right: Vec3,
    half_height: f32,
    mut visible: impl FnMut(Vec3) -> Option<f32>,
) -> Option<f32> {
    let width = mask.width as usize;
    if width == 0 {
        return None;
    }
    for (y, row) in mask.data.chunks_exact(width).enumerate().rev() {
        let v = (y as f32 + 0.5) / mask.height as f32;
        let line = center + Vec3::Y * ((1. - 2. * v) * half_height);
        let mut x = 0;
        while let Some(offset) = row[x..].iter().position(|&solid| solid) {
            let start = x + offset;
            x = start + row[start..].iter().take_while(|&&solid| solid).count();
            for pixel in [(start + x) / 2, start, x - 1] {
                let u = (pixel as f32 + 0.5) / width as f32;
                if let Some(t) = visible(line + right * (2. * u - 1.)) {
                    return Some(t);
                }
            }
        }
    }
    None
}

/// Detect click/interact on the nearest interactable in the world (decoration, NPC, or BSP face)
/// and push exactly one event. By finding the global nearest hit before pushing, this guarantees
/// only one UI can open per interaction — no stacking of events from overlapping targets.
pub(crate) fn world_interact_system(
    input: super::Controls,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: super::Pointer,
    mut params: WorldInteractParams,
    mut corpses: crate::mm6::game::actors::loot::Corpses,
    drops: Query<(
        Entity,
        &crate::mm6::game::actors::projectile::DropItem,
        &GlobalTransform,
    )>,
    mut commands: Commands,
    mut save: ResMut<crate::mm6::game::save::ActiveSave>,
    mut world: ResMut<crate::mm6::game::state::WorldState>,
    party: Res<crate::mm6::game::player::party::Party>,
    assets: Res<crate::mm6::assets::GameAssets>,
) {
    let Ok((cam_global, camera)) = params.camera_query.single() else {
        return;
    };
    let (key, click, gamepad) = check_interact_input(&input, &mouse);
    if !key && !click && !gamepad {
        return;
    }
    let origin = cam_global.translation();
    let dir = if click && !key && !gamepad {
        let Some(ray) = pointer.direction(camera, cam_global, &params.cfg) else {
            return;
        };
        ray
    } else {
        *cam_global.forward()
    };
    let search = super::search_pressed(input);
    let battle = params.ui.mode == super::UiMode::TurnBattle;
    // Search still only loots. A click can aim at a live hostile without
    // activating a doorway or opening dialogue behind it.
    if battle && !search && !click {
        return;
    }
    let range = if search {
        MAX_INTERACT_RANGE
    } else if battle {
        params
            .cfg
            .draw_distance
            .min(openmm_data::assets::monsters::behavior::PURSUIT)
    } else {
        params.cfg.draw_distance
    };
    let occluder_t = params
        .occluder_faces
        .as_mut()
        .map(|of| of.min_hit_t_max(origin, dir, range))
        .unwrap_or(f32::MAX);

    let mut probe = |point: Vec3| {
        if !search
            || (point - origin).dot(dir) <= 0.
            || point.distance_squared(origin) >= range * range
            || !camera.world_to_ndc(cam_global, point).is_some_and(in_search_strip)
        {
            return None;
        }
        let ray = (point - origin).try_normalize()?;
        let limit = params
            .occluder_faces
            .as_mut()
            .map_or(range, |of| of.min_hit_t_max(origin, ray, range));
        Some((ray, limit))
    };

    // Find the single nearest hit across all interactable types.
    enum Hit {
        Item(Entity, openmm_data::save::inventory::rewards::LootItem, Option<usize>),
        Face(u16, Option<String>, Vec3),
        /// Carries (event_id, billboard_index, display_name)
        Decoration(u16, Option<u16>, usize, Option<String>, Vec3),
        Npc(i16, String),
        Monster(Entity, String),
    }
    let mut nearest: Option<(f32, Hit)> = None;

    if !battle && let Some(faces) = params.clickable_faces.as_ref() {
        for face in &faces.faces {
            if let Some(t) = face.hit_distance(origin, dir, occluder_t).or_else(|| {
                let (ray, limit) = probe(face.center())?;
                face.hit_distance(origin, ray, limit)
            }) && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                let name = resolve_event_name(face.event_id, params.map_events.as_deref());
                nearest = Some((t, Hit::Face(face.event_id, name, face.center())));
            }
        }
    }

    let mut sprite_hit = |center: Vec3, half_w: f32, half_h: f32, mask: Option<&super::AlphaMask>, body: bool| {
        let rotation = facing_rotation(origin, dir, center);
        let hit =
            |ray, limit| billboard_hit_test(origin, ray, center, rotation, half_w, half_h, mask).filter(|&t| t < limit);
        hit(dir, occluder_t).or_else(|| {
            if !search {
                return None;
            }
            let mut visible = |point| {
                let (ray, limit) = probe(point)?;
                hit(ray, limit)
            };
            if body && let Some(mask) = mask {
                return search_body(mask, center, rotation * Vec3::X * half_w, half_h, visible);
            }
            [0., -0.5, 0.5]
                .into_iter()
                .find_map(|y| visible(center + Vec3::Y * (half_h * y)))
        })
    };

    // Spatially gated pass over billboard entities. The spatial index already
    // narrows the candidate list to entities whose cell overlaps the interact
    // range, so the heavy matrix + polygon + mask work here only runs for a
    // handful of nearby entities instead of every `WorldEntity` on the map.
    for entity in params.spatial.query_radius(origin.x, origin.z, range) {
        if battle
            && !search
            && !params
                .living
                .get(entity)
                .is_ok_and(|actor| actor.hostile && actor.hp > 0)
        {
            continue;
        }
        if let Ok((info, g_tf, sheet_opt)) = params.decorations.get(entity) {
            if battle || info.hidden || (search && info.event_id == 0 && info.global_event.is_none()) {
                continue;
            }
            let center = g_tf.translation();
            if origin.distance_squared(center) > range * range {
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
            if let Some(t) = sprite_hit(center, half_w, half_h, mask, false)
                && t < range
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                let name = info.interaction_label(params.map_events.as_deref());
                nearest = Some((
                    t,
                    Hit::Decoration(info.event_id, info.global_event, info.billboard_index, name, center),
                ));
            }
            continue;
        }

        // Space searches bodies and talks to friendly NPCs. Never turn a
        // failed search into a targeted attack against a living actor.
        if search
            && let Ok(actor) = params.living.get(entity)
            && (battle || actor.hostile || !params.npcs.contains(entity))
        {
            continue;
        }
        let reach = if battle { range } else { MAX_INTERACT_RANGE };
        if let Ok((info, g_tf, sheet)) = params.npcs.get(entity) {
            // MM6.exe 0x45BC45 checks for a corpse before testing dialogue eligibility.
            if info.npc_id == 0 && params.living.get(entity).is_ok_and(|actor| !actor.hostile) {
                continue;
            }
            let center = g_tf.translation();
            if origin.distance_squared(center) > reach * reach {
                continue;
            }
            let Some((center, sw, sh)) = sheet.display_bounds(center) else {
                continue;
            };
            if let Some(t) = sprite_hit(
                center,
                sw / 2.,
                sh / 2.,
                sheet.current_mask.as_deref(),
                !params.living.contains(entity),
            ) && t < reach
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
            if origin.distance_squared(center) > reach * reach {
                continue;
            }
            let Some((center, sw, sh)) = sheet.display_bounds(center) else {
                continue;
            };
            if let Some(t) = sprite_hit(
                center,
                sw / 2.,
                sh / 2.,
                sheet.current_mask.as_deref(),
                !params.living.contains(entity),
            ) && t < reach
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                nearest = Some((t, Hit::Monster(entity, info.name.clone())));
            }
        }
    }

    for (entity, item, tf) in drops.iter().filter(|_| !battle || search) {
        if let Some(t) = item
            .hit_distance(origin, dir, tf.translation(), MAX_INTERACT_RANGE.min(occluder_t))
            .or_else(|| {
                let (ray, limit) = probe(tf.translation())?;
                item.hit_distance(origin, ray, tf.translation(), limit)
            })
            && nearest.as_ref().is_none_or(|n| t < n.0)
        {
            nearest = Some((t, Hit::Item(entity, item.item, item.slot)));
        }
    }
    let now = params.time.elapsed_secs_f64();
    match nearest {
        Some((_, Hit::Item(entity, id, slot))) => {
            if crate::mm6::game::events::scripting::progress::take_ground_item(
                &mut save, &mut world, &party, &assets, id, slot,
            ) {
                corpses.sounds.play(crate::mm6::screens::FeedbackSound::ItemPickedUp);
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
            } else if !search
                && (battle || dist < MAX_INTERACT_RANGE)
                && let Some(mut ke) = params.attacks
            {
                ke.write(Turn::Attack(Some(entity)));
            }
        }
        None => {
            if click
                && !key
                && !gamepad
                && let Some(item) = save.party.cursor_loot()
                && crate::mm6::game::actors::projectile::ground::throw_item(
                    &mut commands,
                    &assets,
                    &mut world.game_vars,
                    item,
                    origin,
                    dir,
                )
            {
                save.party.surrender_cursor_item(item.id());
            }
        }
    }
}

/// Fire EVT events when the player enters a decoration's trigger radius.
/// Only fires on the rising edge (entering range), not while staying in range.
pub(crate) fn decoration_proximity_system(
    player_query: Query<&Transform, With<Player>>,
    mut triggers: Query<
        (&GlobalTransform, &mut DecorationTrigger),
        Without<crate::mm6::game::events::scripting::decorations::Hidden>,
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

#[cfg(test)]
mod tests;
