//! Monster AI state machine: wander and aggro + obstacle-steering.
//!
//! Monsters start in `Wander` mode, patrolling near their guard position.
//! When the player enters `actor.aggro_range`, they switch to `Aggro` and
//! chase the player using probe-based steering to navigate around walls.
//!
use bevy::{ecs::message::MessageWriter, prelude::*};

use super::timing::ActorClock;
use crate::mm6::GameState;
use crate::mm6::game::actors::Actor;
use crate::mm6::game::actors::combat::{ActorDead, DyingTimer};
use crate::mm6::game::optional::OptionalWrite;
use crate::mm6::game::player::party::turns::Step;
use crate::mm6::game::player::{Player, PlayerSettings};
use crate::mm6::game::sound::effects::PlayOnceSoundEvent;
use crate::mm6::game::sprites::{AnimationState, WorldEntity};
use crate::mm6::game::state::tick::GameTickSet;

use openmm_data::ActorSoundSlot;
use openmm_data::assets::monsters::behavior::{MELEE, MISSILE_HOLD, PURSUIT};

mod contact;
mod route;
pub(super) use route::Route;
mod steering;
use steering::Navigation;

/// Current AI mode for a monster entity.
#[derive(Component, Default, PartialEq, Clone, Copy, Debug)]
pub enum MonsterAiMode {
    /// Patrolling near guard position.
    #[default]
    Wander,
    /// Chasing the player.
    Aggro,
}

pub struct MonsterAiPlugin;

impl Plugin for MonsterAiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            monster_ai_system
                .after(GameTickSet)
                .run_if(in_state(GameState::Game))
                .run_if(crate::mm6::game::player::party::turns::simulation),
        );
    }
}

type Movers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static mut Actor,
        &'static mut AnimationState,
        &'static mut MonsterAiMode,
    ),
    (
        With<WorldEntity>,
        Without<DyingTimer>,
        Without<ActorDead>,
        Without<Player>,
    ),
>;

pub(super) fn monster_ai_system(
    timing: ActorClock,
    mut cover: super::target::CombatCover,
    navigation: Navigation,
    player: (Query<&Transform, With<Player>>, Res<PlayerSettings>),
    mut query: Movers,
    mut random: Local<Option<crate::mm6::game::player::party::creation::SplitMix64>>,
    mut sounds: Option<MessageWriter<PlayOnceSoundEvent>>,
    #[cfg(feature = "perf_log")] mut perf: ResMut<crate::mm6::screens::debug::perf_log::PerfCounters>,
) {
    #[cfg(feature = "perf_log")]
    let _start = crate::mm6::screens::debug::perf_log::perf_start();

    let (player, settings) = player;
    let Ok(player_tf) = player.single() else {
        return;
    };
    let player_pos = player_tf.translation;
    if matches!(timing.phase(), Step::Combat(_)) {
        return;
    }
    #[cfg(feature = "perf_log")]
    let mut ai_count: u32 = 0;
    #[cfg(feature = "perf_log")]
    let mut steer_count: u32 = 0;

    let turn_movement = matches!(timing.phase(), Step::Move(_));
    let first_move = timing.first_movement_frame();
    let mut searches = route::SEARCHES_PER_TICK;
    let pack = if !turn_movement && navigation.outdoors() {
        contact::Pack::nearby(&query, player_pos)
    } else {
        contact::Pack::default()
    };
    for (id, mut transform, mut actor, mut anim_state, mut ai_mode) in query.iter_mut() {
        if first_move {
            actor.route.reset_heading();
        }
        if actor.hp <= 0 {
            continue;
        }

        let Some(elapsed) = timing.elapsed(&actor, transform.translation.distance_squared(player_pos)) else {
            continue;
        };
        if actor.knockback != Vec3::ZERO {
            navigation.apply_impulse(&mut actor, &mut transform.translation, elapsed.seconds);
        }
        if actor.hit_remaining > 0. {
            continue;
        }
        if actor.effects.incapacitated(timing.ticks()) {
            *anim_state = AnimationState::Idle;
            continue;
        }
        let my_pos = transform.translation;
        let slow = actor.effects.slowed(timing.ticks());
        let dt = elapsed.seconds * if slow { 0.5 } else { 1. };
        let travel = steering::Travel {
            seconds: dt,
            turn: match timing.phase() {
                Step::Move(ticks) => Some((ticks, slow)),
                _ => None,
            },
        };

        let proximity = actor.proximity_distance(my_pos, player_pos, settings.eye_height);
        let distance = if turn_movement {
            proximity
        } else {
            actor.party_distance(my_pos, player_pos, settings.eye_height)
        };
        let afraid = actor.effects.afraid(timing.ticks())
            || (actor.hostile && actor.ai_type.flees(actor.hp, actor.max_hp, distance, actor.attributes));
        let charmed = actor.effects.charmed(timing.ticks()) || afraid;
        if charmed || !actor.hostile {
            *ai_mode = MonsterAiMode::Wander;
        }
        // Let attack animation play out without interference.
        if matches!(*anim_state, AnimationState::Attacking) && !turn_movement {
            continue;
        }

        #[cfg(feature = "perf_log")]
        {
            ai_count += 1;
        }

        // Fidget sound: play slot [Fidget] periodically while wandering.
        let fidget_sound = actor.sound_ids[ActorSoundSlot::Fidget as usize];
        if *ai_mode == MonsterAiMode::Wander && fidget_sound > 0 {
            actor.fidget_timer -= dt;
            if actor.fidget_timer <= 0.0 {
                let seed = (transform.translation.x * 0.031 + transform.translation.z * 0.017)
                    .abs()
                    .fract();
                actor.fidget_timer = 10.0 + seed * 15.0;
                sounds.try_write(PlayOnceSoundEvent {
                    actor: Some(id),
                    sound_id: fidget_sound as u32,
                    position: transform.translation,
                });
            }
        }

        // ── Aggro state transitions ──────────────────────────────────────────
        if actor.hostile && !charmed && actor.aggro_range > 0.0 {
            // Sample sight on acquisition. Recheck live cover at attack start and release.
            match *ai_mode {
                MonsterAiMode::Wander if proximity < actor.aggro_range => {
                    if !actor.sight_blocked || elapsed.check_sight {
                        actor.sight_blocked = cover.blocked(my_pos, player_pos);
                    }
                    if !actor.sight_blocked {
                        // 0x407550 promotes all three proximity types in turn mode.
                        // Real time explicitly writes 4 only for type 1 (0x402052).
                        if turn_movement || actor.aggro_range == MELEE {
                            actor.alert();
                        }
                        *ai_mode = MonsterAiMode::Aggro;
                        *anim_state = AnimationState::Walking;
                        debug!("Monster '{}' aggros player", actor.name);
                        let alert_sound = actor.sound_ids[ActorSoundSlot::GotHit as usize];
                        if alert_sound > 0 {
                            sounds.try_write(PlayOnceSoundEvent {
                                actor: Some(id),
                                sound_id: alert_sound as u32,
                                position: my_pos,
                            });
                        }
                    }
                }
                // Switching to turns while already pursuing still runs
                // 0x407517–0x407550, without starting a second alert animation.
                MonsterAiMode::Aggro
                    if turn_movement && !actor.at_full_hostility() && proximity < actor.aggro_range =>
                {
                    actor.sight_blocked = cover.blocked(my_pos, player_pos);
                    if !actor.sight_blocked {
                        actor.alert();
                    }
                }
                MonsterAiMode::Aggro if distance >= PURSUIT => {
                    *ai_mode = MonsterAiMode::Wander;
                    actor.wander_target = actor.guarding_position;
                    actor.wander_timer = 60.0;
                    *anim_state = AnimationState::Walking;
                    debug!("Monster '{}' leashes back to guard position", actor.name);
                }
                _ => {}
            }
        }

        actor.fleeing = afraid && actor.move_speed >= 1.;
        if actor.move_speed < 1. {
            continue;
        }
        if afraid {
            let away = (my_pos - player_pos).with_y(0.).try_normalize().unwrap_or(Vec3::X);
            actor.wander_target = my_pos + away * MISSILE_HOLD;
            actor.wander_timer = 1.;
            *anim_state = AnimationState::Walking;
        }
        // ── Aggro: chase the player with obstacle steering ───────────────────
        if *ai_mode == MonsterAiMode::Aggro {
            let hold = if actor.missile_user && !turn_movement {
                MISSILE_HOLD
            } else {
                MELEE
            };
            // 0x4072E7 checks center distance during a pursuit. The
            // initial decision at 0x407503 uses approximate edge distance.
            let in_reach = if turn_movement && actor.route.continuing_turn() {
                let delta = actor.integer_delta(my_pos, player_pos, settings.eye_height);
                (openmm_data::assets::monsters::combat::combat_distance(delta, 0) as f32) < MELEE
            } else {
                distance < hold
            };
            if in_reach && elapsed.check_sight {
                actor.sight_blocked = cover.blocked(my_pos, player_pos);
            }
            if in_reach && !actor.sight_blocked {
                actor.route.clear();
                let facing = player_pos - my_pos;
                actor.facing_yaw = facing.x.atan2(facing.z);
                if *anim_state == AnimationState::Walking {
                    *anim_state = AnimationState::Idle;
                }
            } else {
                *anim_state = AnimationState::Walking;
                #[cfg(feature = "perf_log")]
                {
                    steer_count += 1;
                }
                // Route to the party's floor, not the camera's elevation.
                let goal = player_pos.with_y(player_pos.y - settings.eye_height + actor.sprite_half_height);
                let goal = if turn_movement {
                    let orbit = actor.missile_user && distance < MISSILE_HOLD;
                    let odd = if actor.ddm_id >= 0 {
                        actor.ddm_id % 2 != 0
                    } else {
                        id.index().index() % 2 != 0
                    };
                    actor.route.turn_goal(my_pos, goal, orbit, odd, elapsed.seconds)
                } else if !actor.missile_user && !actor.sight_blocked && navigation.outdoors() && distance < PURSUIT {
                    let mut roll = || {
                        random
                            .get_or_insert_with(crate::mm6::game::player::party::creation::SplitMix64::seeded)
                            .next_u64()
                    };
                    if !actor.route.separating()
                        && let Some(delta) = pack.blocker(id, my_pos, &actor, goal)
                    {
                        let (heading, seconds) = contact::break_away(delta, goal - my_pos, actor.move_speed, roll());
                        actor.route.separate(heading, seconds);
                        actor.decision_delay = actor.decision_delay.max(seconds);
                    }
                    actor.fleeing = actor.route.separating();
                    actor.route.approach(my_pos, goal, distance, elapsed.seconds, roll)
                } else {
                    actor.route.reset_heading();
                    goal
                };
                if !navigation.pursue(&mut actor, &mut transform.translation, goal, travel, &mut searches) {
                    *anim_state = AnimationState::Idle;
                }
            }
            continue;
        }

        // ── Wander: patrol near guard position ──────────────────────────────
        actor.route.clear();
        actor.wander_timer -= dt;

        if actor.wander_timer <= 0.0 {
            let pos_seed = actor.initial_position.x * 7.3 + actor.initial_position.z * 13.7;

            if *anim_state == AnimationState::Idle {
                let target_hash = actor.wander_target.x * 3.1 + actor.wander_target.z * 5.7;
                let seed = pos_seed * 1.618 + target_hash;
                let angle = seed.sin() * std::f32::consts::TAU;
                let dist = actor.tether_distance * seed.cos().abs();
                actor.wander_target = actor.guarding_position + Vec3::new(angle.cos() * dist, 0.0, angle.sin() * dist);
                actor.wander_timer = 3.0 + (seed.cos().abs()) * 3.0;
                *anim_state = AnimationState::Walking;
            } else {
                actor.wander_timer = 2.0 + (pos_seed * 3.7).sin().abs() * 3.0;
                *anim_state = AnimationState::Idle;
            }
        }

        if *anim_state == AnimationState::Walking {
            let dir = actor.wander_target - my_pos;
            let flat_dir = Vec3::new(dir.x, 0.0, dir.z);
            if flat_dir.length() > 20.0 {
                #[cfg(feature = "perf_log")]
                {
                    steer_count += 1;
                }
                let target = actor.wander_target;
                if !navigation.advance(&mut actor, &mut transform.translation, target, travel, afraid) {
                    *anim_state = AnimationState::Idle;
                    actor.wander_timer = 0.0;
                }
            } else {
                *anim_state = AnimationState::Idle;
                actor.wander_timer = 2.0;
            }
        }
    }

    #[cfg(feature = "perf_log")]
    {
        perf.ai_iter += ai_count;
        perf.ai_steer_calls += steer_count;
        perf.time_ai_us += crate::mm6::screens::debug::perf_log::perf_elapsed_us(_start);
    }
}
