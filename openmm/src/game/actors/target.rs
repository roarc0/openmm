//! Shared visible enemy selection for party attacks and offensive spells.
use super::{
    Actor,
    combat::{ActorDead, DyingTimer},
};
use crate::game::{map::indoor::OccluderFaces, player::PlayerCamera};
use crate::system::config::GameConfig;
use bevy::{ecs::system::SystemParam, prelude::*};

#[derive(SystemParam)]
pub(crate) struct HostileTarget<'w, 's> {
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<PlayerCamera>>,
    actors:
        Query<'w, 's, (Entity, &'static Actor, &'static GlobalTransform), (Without<DyingTimer>, Without<ActorDead>)>,
    walls: Option<ResMut<'w, OccluderFaces>>,
    cfg: Res<'w, GameConfig>,
}
impl HostileTarget<'_, '_> {
    pub fn nearest(&mut self) -> Option<Entity> {
        self.visible().into_iter().next()
    }
    pub fn visible(&mut self) -> Vec<Entity> {
        let Ok((camera, tf)) = self.camera.single() else {
            return vec![];
        };
        let origin = tf.translation();
        let mut seen = Vec::new();
        let limit = self.cfg.draw_distance;
        for (entity, actor, pos) in &self.actors {
            if !actor.hostile || actor.hp <= 0 {
                continue;
            }
            let delta = pos.translation() - origin;
            let distance = delta.length();
            if distance >= limit || delta.dot(*tf.forward()) <= 0. {
                continue;
            }
            let Some(ndc) = camera.world_to_ndc(tf, pos.translation()) else {
                continue;
            };
            if ndc.truncate().abs().max_element() > 1. {
                continue;
            }
            if let Some(walls) = &mut self.walls
                && walls.min_hit_t_max(origin, delta / distance, distance) < distance
            {
                continue;
            }
            seen.push((distance, entity));
        }
        seen.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        seen.into_iter().map(|(_, e)| e).collect()
    }
}
