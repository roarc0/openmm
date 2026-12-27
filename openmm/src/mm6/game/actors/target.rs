//! Shared visible enemy selection for party attacks and offensive spells.
use super::{
    Actor,
    combat::{ActorDead, DyingTimer},
};
use crate::mm6::game::{
    map::{collision::TerrainHeightMap, indoor::OccluderFaces},
    player::PlayerCamera,
};
use crate::system::config::GameConfig;
use bevy::{ecs::system::SystemParam, prelude::*};

type VisibleActors<'w, 's> =
    Query<'w, 's, (Entity, &'static Actor, &'static GlobalTransform), (Without<DyingTimer>, Without<ActorDead>)>;

/// Faces include indoor doors and outdoor models. Outdoor terrain is
/// separate from the model mesh and must occlude the same rays.
#[derive(SystemParam)]
pub(crate) struct CombatCover<'w> {
    walls: Option<ResMut<'w, OccluderFaces>>,
    terrain: Option<Res<'w, TerrainHeightMap>>,
}

impl CombatCover<'_> {
    /// 430BBE includes the party's 32-unit radius. 430C02 then checks
    /// visibility from eye level. Use the same rule for friendly and hostile blasts.
    pub(crate) fn blast_reaches_party(&mut self, eye: Vec3, center: Vec3, radius: f32) -> bool {
        radius > 0. && eye.distance_squared(center) < (radius + 32.).powi(2) && !self.blocked(eye, center)
    }

    pub(crate) fn blocked(&mut self, from: Vec3, to: Vec3) -> bool {
        if self.walls.as_deref_mut().is_some_and(|walls| walls.blocked(from, to)) {
            return true;
        }
        self.terrain.as_deref().is_some_and(|terrain| {
            let delta = to - from;
            let length = delta.length();
            length > 0. && terrain.ray_hit(from, delta / length, length).is_some()
        })
    }
}

#[derive(SystemParam)]
pub(crate) struct CombatTargets<'w, 's> {
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<PlayerCamera>>,
    actors: VisibleActors<'w, 's>,
    cover: CombatCover<'w>,
    cfg: Res<'w, GameConfig>,
}
impl CombatTargets<'_, '_> {
    /// A deliberate shot can hit a bystander. Automatic selection remains
    /// restricted to hostiles, and a missed shot follows the camera pitch.
    pub(crate) fn aim(&mut self, clicked: Option<Entity>, player: &Transform) -> (Option<Entity>, Vec3) {
        let (origin, forward) = self
            .camera
            .single()
            .ok()
            .map(|(_, tf)| (tf.translation(), *tf.forward()))
            .unwrap_or((player.translation, *player.forward()));
        let limit = openmm_data::assets::monsters::behavior::PURSUIT;
        let mut nearest = limit;
        let mut aimed = None;
        for (id, actor, at) in &self.actors {
            if actor.hp <= 0 || clicked.is_some_and(|target| target != id) {
                continue;
            }
            let delta = at.translation() - origin;
            let along = delta.dot(forward);
            if clicked.is_none() {
                if along <= 0. || along >= nearest {
                    continue;
                }
                let miss = delta - forward * along;
                if miss.y.abs() > actor.sprite_half_height
                    || miss.with_y(0.).length_squared() > actor.collision_radius.powi(2)
                {
                    continue;
                }
            }
            if self.cover.blocked(origin, at.translation()) {
                continue;
            }
            nearest = along;
            aimed = Some(id);
        }
        let target = if clicked.is_some() {
            aimed
        } else {
            aimed.or_else(|| {
                self.nearest().filter(|&id| {
                    self.actors
                        .get(id)
                        .is_ok_and(|(_, _, tf)| tf.translation().distance(origin) <= limit)
                })
            })
        };
        (target, forward)
    }
    pub fn nearest(&mut self) -> Option<Entity> {
        self.visible().into_iter().next()
    }
    pub fn visible(&mut self) -> Vec<Entity> {
        self.in_view(false)
    }

    /// 45BE00 reads visible actor sprites up to the supplied depth, including bystanders.
    pub(crate) fn area_targets(&mut self) -> Vec<Entity> {
        self.in_view(true)
    }

    fn in_view(&mut self, area: bool) -> Vec<Entity> {
        let Ok((camera, tf)) = self.camera.single() else {
            return vec![];
        };
        let origin = tf.translation();
        let mut seen = Vec::new();
        let limit = self.cfg.draw_distance;
        for (entity, actor, pos) in &self.actors {
            if (!area && !actor.hostile) || actor.hp <= 0 {
                continue;
            }
            let delta = pos.translation() - origin;
            let distance = delta.length();
            let depth = delta.dot(*tf.forward());
            if distance >= limit || depth <= 0. || (area && depth >= 4096.) {
                continue;
            }
            let Some(ndc) = camera.world_to_ndc(tf, pos.translation()) else {
                continue;
            };
            if ndc.truncate().abs().max_element() > 1. {
                continue;
            }
            if self.cover.blocked(origin, pos.translation()) {
                continue;
            }
            seen.push((distance, entity));
        }
        seen.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        if area {
            seen.truncate(100);
        }
        seen.into_iter().map(|(_, e)| e).collect()
    }
}
