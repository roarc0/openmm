use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::map::outdoor::continent::{Scenery, SceneryCopy};
use crate::mm6::game::map::spatial_index::SpatialIndexSet;

pub mod loading;
pub mod material;
pub(crate) mod shadows;
pub mod tint_buffer;

// Future modules:
// pub mod loot;

// --- Shared components for all world entities ---

/// All world entities that are spawned from map data.
#[derive(Component)]
pub struct WorldEntity;

/// What kind of world entity this is.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub enum EntityKind {
    /// Static decoration: trees, rocks, fountains, etc. Single sprite, no behavior.
    Decoration,
    /// Interactive NPC: has dialogue, directional sprites, idle animations.
    Npc,
    /// Monster: directional sprites, multiple animation states, can be killed and looted.
    Monster,
}

/// Billboard rendering: entity always faces the camera.
#[derive(Component)]
pub struct Billboard;

/// Fixed facing direction in world space (radians, Y-axis rotation).
/// Used by directional decorations (e.g. ships) whose displayed sprite depends
/// on the camera angle relative to this facing. Actor entities use Actor.facing_yaw instead.
#[derive(Component)]
pub struct FacingYaw(pub f32);

/// Animation state for entities that have multiple frames.
#[derive(Component, Debug, Clone, PartialEq, Eq, Default)]
pub enum AnimationState {
    #[default]
    Idle,
    Walking,
    Attacking,
    Hit,
    Dying,
    Dead,
}

/// Marks a billboard sprite that is itself a light source (torch, campfire, brazier, etc.).
/// The lighting tint system skips these entities so the fire/flame texture stays at full
/// brightness regardless of time of day or dungeon ambient.
#[derive(Component)]
pub struct SelfLit;

/// Visibility flicker for torches, candles, and similar decorations.
/// Toggles Visibility at a fixed rate; runs after distance_culling so out-of-range
/// entities stay hidden even when "lit".
///
/// Stateless: lit/unlit is computed from `Time::elapsed_secs()` + a per-entity
/// phase, so `flicker_system` never writes the component. Only `Visibility` is
/// mutated, and only when a torch is currently unlit.
#[derive(Component)]
pub struct DecorFlicker {
    /// Toggles per second.
    pub rate: f32,
    /// Phase offset (in toggle units, not seconds) so nearby torches don't
    /// flicker in sync. Kept in 0..1.
    phase: f32,
}

impl DecorFlicker {
    pub fn new(rate: f32, phase_offset: f32) -> Self {
        Self {
            rate,
            phase: phase_offset.rem_euclid(1.0),
        }
    }

    /// Deterministic lit state at a given elapsed time.
    fn lit(&self, elapsed: f32) -> bool {
        if self.rate <= 0.0 {
            return true;
        }
        // Toggle count since t=0, offset by the per-entity phase. Even → lit.
        let toggles = (elapsed * self.rate + self.phase).floor() as i64;
        toggles & 1 == 0
    }
}

// --- Helpers ---

/// Only the sun-facing copy casts. The visible quad follows the camera.
pub fn apply_shadow_config(commands: &mut Commands, entity: Entity, cast_shadows: bool) {
    let mut sprite = commands.entity(entity);
    sprite.insert((bevy::light::NotShadowReceiver, bevy::light::NotShadowCaster));
    if cast_shadows {
        sprite.insert(shadows::CastSpriteShadow);
    }
}

/// Compute a yaw that keeps billboard planes parallel to the camera direction.
/// Uses `-camera_forward` projected to XZ so orientation does not depend on
/// entity position (approaching does not cause turning).
pub(crate) fn camera_parallel_yaw(cam_forward: Vec3) -> f32 {
    let mut x = -cam_forward.x;
    let mut z = -cam_forward.z;
    if x * x + z * z <= f32::EPSILON {
        // Degenerate forward vector; keep deterministic fallback.
        x = 0.0;
        z = 1.0;
    }
    x.atan2(z)
}

const CLOSE_BLEND_START_DIST_SQ: f32 = 24.0 * 24.0;
const CLOSE_BLEND_END_DIST_SQ: f32 = 96.0 * 96.0;

fn angle_lerp_shortest(from: f32, to: f32, t: f32) -> f32 {
    let delta = (to - from + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    from + delta * t.clamp(0.0, 1.0)
}

/// Compute billboard yaw with close-range stabilization and far-range classic facing.
/// Near the camera this stays parallel to view direction; farther away it faces the
/// camera position to keep panning behavior closer to MM6 feel.
pub(crate) fn billboard_face_yaw(cam_pos: Vec3, cam_forward: Vec3, center: Vec3) -> f32 {
    let to_cam = cam_pos - center;
    let dist_sq = to_cam.x * to_cam.x + to_cam.z * to_cam.z;

    if dist_sq <= CLOSE_BLEND_START_DIST_SQ {
        camera_parallel_yaw(cam_forward)
    } else if dist_sq >= CLOSE_BLEND_END_DIST_SQ {
        to_cam.x.atan2(to_cam.z)
    } else {
        let t = (dist_sq - CLOSE_BLEND_START_DIST_SQ) / (CLOSE_BLEND_END_DIST_SQ - CLOSE_BLEND_START_DIST_SQ);
        angle_lerp_shortest(camera_parallel_yaw(cam_forward), to_cam.x.atan2(to_cam.z), t)
    }
}

/// Quantize billboard yaw so tiny camera jitter doesn't dirty every Transform.
pub(crate) fn quantize_billboard_yaw(raw_yaw: f32) -> f32 {
    (raw_yaw * 128.0 / std::f32::consts::TAU).round() * std::f32::consts::TAU / 128.0
}

/// Compute stable billboard rotation with near/far blended yaw.
pub(crate) fn billboard_face_rotation(cam_pos: Vec3, cam_forward: Vec3, center: Vec3) -> Quat {
    Quat::from_rotation_y(quantize_billboard_yaw(billboard_face_yaw(cam_pos, cam_forward, center)))
}

// --- Plugin ---

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        shadows::register(app);
        // Distance culling now lives in `spatial_index::rebuild_and_cull` so
        // the grid build and the per-entity visibility write share a single
        // iteration. Everything here runs after that set.
        app.add_systems(
            Update,
            loading::resize_actors
                .after(SpatialIndexSet)
                .run_if(in_state(GameState::Game)),
        );
        app.add_systems(
            Update,
            (
                flicker_system.run_if(crate::mm6::game::ui::is_world_mode),
                loading::update_sprite_sheets,
                billboard_face_camera,
            )
                .chain()
                .after(SpatialIndexSet)
                .run_if(in_state(GameState::Game))
                .run_if(crate::mm6::game::ui::combat_view),
        );
    }
}

/// Toggle visibility for flickering decorations (torches, candles, etc.).
/// Runs after `SpatialIndexSet` (which performs distance culling): when
/// unlit it forces Hidden; when lit it leaves whatever the cull set, so
/// out-of-range entities stay hidden.
fn flicker_system(
    cfg: Res<crate::system::config::GameConfig>,
    time: Res<Time>,
    mut query: Query<(&DecorFlicker, &mut Visibility, Has<SelfLit>)>,
    #[cfg(feature = "perf_log")] mut perf: ResMut<crate::mm6::screens::debug::perf_log::PerfCounters>,
) {
    #[cfg(feature = "perf_log")]
    let _start = crate::mm6::screens::debug::perf_log::perf_start();

    let elapsed = time.elapsed_secs();
    for (flicker, mut vis, self_lit) in query.iter_mut() {
        if cfg.flicker && self_lit {
            continue;
        }
        #[cfg(feature = "perf_log")]
        {
            perf.flicker_iter += 1;
        }
        if !flicker.lit(elapsed) {
            if *vis != Visibility::Hidden {
                #[cfg(feature = "perf_log")]
                {
                    perf.flicker_writes += 1;
                }
            }
            vis.set_if_neq(Visibility::Hidden);
        }
    }

    #[cfg(feature = "perf_log")]
    {
        perf.time_flicker_us += crate::mm6::screens::debug::perf_log::perf_elapsed_us(_start);
    }
}

/// Rotate visible billboard entities to face the camera (Y-axis only, stays upright).
/// Only processes visible entities — distance_culling already hides far ones.
/// Skips entities with SpriteSheet (those are handled by update_sprite_sheets).
fn billboard_face_camera(
    camera_query: Query<&GlobalTransform, With<crate::mm6::game::player::PlayerCamera>>,
    mut last_view: Local<Option<(Vec3, Vec3)>>,
    mut near_scenery: Local<bool>,
    mut billboard_query: Query<
        (&mut Transform, Ref<GlobalTransform>, Ref<Visibility>),
        (With<Billboard>, Without<loading::SpriteSheet>, Without<SceneryCopy>),
    >,
    roots: Query<(&Scenery, Ref<Transform>, Ref<Visibility>), (Without<Billboard>, Without<SceneryCopy>)>,
    groups: Query<(Ref<Children>, Ref<Visibility>)>,
    mut copies: Query<&mut Transform, With<SceneryCopy>>,
    #[cfg(feature = "perf_log")] mut perf: ResMut<crate::mm6::screens::debug::perf_log::PerfCounters>,
) {
    #[cfg(feature = "perf_log")]
    let _start = crate::mm6::screens::debug::perf_log::perf_start();

    let Ok(camera_gt) = camera_query.single() else {
        return;
    };
    let cam_pos = camera_gt.translation();
    let cam_forward = camera_gt.forward().as_vec3();

    let view = (cam_pos, cam_forward);
    let previous = last_view.replace(view);
    let view_changed = previous != Some(view);
    // Far yaw depends only on horizontal camera position. Remember whether
    // any static copy was in the close blend when we last moved.
    let moved = previous.is_none_or(|(pos, _)| pos.xz() != cam_pos.xz());
    if moved {
        *near_scenery = false;
    }
    let refresh_scenery = moved || (view_changed && *near_scenery);
    for (mut transform, global_transform, vis) in billboard_query.iter_mut() {
        #[cfg(feature = "perf_log")]
        {
            perf.billboard_iter += 1;
        }
        if *vis == Visibility::Hidden {
            continue;
        }
        // Re-evaluate newly revealed sprites even when the camera is stationary.
        if !view_changed && !global_transform.is_changed() && !vis.is_changed() && !transform.is_changed() {
            continue;
        }
        let new_rot = billboard_face_rotation(cam_pos, cam_forward, global_transform.translation());
        if transform.rotation != new_rot {
            transform.rotation = new_rot;
            #[cfg(feature = "perf_log")]
            {
                perf.billboard_rot_writes += 1;
            }
        }
    }

    // Parked maps have static, render-only copies. Check one root per map
    // instead of reading every tree's transform each frame. A crossing can
    // move or reveal a group before global transforms propagate in PostUpdate.
    for (scenery, root, visibility) in &roots {
        if *visibility == Visibility::Hidden {
            continue;
        }
        let Ok((children, group)) = groups.get(scenery.0) else {
            continue;
        };
        if *group == Visibility::Hidden
            || !(refresh_scenery
                || root.is_changed()
                || visibility.is_changed()
                || group.is_changed()
                || children.is_changed())
        {
            continue;
        }
        let mut sprites = copies.iter_many_mut(children.iter()).matched();
        while let Some(mut transform) = sprites.fetch_next() {
            let center = root.translation + transform.translation;
            if (cam_pos - center).xz().length_squared() < CLOSE_BLEND_END_DIST_SQ {
                *near_scenery = true;
            }
            let rotation = billboard_face_rotation(cam_pos, cam_forward, center);
            #[cfg(feature = "perf_log")]
            {
                perf.billboard_iter += 1;
                perf.billboard_rot_writes += u32::from(transform.rotation != rotation);
            }
            if transform.rotation != rotation {
                transform.rotation = rotation;
            }
        }
    }

    #[cfg(feature = "perf_log")]
    {
        perf.time_billboard_face_us += crate::mm6::screens::debug::perf_log::perf_elapsed_us(_start);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revealed_billboards_face_a_stationary_camera() {
        let mut app = App::new();
        #[cfg(feature = "perf_log")]
        app.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
        app.add_systems(Update, billboard_face_camera);
        app.world_mut()
            .spawn((crate::mm6::game::player::PlayerCamera, GlobalTransform::IDENTITY));
        let center = Vec3::X * 500.0;
        let sprite = app
            .world_mut()
            .spawn((
                Billboard,
                Transform::default(),
                GlobalTransform::from_translation(center),
                Visibility::Hidden,
            ))
            .id();
        app.update();
        app.update();
        app.world_mut().entity_mut(sprite).insert(Visibility::Inherited);
        app.update();
        assert_eq!(
            app.world().get::<Transform>(sprite).unwrap().rotation,
            billboard_face_rotation(Vec3::ZERO, Vec3::NEG_Z, center)
        );
    }

    #[test]
    fn parked_scenery_skips_hidden_maps_and_tracks_crossings() {
        let mut app = App::new();
        #[cfg(feature = "perf_log")]
        app.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
        app.add_systems(Update, billboard_face_camera);
        let world = app.world_mut();
        world.spawn((crate::mm6::game::player::PlayerCamera, GlobalTransform::IDENTITY));
        let root = world
            .spawn((Transform::from_xyz(500., 0., 0.), Visibility::Hidden))
            .id();
        let group = world
            .spawn((ChildOf(root), Transform::default(), Visibility::Inherited))
            .id();
        world.entity_mut(root).insert(Scenery(group));
        let tree = world
            .spawn((
                ChildOf(group),
                Billboard,
                SceneryCopy,
                Transform::default(),
                Visibility::Inherited,
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<Transform>(tree).unwrap().rotation, Quat::IDENTITY);
        app.world_mut().entity_mut(root).insert(Visibility::Inherited);
        app.update();
        let facing = |x| billboard_face_rotation(Vec3::ZERO, Vec3::NEG_Z, Vec3::X * x);
        assert_eq!(app.world().get::<Transform>(tree).unwrap().rotation, facing(500.));
        app.world_mut().entity_mut(group).insert(Visibility::Hidden);
        app.world_mut().get_mut::<Transform>(root).unwrap().translation.x = -500.;
        app.update();
        assert_eq!(app.world().get::<Transform>(tree).unwrap().rotation, facing(500.));
        app.world_mut().entity_mut(group).insert(Visibility::Inherited);
        app.update();
        assert_eq!(app.world().get::<Transform>(tree).unwrap().rotation, facing(-500.));
    }

    #[test]
    fn flicker_starts_lit_with_zero_phase() {
        let f = DecorFlicker::new(2.0, 0.0);
        assert!(f.lit(0.0));
    }

    #[test]
    fn flicker_toggles_at_rate() {
        // rate=2 ⇒ toggle every 0.5s. Starting lit at t=0.
        let f = DecorFlicker::new(2.0, 0.0);
        assert!(f.lit(0.0));
        assert!(f.lit(0.25));
        assert!(!f.lit(0.5));
        assert!(!f.lit(0.75));
        assert!(f.lit(1.0));
        assert!(f.lit(1.25));
        assert!(!f.lit(1.5));
    }

    #[test]
    fn flicker_phase_offsets_toggle_timing() {
        // rate=2, phase=0.5 ⇒ first toggle happens 0.25s earlier than with
        // phase=0 (since 0.25*2 + 0.5 == 1.0). Ensures neighbouring torches
        // with different phases don't flicker in lock-step.
        let zero = DecorFlicker::new(2.0, 0.0);
        let half = DecorFlicker::new(2.0, 0.5);
        assert!(zero.lit(0.0));
        assert!(half.lit(0.0));
        // t=0.25 — zero is still lit, half has just toggled off.
        assert!(zero.lit(0.25));
        assert!(!half.lit(0.25));
        // t=0.5 — zero just toggled off, half still off (2nd half of its dark period).
        assert!(!zero.lit(0.5));
        assert!(!half.lit(0.5));
        // t=0.75 — zero still off, half toggled back on.
        assert!(!zero.lit(0.75));
        assert!(half.lit(0.75));
    }

    #[test]
    fn flicker_phase_is_wrapped_to_unit_interval() {
        // phase_offset > 1.0 should wrap.
        let a = DecorFlicker::new(2.0, 0.25);
        let b = DecorFlicker::new(2.0, 1.25);
        let c = DecorFlicker::new(2.0, -0.75);
        for t in [0.0, 0.1, 0.3, 1.7] {
            assert_eq!(a.lit(t), b.lit(t));
            assert_eq!(a.lit(t), c.lit(t));
        }
    }

    #[test]
    fn flicker_rate_zero_is_always_lit() {
        let f = DecorFlicker::new(0.0, 0.123);
        assert!(f.lit(0.0));
        assert!(f.lit(1.0));
        assert!(f.lit(1e6));
    }

    #[test]
    fn flicker_is_stateless_pure() {
        // Same inputs must always return the same output — no timer drift.
        let f = DecorFlicker::new(3.5, 0.2);
        for _ in 0..100 {
            assert_eq!(f.lit(0.7), f.lit(0.7));
            assert_eq!(f.lit(42.123), f.lit(42.123));
        }
    }

    #[test]
    fn camera_parallel_yaw_uses_camera_forward_projection() {
        // Camera looks toward -Z => billboard faces +Z (yaw 0).
        let yaw = camera_parallel_yaw(Vec3::new(0.0, 0.0, -1.0));
        assert!((yaw - 0.0).abs() < 1e-6);
    }

    #[test]
    fn billboard_face_rotation_is_stable_when_very_close() {
        let cam_pos = Vec3::ZERO;
        let cam_forward = Vec3::new(0.0, 0.0, -1.0);
        // Both centers are within close-range stabilization zone.
        let a = billboard_face_rotation(cam_pos, cam_forward, Vec3::new(6.0, 0.0, 2.0));
        let b = billboard_face_rotation(cam_pos, cam_forward, Vec3::new(-8.0, 0.0, -3.0));
        assert_eq!(a, b);
    }

    #[test]
    fn camera_parallel_yaw_handles_degenerate_forward() {
        // Looking straight up/down produces zero XZ projection; keep deterministic yaw.
        let yaw = camera_parallel_yaw(Vec3::Y);
        assert!((yaw - 0.0).abs() < 1e-6);
    }

    #[test]
    fn billboard_face_yaw_transitions_to_camera_position_when_far() {
        let cam_pos = Vec3::ZERO;
        let cam_forward = Vec3::new(0.0, 0.0, -1.0);

        // Far sprite to the right: should mostly match classic camera-position yaw.
        let center = Vec3::new(400.0, 0.0, 0.0);
        let yaw = billboard_face_yaw(cam_pos, cam_forward, center);
        let expected = (cam_pos - center).x.atan2((cam_pos - center).z);
        assert!((yaw - expected).abs() < 0.05);
    }

    #[test]
    fn camera_quad_never_casts_directly() {
        let mut world = World::new();
        for enabled in [true, false] {
            let entity = world.spawn_empty().id();
            apply_shadow_config(&mut world.commands(), entity, enabled);
            world.flush();
            assert_eq!(world.get::<shadows::CastSpriteShadow>(entity).is_some(), enabled);
            assert!(world.get::<bevy::light::NotShadowCaster>(entity).is_some());
        }
    }
}
