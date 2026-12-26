//! Dark Magic raises one visible corpse without changing its allegiance.
use super::*;
use crate::game::{
    actors::{MonsterAiMode, combat::ActorDead, damage::CombatProfile},
    map::indoor::OccluderFaces,
    player::PlayerCamera,
    sprites::AnimationState,
};
use bevy::ecs::system::SystemParam;
use openmm_data::assets::spells::reanimate::{RANGE, eligible};

#[derive(SystemParam)]
pub(crate) struct Reanimate<'w, 's> {
    commands: Commands<'w, 's>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<PlayerCamera>>,
    walls: Option<ResMut<'w, OccluderFaces>>,
    corpses: Query<
        'w,
        's,
        (
            Entity,
            &'static mut Actor,
            &'static GlobalTransform,
            &'static mut AnimationState,
            &'static mut MonsterAiMode,
        ),
        (With<ActorDead>, With<CombatProfile>),
    >,
}

impl Reanimate<'_, '_> {
    pub(super) fn cast(&mut self, level: i16, rank: usize, _clock: &GameTime) -> bool {
        let Ok((camera, tf)) = self.camera.single() else {
            return false;
        };
        let origin = tf.translation();
        let mut nearest = None;
        let mut best = f32::from(RANGE);
        for (entity, actor, position, _, _) in &self.corpses {
            if actor.hp > 0 {
                continue;
            }
            let delta = position.translation() - origin;
            let dist = delta.length();
            if dist >= best || delta.dot(*tf.forward()) <= 0. {
                continue;
            }
            if !camera
                .world_to_ndc(tf, position.translation())
                .is_some_and(|v| v.truncate().abs().max_element() <= 1.)
            {
                continue;
            }
            if let Some(walls) = &mut self.walls
                && walls.min_hit_t_max(origin, delta / dist, dist) < dist
            {
                continue;
            }
            nearest = Some(entity);
            best = dist;
        }
        let Some(entity) = nearest else {
            return false;
        };
        let Ok((_, mut actor, _, mut anim, mut mode)) = self.corpses.get_mut(entity) else {
            return false;
        };
        if !eligible(level, rank, actor.max_hp) {
            return false;
        }
        actor.hp = actor.max_hp;

        actor.effects = default();
        actor.attack_timer = 0.;
        actor.attack_anim_remaining = 0.;
        *mode = MonsterAiMode::Wander;
        *anim = AnimationState::Idle;
        self.commands.entity(entity).remove::<ActorDead>();
        true
    }
}
