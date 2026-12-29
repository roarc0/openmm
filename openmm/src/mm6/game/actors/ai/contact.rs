//! Contact response for a pursuing pack. Snapshot before movement so the
//! result does not depend on which actor Bevy happens to advance first.
use super::{Actor, Movers, PURSUIT};
use bevy::prelude::*;

struct Body {
    id: Entity,
    center: Vec3,
    height: f32,
    radius: f32,
}

impl Body {
    fn new(id: Entity, center: Vec3, actor: &Actor) -> Self {
        Self {
            id,
            center,
            height: actor.sprite_half_height,
            radius: actor.reach_radius(),
        }
    }

    fn obstacle(&self, other: &Self, toward: Vec3, step: f32) -> Option<Vec3> {
        let delta = other.center - self.center;
        let flat = delta.with_y(0.);
        if self.id == other.id || delta.y.abs() >= self.height + other.height {
            return None;
        }
        // 0x460F22 skips already interpenetrating bodies. 0x460F30 and
        // 0x461D24 sweep the mover's radius against a 40-unit obstacle.
        let feet = delta.with_y(delta.y + self.height - other.height).abs().as_uvec3();
        if (openmm_data::utils::approximate_distance(feet.to_array()) as f32) < self.radius + other.radius {
            return None;
        }
        let heading = toward.with_y(0.).normalize_or_zero();
        let along = flat.dot(heading);
        let nearest = flat - heading * along.min(step);
        (along > 0. && nearest.length_squared() <= (self.radius + 40.).powi(2)).then_some(flat)
    }
}

#[derive(Default)]
pub(super) struct Pack(Vec<Body>);
impl Pack {
    pub(super) fn nearby(query: &Movers, player: Vec3, ticks: u64) -> Self {
        Self(
            query
                .iter()
                .filter(|(_, tf, a, _, _)| {
                    a.hp > 0
                        && !a.effects.incapacitated(ticks)
                        && tf.translation.distance_squared(player) < (PURSUIT + 512.).powi(2)
                })
                .map(|(id, tf, a, _, _)| Body::new(id, tf.translation, a))
                .collect(),
        )
    }

    pub(super) fn blocker(&self, id: Entity, pos: Vec3, actor: &Actor, goal: Vec3, step: f32) -> Option<Vec3> {
        let body = Body::new(id, pos, actor);
        self.0
            .iter()
            .filter_map(|other| body.obstacle(other, goal - pos, step))
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
    }
}

// 0x46217A calls 0x402DD0 after an outdoor actor collision. At
// 0x402FA2 the action lasts min(256, horizontal distance * 128 / speed).
pub(super) fn break_away(delta: Vec3, toward: Vec3, speed: f32, random: u64) -> (Vec3, f32) {
    let ticks = (delta.length() * 128. / speed).floor().clamp(1., 256.);
    let away = (-delta)
        .try_normalize()
        .unwrap_or_else(|| -toward.with_y(0.).normalize_or_zero());
    // 0x402FDF adds a quarter turn plus a random half turn to the
    // bearing to the obstacle. Center that arc on the reverse bearing.
    let angle = ((random % 1024) as f32 - 512.) * std::f32::consts::TAU / 2048.;
    (Quat::from_rotation_y(angle) * away, ticks / 128.)
}

#[test]
fn pursuing_pack_separates_only_on_the_same_floor_and_in_front() {
    let body = |i, center| Body {
        id: Entity::from_raw_u32(i).unwrap(),
        center,
        height: 70.,
        radius: 32.,
    };
    let me = body(1, Vec3::ZERO);
    let front = body(2, Vec3::X * 80.);
    assert_eq!(me.obstacle(&front, Vec3::X, 8.), Some(front.center));
    assert_eq!(me.obstacle(&front, Vec3::NEG_X, 8.), None);
    assert_eq!(me.obstacle(&body(3, Vec3::Y * 140. + Vec3::X * 80.), Vec3::X, 8.), None);
    assert_eq!(me.obstacle(&me, Vec3::X, 8.), None);
    assert_eq!(me.obstacle(&front, Vec3::X, 7.), None);
    assert_eq!(me.obstacle(&body(4, Vec3::X * 50.), Vec3::X, 20.), None);
    let (heading, time) = break_away(front.center, Vec3::X, 160., 128);
    assert!(heading.x < 0.);
    assert_eq!(time, 0.5);
    let turn = |roll| break_away(front.center, Vec3::X, 160., roll).0;
    assert!(turn(256).z * turn(768).z < 0.);
    assert!(turn(512).abs_diff_eq(Vec3::NEG_X, 1e-5));
}
