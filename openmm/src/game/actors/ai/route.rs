//! Local pursuit detours. Only blocked actors request a search. Every edge
//! follows the same floor, water, door and wall rules as a live movement step.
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
pub(in crate::game::actors) struct Route {
    // Reversed so the next waypoint can be popped without shifting the rest.
    steps: Vec<Vec3>,
    goal: Vec3,
    retry: f32,
    shortcut_delay: f32,
}

impl Route {
    pub(super) fn clear(&mut self) {
        self.steps.clear();
        self.retry = 0.;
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
        dt: f32,
        searches: &mut usize,
    ) -> bool {
        actor.route.retry -= dt;
        if !actor.route.steps.is_empty() {
            actor.route.shortcut_delay -= dt;
            // A door may have opened since this route was computed. Check
            // the actor's whole body rather than a ray to the party's eye.
            if target.distance_squared(actor.route.goal) > (2. * PITCH).powi(2) {
                actor.route.steps.clear();
            } else if actor.route.shortcut_delay <= 0. {
                actor.route.shortcut_delay = 0.25;
                if self.traverse(actor, *pos, target).is_some() {
                    actor.route.steps.clear();
                }
            }
        }
        // Keep cheap local steering for open ground and simple wall slides.
        let moved = self.advance(actor, pos, target, dt);
        if !moved || actor.cached_steer_offset.is_some() {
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
        let count = (delta.length() / actor.collision_radius).ceil().max(1.) as usize;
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

    fn detour(&self, actor: &Actor, start: Vec3, goal: Vec3) -> Vec<Vec3> {
        // A* on a grid anchored at the collision point. Keep the resolved
        // height per cell so the next probe starts on the correct floor.
        let estimate = |p: Vec3| {
            let d = (goal - p).xz().abs() / PITCH;
            (10. * d.max_element() + 4. * d.min_element()) as i32
        };
        let mut open = BinaryHeap::from([Reverse((estimate(start), 0, (0, 0)))]);
        let mut nodes = HashMap::from([((0, 0), (0, start, (0, 0)))]);
        for _ in 0..SEARCH_LIMIT {
            let Some(Reverse((_, cost, key))) = open.pop() else {
                break;
            };
            let (best, at, _) = nodes[&key];
            if cost != best {
                continue;
            }
            if (goal - at).xz().length_squared() <= PITCH * PITCH && self.traverse(actor, at, goal).is_some() {
                let mut path = Vec::new();
                let mut cursor = key;
                while cursor != (0, 0) {
                    let (_, point, prev) = nodes[&cursor];
                    path.push(point);
                    cursor = prev;
                }
                return path;
            }
            for dx in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let next = (key.0 + dx, key.1 + dz);
                    let new_cost = cost + if dx == 0 || dz == 0 { 10 } else { 14 };
                    if nodes.get(&next).is_some_and(|(known, _, _)| *known <= new_cost) {
                        continue;
                    }
                    let dest = start + Vec3::new(next.0 as f32, 0., next.1 as f32) * PITCH;
                    let Some(point) = self.traverse(actor, at, dest) else {
                        continue;
                    };
                    nodes.insert(next, (new_cost, point, key));
                    open.push(Reverse((new_cost + estimate(point), new_cost, next)));
                }
            }
        }
        Vec::new()
    }
}
