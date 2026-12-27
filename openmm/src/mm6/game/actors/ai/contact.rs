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

    fn obstacle(&self, other: &Self, toward: Vec3) -> Option<Vec3> {
        let delta = other.center - self.center;
        let flat = delta.with_y(0.);
        (self.id != other.id
            && delta.y.abs() < self.height + other.height
            && flat.length_squared() < (self.radius + other.radius).powi(2)
            && flat.dot(toward) >= 0.)
            .then_some(flat)
    }
}

#[derive(Default)]
pub(super) struct Pack(Vec<Body>);
impl Pack {
    pub(super) fn nearby(query: &Movers, player: Vec3) -> Self {
        Self(
            query
                .iter()
                .filter(|(_, tf, a, _, _)| {
                    a.hp > 0 && a.hostile && tf.translation.distance_squared(player) < (PURSUIT + 512.).powi(2)
                })
                .map(|(id, tf, a, _, _)| Body::new(id, tf.translation, a))
                .collect(),
        )
    }

    pub(super) fn blocker(&self, id: Entity, pos: Vec3, actor: &Actor, goal: Vec3) -> Option<Vec3> {
        let body = Body::new(id, pos, actor);
        self.0
            .iter()
            .filter_map(|other| body.obstacle(other, goal - pos))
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
    let angle = (random % 512) as f32 * std::f32::consts::TAU / 2048.;
    (Quat::from_rotation_y(angle) * away, ticks / 128.)
}

#[test]
fn pursuing_pack_separates_only_on_the_same_floor_and_in_front() {
    let body = |i, center| Body {
        id: Entity::from_raw_u32(i).unwrap(),
        center,
        height: 70.,
        radius: 56.,
    };
    let me = body(1, Vec3::ZERO);
    let front = body(2, Vec3::X * 80.);
    assert_eq!(me.obstacle(&front, Vec3::X), Some(front.center));
    assert_eq!(me.obstacle(&front, Vec3::NEG_X), None);
    assert_eq!(me.obstacle(&body(3, Vec3::Y * 140.), Vec3::X), None);
    assert_eq!(me.obstacle(&me, Vec3::X), None);
    let (heading, time) = break_away(front.center, Vec3::X, 160., 128);
    assert!(heading.x < 0.);
    assert_eq!(time, 0.5);
}
