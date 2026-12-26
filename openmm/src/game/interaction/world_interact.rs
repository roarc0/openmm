use bevy::prelude::*;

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

// MM6 0x45B8A0 scans a 100-pixel strip across the full height of the
// 460-pixel world view. Probe visible candidate points instead of reading
// the GPU depth buffer back to the CPU.
fn in_search_strip(ndc: Vec3) -> bool {
    ndc.x.abs() <= 100. / 460. && ndc.y.abs() <= 1. && (0.0..=1.0).contains(&ndc.z)
}

/// Detect click/interact on the nearest interactable in the world (decoration, NPC, or BSP face)
/// and push exactly one event. By finding the global nearest hit before pushing, this guarantees
/// only one UI can open per interaction — no stacking of events from overlapping targets.
pub(crate) fn world_interact_system(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    gamepads: Query<&Gamepad>,
    pointer: super::Pointer,
    mut params: WorldInteractParams,
    mut corpses: crate::game::actors::loot::Corpses,
    drops: Query<(Entity, &crate::game::actors::projectile::DropItem, &GlobalTransform)>,
    mut commands: Commands,
    mut save: ResMut<crate::game::save::ActiveSave>,
    mut world: ResMut<crate::game::state::WorldState>,
    party: Res<crate::game::player::party::Party>,
    assets: Res<crate::assets::GameAssets>,
) {
    let Ok((cam_global, camera)) = params.camera_query.single() else {
        return;
    };
    let (key, click, gamepad) = check_interact_input(&keys, &mouse, &gamepads);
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
    let search = keys.just_pressed(KeyCode::Space);
    let loot_only = params.ui.mode == super::UiMode::TurnBattle;
    let range = if search {
        MAX_INTERACT_RANGE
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
    if !loot_only && let Some(faces) = params.clickable_faces.as_ref() {
        for face in &faces.faces {
            let face_hit = |ray, limit: f32| {
                let t = ray_plane_intersect(origin, ray, face.normal, face.plane_dist)?;
                let hit = origin + ray * t;
                (t < MAX_INTERACT_RANGE && t <= limit + 0.01 && point_in_polygon(hit, &face.vertices, face.normal))
                    .then_some(t)
            };
            if let Some(t) = face_hit(dir, occluder_t).or_else(|| {
                let (ray, limit) = probe(face.center())?;
                face_hit(ray, limit)
            }) && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                let name = resolve_event_name(face.event_id, &params.map_events);
                nearest = Some((t, Hit::Face(face.event_id, name, face.center())));
            }
        }
    }

    let mut sprite_hit = |center: Vec3, half_w: f32, half_h: f32, mask: Option<&super::AlphaMask>| {
        let rotation = facing_rotation(origin, dir, center);
        let hit =
            |ray, limit| billboard_hit_test(origin, ray, center, rotation, half_w, half_h, mask).filter(|&t| t < limit);
        hit(dir, occluder_t).or_else(|| {
            if !search {
                return None;
            }
            [0., -0.5, 0.5].into_iter().find_map(|y| {
                let (ray, limit) = probe(center + Vec3::Y * (half_h * y))?;
                hit(ray, limit)
            })
        })
    };

    // Spatially gated pass over billboard entities. The spatial index already
    // narrows the candidate list to entities whose cell overlaps the interact
    // range, so the heavy matrix + polygon + mask work here only runs for a
    // handful of nearby entities instead of every `WorldEntity` on the map.
    for entity in params.spatial.query_radius(origin.x, origin.z, range) {
        if let Ok((info, g_tf, sheet_opt)) = params.decorations.get(entity) {
            if loot_only || info.hidden || (search && info.event_id == 0 && info.global_event.is_none()) {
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
            if let Some(t) = sprite_hit(center, half_w, half_h, mask)
                && t < range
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

        // Space searches bodies and talks to friendly NPCs. Never turn a
        // failed search into a targeted attack against a living actor.
        if search
            && let Ok(actor) = params.living.get(entity)
            && (loot_only || actor.hostile || !params.npcs.contains(entity))
        {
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
            if let Some(t) = sprite_hit(center, sw / 2., sh / 2., sheet.current_mask.as_deref())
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
            if let Some(t) = sprite_hit(center, sw / 2., sh / 2., sheet.current_mask.as_deref())
                && t < MAX_INTERACT_RANGE
                && nearest.as_ref().is_none_or(|n| t < n.0)
            {
                nearest = Some((t, Hit::Monster(entity, info.name.clone())));
            }
        }
    }

    for (entity, item, tf) in &drops {
        if let Some(t) = item
            .hit_distance(origin, dir, tf.translation(), MAX_INTERACT_RANGE.min(occluder_t))
            .or_else(|| {
                let (ray, limit) = probe(tf.translation())?;
                item.hit_distance(origin, ray, tf.translation(), limit)
            })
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
            } else if !search
                && dist < MAX_INTERACT_RANGE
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

#[test]
#[ignore = "uses installed MM6 item data"]
fn space_searches_below_crosshair_once_without_enter_or_click_side_effects() {
    use crate::game::{actors::projectile::DropItem, events::casting::learned_spell, state::WorldState};
    let mut app = learned_spell(12, 301, 2, 20);
    app.init_resource::<WorldState>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<EventQueue>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, world_interact_system);
    use bevy::camera::CameraProjection;
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    let mut drop_at = |x, y, z| {
        app.world_mut()
            .spawn((
                DropItem { item: 301, radius: 8. },
                GlobalTransform::from_translation(Vec3::new(x, y, z)),
            ))
            .id()
    };
    let hidden = drop_at(0., 40., -100.);
    let side = drop_at(60., 0., -100.);
    let near = drop_at(0., -60., -150.);
    let far = drop_at(0., -60., -240.);
    let distant = drop_at(0., 0., -600.);
    // The upper half is occluded. A center-only wall test would miss this.
    app.insert_resource(OccluderFaces::new(vec![crate::game::map::indoor::OccluderFaceInfo {
        normal: Vec3::Z,
        plane_dist: -50.,
        vertices: vec![
            Vec3::new(-40., 5., -50.),
            Vec3::new(40., 5., -50.),
            Vec3::new(40., 60., -50.),
            Vec3::new(-40., 60., -50.),
        ],
    }]));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_some());
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset_all();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(KeyCode::Space);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_none());
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
    app.update();
    for entity in [hidden, side, far, distant] {
        assert!(app.world().get::<DropItem>(entity).is_some());
    }
}
