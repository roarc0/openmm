//! One clock for AI movement and attack recovery. Real time may batch distant
//! actors. A turn step already contains the exact elapsed recovery ticks.
use super::Actor;
use crate::mm6::game::{
    player::party::turns::{Round, Step},
    state::tick::{GameTickConfig, actor_steps, position_phase},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::save::character::RECOVERY_PER_SECOND;

// MM6.exe 0x40154D considers indoor actors up to 10240 units.
// Graphics settings must not pause enemies at short draw distances.
pub(super) const ACTIVE_RANGE_SQ: f32 = 10240. * 10240.;

#[derive(SystemParam)]
pub(super) struct ActorClock<'w> {
    time: Res<'w, Time>,
    game_time: Res<'w, crate::mm6::game::state::GameTime>,
    schedule: Res<'w, GameTickConfig>,
    round: Option<Res<'w, Round>>,
}
pub(super) struct Elapsed {
    pub seconds: f32,
    pub check_sight: bool,
}

impl ActorClock<'_> {
    pub fn ticks(&self) -> u64 {
        self.game_time.ticks()
    }
    pub fn phase(&self) -> Step {
        self.round.as_deref().map_or(Step::Waiting, |r| r.step)
    }
    pub fn first_movement_frame(&self) -> bool {
        self.round.as_ref().is_some_and(|r| r.first_movement_frame())
    }
    pub fn dispatch(&self) -> Option<f32> {
        self.round.as_ref()?.dispatch
    }
    pub fn frame_seconds(&self) -> f32 {
        self.time.delta_secs()
    }
    pub fn elapsed(&self, actor: &Actor, distance_sq: f32) -> Option<Elapsed> {
        let limit = ACTIVE_RANGE_SQ;
        if distance_sq > limit {
            return None;
        }
        if let Step::Enemy(ticks) | Step::Move(ticks) | Step::Combat(ticks) = self.phase() {
            return Some(Elapsed {
                seconds: f32::from(ticks) / RECOVERY_PER_SECOND,
                check_sight: true,
            });
        }
        let phase = position_phase(actor.initial_position.x, actor.initial_position.z);
        let tick = self.schedule.tick;
        let steps = actor_steps(
            tick,
            phase,
            distance_sq,
            self.schedule.close_range_sq,
            self.schedule.medium_range_sq,
            limit,
        )?;
        Some(Elapsed {
            seconds: self.time.delta_secs() * steps as f32,
            check_sight: tick.wrapping_add(phase) % 8 < steps,
        })
    }
}
