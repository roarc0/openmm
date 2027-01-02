use super::super::controls::{Action, Controls};
use super::WaterWalking;
use crate::mm6::game::{
    events::reactions::{Kind, Reaction},
    player::party::Party,
};
use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::{GamepadAxis, GamepadInput};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::mm6::game::events::scripting::decorations::Hidden;
use crate::mm6::game::map::collision::{
    BuildingColliders, MAX_STEP_UP, TerrainHeightMap, WaterMap, sample_terrain_height,
};
use crate::mm6::game::spawn::WorldObstacle;
use crate::mm6::prepare::loading::PreparedIndoorWorld;
use crate::system::config::GameConfig;

use super::{MouseLookEnabled, Player, PlayerCamera, PlayerPhysics, PlayerSettings, SpeedMultiplier};
use crate::mm6::game::actors::Actor;

// --- Map collision bundle ---

/// All optional per-map collision resources bundled into a single SystemParam
/// to stay within Bevy's 16-parameter limit on system functions.
#[derive(SystemParam)]
pub(super) struct MapColliders<'w> {
    indoor_world: Option<Res<'w, PreparedIndoorWorld>>,
    height_map: Option<Res<'w, TerrainHeightMap>>,
    colliders: Option<Res<'w, BuildingColliders>>,
    door_colliders: Option<Res<'w, crate::mm6::game::map::indoor::DoorColliders>>,
    water_map: Option<Res<'w, WaterMap>>,
    water_walking: Option<Res<'w, WaterWalking>>,
}

// --- Gamepad helpers ---

const STICK_DEADZONE: f32 = 0.15;

fn apply_deadzone(value: f32) -> f32 {
    if value.abs() < STICK_DEADZONE {
        0.0
    } else {
        (value - STICK_DEADZONE.copysign(value)) / (1.0 - STICK_DEADZONE)
    }
}

/// Read the right stick, falling back to LeftZ/RightZ for unmapped controllers.
fn right_stick_with_fallback(gp: &Gamepad) -> Vec2 {
    let standard = gp.right_stick();
    if standard != Vec2::ZERO {
        return standard;
    }
    // Unmapped controllers (e.g. GameSir) report right stick as LeftZ/RightZ
    Vec2::new(
        gp.get(GamepadInput::Axis(GamepadAxis::LeftZ)).unwrap_or(0.0),
        gp.get(GamepadInput::Axis(GamepadAxis::RightZ)).unwrap_or(0.0),
    )
}

// --- Movement ---

pub(super) fn toggle_run_mode(input: Controls, mut world_state: ResMut<crate::mm6::game::state::WorldState>) {
    if input.just(Action::ToggleRun) {
        world_state.player.is_running = !world_state.player.is_running;
        info!("Run mode: {}", if world_state.player.is_running { "ON" } else { "OFF" });
    }
}

pub(super) fn toggle_fly_mode(
    input: Controls,
    physics_query: Query<&PlayerPhysics, With<Player>>,
    mut world_state: ResMut<crate::mm6::game::state::WorldState>,
) {
    let home = input.just(Action::Land);
    if home && !input.held(Action::Modifier) {
        world_state.player.fly_mode = false;
        world_state.game_vars.flying = false;
        return;
    }
    if home || input.just(Action::ToggleFly) {
        world_state.player.fly_mode = !world_state.player.fly_mode;
        info!("Fly mode: {}", if world_state.player.fly_mode { "ON" } else { "OFF" });
        // The ground flag still describes the frame before takeoff.
        return;
    }
    // Disengage fly when touching ground or a BSP floor surface
    if world_state.player.fly_mode
        && let Ok(physics) = physics_query.single()
        && physics.on_ground
    {
        world_state.player.fly_mode = false;
        info!("Fly mode: OFF (landed)");
    }
}

pub(super) fn toggle_mouse_look(
    input: Controls,
    cfg: Res<GameConfig>,
    mut mouse_look: ResMut<MouseLookEnabled>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if cfg.capslock_toggle_mouse_look && input.just(Action::MouseLook) {
        mouse_look.0 = !mouse_look.0;
        crate::mm6::game::ui::grab_cursor(&mut cursors, mouse_look.0);
        info!("Mouse look: {}", if mouse_look.0 { "ON" } else { "OFF" });
    }
}

/// Moves from `from` towards `dest` applying wall collision in substeps.
/// Each substep is at most `radius` units long, preventing tunnelling at high speeds.
fn move_with_substeps(
    from: Vec3,
    dest: Vec3,
    radius: f32,
    eye_height: f32,
    colliders: Option<&BuildingColliders>,
    door_colliders: Option<&crate::mm6::game::map::indoor::DoorColliders>,
) -> Vec3 {
    let movement = dest - from;
    let dist = movement.length();
    if dist < 0.001 {
        return from;
    }
    let steps = ((dist / radius).ceil() as u32).max(1);
    let step = movement / steps as f32;
    let mut pos = from;
    for _ in 0..steps {
        let step_start = pos; // saved for rollback if a door panel blocks this substep
        let step_dest = pos + step;
        if let Some(c) = colliders {
            pos = c.resolve_movement(pos, step_dest, radius, eye_height);
        } else {
            pos = step_dest;
        }
        // Pass `pos` (already resolved by static collider) as `to` — not `step_dest`.
        // Using step_dest here would override the static collider's push, letting the
        // player walk through static walls whenever the door collider has no active walls.
        if let Some(dc) = door_colliders {
            pos = dc.resolve_movement(step_start, pos, radius, eye_height);
            // Block movement into areas closed off by horizontal door panels (trapdoors, slabs).
            // If the new position intersects a closed panel, roll back this substep.
            let feet_y = pos.y - eye_height;
            if dc.blocks_entry(pos.x, pos.z, feet_y, pos.y, radius) {
                pos = step_start;
            }
        }
    }
    pos
}

type Obstacles<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static WorldObstacle, Option<&'static Actor>),
    (Without<Player>, Without<Hidden>),
>;

/// Push `pos` out of all `WorldObstacle` cylinders that overlap it in XZ.
///
/// Each obstacle is a vertical cylinder centred at `obs_tf.translation` with
/// the given radius. A Y-height guard skips obstacles whose centre is more
/// than `2 * eye_height` away vertically (different floors / aerial actors).
fn push_out_of_obstacles(mut pos: Vec3, player_radius: f32, eye_height: f32, obstacles: &Obstacles) -> Vec3 {
    for (obs_tf, obs, actor) in obstacles.iter() {
        if let Some(actor) = actor
            && actor.hp <= 0
        {
            continue;
        }
        let obs_pos = obs_tf.translation;
        if (obs_pos.y - pos.y).abs() > eye_height * 2.0 {
            continue;
        }
        let dx = pos.x - obs_pos.x;
        let dz = pos.z - obs_pos.z;
        let dist_sq = dx * dx + dz * dz;
        let min_dist = player_radius + obs.radius;
        if dist_sq < min_dist * min_dist && dist_sq > 0.001 {
            let dist = dist_sq.sqrt();
            let push = min_dist - dist;
            pos.x += dx / dist * push;
            pos.z += dz / dist * push;
        }
    }
    pos
}

pub(super) fn player_movement(
    air: Option<Res<super::air::AirMagic>>,
    input: Controls,
    time: Res<Time>,
    settings: Res<PlayerSettings>,
    cfg: Res<GameConfig>,
    world_state: Res<crate::mm6::game::state::WorldState>,
    speed_mul: Res<SpeedMultiplier>,
    controls: Option<Res<crate::mm6::game::controls::ControlSettings>>,
    (mut turn_progress, ui): (Local<f32>, Res<crate::mm6::game::ui::UiState>),
    mouse_look: Option<Res<MouseLookEnabled>>,
    map: MapColliders<'_>,
    obstacles: Obstacles,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    mut query: Query<(&mut Transform, &mut PlayerPhysics), With<Player>>,
) {
    // Read the movement axes.
    let mut gp_left = Vec2::ZERO;
    let jump = input.just(Action::Jump);
    for gp in input.pads.iter() {
        let [side, forward, _, _] = cfg.input.sticks(gp.left_stick(), right_stick_with_fallback(gp));
        gp_left.x += apply_deadzone(side);
        gp_left.y += apply_deadzone(forward);
    }
    let has_gamepad_input = gp_left != Vec2::ZERO
        || input.pads.iter().any(|pad| {
            [
                Action::Forward,
                Action::Backward,
                Action::StrafeLeft,
                Action::StrafeRight,
                Action::TurnLeft,
                Action::TurnRight,
                Action::FlyUp,
                Action::FlyDown,
            ]
            .iter()
            .any(|&action| pad.any_pressed(cfg.input.buttons(action).iter().copied()))
        });

    let Ok(cursor_options) = cursor_query.single() else {
        return;
    };
    // Flight controls remain active with a free cursor. Menus and the console
    // already block this system through game_input_active.
    let battle = ui.mode == crate::mm6::game::ui::UiMode::TurnBattle;
    let looking = mouse_look.as_ref().map_or(cfg.mouse_look, |m| m.0);
    if !battle
        && looking
        && !world_state.player.fly_mode
        && !has_gamepad_input
        && !jump
        && matches!(cursor_options.grab_mode, CursorGrabMode::None)
    {
        return;
    }

    let running = world_state.player.is_running ^ input.held(Action::Run);
    let scale = speed_mul.0 * cfg.movement_speed;
    let fly_speed = if running { settings.fly_speed } else { settings.speed } * scale;

    // turn_speed from config (degrees/sec → radians/sec)
    let turn_speed = cfg.turn_speed.to_radians();

    for (mut transform, mut physics) in query.iter_mut() {
        let left = input.held(Action::TurnLeft);
        let right = input.held(Action::TurnRight);
        let strafe = (!battle && !cfg.input.modern() && cfg.always_strafe && looking) || input.held(Action::Modifier);
        if !strafe && left != right {
            let sign = if left { 1. } else { -1. };
            let delta = turn_speed * time.delta_secs();
            let turn = if let Some(steps) = controls.as_ref().and_then(|c| c.turning.steps()) {
                let step = std::f32::consts::TAU / f32::from(steps);
                if input.just(Action::TurnLeft) || input.just(Action::TurnRight) {
                    *turn_progress = step;
                }
                *turn_progress += delta;
                let angle = (*turn_progress / step).floor() * step;
                *turn_progress -= angle;
                angle
            } else {
                if running { delta * 2. } else { delta }
            };
            transform.rotate_y(sign * turn);
        }

        // The original allows looking and turning during a turn, but no walking, flight or jumping.
        if battle {
            continue;
        }

        // Horizontal movement
        let forward = transform.forward().as_vec3();
        let right = transform.right().as_vec3();
        let forward_flat = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
        let right_flat = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

        // MM6 adds axes independently. Running only boosts forward ground travel.
        let axis = |positive, negative| f32::from(input.held(positive)) - f32::from(input.held(negative));
        let ahead = (gp_left.y + axis(Action::Forward, Action::Backward)).clamp(-1., 1.);
        let side = (gp_left.x
            + axis(Action::StrafeRight, Action::StrafeLeft)
            + if strafe {
                axis(Action::TurnRight, Action::TurnLeft)
            } else {
                0.
            })
        .clamp(-1., 1.);
        let forward_speed = if world_state.player.fly_mode {
            fly_speed
        } else if running && ahead > 0. {
            settings.run_speed * scale
        } else {
            settings.speed * scale
        };
        let velocity = forward_flat * (ahead * forward_speed) + right_flat * (side * settings.speed * 0.5 * scale);

        let leap = air.as_ref().map_or(Vec3::ZERO, |a| a.leap);
        let movement = if leap != Vec3::ZERO { leap } else { velocity } * time.delta_secs();
        if movement != Vec3::ZERO {
            if world_state.player.fly_mode {
                let from = transform.translation;
                let dest = from + movement;
                let resolved = move_with_substeps(
                    from,
                    dest,
                    settings.collision_radius,
                    settings.eye_height,
                    map.colliders.as_deref(),
                    map.door_colliders.as_deref(),
                );
                transform.translation =
                    push_out_of_obstacles(resolved, settings.collision_radius, settings.eye_height, &obstacles);
            } else {
                let from = transform.translation;
                let mut dest = from + movement;

                // Terrain slope check — block movement if slope angle > ~35 degrees.
                // Skip entirely when the player is on BSP floor geometry (e.g. inside a castle):
                // the terrain heightmap doesn't match the building floor and would wrongly block stairs.
                let on_bsp_floor = map
                    .colliders
                    .as_ref()
                    .and_then(|c| {
                        let feet_y = from.y - settings.eye_height;
                        c.floor_height_at(from.x, from.z, feet_y, MAX_STEP_UP)
                    })
                    .is_some();
                if !on_bsp_floor && let Some(ref hm) = map.height_map {
                    let current_ground = sample_terrain_height(&hm.heights, from.x, from.z);
                    let dest_ground = sample_terrain_height(&hm.heights, dest.x, dest.z);
                    let height_diff = dest_ground - current_ground;

                    if height_diff > 0.0 {
                        let horiz_dist = ((dest.x - from.x).powi(2) + (dest.z - from.z).powi(2)).sqrt().max(0.1);
                        let slope_angle = (height_diff / horiz_dist).atan();

                        if slope_angle > 0.6 {
                            // ~35 degrees, matches physics slide threshold
                            // Try sliding along each axis independently
                            let mut slid = from;
                            let gx = sample_terrain_height(&hm.heights, dest.x, from.z);
                            let dx = (dest.x - from.x).abs().max(0.1);
                            if ((gx - current_ground) / dx).atan() <= 0.6 {
                                slid.x = dest.x;
                            }
                            let gz = sample_terrain_height(&hm.heights, slid.x, dest.z);
                            let dz = (dest.z - from.z).abs().max(0.1);
                            if ((gz - current_ground) / dz).atan() <= 0.6 {
                                slid.z = dest.z;
                            }
                            dest = slid;
                        }
                    }
                } // !on_bsp_floor

                // Water check
                let can_enter_water = map
                    .water_walking
                    .as_deref()
                    .is_some_and(|w| *w != WaterWalking::Inactive)
                    || world_state.player.fly_mode
                    || !physics.on_ground;
                if !can_enter_water
                    && let Some(ref wm) = map.water_map
                    && wm.is_water_at(dest.x, dest.z)
                    && !wm.is_water_at(from.x, from.z)
                {
                    let feet_y = from.y - settings.eye_height;
                    let on_bridge = map
                        .colliders
                        .as_ref()
                        .and_then(|c| c.floor_height_at(dest.x, dest.z, feet_y, MAX_STEP_UP))
                        .is_some();
                    if !on_bridge {
                        dest = from;
                    }
                }

                let resolved = move_with_substeps(
                    from,
                    dest,
                    settings.collision_radius,
                    settings.eye_height,
                    map.colliders.as_deref(),
                    map.door_colliders.as_deref(),
                );
                let resolved =
                    push_out_of_obstacles(resolved, settings.collision_radius, settings.eye_height, &obstacles);
                // MM6.exe 0x4647EE..0x464830 rejects a missing indoor floor
                // before committing the new party position. Probe after wall
                // and actor pushes. A lower landing still permits a real fall.
                let outside = map.indoor_world.is_some()
                    && on_bsp_floor
                    && map.colliders.as_ref().is_some_and(|c| {
                        c.floor_height_at(resolved.x, resolved.z, from.y - settings.eye_height, MAX_STEP_UP)
                            .is_none()
                    });
                if !outside {
                    transform.translation.x = resolved.x;
                    transform.translation.z = resolved.z;
                }
            }
        }

        // Jump (keyboard or gamepad South/A button)
        if !world_state.player.fly_mode && physics.on_ground && jump {
            physics.vertical_velocity = settings.jump_velocity;
            physics.on_ground = false;
        }

        // Fly vertical with BSP collision
        if world_state.player.fly_mode {
            let mut dy = 0.0_f32;
            if input.held(Action::FlyUp) {
                dy += fly_speed * time.delta_secs();
            }
            if input.held(Action::FlyDown) {
                dy -= fly_speed * time.delta_secs();
            }
            if dy.abs() > 0.0 {
                let from = transform.translation;
                let mut dest = from + Vec3::new(0.0, dy, 0.0);
                if let Some(ref c) = map.colliders {
                    dest = c.resolve_movement(from, dest, settings.collision_radius, settings.eye_height);
                }
                if let Some(ref dc) = map.door_colliders {
                    dest = dc.resolve_movement(from, dest, settings.collision_radius, settings.eye_height);
                }
                transform.translation = dest;
            }
        }

        // No position clamp — the map transition system in odm.rs
        // detects when the player crosses the play area boundary and
        // loads the adjacent map automatically.
    }
}

// --- Camera look ---

pub(super) fn player_look(
    party: Res<Party>,
    mut reactions: MessageWriter<Reaction>,
    mut keyboard: MessageReader<bevy::input::keyboard::KeyboardInput>,
    input: Controls,
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<PlayerSettings>,
    cfg: Res<GameConfig>,
    mouse_look: Res<MouseLookEnabled>,
    cursor_query: Query<&CursorOptions, With<PrimaryWindow>>,
    accumulated: Res<AccumulatedMouseMotion>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    time: Res<Time>,
    mut player_query: Query<&mut Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
) {
    // Gamepad right stick look (with fallback for unmapped controllers)
    let mut gp_look = Vec2::ZERO;
    for gp in input.pads.iter() {
        let [_, _, yaw, pitch] = cfg.input.sticks(gp.left_stick(), right_stick_with_fallback(gp));
        gp_look.x += apply_deadzone(yaw);
        gp_look.y += apply_deadzone(pitch);
    }

    let Ok(cursor_options) = cursor_query.single() else {
        return;
    };

    // Mouse look active when runtime toggle is on AND cursor is grabbed
    let mouse_active = mouse_look.0 && !matches!(cursor_options.grab_mode, CursorGrabMode::None);

    let Ok(window) = primary_window.single() else {
        return;
    };

    let window_scale = window.height().min(window.width());
    let delta = accumulated.delta;

    // Per-axis sensitivity from runtime resource (scaled by base sensitivity factor)
    let sens_x = settings.sensitivity * cfg.mouse_sensitivity_x;
    let sens_y = settings.sensitivity * cfg.mouse_sensitivity_y;

    for mut transform in player_query.iter_mut() {
        // Mouse yaw
        if mouse_active && delta.x != 0.0 {
            let yaw = -(sens_x * delta.x * window_scale).to_radians();
            transform.rotate_y(yaw);
        }
        // Gamepad yaw (right stick X)
        if gp_look.x.abs() > 0.0 {
            transform.rotate_y(-gp_look.x * settings.rotation_speed * time.delta_secs());
        }
    }

    // 0x464308 and 0x465A21 use 25 of 2048 angular units, capped at 128.
    const PITCH_STEP: f32 = 25. * std::f32::consts::TAU / 2048.;

    // MM6 queues pitch actions on WM_KEYDOWN, including OS repeats.

    // VI 0x46434B/0x464399 and 0x465A92 react to the command even at the pitch limit.
    let mut steps = 0;
    let mut look = |direction| {
        steps += direction;
        reactions.write(Reaction {
            member: party.active,
            kind: Kind::Animation(if direction > 0 { 63 } else { 64 }),
        });
    };
    if input.just(Action::LookUp) {
        look(1);
    }
    if input.just(Action::LookDown) {
        look(-1);
    }
    let mut reset = input.just(Action::Center);
    for event in keyboard
        .read()
        .filter(|e| e.repeat && e.state.is_pressed() && keys.pressed(e.key_code))
    {
        let code = &event.key_code;
        if cfg.input.keys(Action::LookUp).contains(code) {
            look(1);
        } else if cfg.input.keys(Action::LookDown).contains(code) {
            look(-1);
        } else if cfg.input.keys(Action::Center).contains(code) {
            reset = true;
        }
    }
    if (!mouse_active || delta.y == 0.0) && gp_look.y == 0.0 && steps == 0 && !reset {
        return;
    }
    for mut transform in camera_query.iter_mut() {
        let (_, mut pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);
        // Mouse pitch
        if mouse_active {
            pitch -= (sens_y * delta.y * window_scale).to_radians();
        }
        // Gamepad pitch (right stick Y) — reduced sensitivity, pitch isn't critical
        if gp_look.y.abs() > 0.0 {
            pitch += gp_look.y * settings.rotation_speed * 0.3 * time.delta_secs();
        }
        pitch += steps as f32 * PITCH_STEP;
        if reset {
            pitch = 0.0;
        }
        let limit = if mouse_active || gp_look.y != 0. {
            std::f32::consts::FRAC_PI_4
        } else {
            std::f32::consts::FRAC_PI_8
        };
        pitch = pitch.clamp(-limit, limit);
        transform.rotation = Quat::from_axis_angle(Vec3::X, pitch);
    }
}

// --- Cursor ---

/// ESC two-stage: first press ungrab cursor, second press (cursor already free) opens options.
pub(super) fn cursor_grab(
    keys: Res<ButtonInput<KeyCode>>,
    input: Controls,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
    mut actions: Option<bevy::ecs::message::MessageWriter<crate::mm6::screens::runtime::ScreenActions>>,
    screen_layers: Option<Res<crate::mm6::screens::runtime::ScreenLayers>>,
) {
    // Keep an escape route even when Custom has cleared both bindings.
    if !keys.just_pressed(KeyCode::Escape) && input.key(Action::Options).is_none() {
        return;
    }

    // Mutually exclusive: if an interactive Modal screen is open, it handles Escape exclusively.
    if let Some(ref layers) = screen_layers
        && layers.has_modal()
    {
        return;
    }

    let Ok(mut cursor_options) = cursor_query.single_mut() else {
        return;
    };
    if cursor_options.grab_mode != CursorGrabMode::None {
        // First ESC: ungrab cursor.
        cursor_options.grab_mode = CursorGrabMode::None;
        cursor_options.visible = true;
    } else {
        // Second ESC: open options (keep cursor unlocked).
        if let Some(ref mut writer) = actions {
            writer.write(crate::mm6::screens::runtime::ScreenActions {
                actions: vec!["ShowScreen(\"ingame_menu_options\")".to_string()],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mm6::game::state::WorldState;

    #[test]
    fn hidden_decorations_stop_blocking_until_shown() {
        use bevy::ecs::system::RunSystemOnce;

        let mut world = World::new();
        let prop = world.spawn((Transform::default(), WorldObstacle { radius: 16. })).id();
        let step = |obstacles: Obstacles| push_out_of_obstacles(Vec3::X, 24., 160., &obstacles);
        assert_eq!(world.run_system_once(step).unwrap(), Vec3::X * 40.);
        world.entity_mut(prop).insert(Hidden);
        assert_eq!(world.run_system_once(step).unwrap(), Vec3::X);
        world.entity_mut(prop).remove::<Hidden>();
        assert_eq!(world.run_system_once(step).unwrap(), Vec3::X * 40.);
        world.entity_mut(prop).remove::<WorldObstacle>();
        assert_eq!(world.run_system_once(step).unwrap(), Vec3::X);
    }

    #[test]
    fn free_cursor_allows_jump_takeoff_and_landing() {
        use crate::mm6::game::player::{PlayerInputSet, physics::PhysicsPlugin};

        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(1.0 / 60.0));
        app.insert_resource(time)
            .insert_resource(State::new(crate::mm6::GameState::Game))
            .init_resource::<crate::mm6::game::ui::UiState>()
            .init_resource::<WorldState>()
            .init_resource::<PlayerSettings>()
            .init_resource::<GameConfig>()
            .init_resource::<SpeedMultiplier>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TerrainHeightMap {
                heights: vec![0; 128 * 128],
            })
            .add_plugins(PhysicsPlugin)
            .add_systems(
                Update,
                (toggle_fly_mode, player_movement).chain().in_set(PlayerInputSet),
            );
        let window = app.world_mut().spawn((PrimaryWindow, CursorOptions::default())).id();
        let player = app
            .world_mut()
            .spawn((Player, PlayerPhysics::default(), Transform::default()))
            .id();
        let height = |app: &App| app.world().get::<Transform>(player).unwrap().translation.y;
        let frame = |app: &mut App, key: Option<KeyCode>| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            if let Some(key) = key {
                keys.press(key);
            }
            app.update();
        };

        frame(&mut app, None);
        let floor = height(&app);
        frame(&mut app, Some(KeyCode::Space));
        assert_eq!(height(&app), floor);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        for button in [GamepadButton::West, GamepadButton::South] {
            app.world_mut()
                .get_mut::<Gamepad>(pad)
                .unwrap()
                .digital_mut()
                .press(button);
            frame(&mut app, None);
            assert_eq!(height(&app) > floor, button == GamepadButton::South);
            app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        }
        for _ in 0..120 {
            frame(&mut app, None);
        }
        assert_eq!(height(&app), floor, "holding jump must not auto-jump");
        for ms in [1, 150, 16] {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(ms));
            frame(&mut app, Some(KeyCode::KeyX));
            assert!(height(&app) > floor, "jump cancelled at {ms} ms");
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f32(1. / 60.));
            for _ in 0..120 {
                frame(&mut app, None);
            }
            assert_eq!(height(&app), floor);
        }
        app.world_mut().resource_mut::<GameConfig>().mouse_look = false;
        frame(&mut app, Some(KeyCode::KeyW));
        assert!(
            app.world().get::<Transform>(player).unwrap().translation.z < 0.,
            "free pointer must allow walking"
        );
        frame(&mut app, Some(KeyCode::Home));
        assert!(!app.world().resource::<WorldState>().player.fly_mode);
        let debug_flight = |app: &mut App| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::ControlLeft);
            keys.press(KeyCode::Home);
            app.update();
        };
        debug_flight(&mut app);
        frame(&mut app, None);
        assert!(app.world().resource::<WorldState>().player.fly_mode);
        frame(&mut app, Some(KeyCode::PageUp));
        assert!(height(&app) > floor);
        frame(&mut app, Some(KeyCode::Insert));
        frame(&mut app, Some(KeyCode::Insert));
        frame(&mut app, None);
        assert_eq!(height(&app), floor);
        assert!(!app.world().resource::<WorldState>().player.fly_mode);

        app.world_mut().get_mut::<CursorOptions>(window).unwrap().grab_mode = CursorGrabMode::Locked;
        debug_flight(&mut app);
        frame(&mut app, Some(KeyCode::PageUp));
        assert!(height(&app) > floor);
        frame(&mut app, Some(KeyCode::Home));
        assert!(!app.world().resource::<WorldState>().player.fly_mode);
    }
    #[test]
    fn keyboard_pitch_steps_clamps_and_returns_to_level() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<PlayerSettings>()
            .init_resource::<GameConfig>()
            .insert_resource(MouseLookEnabled(false))
            .init_resource::<AccumulatedMouseMotion>()
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .insert_resource(Party { active: 2, ..default() })
            .add_message::<Reaction>()
            .add_systems(Update, player_look);
        app.world_mut()
            .spawn((Window::default(), PrimaryWindow, CursorOptions::default()));
        app.world_mut().resource_mut::<GameConfig>().input.mac = true;
        let camera = app.world_mut().spawn((PlayerCamera, Transform::default())).id();
        let mut press = |key| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            let events = app
                .world_mut()
                .resource_mut::<Messages<Reaction>>()
                .drain()
                .collect::<Vec<_>>();
            let expected = match key {
                KeyCode::PageDown | KeyCode::Period => Some(63),
                KeyCode::Delete | KeyCode::Comma => Some(64),
                _ => None,
            };
            assert_eq!(
                events.first().map(|event| {
                    assert_eq!(event.member, 2);
                    let Kind::Animation(id) = event.kind else { panic!() };
                    id
                }),
                expected
            );
            assert_eq!(events.len(), usize::from(expected.is_some()));
            app.world()
                .get::<Transform>(camera)
                .unwrap()
                .rotation
                .to_euler(EulerRot::YXZ)
                .1
        };
        use std::f32::consts::{FRAC_PI_8, TAU};
        assert!((press(KeyCode::PageDown) - TAU * 25. / 2048.).abs() < 1e-5);
        for _ in 0..6 {
            press(KeyCode::PageDown);
        }
        assert!((press(KeyCode::PageDown) - FRAC_PI_8).abs() < 1e-5);
        for _ in 0..11 {
            press(KeyCode::Delete);
        }
        assert!((press(KeyCode::Delete) + FRAC_PI_8).abs() < 1e-5);
        assert!(press(KeyCode::End).abs() < 1e-5);
        assert!((press(KeyCode::Period) - TAU * 25. / 2048.).abs() < 1e-5);
        assert!(press(KeyCode::Backquote).abs() < 1e-5);
        assert!((press(KeyCode::Comma) + TAU * 25. / 2048.).abs() < 1e-5);
    }

    #[test]
    fn mac_alternates_extend_original_fly_and_pitch_keys_without_collisions() {
        use crate::system::config::input::InputConfig;
        let mut pc = InputConfig::default();
        pc.mac = false;
        let mut mac = pc.clone();
        mac.mac = true;
        let mut seen = Vec::new();
        for &action in Action::ALL {
            assert!(mac.keys(action).starts_with(pc.keys(action)));
            for &key in mac.keys(action) {
                assert!(!seen.contains(&key));
                seen.push(key);
            }
        }
        assert_eq!(mac.keys(Action::FlyUp), &[KeyCode::PageUp, KeyCode::Quote]);
    }

    #[test]
    fn shift_reverses_pace_ctrl_strafes_and_turn_battle_only_turns() {
        use crate::mm6::game::ui::{UiMode, UiState};
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs_f32(0.1));
        app.insert_resource(time)
            .init_resource::<UiState>()
            .init_resource::<WorldState>()
            .init_resource::<PlayerSettings>()
            .init_resource::<GameConfig>()
            .init_resource::<SpeedMultiplier>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, player_movement);
        app.world_mut()
            .resource_mut::<GameConfig>()
            .apply_profile(crate::system::config::Profile::Classic);
        app.world_mut().spawn((
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Locked,
                ..default()
            },
        ));
        let player = app
            .world_mut()
            .spawn((Player, PlayerPhysics::default(), Transform::default()))
            .id();
        let frame = |app: &mut App, buttons: &[KeyCode]| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            for key in buttons {
                keys.press(*key);
            }
            *app.world_mut().get_mut::<Transform>(player).unwrap() = Transform::default();
            app.update();
            *app.world().get::<Transform>(player).unwrap()
        };
        use KeyCode::*;
        for run in [false, true] {
            app.world_mut().resource_mut::<WorldState>().player.is_running = run;
            let normal = frame(&mut app, &[ArrowUp]).translation.length();
            let shifted = frame(&mut app, &[ArrowUp, ShiftRight]).translation.length();
            assert_eq!(normal > shifted, run);
            assert!(normal > 0. && shifted > 0.);
        }
        assert_eq!(frame(&mut app, &[ArrowUp]).translation.z, -76.8);
        assert_eq!(frame(&mut app, &[ArrowDown]).translation.z, 38.4);
        assert_eq!(frame(&mut app, &[ArrowUp, ShiftLeft]).translation.z, -38.4);
        let side = frame(&mut app, &[ControlLeft, ArrowLeft]);
        assert_eq!(side.translation.x, -19.2);
        assert_eq!(side.rotation, Quat::IDENTITY);
        let diagonal = frame(&mut app, &[ControlLeft, ArrowLeft, ArrowUp]);
        assert_eq!(diagonal.translation, Vec3::new(-19.2, 0., -76.8));
        for factor in [1.25, 2., 4., 8., 1.] {
            app.world_mut().resource_mut::<GameConfig>().movement_speed = factor;
            let z = frame(&mut app, &[ArrowUp]).translation.z;
            assert!((z + 76.8 * factor).abs() < 0.001);
        }
        app.world_mut()
            .resource_mut::<GameConfig>()
            .input
            .select(crate::system::config::Profile::Modern);
        for looking in [false, true] {
            app.world_mut().resource_mut::<GameConfig>().mouse_look = looking;
            let diagonal = frame(&mut app, &[KeyW, KeyA]);
            assert_eq!(diagonal.translation, Vec3::new(-19.2, 0., -76.8));
            assert_eq!(diagonal.rotation, Quat::IDENTITY);
            assert_eq!(frame(&mut app, &[KeyS, KeyD]).translation, Vec3::new(19.2, 0., 38.4));
            assert_eq!(frame(&mut app, &[KeyQ, KeyE]).translation, Vec3::ZERO);
        }
        app.world_mut().resource_mut::<UiState>().mode = UiMode::TurnBattle;
        let turn = frame(&mut app, &[ArrowRight, ArrowUp]);
        assert_ne!(turn.rotation, Quat::IDENTITY);
        assert_eq!(turn.translation, Vec3::ZERO);
    }
}
