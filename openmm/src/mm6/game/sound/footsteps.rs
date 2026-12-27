use bevy::prelude::*;
use openmm_data::dtile::Tileset;

use super::SoundManager;
use crate::mm6::game::InGame;
use crate::mm6::game::map::is_outdoor;
use crate::mm6::game::player::Player;
use crate::mm6::prepare::loading::PreparedWorld;

/// Base terrain suffix used to build footstep sound names ("Walk<Suffix>" / "Run<Suffix>").
fn terrain_suffix(tileset: Tileset) -> &'static str {
    match tileset {
        Tileset::Grass => "Grass",
        Tileset::Snow => "Snow",
        Tileset::Desert => "Desert",
        Tileset::Volcanic => "Badlands",
        Tileset::Dirt => "Dirt",
        Tileset::Water => "Water",
        Tileset::CrackedSwamp | Tileset::Swamp => "Swamp",
        Tileset::Road => "Road",
    }
}

#[derive(Default)]
struct FootstepState {
    player: Option<Entity>,
    last_position: Vec3,
    grace: std::time::Duration,
    sound_entity: Option<Entity>,
    current_tileset: Option<Tileset>,
    current_running: bool,
}

impl FootstepState {
    fn moving(&mut self, player: Entity, position: Vec3, delta: std::time::Duration) -> bool {
        if self.player != Some(player) {
            // Map teardown removes InGame audio. Never reuse that entity on a new map.
            *self = Self {
                player: Some(player),
                last_position: position,
                ..default()
            };
            return false;
        }
        let displacement = (position - self.last_position).xz();
        self.last_position = position;
        // A one-unit per-frame threshold cut out slow walks at high frame rates.
        // Bridge short gaps between movement ticks without restarting the WAV.
        if displacement.length_squared() > 0.0001 {
            self.grace = std::time::Duration::from_millis(60);
        } else {
            self.grace = self.grace.saturating_sub(delta);
        }
        !self.grace.is_zero()
    }
}

pub struct FootstepsPlugin;

impl Plugin for FootstepsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            footstep_system
                // Read the player transform *after* movement/look have written
                // it — otherwise footsteps lag one frame behind input.
                .after(crate::mm6::game::player::PlayerInputSet)
                .run_if(resource_exists::<SoundManager>)
                .run_if(is_outdoor),
        );
    }
}

fn footstep_system(
    mut commands: Commands,
    mut sound_manager: ResMut<SoundManager>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    prepared: Res<PreparedWorld>,
    player_query: Query<(Entity, &Transform), With<Player>>,
    time: Res<Time>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    cfg: Res<crate::system::config::GameConfig>,
    world_state: Res<crate::mm6::game::state::WorldState>,
    mut state: Local<FootstepState>,
    controls: Option<Res<crate::mm6::game::controls::ControlSettings>>,
) {
    let Ok((player, player_tf)) = player_query.single() else {
        return;
    };
    let pos = player_tf.translation;
    let moving = state.moving(player, pos, time.delta());

    if !moving || controls.is_some_and(|c| !c.walk_sound) || cfg.sfx_volume <= 0.0 || world_state.player.fly_mode {
        if let Some(entity) = state.sound_entity.take() {
            commands.entity(entity).try_despawn();
            state.current_tileset = None;
        }
        return;
    }

    let tileset = prepared.terrain_at(pos.x, pos.z).unwrap_or(Tileset::Dirt);
    let running =
        world_state.player.is_running ^ keys.is_some_and(|k| k.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));

    if state.current_tileset != Some(tileset) {
        debug!("Terrain: {:?}", tileset);
    }

    // Reuse current loop only if both terrain and walk/run mode are unchanged.
    if state.current_tileset == Some(tileset) && state.current_running == running && state.sound_entity.is_some() {
        return;
    }

    if let Some(entity) = state.sound_entity.take() {
        commands.entity(entity).try_despawn();
    }

    let prefix = if running { "Run" } else { "Walk" };
    let sound_name = format!("{}{}", prefix, terrain_suffix(tileset));
    let Some(sound_id) = sound_manager.dsounds.get_by_name(&sound_name).map(|s| s.sound_id) else {
        warn!("Footstep sound '{}' not found in dsounds", sound_name);
        return;
    };
    let Some(handle) = sound_manager.load_sound(sound_id, &mut audio_sources) else {
        return;
    };

    let entity = commands
        .spawn((
            AudioPlayer(handle),
            PlaybackSettings::LOOP.with_volume(bevy::audio::Volume::Linear(cfg.sfx_volume)),
            InGame,
        ))
        .id();

    state.sound_entity = Some(entity);
    state.current_tileset = Some(tileset);
    state.current_running = running;
}

#[test]
fn footsteps_survive_short_frames_and_reset_on_respawn() {
    let mut steps = FootstepState::default();
    let mut world = World::new();
    let player = world.spawn_empty().id();
    let next = world.spawn_empty().id();
    let dt = std::time::Duration::from_millis(8);
    assert!(!steps.moving(player, Vec3::X, dt));
    assert!(steps.moving(player, Vec3::X * 1.5, dt));
    assert!(steps.moving(player, Vec3::X * 1.5, dt));
    assert!(!steps.moving(player, Vec3::X * 1.5, dt * 20));
    assert!(!steps.moving(next, Vec3::X * 4000., dt));
}
