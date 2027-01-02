//! Monster melee and missile attack system.
//! Manages swing timing, animation, audio and death transitions.

use bevy::{ecs::message::MessageWriter, prelude::*};

use super::timing::ActorClock;
use crate::mm6::GameState;
use crate::mm6::game::actors::{
    Actor, MonsterAiMode,
    damage::{CombatProfile, Incoming, reward},
};
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::player::party::turns::{self, Round, Step};
use crate::mm6::game::player::{Player, PlayerSettings};
use crate::mm6::game::save::actors::Origin;
use crate::mm6::game::sound::effects::{PlayOnceSoundEvent, SoundSource};
use crate::mm6::game::sprites::AnimationState;
use crate::mm6::game::state::tick::GameTickSet;
use crate::mm6::game::{player::party::Party, save::ActiveSave};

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
        if std::env::var_os("OPENMM_TRACE_COMBAT").is_some() {
            app.add_systems(Last, super::trace::sample.run_if(in_state(GameState::Game)));
        }
        app.add_observer(super::damage::penalize_aggression)
            .add_observer(crate::mm6::game::sound::actor_sounds::flinch)
            .add_observer(super::splat::on_hit)
            .add_observer(super::aggression::rally)
            .add_message::<KillActorEvent>()
            .add_systems(
                Update,
                super::strike::attack
                    .after(crate::mm6::game::events::casting::handle)
                    .after(crate::mm6::game::player::party::turns::update)
                    .after(crate::mm6::game::player::PlayerInputSet)
                    .run_if(in_state(GameState::Game)),
            )
            .add_systems(PostUpdate, monster_die_system.run_if(in_state(GameState::Game)))
            .add_systems(
                PostUpdate,
                super::splat::render
                    .before(bevy::transform::TransformSystems::Propagate)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::combat_view)
                    .run_if(resource_exists::<Assets<crate::mm6::game::sprites::material::SpriteMaterial>>),
            )
            .add_systems(
                FixedUpdate,
                (
                    monster_attack_system.run_if(
                        turns::simulation.or_else(|round: Option<Res<Round>>| {
                            round.is_some_and(|r| matches!(r.step, Step::Enemy(_)))
                        }),
                    ),
                    dying_to_dead_system.run_if(crate::mm6::game::ui::combat_view),
                )
                    .after(GameTickSet)
                    .after(super::ai::monster_ai_system)
                    .run_if(in_state(GameState::Game)),
            );
    }
}

type Attackers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Actor,
        &'static mut AnimationState,
        &'static CombatProfile,
        &'static MonsterAiMode,
        Option<&'static Origin>,
    ),
    (Without<DyingTimer>, Without<ActorDead>),
>;

fn can_fight(actor: &Actor, ticks: u64) -> bool {
    actor.hostile
        && actor.hp > 0
        && !actor.effects.incapacitated(ticks)
        && !actor.effects.afraid(ticks)
        && !actor.effects.charmed(ticks)
}

fn melee_in_range(actor: &Actor, enemy: &CombatProfile, distance: f32) -> Option<bool> {
    use openmm_data::assets::monsters::behavior::{MELEE, PURSUIT};
    if distance >= PURSUIT || actor.ai_type.flees(actor.hp, actor.max_hp, distance, actor.attributes) {
        return None;
    }
    let melee = distance < MELEE;
    (melee || enemy.0.can_attack_at_range()).then_some(melee)
}

type Candidates<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Actor, &'static Transform, &'static MonsterAiMode),
    (
        With<CombatProfile>,
        With<AnimationState>,
        Without<DyingTimer>,
        Without<ActorDead>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct EnemyTurns<'w, 's> {
    candidates: Candidates<'w, 's>,
    player: Query<'w, 's, &'static Transform, With<Player>>,
}

impl EnemyTurns<'_, '_> {
    // Use live actors so deaths, control effects and new hostiles take effect
    // immediately. Source slots, unlike query order, survive a map reload.
    pub(crate) fn animating(&self, now: u64) -> bool {
        let Ok(player) = self.player.single() else { return false };
        self.candidates.iter().any(|(_, actor, tf, mode)| {
            actor.winding.is_some()
                && *mode == MonsterAiMode::Aggro
                && can_fight(actor, now)
                && tf.translation.distance_squared(player.translation) <= super::timing::ACTIVE_RANGE_SQ
        })
    }

    pub(crate) fn next(&self, now: u64) -> Option<u16> {
        let player = self.player.single().ok()?.translation;
        let limit = super::timing::ACTIVE_RANGE_SQ;
        self.candidates
            .iter()
            .filter_map(|(_, actor, tf, mode)| {
                if *mode != MonsterAiMode::Aggro
                    || !can_fight(actor, now)
                    || tf.translation.distance_squared(player) > limit
                {
                    return None;
                }
                let remaining = actor
                    .attack_timer
                    .max(actor.attack_anim_remaining)
                    .max(actor.decision_delay)
                    .max(actor.hit_remaining);
                let ticks = (remaining * openmm_data::save::character::RECOVERY_PER_SECOND).ceil() as u16;
                Some(ticks)
            })
            .min()
    }
}

fn monster_attack_system(
    timing: ActorClock,
    mut incoming: Incoming,
    mut actors: Attackers,
    mut order: Local<Vec<(Option<Origin>, Entity)>>,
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
        Step::Combat(_) | Step::Enemy(_) => true,
        Step::Waiting => false,
    };
    // Source slots are stable across map reloads and ECS archetype changes.
    order.clear();
    order.extend(actors.iter().map(|(id, _, _, _, _, _, origin)| (origin.copied(), id)));
    if turn_based {
        order.sort_unstable();
    }
    for &(_, id) in order.iter() {
        let Ok((_, transform, mut actor, mut anim_state, enemy, mode, _)) = actors.get_mut(id) else {
            continue;
        };
        if matches!(timing.phase(), Step::Enemy(_)) && actor.winding.is_none() {
            continue;
        }
        let distance_sq = transform.translation.distance_squared(player_pos);
        // 0x401B5D advances recovery even for actors outside the active list.
        if !turn_based && distance_sq > super::timing::ACTIVE_RANGE_SQ {
            let dt = timing.frame_seconds();
            actor.attack_timer = (actor.attack_timer - dt).max(0.);
            actor.decision_delay = (actor.decision_delay - dt).max(0.);
            continue;
        }
        let Some(elapsed) = timing.elapsed(&actor, distance_sq) else {
            continue;
        };
        let dt = elapsed.seconds;
        if actor.hit_remaining > 0. {
            actor.hit_remaining = (actor.hit_remaining - dt).max(0.);
            if !turn_based {
                actor.attack_timer = (actor.attack_timer - dt).max(0.);
            }
            if actor.hit_remaining == 0. {
                *anim_state = AnimationState::Idle;
            }
            if !turn_based || actor.hit_remaining > 0. {
                continue;
            }
        }
        if !can_fight(&actor, timing.ticks()) {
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

        // A windup plays in wall time. Only the shared initiative clock
        // spends recovery, including on the frame that releases a blow.
        if !matches!(timing.phase(), Step::Enemy(_)) {
            actor.attack_timer = (actor.attack_timer - dt).max(0.);
            actor.decision_delay = (actor.decision_delay - dt).max(0.);
        }
        if matches!(timing.phase(), Step::Combat(_)) && timing.dispatch().is_none() {
            continue;
        }
        if actor.attack_anim_remaining <= 0.
            && let Some(choice) = actor.winding
        {
            actor.winding = None;
            if *mode == MonsterAiMode::Aggro {
                incoming.release(
                    enemy,
                    &actor,
                    transform.translation,
                    player_pos,
                    settings.eye_height,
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
        let slow = actor.effects.slowed(timing.ticks());
        let recovery = openmm_data::assets::monsters::behavior::recovery(enemy.0.recovery, turn_based, slow);
        if turn_based {
            // 0x407192 and 0x406940 also assign recovery to standing actors
            // that cannot make a valid attack at their current distance.
            actor.attack_timer = recovery.max(1. / openmm_data::save::character::RECOVERY_PER_SECOND);
        }
        let Some(melee) = melee_in_range(&actor, enemy, distance) else {
            continue;
        };
        let Some(choice) = incoming.begin(enemy, &mut actor, transform.translation, player_pos, melee) else {
            if !turn_based {
                actor.decision_delay = 0.25;
            }
            continue;
        };
        *anim_state = AnimationState::Attacking;
        let windup = enemy.0.windup(choice);
        actor.winding = Some(choice);
        actor.attack_anim_remaining = if windup > 0. { windup } else { ATTACK_ANIM_SECS };
        if !turn_based {
            actor.attack_timer = if slow { recovery } else { actor.recovery_secs };
            actor.attack_timer = enemy
                .0
                .realtime_delay(choice, actor.attack_timer, actor.attack_anim_remaining);
        }

        if let Some(frame) = timing.dispatch() {
            actor.attack_anim_remaining = (actor.attack_anim_remaining - frame).max(0.);
            if actor.attack_anim_remaining == 0. {
                actor.winding = None;
                *anim_state = AnimationState::Idle;
                incoming.release(
                    enemy,
                    &actor,
                    transform.translation,
                    player_pos,
                    settings.eye_height,
                    choice,
                );
            }
        }
        let attack_sound = actor.sound_ids[ActorSoundSlot::Attack as usize];
        if attack_sound > 0 {
            sounds.try_write(PlayOnceSoundEvent {
                source: SoundSource::Actor(id),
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
        Option<&'static crate::mm6::game::events::hive::Boss>,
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
    mut world_state: Option<ResMut<crate::mm6::game::state::WorldState>>,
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
            commands.run_system_cached_with(crate::mm6::game::events::hive::on_death, *boss);
        }
        if let Some(enemy) = enemy
            && actor.hostile
            && first_death
        {
            save.party.credit_bounty(enemy.0.monster_id);
            reward(enemy, &mut party, &mut save);
        }
        actor.winding = None;
        actor.hp = 0;
        actor.credited = true;
        info!("Actor '{}' (ddm_id={}) killed (hp→0)", actor.name, actor.ddm_id);
        *anim_state = AnimationState::Dying;
        let die_sound = actor.sound_ids[ActorSoundSlot::Die as usize];
        if die_sound > 0 {
            sounds.try_write(PlayOnceSoundEvent {
                source: SoundSource::Actor(*entity),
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
