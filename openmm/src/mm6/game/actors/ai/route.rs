//! Local pursuit detours. Only blocked actors request a search. Every edge
//! follows the same floor, water, door and wall rules as a live movement step.
use super::super::physics::ACTOR_MAX_CLIMB;
use super::{Actor, Navigation};
use bevy::prelude::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

const PITCH: f32 = 64.;
const SEARCH_LIMIT: usize = 192;
const RETRY: f32 = 0.75;
pub(super) const SEARCHES_PER_TICK: usize = 3;

#[derive(Default)]
pub(in crate::mm6::game::actors) struct Route {
    // Reversed so the next waypoint can be popped without shifting the rest.
    steps: Vec<Vec3>,
    goal: Vec3,
    retry: f32,
    shortcut_delay: f32,
    heading: Vec3,
    heading_remaining: f32,
    separating: bool,
}

impl Route {
    pub(in crate::mm6::game::actors) fn clear(&mut self) {
        self.steps.clear();
        self.retry = 0.;
        self.reset_heading();
    }

    pub(super) fn reset_heading(&mut self) {
        self.heading_remaining = 0.;
        self.separating = false;
    }

    pub(super) fn separating(&self) -> bool {
        self.separating && self.heading_remaining > 0.
    }

    pub(super) fn separate(&mut self, heading: Vec3, seconds: f32) {
        self.heading = heading;
        self.heading_remaining = seconds;
        self.separating = true;
    }

    /// MM6 0x402619, 0x402AE3 and 0x402CB7. A normal melee pursuit
    /// uses a short direct heading near the party and longer angled runs
    /// farther away. Leave obstacle routes in charge when steering fails.
    pub(super) fn approach(
        &mut self,
        pos: Vec3,
        goal: Vec3,
        distance: f32,
        dt: f32,
        roll: impl FnOnce() -> u64,
    ) -> Vec3 {
        if !self.steps.is_empty() || self.retry > 0. {
            self.reset_heading();
            return goal;
        }
        let delta = goal - pos;
        if self.heading_remaining <= 0. {
            self.separating = false;
            self.heading = delta.with_y(0.).normalize_or_zero();
            if distance >= super::MISSILE_HOLD {
                let sign = if roll() & 1 == 0 { -1. } else { 1. };
                self.heading = Quat::from_rotation_y(sign * std::f32::consts::FRAC_PI_4) * self.heading;
                self.heading_remaining = 1.;
            } else {
                self.heading_remaining = 32. / 128.;
            }
        }
        self.heading_remaining -= dt;
        (pos + self.heading * delta.xz().length()).with_y(goal.y)
    }
    pub(super) fn continuing_turn(&self) -> bool {
        self.heading_remaining > 0.
    }

    // 0x407626 chooses 32-tick pursuit actions. Near archers aim
    // around the party by 16 angular units, alternating by slot (0x402827).
    pub(super) fn turn_goal(&mut self, pos: Vec3, goal: Vec3, orbit: bool, odd: bool, seconds: f32) -> Vec3 {
        if self.heading_remaining <= 0. {
            let radial = (pos - goal).with_y(0.);
            let delta = if orbit {
                let angle = std::f32::consts::TAU * 16. / 2048.;
                Quat::from_rotation_y(if odd { -angle } else { angle }) * radial - radial
            } else {
                -radial
            };
            self.heading = delta.normalize_or_zero();
            // Initial assignment does not age the action. 0x40738A
            // renews it only once elapsed ticks exceed the duration.
            self.heading_remaining = 32. / 128. + seconds;
        }
        self.heading_remaining -= seconds;
        (pos + self.heading * (goal - pos).xz().length()).with_y(goal.y)
    }

    pub(super) fn waypoint(&mut self, pos: Vec3, target: Vec3) -> Vec3 {
        while self.steps.last().is_some_and(|p| (*p - pos).xz().length_squared() < 1.) {
            self.steps.pop();
        }
        self.steps.last().copied().unwrap_or(target)
    }
}

impl Navigation<'_> {
    pub(super) fn pursue(
        &self,
        actor: &mut Actor,
        pos: &mut Vec3,
        target: Vec3,
        travel: super::steering::Travel,
        searches: &mut usize,
    ) -> bool {
        let dt = travel.seconds;
        actor.route.retry -= dt;
        if !actor.route.steps.is_empty() {
            actor.route.shortcut_delay -= dt;
            // A door may have opened since this route was computed. Check
            // the actor's whole body rather than a ray to the party's eye.
            if target.distance_squared(actor.route.goal) > (2. * PITCH).powi(2) {
                actor.route.steps.clear();
            } else if actor.route.shortcut_delay <= 0. {
                actor.route.shortcut_delay = 0.25;
                if self.reaches(actor, *pos, target) {
                    actor.route.steps.clear();
                }
            }
        }
        // Keep cheap local steering for open ground and simple wall slides.
        let moved = self.advance(actor, pos, target, travel, true);
        let different_floor = self.indoor_floors(actor).is_some() && (pos.y - target.y).abs() > ACTOR_MAX_CLIMB;
        if !moved || actor.cached_steer_offset.is_some() || (different_floor && actor.route.steps.is_empty()) {
            actor.route.steps.clear();
            if actor.route.retry <= 0. && *searches > 0 {
                *searches -= 1;
                actor.route.retry = RETRY;
                actor.route.shortcut_delay = 0.25;
                actor.route.goal = target;
                actor.route.steps = self.detour(actor, *pos, target);
            }
        }
        moved
    }

    fn traverse(&self, actor: &Actor, mut from: Vec3, to: Vec3) -> Option<Vec3> {
        let delta = (to - from).with_y(0.);
        let count = (delta.length() / self.movement_radius(actor)).ceil().max(1.) as usize;
        let step = delta / count as f32;
        for _ in 0..count {
            let intended = from + step;
            from = self.probe(actor, from, intended);
            if (from - intended).xz().length_squared() > 0.0001 {
                return None;
            }
        }
        Some(from)
    }

    fn reaches(&self, actor: &Actor, from: Vec3, goal: Vec3) -> bool {
        self.traverse(actor, from, goal)
            .is_some_and(|at| self.indoor_floors(actor).is_none() || (at.y - goal.y).abs() <= ACTOR_MAX_CLIMB)
    }

    fn detour(&self, actor: &Actor, start: Vec3, goal: Vec3) -> Vec<Vec3> {
        // A* on a grid anchored at the collision point. Keep the resolved
        // height per cell so the next probe starts on the correct floor.
        let estimate = |p: Vec3| {
            let d = (goal - p).xz().abs() / PITCH;
            (10. * d.max_element() + 4. * d.min_element()) as i32
        };
        // The same horizontal cell may be visited under a bridge and on
        // its deck. Keep the actual floor height for edge traversal.
        let stacked = self.indoor_floors(actor).is_some();
        let layer = |p: Vec3| {
            if stacked {
                ((p.y - start.y) / ACTOR_MAX_CLIMB).round() as i32
            } else {
                0
            }
        };
        let root = (0, 0, 0);
        let mut open = BinaryHeap::from([Reverse((estimate(start), 0, root))]);
        let mut nodes = HashMap::from([(root, (0, start, root))]);
        // On equal total cost expand the closer node first. A broad
        // diagonal corridor otherwise spends the search budget on ties.
        let mut closest = root;
        let mut remaining = estimate(start);
        for _ in 0..SEARCH_LIMIT {
            let Some(Reverse((_, negative_cost, key))) = open.pop() else {
                break;
            };
            let cost = -negative_cost;
            let (best, at, _) = nodes[&key];
            if cost != best {
                continue;
            }
            if (goal - at).xz().length_squared() <= PITCH * PITCH && self.reaches(actor, at, goal) {
                closest = key;
                break;
            }
            // Keep a useful prefix when the party is beyond this search.
            // Avoid oscillating for sub-cell gains at a closed door.
            let distance = estimate(at);
            if distance < remaining && distance + 20 <= estimate(start) {
                closest = key;
                remaining = distance;
            }
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let next = (key.0 + dx, key.1 + dz, 0);
                    let new_cost = cost + if dx == 0 || dz == 0 { 10 } else { 14 };
                    if !stacked && nodes.get(&next).is_some_and(|(known, _, _)| *known <= new_cost) {
                        continue;
                    }
                    let dest = start + Vec3::new(next.0 as f32, 0., next.1 as f32) * PITCH;
                    let Some(point) = self.traverse(actor, at, dest) else {
                        continue;
                    };
                    let next = (next.0, next.1, layer(point));
                    if stacked && nodes.get(&next).is_some_and(|(known, _, _)| *known <= new_cost) {
                        continue;
                    }
                    nodes.insert(next, (new_cost, point, key));
                    open.push(Reverse((new_cost + estimate(point), -new_cost, next)));
                }
            }
        }
        let mut path = Vec::new();
        while closest != root {
            let (_, point, prev) = nodes[&closest];
            path.push(point);
            closest = prev;
        }
        path
    }
}

#[test]
fn far_heading_lasts_one_second_then_closes_directly() {
    let mut route = Route::default();
    let goal = Vec3::X * 1500.;
    let first = route.approach(Vec3::ZERO, goal, 1024., 0.5, || 1);
    assert!((first.x - first.z.abs()).abs() < 0.01);
    let second = route.approach(Vec3::ZERO, goal, 990., 0.5, || panic!());
    assert_eq!(first, second);
    assert_eq!(route.approach(Vec3::ZERO, goal, 990., 0.25, || panic!()), goal);
    route.clear();
    let opposite = route.approach(Vec3::ZERO, goal, 1024., 0.25, || 0);
    assert!((opposite.z + first.z).abs() < 0.01);
}
