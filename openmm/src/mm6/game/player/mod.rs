//! Player systems — spawn, physics, camera, torch, and key bindings.
pub(crate) mod air;
mod fall;
mod input;
pub(crate) mod party;
pub(crate) mod physics;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::mm6::GameState;
use crate::mm6::game::InGame;
use crate::mm6::game::map::collision::{BuildingColliders, MAX_STEP_UP, WaterMap, probe_ground_height};
use crate::mm6::game::save::ActiveSave;
use crate::mm6::prepare::loading::{PreparedIndoorWorld, PreparedWorld};
use crate::system::config::GameConfig;

use input::{cursor_grab, player_look, player_movement, toggle_fly_mode, toggle_mouse_look, toggle_run_mode};

/// Whether the player can walk on water (e.g. from a spell).
#[derive(Resource, Default, PartialEq, Eq, Debug)]
pub(crate) enum WaterWalking {
    #[default]
    Inactive,
    Ready,
    Walking,
}

// --- Constants ---

const WALK_SPEED: f32 = 640.0;
const RUN_SPEED: f32 = WALK_SPEED * 1.5;
const FLY_SPEED: f32 = 1920.0;
const ROTATION_SPEED: f32 = 1.8;
// MM6 party.bin starts with standing height, default height and two eye levels.
pub(crate) const STANDING_HEIGHT: f32 = 192.;
const EYE_HEIGHT: f32 = 160.0;
const GRAVITY: f32 = 9800.0;
const JUMP_VELOCITY: f32 = 1300.0;
const COLLISION_RADIUS: f32 = 24.0;

// --- Components ---

#[derive(Component)]
pub struct Player;

/// Marker for the bright inner torch light (close-range hot core).
#[derive(Component)]
pub struct PartyTorch;

/// Marker for the dim outer torch fill (wide ambient bleed).
#[derive(Component)]
pub struct PartyTorchFill;

// Bevy reads the ambient override from the view that renders the scene.
#[derive(Component)]
#[require(AmbientLight)]
pub struct PlayerCamera;

#[derive(Component, Default)]
#[require(fall::Descent)]
pub struct PlayerPhysics {
    pub vertical_velocity: f32,
    pub on_ground: bool,
}

// --- Resources ---

/// System set label for player input systems (movement, look, cursor).
/// Used by other systems to order themselves after player input is processed.
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub struct PlayerInputSet;

/// Runtime toggle for mouse look — initialized from config, toggled by F3.
#[derive(Resource)]
pub struct MouseLookEnabled(pub bool);

/// Runtime walk/run/fly speed multiplier — adjusted via the console `speed` command.
#[derive(Resource)]
pub struct SpeedMultiplier(pub f32);

impl Default for SpeedMultiplier {
    fn default() -> Self {
        Self(1.0)
    }
}

#[derive(Resource)]
pub struct PlayerSettings {
    pub sensitivity: f32,
    pub speed: f32,
    pub run_speed: f32,
    pub fly_speed: f32,
    pub rotation_speed: f32,
    pub eye_height: f32,
    pub gravity: f32,
    pub jump_velocity: f32,
    pub collision_radius: f32,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            sensitivity: 0.00006,
            speed: WALK_SPEED,
            run_speed: RUN_SPEED,
            fly_speed: FLY_SPEED,
            rotation_speed: ROTATION_SPEED,
            eye_height: EYE_HEIGHT,
            gravity: GRAVITY,
            jump_velocity: JUMP_VELOCITY,
            collision_radius: COLLISION_RADIUS,
        }
    }
}

#[derive(Resource)]
pub struct PlayerKeyBindings {
    pub move_forward: KeyCode,
    pub move_backward: KeyCode,
    pub strafe_left: KeyCode,
    pub strafe_right: KeyCode,
    pub rotate_left: KeyCode,
    pub rotate_right: KeyCode,
    pub jump: KeyCode,
    /// Fly and pitch actions accept several keys. Compact Mac keyboards have
    /// no Insert key and reach Page Up, Home, End and Delete only through Fn.
    pub fly_up: Vec<KeyCode>,
    pub fly_down: Vec<KeyCode>,
    pub land: Vec<KeyCode>,
    pub look_up: Vec<KeyCode>,
    pub look_down: Vec<KeyCode>,
    pub center_view: Vec<KeyCode>,
    pub toggle_run: KeyCode,
    pub toggle_grab_cursor: KeyCode,
}

impl Default for PlayerKeyBindings {
    fn default() -> Self {
        Self::for_platform(cfg!(target_os = "macos"))
    }
}

impl PlayerKeyBindings {
    /// MM6 bindings. On macOS, punctuation keys next to Return are added as
    /// alternates; the original keys keep working on full-size keyboards.
    pub fn for_platform(mac: bool) -> Self {
        let keys = |pc: KeyCode, alt: KeyCode| if mac { vec![pc, alt] } else { vec![pc] };
        Self {
            move_forward: KeyCode::ArrowUp,
            move_backward: KeyCode::ArrowDown,
            strafe_left: KeyCode::ArrowLeft,
            strafe_right: KeyCode::ArrowRight,
            rotate_left: KeyCode::ArrowLeft,
            rotate_right: KeyCode::ArrowRight,
            jump: KeyCode::KeyX,
            fly_up: keys(KeyCode::PageUp, KeyCode::Quote),
            fly_down: keys(KeyCode::Insert, KeyCode::Slash),
            land: keys(KeyCode::Home, KeyCode::Semicolon),
            look_up: keys(KeyCode::PageDown, KeyCode::Period),
            look_down: keys(KeyCode::Delete, KeyCode::Comma),
            center_view: keys(KeyCode::End, KeyCode::Backquote),
            toggle_run: KeyCode::CapsLock,
            toggle_grab_cursor: KeyCode::Escape,
        }
    }
}

// --- Plugin ---

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSettings>()
            .init_resource::<PlayerKeyBindings>()
            .init_resource::<SpeedMultiplier>()
            .init_resource::<air::AirMagic>()
            .add_systems(OnEnter(GameState::Game), air::clear)
            .add_systems(
                Update,
                fall::react
                    .after(physics::gravity_system)
                    .before(crate::mm6::game::events::reactions::update)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode),
            )
            .add_systems(
                Update,
                air::update
                    .after(toggle_fly_mode)
                    .before(player_movement)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode),
            )
            .add_systems(OnEnter(GameState::Menu), |mut commands: Commands| {
                commands.remove_resource::<MouseLookEnabled>();
            })
            .add_systems(PostUpdate, restore_free_pointer.run_if(in_state(GameState::Game)))
            .add_systems(OnEnter(GameState::Game), (spawn_player, grab_cursor_on_enter))
            // `PlayerInputSet` bundles every per-frame input/movement system
            // so other systems can order themselves with `.after(PlayerInputSet)`.
            // Within the set, toggles (run/fly/mouse-look) must run before the
            // movement/look systems that read them — other members are
            // independent and allowed to run in parallel.
            .add_systems(
                Update,
                (toggle_run_mode, toggle_fly_mode, toggle_mouse_look)
                    .before(player_movement)
                    .before(player_look)
                    .in_set(PlayerInputSet)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::game_input_active),
            )
            .add_systems(
                Update,
                (player_movement, player_look)
                    .in_set(PlayerInputSet)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::game_input_active.or_else(crate::mm6::game::ui::battle_view)),
            )
            .add_systems(
                Update,
                (cursor_grab, log_gamepads)
                    .in_set(PlayerInputSet)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::game_input_active),
            )
            // Torch visibility follows GameTime, which freezes while UiMode ≠ World.
            // Gate the system so it doesn't flicker the torch on/off during dialogues.
            .add_systems(
                Update,
                party_torch_system
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::is_world_mode),
            )
            .add_systems(PostUpdate, sync_player_to_world_state.run_if(in_state(GameState::Game)))
            .add_systems(
                Update,
                update_water_walking
                    .after(PlayerInputSet)
                    .run_if(in_state(GameState::Game)),
            );
    }
}

fn log_gamepads(gamepads: Query<(Entity, &Gamepad), Added<Gamepad>>) {
    for (entity, gp) in gamepads.iter() {
        info!(
            "Gamepad connected: entity={:?} vendor={:?} product={:?}",
            entity,
            gp.vendor_id(),
            gp.product_id()
        );
    }
}

// --- Setup ---

fn grab_cursor_on_enter(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    mut world: ResMut<crate::mm6::game::state::WorldState>,
    current: Option<Res<MouseLookEnabled>>,
    mut cursor_query: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    // Read Advanced after leaving the menu. Keep temporary F3 and CapsLock
    // choices across doors and changes of map.
    let enabled = if let Some(mode) = current {
        mode.0
    } else {
        commands.insert_resource(MouseLookEnabled(cfg.mouse_look));
        world.player.is_running = cfg.always_run;
        cfg.mouse_look
    };
    crate::mm6::game::ui::grab_cursor(&mut cursor_query, enabled);
}

// Overlay close handlers can request a grab independently of the player.
fn restore_free_pointer(mode: Res<MouseLookEnabled>, mut windows: Query<&mut CursorOptions, With<PrimaryWindow>>) {
    if !mode.0
        && let Ok(mut cursor) = windows.single_mut()
        && (cursor.grab_mode != CursorGrabMode::None || !cursor.visible)
    {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

#[test]
fn classic_pointer_survives_overlay_and_map_changes() {
    use crate::mm6::game::state::WorldState;
    let mut app = App::new();
    app.insert_resource(GameConfig {
        mouse_look: false,
        always_run: false,
        ..default()
    })
    .init_resource::<WorldState>()
    .init_resource::<ButtonInput<KeyCode>>()
    .add_systems(
        Update,
        (grab_cursor_on_enter, toggle_mouse_look, restore_free_pointer).chain(),
    );
    let window = app.world_mut().spawn((PrimaryWindow, CursorOptions::default())).id();
    app.update();
    assert!(app.world().get::<CursorOptions>(window).unwrap().visible);
    assert!(!app.world().resource::<WorldState>().player.is_running);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::F3);
    app.update();
    assert!(!app.world().get::<CursorOptions>(window).unwrap().visible);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    app.update();
    assert!(app.world().resource::<MouseLookEnabled>().0);
}

fn saved_spawn_matches(
    current: &openmm_data::utils::MapName,
    saved: &openmm_data::utils::MapName,
    position: Vec3,
) -> bool {
    current == saved && position != Vec3::ZERO
}

#[test]
fn explicit_map_does_not_inherit_an_unrelated_checkpoint_position() {
    use openmm_data::utils::MapName;
    let oracle = MapName::try_from("oracle.blv").unwrap();
    let coast = MapName::try_from("oute3.odm").unwrap();
    let pos = Vec3::new(16532., 96., 15888.);
    assert!(!saved_spawn_matches(&oracle, &coast, pos));
    assert!(!saved_spawn_matches(&coast, &oracle, pos));
    assert!(saved_spawn_matches(&coast, &coast, pos));
    assert!(!saved_spawn_matches(&oracle, &oracle, Vec3::ZERO));
}

pub(super) fn spawn_player(
    controls: Option<Res<crate::mm6::game::controls::ControlSettings>>,
    world: Res<crate::mm6::game::state::WorldState>,
    current: Res<crate::mm6::game::map::CurrentMap>,
    mut commands: Commands,
    prepared: Option<Res<PreparedWorld>>,
    indoor: Option<Res<PreparedIndoorWorld>>,
    colliders: Option<Res<BuildingColliders>>,
    settings: Res<PlayerSettings>,
    cfg: Res<crate::system::config::GameConfig>,
    mut active_save: ResMut<ActiveSave>,
) {
    let is_indoor = indoor.is_some();

    // A CLI map override can coexist with an autosave from a different scene.
    // MoveToMap updates both the destination and position before loading.
    let has_save_pos = saved_spawn_matches(&current.0, &active_save.map_name, active_save.spawn_position);
    let beacon = active_save
        .pending_beacon_pitch
        .take()
        .filter(|_| current.0 == active_save.map_name);
    // Resolve spawn position
    let (start_x, start_y, start_z, start_yaw) = if beacon.is_some() {
        let pos = active_save.spawn_position;
        (pos.x, pos.y + settings.eye_height, pos.z, active_save.spawn_yaw)
    } else if let Some(ref _indoor) = indoor {
        // Indoor: prefer save position if non-zero (loading a save),
        // otherwise use start_points (MoveToMap / console load).
        let pos = active_save.spawn_position;
        if has_save_pos {
            info!(
                "Indoor spawn from save: pos={:?} yaw={:.1}",
                pos,
                active_save.spawn_yaw.to_degrees()
            );
            (pos.x, pos.y + settings.eye_height, pos.z, active_save.spawn_yaw)
        } else if let Some(sp) = _indoor.start_points.first() {
            info!(
                "Indoor spawn from start_point: pos={:?} yaw={:.1}",
                sp.position,
                sp.yaw.to_degrees()
            );
            (
                sp.position.x,
                sp.position.y + settings.eye_height,
                sp.position.z,
                sp.yaw,
            )
        } else {
            (0.0, settings.eye_height, 0.0, 0.0)
        }
    } else if let Some(ref prepared) = prepared {
        // Outdoor: prefer save_data position (set by MoveToMap / dungeon exit) if non-zero,
        // otherwise use the map's default "party start" spawn point
        let pos = active_save.spawn_position;
        if has_save_pos {
            let y =
                crate::mm6::game::map::collision::support_height(&prepared.map.height_map, colliders.as_deref(), pos)
                    + settings.eye_height;
            let y = if world.game_vars.flying {
                y.max(pos.y + settings.eye_height)
            } else {
                y
            };
            (pos.x, y, pos.z, active_save.spawn_yaw)
        } else {
            let party_start = prepared.start_points.iter().find(|sp| {
                sp.name.to_lowercase().contains("party start") || sp.name.to_lowercase().contains("party_start")
            });
            if let Some(sp) = party_start {
                let y = probe_ground_height(
                    &prepared.map.height_map,
                    colliders.as_deref(),
                    sp.position.x,
                    sp.position.z,
                ) + settings.eye_height;
                (sp.position.x, y, sp.position.z, sp.yaw)
            } else {
                (0.0, settings.eye_height, 0.0, 0.0)
            }
        }
    } else {
        (
            active_save.spawn_position.x,
            active_save.spawn_position.y,
            active_save.spawn_position.z,
            active_save.spawn_yaw,
        )
    };

    let turning = controls
        .as_ref()
        .map_or(crate::mm6::game::controls::Turning::Profile, |c| c.turning);
    let start_yaw = if beacon.is_some() {
        start_yaw
    } else {
        turning.loaded_yaw(&cfg, start_yaw)
    };
    info!(
        "Player spawn: pos=({:.1}, {:.1}, {:.1}) yaw={:.1}deg indoor={}",
        start_x,
        start_y,
        start_z,
        start_yaw.to_degrees(),
        is_indoor
    );

    let mut player_entity = commands.spawn((
        Name::new("player"),
        Player,
        PlayerPhysics::default(),
        Transform::from_xyz(start_x, start_y, start_z).with_rotation(Quat::from_rotation_y(start_yaw)),
        Visibility::default(),
        InGame,
    ));

    let pitch = crate::mm6::game::map::coords::mm6_to_bevy_pitch(
        beacon
            .or_else(|| has_save_pos.then_some(active_save.party.look_angle))
            .unwrap_or_default(),
    );
    player_entity.with_children(|parent| {
        let mut cam = parent.spawn((
            Name::new("player_camera"),
            PlayerCamera,
            RenderLayers::from_layers(&[0, crate::mm6::screens::debug::DEBUG_GIZMO_RENDER_LAYER]),
            Camera3d::default(),
            SpatialListener::new(4.0),
            crate::shared::engine::camera_msaa(&cfg),
            Transform::from_rotation(Quat::from_rotation_x(pitch)),
            Projection::Perspective(PerspectiveProjection {
                // MM6 FOV: 75 degrees outdoor, 60 degrees indoor (from OpenEnroth)
                fov: if is_indoor {
                    60.0_f32.to_radians()
                } else {
                    75.0_f32.to_radians()
                },
                near: 10.0,
                far: 100000.0,
                ..Default::default()
            }),
        ));
        if let Some(fxaa) = crate::shared::engine::camera_fxaa(&cfg) {
            cam.insert(fxaa);
        }
        if let Some(smaa) = crate::shared::engine::camera_smaa(&cfg) {
            cam.insert(smaa);
        }
        if let Some(taa) = crate::shared::engine::camera_taa(&cfg) {
            cam.insert(taa);
        }
        if let Some(bloom) = crate::shared::engine::camera_bloom(&cfg) {
            cam.insert(bloom);
        }
        let reflective_water = cfg.uses_reflective_water() && !is_indoor;
        if reflective_water {
            // Copy opaque scene color once, before the water pass.
            cam.insert(bevy::pbr::ScreenSpaceTransmission::default());
        }
        // Water traces reflection rays against the same depth buffer as SSAO and DoF.
        // Normal prepass is only needed by SSAO.
        if cfg.ssao || cfg.depth_of_field || reflective_water {
            cam.insert(bevy::core_pipeline::prepass::DepthPrepass);
        }
        if cfg.ssao {
            cam.insert(bevy::core_pipeline::prepass::NormalPrepass);
        }
        if let Some(ssao) = crate::shared::engine::camera_ssao(&cfg) {
            cam.insert(ssao);
        }
        if let Some(motion_blur) = crate::shared::engine::camera_motion_blur(&cfg) {
            cam.insert(motion_blur);
        }
        if let Some(dof) = crate::shared::engine::camera_dof(&cfg) {
            cam.insert(dof);
        }
        // Always apply tonemapping + exposure for consistent physically-based rendering.
        cam.insert(crate::shared::engine::camera_tonemapping(&cfg));
        cam.insert(crate::shared::engine::camera_exposure(&cfg));
        if !is_indoor {
            // Outdoor: horizon haze blending into sky colour.
            cam.insert(DistanceFog {
                color: Color::srgba(0.45, 0.55, 0.8, 1.0),
                falloff: FogFalloff::Linear {
                    start: cfg.fog_start,
                    end: cfg.fog_end,
                },
                ..default()
            });
        } else {
            // Indoor: black void beyond the torchlight.
            // Rooms are ~500–3500 units diagonal; fog starts at 1 room length and
            // reaches full black at ~3 room lengths so corridors vanish into darkness.
            cam.insert(DistanceFog {
                color: Color::srgba(0.0, 0.0, 0.0, 1.0),
                falloff: FogFalloff::Linear {
                    start: 500.0,
                    end: 2000.0,
                },
                ..default()
            });
        }

        // Party torch: two overlapping lights for a non-linear profile.
        // Inner (PartyTorch): bright, tight range — hot core close to the player.
        // Outer (PartyTorchFill): dim, wide range — gentle ambient bleed.
        // Both start at intensity 0; party_torch_system activates them.
        // Indoor rooms are ~500–3500 units; outdoor is open terrain up to fog distance.
        let (torch_range, fill_range) = if is_indoor {
            (1500.0_f32, 7000.0_f32)
        } else {
            (3500.0_f32, 7000.0_f32)
        };
        parent.spawn((
            Name::new("party_torch"),
            PartyTorch,
            PointLight {
                color: Color::srgb(1.0, 0.82, 0.45),
                intensity: 0.0,
                range: torch_range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, -60.0, 0.0),
        ));
        parent.spawn((
            Name::new("party_torch_fill"),
            PartyTorchFill,
            PointLight {
                color: Color::srgb(0.85, 0.65, 0.30),
                intensity: 0.0,
                range: fill_range,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, -60.0, 0.0),
        ));
    });
}

// --- Torch ---

/// Show/hide the party torch based on context:
/// - Indoor: always on (dungeons have no daylight).
/// - Outdoor: on in darkness or while Torch Light is active.
///
/// The inner light creates a bright core close to the player.
const TORCH_INTENSITY: f32 = 200_000_000.0;
/// Outer fill: dim wide bleed so the dungeon fades rather than hard-cuts to black.
const TORCH_FILL_INTENSITY: f32 = 80_000_000.0;

fn party_torch_system(
    cfg: Res<crate::system::config::GameConfig>,
    save: Option<Res<ActiveSave>>,
    indoor: Option<Res<PreparedIndoorWorld>>,
    game_time: Option<Res<crate::mm6::game::state::GameTime>>,
    mut torch_query: Query<&mut PointLight, With<PartyTorch>>,
    mut fill_query: Query<&mut PointLight, (With<PartyTorchFill>, Without<PartyTorch>)>,
) {
    let is_indoor = indoor.is_some();
    let lit = if is_indoor {
        true
    } else if let Some(gt) = game_time.as_ref() {
        let t = gt.time_of_day();
        !(0.25..=0.75).contains(&t)
    } else {
        false
    };
    let pulse = game_time
        .as_deref()
        .filter(|_| cfg.flicker && lit)
        .map_or(1., crate::mm6::game::rendering::flame::party_factor);
    let power = save
        .zip(game_time)
        .and_then(|(save, t)| {
            save.party
                .buff(openmm_data::save::buffs::PartyBuff::Torch, t.total_minutes())
        })
        .map_or(0., |b| f32::from(b.power.min(4)));
    let (target, fill_target) = if lit || power > 0. {
        let scale = power.max(1.).powi(2);
        (scale * TORCH_INTENSITY * pulse, scale * TORCH_FILL_INTENSITY)
    } else {
        (0.0, 0.0)
    };
    for mut light in &mut torch_query {
        if (light.intensity - target).abs() > 1.0 {
            light.intensity = target;
        }
    }
    for mut light in &mut fill_query {
        if (light.intensity - fill_target).abs() > 1.0 {
            light.intensity = fill_target;
        }
    }
}

/// Copy Player entity transform → WorldState every frame (PostUpdate).
fn sync_player_to_world_state(
    mut world_state: ResMut<crate::mm6::game::state::WorldState>,
    player_query: Query<&Transform, With<Player>>,
) {
    if let Ok(transform) = player_query.single() {
        let (yaw, _, _) = transform.rotation.to_euler(EulerRot::YXZ);
        if world_state.player.position != transform.translation || world_state.player.yaw != yaw {
            world_state.player.position = transform.translation;
            world_state.player.yaw = yaw;
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct WaterContact<'w, 's> {
    player: Query<'w, 's, (&'static Transform, &'static PlayerPhysics), With<Player>>,
    water: Option<Res<'w, WaterMap>>,
    colliders: Option<Res<'w, BuildingColliders>>,
    settings: Res<'w, PlayerSettings>,
}

impl WaterContact<'_, '_> {
    fn on_open_water(&self) -> Option<bool> {
        let (transform, physics) = self.player.single().ok()?;
        let pos = transform.translation;
        let water = self.water.as_ref()?;
        let feet_y = pos.y - self.settings.eye_height;
        Some(
            physics.on_ground
                && water.is_water_at(pos.x, pos.z)
                && self
                    .colliders
                    .as_ref()
                    .and_then(|c| c.floor_height_at(pos.x, pos.z, feet_y, MAX_STEP_UP))
                    .is_none(),
        )
    }
}

/// Maintain spell upkeep and publish the same state to movement and the HUD.
pub(crate) fn update_water_walking(
    contact: WaterContact,
    walking: Option<ResMut<WaterWalking>>,
    mut save: ResMut<ActiveSave>,
    mut party: ResMut<party::Party>,
    clock: Res<crate::mm6::game::state::GameTime>,
    mut previous: Local<Option<u64>>,
) {
    let Some(mut state) = walking else { return };
    let Some(on_water) = contact.on_open_water() else {
        state.set_if_neq(WaterWalking::Inactive);
        return;
    };
    let now = clock.total_minutes();
    let last = previous.replace(now).unwrap_or(now);
    let mut active = false;
    if let Some(buff) = save.party.buff(openmm_data::save::buffs::PartyBuff::WaterWalk, now) {
        active = true;
        if let Some(i) = buff.caster {
            if on_water && now / 20 > last / 20 {
                let m = &mut party.members[i];
                m.sp = m.sp.saturating_sub(1).max(0);
                save.party.characters[i].sp = i32::from(m.sp);
            }
            active = party.members[i].sp > 0;
        }
    }
    state.set_if_neq(match (active, on_water) {
        (false, _) => WaterWalking::Inactive,
        (true, false) => WaterWalking::Ready,
        (true, true) => WaterWalking::Walking,
    });
}

#[cfg(test)]
mod sync_tests {
    use super::*;
    use crate::mm6::game::state::WorldState;

    #[test]
    fn idle_player_does_not_invalidate_world_bindings() {
        let mut app = App::new();
        app.init_resource::<WorldState>()
            .add_systems(Update, sync_player_to_world_state);
        let player = app.world_mut().spawn((Player, Transform::from_xyz(1.0, 2.0, 3.0))).id();
        app.update();
        let initial = app.world().resource_ref::<WorldState>().last_changed();
        app.update();
        assert_eq!(initial, app.world().resource_ref::<WorldState>().last_changed());
        app.world_mut().get_mut::<Transform>(player).unwrap().rotate_y(1.0);
        app.update();
        assert!((app.world().resource::<WorldState>().player.yaw - 1.0).abs() < 1e-5);
    }
}

/// Replay the normal terrain, wall, gravity and pose systems without a renderer.
#[cfg(test)]
pub(crate) fn walk_schedule() -> Schedule {
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            player_movement,
            physics::gravity_system,
            sync_player_to_world_state,
            crate::mm6::game::state::time::advance_game_time,
        )
            .chain(),
    );
    schedule
}
