//! Shared short-range steering for pursuit, flight and patrol.
use crate::mm6::game::{
    actors::{
        Actor,
        physics::{is_passable, snap_actor_y},
    },
    map::{
        collision::{BuildingColliders, TerrainHeightMap, WaterMap},
        indoor::DoorColliders,
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};

pub(super) struct Travel {
    pub seconds: f32,
    pub slow: bool,
    pub turn: Option<u16>,
}

#[derive(SystemParam)]
pub(in crate::mm6::game::actors) struct Navigation<'w> {
    buildings: Option<Res<'w, BuildingColliders>>,
    doors: Option<Res<'w, DoorColliders>>,
    terrain: Option<Res<'w, TerrainHeightMap>>,
    water: Option<Res<'w, WaterMap>>,
}

impl Travel {
    pub(super) fn distance(&self, actor: &Actor, running: bool) -> f32 {
        let pace = openmm_data::assets::monsters::behavior::realtime_speed(actor.move_speed as u16, self.slow, running);
        f32::from(pace) * self.seconds
    }
}

impl Navigation<'_> {
    // VI 0x461A67 uses a fixed outdoor walking radius regardless of sprite width.
    pub(super) fn movement_radius(&self, actor: &Actor) -> f32 {
        if self.terrain.is_some() && !actor.can_fly {
            40.
        } else {
            actor.collision_radius
        }
    }

    pub(super) fn indoor_floors(&self, actor: &Actor) -> Option<&BuildingColliders> {
        self.buildings
            .as_deref()
            .filter(|c| !actor.can_fly && self.terrain.is_none() && !c.floors.is_empty())
    }
    // Integrate exponential drag exactly so a turn step and several small
    // real-time steps cover the same distance. Drag is an engine estimate.
    pub(super) fn apply_impulse(&self, actor: &mut Actor, pos: &mut Vec3, dt: f32) {
        const DRAG: f32 = 5.;
        let retained = (-DRAG * dt).exp();
        let direction = actor.knockback.normalize_or_zero();
        let mut distance = actor.knockback.length() * (1. - retained) / DRAG;
        actor.knockback *= retained;
        if actor.knockback.length_squared() < 1. {
            actor.knockback = Vec3::ZERO;
        }
        while distance > 0. {
            let step = distance.min(self.movement_radius(actor).max(1.));
            let next = self.probe(actor, *pos, *pos + direction * step);
            let progress = (next - *pos).dot(direction);
            *pos = next;
            if progress < step * 0.99 {
                actor.knockback = Vec3::ZERO;
                break;
            }
            distance -= step;
        }
    }

    pub(super) fn advance(
        &self,
        actor: &mut Actor,
        pos: &mut Vec3,
        target: Vec3,
        travel: Travel,
        running: bool,
    ) -> bool {
        let mut budget = travel.distance(actor, running);
        if let Some(ticks) = travel.turn {
            let goal = actor.route.waypoint(*pos, target);
            let d = goal - *pos;
            let [x, y, z] = openmm_data::assets::monsters::behavior::turn_stride(
                actor.move_speed as u16,
                travel.slow,
                running,
                ticks,
                [d.x, -d.z, if actor.can_fly { d.y } else { 0. }],
            );
            let stride =
                Vec3::from(crate::mm6::game::map::coords::mm6_position_to_bevy(x, y, z)).clamp_length_max(d.length());
            budget = stride.length();
            // Preserve integer endpoints on clear ground. Use the same
            // collision probes and detours as real time for blocked paths.
            if budget <= self.movement_radius(actor) && budget > 0. {
                let dest = *pos + stride;
                let next = self.probe(actor, *pos, dest);
                if next.xz() == dest.xz() {
                    actor.cached_steer_offset = None;
                    actor.facing_yaw = d.x.atan2(d.z);
                    *pos = next;
                    return true;
                }
            }
        }
        let start = *pos;
        // Collision resolves penetration near the end of each step. A long
        // turn or a throttled actor must never jump across the whole wall.
        while budget > 0. {
            let step = budget.min(self.movement_radius(actor));
            let target = actor.route.waypoint(*pos, target);
            let delta = target - *pos;
            let stride = if actor.can_fly { delta } else { delta.with_y(0.) }.clamp_length_max(step);
            let step = stride.length();
            if step < 0.001 {
                break;
            }
            let mut offset = actor.cached_steer_offset;
            let (mut next, yaw) = steer(*pos, target, stride.xz().length(), &mut offset, |dest| {
                self.probe(actor, *pos, dest)
            });
            if stride.y != 0. {
                next = self.probe(actor, next, next + Vec3::Y * stride.y);
            }
            actor.cached_steer_offset = offset;
            if next == *pos {
                break;
            }
            if next.xz() != pos.xz() {
                actor.facing_yaw = yaw;
            }
            *pos = next;
            budget -= step;
        }
        *pos != start
    }

    pub(super) fn probe(&self, actor: &Actor, from: Vec3, mut dest: Vec3) -> Vec3 {
        let radius = self.movement_radius(actor);
        let height = actor.sprite_half_height;
        if let Some(walls) = &self.buildings {
            dest = walls.resolve_movement(from, dest, radius, height);
        }
        if let Some(doors) = &self.doors {
            // Door walls expect a top position and the distance down to the
            // feet. An actor transform is at mid-body, unlike the player eye.
            let top = Vec3::Y * height;
            let resolved = doors.resolve_movement(from + top, dest + top, radius, height * 2.);
            dest.x = resolved.x;
            dest.z = resolved.z;
        }
        // A missing indoor floor is a ledge, not a continuation of the
        // previous platform. Use the same step limit going down as going up.
        let y = if actor.can_fly {
            // MM6.exe 460A6B computes vertical velocity from pitch. Keep
            // altitude over gaps and limit travel to the current room.
            let feet = from.y - height;
            let mut low = self.terrain.as_ref().map_or(f32::MIN, |terrain| {
                crate::mm6::game::map::collision::sample_terrain_height(&terrain.heights, dest.x, dest.z) + height
            });
            let mut high = f32::MAX;
            if let Some(room) = &self.buildings {
                if let Some(floor) = room.floor_height_at(dest.x, dest.z, feet, 0.) {
                    low = low.max(floor + height);
                }
                if let Some(ceiling) = room.ceiling_height_at(dest.x, dest.z, from.y + height - 0.01, feet) {
                    high = ceiling - height;
                }
            }
            if low > high || low > from.y + (dest - from).xz().length() + 0.01 {
                return from;
            }
            dest.y.clamp(low, high)
        } else if let Some(floors) = self.indoor_floors(actor) {
            let feet = from.y - height;
            let climb = super::super::physics::ACTOR_MAX_CLIMB;
            let Some(floor) = floors.floor_height_at(dest.x, dest.z, feet, climb) else {
                return from;
            };
            if feet - floor > climb {
                return from;
            }
            floor + height
        } else {
            snap_actor_y(dest, height, self.terrain.as_deref(), self.buildings.as_deref())
        };
        // Check the underside of lifting doors at the resolved elevation.
        // Stepping onto a stair can put the head inside a previously clear slab.
        if self
            .doors
            .as_ref()
            .is_some_and(|doors| doors.blocks_entry(dest.x, dest.z, y - height, y + height, radius))
        {
            return from;
        }
        if is_passable(actor, from.y, dest, y, self.water.as_deref()) {
            dest.with_y(y)
        } else {
            from
        }
    }
}

/// Probe terrain as well as solid walls before choosing a heading. Measure
/// horizontal progress only, so a change of floor height cannot win a probe.
fn steer(from: Vec3, target: Vec3, step: f32, cache: &mut Option<f32>, probe: impl Fn(Vec3) -> Vec3) -> (Vec3, f32) {
    let delta = (target - from).with_y(0.);
    let remaining = delta.length();
    if remaining < 1. {
        *cache = None;
        return (from, 0.);
    }
    let yaw = delta.x.atan2(delta.z);
    let stride = step.min(remaining);
    let candidate = |offset: f32| {
        let angle = yaw + offset;
        let dir = Vec3::new(angle.sin(), 0., angle.cos());
        let next = probe(from + dir * stride);
        let progress = (next - from).dot(dir);
        (next, angle, progress)
    };
    let (mut best, mut facing, mut progress) = candidate(0.);
    if progress >= stride * 0.7 {
        *cache = None;
        return (best, facing);
    }
    if let Some(offset) = *cache {
        let (p, a, d) = candidate(offset);
        if d >= stride * 0.7 {
            return (p, a);
        }
    }
    *cache = None;
    for degrees in [45f32, -45., 90., -90.] {
        let offset = degrees.to_radians();
        let (p, a, d) = candidate(offset);
        if d > progress + 0.001 {
            best = p;
            facing = a;
            progress = d;
            *cache = Some(offset);
        }
    }
    if progress <= 0. { (from, yaw) } else { (best, facing) }
}

#[test]
fn steering_stops_at_target_and_clears_the_detour() {
    let mut cache = Some(0.7);
    let point = Vec3::X * 10.;
    let (dest, yaw) = steer(Vec3::ZERO, point, 70., &mut cache, |p| p);
    assert_eq!(cache, None);
    assert!(dest.distance(point) < 0.001);
    assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 0.001);
    cache = Some(0.5);
    assert_eq!(steer(point, point, 1., &mut cache, |p| p).0, point);
    assert_eq!(cache, None);
}

#[test]
fn a_blocked_direct_route_tries_terrain_safe_alternatives() {
    let mut cache = None;
    let (next, _) = steer(Vec3::ZERO, Vec3::X * 500., 10., &mut cache, |p| {
        if p.z.abs() < 4. { Vec3::ZERO } else { p }
    });
    assert!(next.x > 0. && next.z.abs() > 4.);
    assert!(cache.is_some());
}
