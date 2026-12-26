//! Monster melee and missile attack system.
//! Manages swing timing, animation, audio and death transitions.

use bevy::{ecs::message::MessageWriter, prelude::*};

use super::timing::ActorClock;
use crate::GameState;
use crate::game::actors::{
    Actor, MonsterAiMode,
    damage::{CombatProfile, Incoming, reward},
};
use crate::game::optional::OptionalWrite;
use crate::game::player::party::turns::Step;
use crate::game::player::{Player, PlayerSettings};
use crate::game::sound::effects::PlayOnceSoundEvent;
use crate::game::sprites::AnimationState;
use crate::game::state::tick::GameTickSet;
use crate::game::{player::party::Party, save::ActiveSave};

use openmm_data::ActorSoundSlot;

/// Per-attack animation duration in seconds (approx 5 frames at 0.15s).
pub(crate) const ATTACK_ANIM_SECS: f32 = 0.75;
/// Seconds the dying animation plays before transitioning to Dead state.
const DYING_ANIM_SECS: f32 = 1.5;

/// Lethal combat result. Consumed even during paused turns.
#[derive(Message)]
pub struct KillActorEvent(pub Entity);

/// Marker added to a monster that is currently playing its dying animation.
#[derive(Component)]
pub struct DyingTimer(pub f32);

/// Permanent marker on dead monsters. Excludes them from all AI queries.
/// The entity stays in the world as a lootable corpse.
#[derive(Component)]
pub struct ActorDead;

/// Survives Reanimate even after the visible death state has been cleared.
#[derive(Component)]
pub(crate) struct Credited;

pub struct ActorCombatPlugin;

impl Plugin for ActorCombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(super::damage::penalize_aggression)
            .add_observer(super::aggression::rally)
            .add_message::<KillActorEvent>()
            .add_systems(
                Update,
                super::strike::attack
                    .after(crate::game::player::party::turns::update)
                    .after(crate::game::player::PlayerInputSet)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(PostUpdate, monster_die_system.run_if(in_state(GameState::Game)))
            .add_systems(
                FixedUpdate,
                (monster_attack_system, dying_to_dead_system)
                    .after(GameTickSet)
                    .after(super::ai::monster_ai_system)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::game::player::party::turns::simulation),
            );
    }
}

type Attackers<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static mut Actor,
        &'static mut AnimationState,
        &'static CombatProfile,
        &'static MonsterAiMode,
    ),
    (Without<DyingTimer>, Without<ActorDead>),
>;

fn monster_attack_system(
    timing: ActorClock,
    mut incoming: Incoming,
    mut commands: Commands,
    clock: Res<crate::game::state::GameTime>,
    mut actors: Attackers,
    player: Query<&Transform, With<Player>>,
    settings: Res<PlayerSettings>,
    mut sounds: Option<MessageWriter<PlayOnceSoundEvent>>,
) {
    let Ok(player_tf) = player.single() else {
        return;
    };
    let player_pos = player_tf.translation;
    let turn_based = match timing.phase() {
        Step::Move(_) => return,
        Step::Combat(_) => true,
        Step::Waiting => false,
    };
    for (transform, mut actor, mut anim_state, enemy, mode) in actors.iter_mut() {
        let Some(elapsed) = timing.elapsed(&actor, transform.translation.distance_squared(player_pos)) else {
            continue;
        };
        let dt = elapsed.seconds;
        if actor.hit_remaining > 0. {
            actor.hit_remaining = (actor.hit_remaining - dt).max(0.);
            actor.attack_timer = (actor.attack_timer - dt).max(0.);
            if actor.hit_remaining == 0. {
                *anim_state = AnimationState::Idle;
            }
            continue;
        }
        if !actor.hostile
            || actor.hp <= 0
            || actor.effects.incapacitated(clock.ticks())
            || actor.effects.afraid(clock.ticks())
            || actor.effects.charmed(clock.ticks())
        {
            if actor.winding.is_some() {
                actor.winding = None;
                actor.attack_anim_remaining = 0.;
                *anim_state = AnimationState::Idle;
            }
            continue;
        }

        // Tick attack animation; revert to Idle when done.
        if actor.attack_anim_remaining > 0.0 {
            actor.attack_anim_remaining -= dt;
            if actor.attack_anim_remaining <= 0.0 {
                *anim_state = AnimationState::Idle;
            }
        }

        if actor.attack_timer > 0. {
            actor.attack_timer = (actor.attack_timer - dt).max(0.);
        }
        if actor.decision_delay > 0. {
            actor.decision_delay = (actor.decision_delay - dt).max(0.);
        }
        if actor.attack_anim_remaining <= 0.
            && let Some(choice) = actor.winding
        {
            actor.winding = None;
            let melee = actor.party_distance(transform.translation, player_pos, settings.eye_height)
                < openmm_data::assets::monsters::behavior::MELEE;
            if *mode == MonsterAiMode::Aggro {
                incoming.release(
                    enemy,
                    &actor,
                    transform.translation,
                    player_pos,
                    melee,
                    &mut commands,
                    choice,
                );
            }
            continue;
        }
        if *mode != MonsterAiMode::Aggro
            || actor.attack_timer > 0.
            || actor.attack_anim_remaining > 0.
            || actor.decision_delay > 0.
        {
            continue;
        }
        let distance = actor.party_distance(transform.translation, player_pos, settings.eye_height);
        if distance >= openmm_data::assets::monsters::behavior::PURSUIT {
            continue;
        }
        if actor.ai_type.flees(actor.hp, actor.max_hp, distance, actor.attributes) {
            continue;
        }
        let melee = distance < openmm_data::assets::monsters::behavior::MELEE;
        if !melee && !enemy.0.can_attack_at_range() {
            continue;
        }
        let Some(choice) = incoming.begin(enemy, &mut actor, transform.translation, player_pos, melee) else {
            actor.decision_delay = 0.25;
            continue;
        };
        let slow = actor.effects.slowed(clock.ticks());
        actor.attack_timer = if !turn_based && !slow {
            actor.recovery_secs
        } else {
            openmm_data::assets::monsters::behavior::recovery(enemy.0.recovery, turn_based, slow)
        };
        *anim_state = AnimationState::Attacking;
        let windup = enemy.0.windup(choice);
        if turn_based {
            incoming.release(
                enemy,
                &actor,
                transform.translation,
                player_pos,
                melee,
                &mut commands,
                choice,
            );
            actor.attack_anim_remaining = windup.min(actor.attack_timer);
        } else {
            actor.winding = Some(choice);
            actor.attack_anim_remaining = if windup > 0. { windup } else { ATTACK_ANIM_SECS };
            if choice == openmm_data::assets::monsters::combat::Choice::Primary && enemy.0.primary_missile() {
                actor.attack_timer += actor.attack_anim_remaining;
            }
        }

        let attack_sound = actor.sound_ids[ActorSoundSlot::Attack as usize];
        if attack_sound > 0 {
            sounds.try_write(PlayOnceSoundEvent {
                sound_id: attack_sound as u32,
                position: transform.translation,
            });
        }
    }
}

type DeathCandidates<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Actor,
        &'static Transform,
        &'static mut AnimationState,
        Option<&'static CombatProfile>,
        Has<Credited>,
        Option<&'static crate::game::events::hive::Boss>,
    ),
    Without<DyingTimer>,
>;

/// Handle lethal damage: set dying animation, play die sound, add DyingTimer.
pub(crate) fn monster_die_system(
    mut kill_events: bevy::ecs::message::MessageReader<KillActorEvent>,
    mut actors: DeathCandidates,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut commands: Commands,
    mut sounds: Option<MessageWriter<PlayOnceSoundEvent>>,
    mut world_state: Option<ResMut<crate::game::state::WorldState>>,
) {
    for KillActorEvent(entity) in kill_events.read() {
        let Ok((mut actor, transform, mut anim_state, enemy, credited, boss)) = actors.get_mut(*entity) else {
            continue;
        };
        if matches!(*anim_state, AnimationState::Dying | AnimationState::Dead) {
            continue;
        }
        // The EVT group override takes priority over the source DDM group.
        // Reanimated corpses retain their original death and cannot pay twice.
        commands.trigger(super::aggression::Alert(*entity));
        let mut first_death = !credited;
        if let Some(ws) = world_state.as_deref_mut() {
            if actor.ddm_id >= 0 {
                let key = ws.map.name.to_string();
                first_death &= ws.game_vars.dead_actor_ids.entry(key).or_default().insert(actor.ddm_id);
            }
            if first_death {
                let vars = &mut ws.game_vars;
                let group = vars.actor_groups.get(&actor.ddm_id).copied().unwrap_or(actor.group_id);
                let count = vars.killed_groups.entry(group).or_default();
                *count = count.saturating_add(1);
            }
        }
        if first_death && let Some(boss) = boss {
            commands.run_system_cached_with(crate::game::events::hive::on_death, *boss);
        }
        if let Some(enemy) = enemy
            && actor.hostile
            && first_death
        {
            reward(enemy, &mut party, &mut save);
        }
        actor.winding = None;
        actor.hp = 0;
        actor.credited = true;
        info!("Actor '{}' (ddm_id={}) killed (hp→0)", actor.name, actor.ddm_id);
        *anim_state = AnimationState::Dying;
        // Play got_hit immediately (impact grunt), then die as the animation starts.
        let hit_sound = actor.sound_ids[ActorSoundSlot::GotHit as usize];
        if hit_sound > 0 {
            sounds.try_write(PlayOnceSoundEvent {
                sound_id: hit_sound as u32,
                position: transform.translation,
            });
        }
        let die_sound = actor.sound_ids[ActorSoundSlot::Die as usize];
        if die_sound > 0 {
            sounds.try_write(PlayOnceSoundEvent {
                sound_id: die_sound as u32,
                position: transform.translation,
            });
        }
        let duration = enemy
            .map(|e| e.0.animation_ticks[2])
            .filter(|t| *t > 0)
            .map_or(DYING_ANIM_SECS, |t| {
                f32::from(t) / openmm_data::save::character::RECOVERY_PER_SECOND
            });
        commands.entity(*entity).insert((DyingTimer(duration), Credited));
    }
}

/// When DyingTimer expires, transition to Dead state and remove the timer.
/// The corpse stays in the world until looted.
fn dying_to_dead_system(
    time: Res<Time>,
    mut query: Query<(Entity, &mut DyingTimer, &mut AnimationState)>,
    mut commands: Commands,
) {
    for (entity, mut timer, mut anim_state) in query.iter_mut() {
        timer.0 -= time.delta_secs();
        if timer.0 <= 0.0 {
            *anim_state = AnimationState::Dead;
            commands.entity(entity).remove::<DyingTimer>().insert(ActorDead);
        }
    }
}
