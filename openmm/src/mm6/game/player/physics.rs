use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::game::map::collision::{BuildingColliders, TerrainHeightMap, sample_terrain_height};
use crate::mm6::game::player::{Player, PlayerPhysics, PlayerSettings};

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        // Collision resources (BuildingColliders, TerrainHeightMap, WaterMap)
        // are built during the loading pipeline so they're available at
        // spawn time for probe_ground_height (bridges, BSP floors).
        app.add_systems(
            Update,
            // Resolve ground contact before handling the landing.
            gravity_system
                .after(super::PlayerInputSet)
                .run_if(in_state(GameState::Game))
                .run_if(crate::mm6::game::ui::is_world_mode),
        );
    }
}

// MM6 party.bin starts with current/default height and current/default
// eye level (192, 192, 160, 160). The camera only needs the space above
// the eyes. Reserving a second eye height pushes feet below low passages.
const HEADROOM: f32 = super::STANDING_HEIGHT - super::EYE_HEIGHT;

/// Maximum terrain slope angle (radians) the player can stand on.
/// ~35 degrees — anything steeper slides the player downhill.
const MAX_SLOPE_ANGLE: f32 = 0.6;
/// How fast the player slides down steep slopes.
const SLOPE_SLIDE_SPEED: f32 = 4000.0;
/// Sample offset for terrain gradient calculation.
const SLOPE_SAMPLE_DIST: f32 = 32.0;

pub(super) fn gravity_system(
    air: Option<Res<super::air::AirMagic>>,
    time: Res<Time>,
    height_map: Option<Res<TerrainHeightMap>>,
    colliders: Option<Res<BuildingColliders>>,
    settings: Res<PlayerSettings>,
    world_state: Res<crate::mm6::game::state::WorldState>,
    mut query: Query<(&mut Transform, &mut PlayerPhysics), With<Player>>,
) {
    // Need at least one ground source
    if height_map.is_none() && colliders.is_none() {
        return;
    }

    let dt = time.delta_secs();

    for (mut player_transform, mut physics) in query.iter_mut() {
        // Gravity and floor clamping cancel at rest. Only propagate the final pose.
        let mut transform = *player_transform;
        let feet_y = transform.translation.y - settings.eye_height;

        let terrain_h = height_map
            .as_deref()
            .map(|hm| sample_terrain_height(&hm.heights, transform.translation.x, transform.translation.z))
            .unwrap_or(f32::MIN);
        let bsp_floor_h = colliders
            .as_deref()
            .and_then(|c| {
                c.floor_height_at(
                    transform.translation.x,
                    transform.translation.z,
                    feet_y,
                    crate::mm6::game::map::collision::MAX_STEP_UP,
                )
            })
            .unwrap_or(f32::MIN);
        let ground_y = terrain_h.max(bsp_floor_h) + settings.eye_height;

        // Ceiling clamp: prevent player from going above the lowest ceiling
        let ceiling_y = colliders
            .as_deref()
            .and_then(|c| {
                c.ceiling_height_at(
                    transform.translation.x,
                    transform.translation.z,
                    transform.translation.y,
                    feet_y,
                )
            })
            .unwrap_or(f32::MAX);
        let max_eye_y = (ceiling_y - HEADROOM).max(ground_y);

        if world_state.player.fly_mode {
            physics.vertical_velocity = 0.0;
            physics.on_ground = false;
            if transform.translation.y < ground_y {
                transform.translation.y = ground_y;
                physics.on_ground = true;
            }
            if transform.translation.y > max_eye_y {
                transform.translation.y = max_eye_y;
            }
        } else {
            // Integrate over the frame. Using only the final velocity erases
            // takeoff when a long frame spans the apex of a jump.
            let initial = physics.vertical_velocity;
            physics.vertical_velocity -= settings.gravity * dt;
            let mut rise = (initial + physics.vertical_velocity) * 0.5 * dt;
            if air.as_ref().is_some_and(|a| a.feather && a.leap == Vec3::ZERO) {
                physics.vertical_velocity = physics.vertical_velocity.max(-settings.speed);
                rise = rise.max(-settings.speed * dt);
            }
            transform.translation.y += rise;

            // Ground snapping is for landings. At high FPS the first upward
            // step can be smaller than the two-unit contact tolerance.
            if transform.translation.y < ground_y
                || (physics.vertical_velocity <= 0. && transform.translation.y - ground_y < 2.0)
            {
                transform.translation.y = ground_y;
                physics.vertical_velocity = 0.0;
                physics.on_ground = true;
            } else {
                physics.on_ground = false;
            }

            // Ceiling clamp
            if transform.translation.y > max_eye_y {
                transform.translation.y = max_eye_y;
                physics.vertical_velocity = 0.0;
            }

            // Slope sliding: only on outdoor terrain

            if physics.on_ground
                && let Some(ref hm) = height_map
            {
                let px = transform.translation.x;
                let pz = transform.translation.z;
                let h_xp = sample_terrain_height(&hm.heights, px + SLOPE_SAMPLE_DIST, pz);
                let h_xn = sample_terrain_height(&hm.heights, px - SLOPE_SAMPLE_DIST, pz);
                let h_zp = sample_terrain_height(&hm.heights, px, pz + SLOPE_SAMPLE_DIST);
                let h_zn = sample_terrain_height(&hm.heights, px, pz - SLOPE_SAMPLE_DIST);

                let grad_x = (h_xp - h_xn) / (2.0 * SLOPE_SAMPLE_DIST);
                let grad_z = (h_zp - h_zn) / (2.0 * SLOPE_SAMPLE_DIST);
                let slope = (grad_x * grad_x + grad_z * grad_z).sqrt();

                if slope > MAX_SLOPE_ANGLE.tan() {
                    let slide_strength = (slope - MAX_SLOPE_ANGLE.tan()) * SLOPE_SLIDE_SPEED * dt;
                    let grad_len = slope.max(0.001);
                    transform.translation.x -= (grad_x / grad_len) * slide_strength;
                    transform.translation.z -= (grad_z / grad_len) * slide_strength;
                }
            }
        }
        player_transform.set_if_neq(transform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goblinwatch_corridor_preserves_standing_height_and_limits_ascent() {
        use crate::mm6::game::map::collision::{CollisionTriangle, build_indoor_colliders};
        let surface = |y| {
            CollisionTriangle::new(
                Vec3::new(-100., y, -100.),
                Vec3::new(100., y, -100.),
                Vec3::new(0., y, 100.),
            )
        };
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::mm6::game::state::WorldState>()
            .init_resource::<PlayerSettings>()
            .insert_resource(build_indoor_colliders(vec![], vec![surface(0.)], vec![surface(256.)]))
            .add_systems(Update, gravity_system);
        let eye = app.world().resource::<PlayerSettings>().eye_height;
        let id = app
            .world_mut()
            .spawn((Player, PlayerPhysics::default(), Transform::from_xyz(0., eye, 0.)))
            .id();
        for fly in [false, true] {
            app.world_mut()
                .resource_mut::<crate::mm6::game::state::WorldState>()
                .player
                .fly_mode = fly;
            for (height, expected) in [(eye, eye), (250., 224.)] {
                app.world_mut().get_mut::<Transform>(id).unwrap().translation.y = height;
                app.update();
                assert_eq!(app.world().get::<Transform>(id).unwrap().translation.y, expected);
            }
        }
    }

    #[test]
    fn gravity_leaves_grounded_transforms_clean() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.insert_resource(time)
            .init_resource::<crate::mm6::game::state::WorldState>()
            .init_resource::<PlayerSettings>()
            .insert_resource(TerrainHeightMap {
                heights: vec![0; 128 * 128],
            })
            .add_systems(Update, gravity_system);
        let id = app
            .world_mut()
            .spawn((Player, PlayerPhysics::default(), Transform::default()))
            .id();
        app.update();
        let pose = |app: &App| app.world().entity(id).get_ref::<Transform>().unwrap().last_changed();
        let settled = pose(&app);
        assert!(app.world().get::<PlayerPhysics>(id).unwrap().on_ground);
        app.update();
        assert_eq!(settled, pose(&app));
    }
}
