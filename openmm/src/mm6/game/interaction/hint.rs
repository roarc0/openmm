use bevy::prelude::*;

use crate::mm6::game::events::MapEvents;
use crate::mm6::game::map::indoor::OccluderFaces;
use crate::mm6::game::map::spatial_index::EntitySpatialIndex;
use crate::mm6::game::player::PlayerCamera;
use crate::mm6::game::sprites::loading::SpriteSheet;
use crate::mm6::game::ui::UiState;

use super::clickable;
use super::raycast::{billboard_hit_test, resolve_event_name};
use super::{DecorationInfo, MAX_INTERACT_RANGE, MonsterInteractable, NpcInteractable, facing_rotation};
use crate::system::config::GameConfig;

/// Show the nearest interactive object's name in the footer — pixel-accurate for all types.
pub(crate) fn hover_hint_system(
    pointer: super::Pointer,
    camera_query: Query<(&GlobalTransform, &Camera), With<PlayerCamera>>,
    clickable_faces: Option<Res<clickable::Faces>>,
    mut occluder_faces: Option<ResMut<OccluderFaces>>,
    decorations: Query<(&DecorationInfo, &GlobalTransform, Option<&SpriteSheet>)>,
    npcs: Query<(&NpcInteractable, &GlobalTransform, &SpriteSheet)>,
    monsters: Query<(&MonsterInteractable, &GlobalTransform, &SpriteSheet)>,
    drops: Query<(&super::DropItem, &GlobalTransform)>,
    assets: Res<crate::mm6::assets::GameAssets>,
    spatial: Res<EntitySpatialIndex>,
    map_events: Option<Res<MapEvents>>,
    mut footer: ResMut<UiState>,
    ui_hovered: Option<Res<crate::mm6::screens::runtime::ScreenUiHovered>>,
    cfg: Res<GameConfig>,
    #[cfg(feature = "perf_log")] mut perf: ResMut<crate::mm6::screens::debug::perf_log::PerfCounters>,
) {
    #[cfg(feature = "perf_log")]
    let _start = crate::mm6::screens::debug::perf_log::perf_start();

    let ui_hovered = ui_hovered.as_ref().map(|r| r.0).unwrap_or(false);
    let Ok((cam_global, camera)) = camera_query.single() else {
        return;
    };
    let origin = cam_global.translation();
    let Some(dir) = pointer.direction(camera, cam_global, &cfg) else {
        if !ui_hovered {
            footer.footer.clear();
        }
        return;
    };
    let occluder_t = occluder_faces
        .as_mut()
        .map(|of| of.min_hit_t_max(origin, dir, cfg.draw_distance))
        .unwrap_or(f32::MAX);

    let mut nearest: Option<(f32, String)> = None;

    // BSP faces (outdoor buildings) — capped to same arm's reach as billboards.
    if let Some(faces) = clickable_faces.as_ref() {
        for face in &faces.faces {
            #[cfg(feature = "perf_log")]
            {
                perf.hover_face_tests += 1;
            }
            if let Some(t) = face.hit_distance(origin, dir, occluder_t)
                && nearest.as_ref().is_none_or(|n| t < n.0)
                && let Some(name) = resolve_event_name(face.event_id, map_events.as_deref())
            {
                nearest = Some((t, name));
            }
        }
    }

    let max_range_sq = MAX_INTERACT_RANGE * MAX_INTERACT_RANGE;

    // Billboard entities — spatial index narrows to the interact cell block,
    // then the same per-entity hit test runs as before.
    for entity in spatial.query_radius(origin.x, origin.z, MAX_INTERACT_RANGE) {
        #[cfg(feature = "perf_log")]
        {
            perf.hover_candidates += 1;
        }
        if let Ok((info, g_tf, sheet_opt)) = decorations.get(entity) {
            let center = g_tf.translation();
            if origin.distance_squared(center) > max_range_sq {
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
                && t < MAX_INTERACT_RANGE
                && (nearest.is_none() || t < nearest.as_ref().unwrap().0)
                && (info.event_id > 0 || info.global_event.is_some())
            {
                let name = info.interaction_label(map_events.as_deref());

                if let Some(name) = name {
                    nearest = Some((t, name));
                }
            }
            continue;
        }

        if let Ok((info, g_tf, sheet)) = npcs.get(entity) {
            let center = g_tf.translation();
            if origin.distance_squared(center) > max_range_sq {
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
                && (nearest.is_none() || t < nearest.as_ref().unwrap().0)
            {
                nearest = Some((t, info.name.clone()));
            }
            continue;
        }

        if let Ok((info, g_tf, sheet)) = monsters.get(entity) {
            let center = g_tf.translation();
            if origin.distance_squared(center) > max_range_sq {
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
                && (nearest.is_none() || t < nearest.as_ref().unwrap().0)
            {
                nearest = Some((t, info.name.clone()));
            }
        }
    }

    let limit = nearest.as_ref().map_or(occluder_t, |(t, _)| t.min(occluder_t));
    let name = super::nearest_drop(&drops, origin, dir, limit)
        .and_then(|id| assets.data().items_table.as_ref()?.get(id))
        .map(|item| item.name.as_str())
        .or_else(|| nearest.as_ref().map(|(_, name)| name.as_str()));
    match name {
        Some(name) => footer.footer.set(name),
        // Don't clear footer when a screen UI element is being hovered —
        // the screen system owns the hint text in that case.
        None => {
            if !ui_hovered {
                footer.footer.clear();
            }
        }
    }

    #[cfg(feature = "perf_log")]
    {
        perf.time_hover_hint_us += crate::mm6::screens::debug::perf_log::perf_elapsed_us(_start);
    }
}

#[test]
#[ignore = "uses installed MM6 item names"]
fn hover_names_the_nearest_reachable_drop() {
    use crate::mm6::{assets::GameAssets, game::actors::projectile::DropItem};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let db = assets.data().items_table.as_ref().unwrap();
    let names = [463, 301].map(|id| db.get(id).unwrap().name.clone());
    let mut app = App::new();
    app.insert_resource(assets)
        .init_resource::<GameConfig>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<UiState>()
        .add_systems(Update, hover_hint_system);
    #[cfg(feature = "perf_log")]
    app.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
    app.world_mut()
        .spawn((PlayerCamera, Camera::default(), GlobalTransform::IDENTITY));
    let mut drop_at = |item, slot, x, z| {
        app.world_mut()
            .spawn((
                DropItem {
                    item: openmm_data::save::inventory::rewards::LootItem::Fixed(item),
                    slot,
                    radius: 8.,
                },
                GlobalTransform::from_translation(Vec3::new(x, 0., z)),
            ))
            .id()
    };
    drop_at(301, None, 20., -50.);
    drop_at(463, Some(1), 0., -600.);
    let far = drop_at(301, None, 0., -200.);
    let near = drop_at(463, Some(0), 0., -100.);
    for (entity, name) in [(near, &names[0]), (far, &names[1])] {
        app.update();
        assert_eq!(app.world().resource::<UiState>().footer.text(), name);
        app.world_mut().despawn(entity);
    }
    app.update();
    assert_eq!(app.world().resource::<UiState>().footer.text(), "");
}
