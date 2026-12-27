//! Ground navigation for the outdoor viewer. VI retains its party physics.
use super::collision::{BuildingColliders, MAX_STEP_UP, WaterMap, build_outdoor_colliders};
use bevy::prelude::*;
use openmm_data::{
    games::outdoor::{Outdoor, PartyStart},
    odm::{ODM_HEIGHT_SCALE, ODM_SIZE, ODM_TILE_SCALE},
};

const EYE: f32 = 160.;
const RADIUS: f32 = 24.;
const GRAVITY: f32 = 9800.;
const MIN: f32 = -(ODM_SIZE as f32 * 0.5) * ODM_TILE_SCALE;
const MAX: f32 = MIN + (ODM_SIZE - 1) as f32 * ODM_TILE_SCALE;

#[derive(Resource)]
pub(super) struct Ground {
    heights: Vec<u8>,
    water: WaterMap,
    buildings: BuildingColliders,
}

impl Ground {
    pub fn new(map: Outdoor) -> Self {
        Self {
            buildings: build_outdoor_colliders(&map.models),
            heights: map.heights,
            water: WaterMap { cells: map.deep_water },
        }
    }

    /// Interpolate the actual two triangles rendered by the preview, split
    /// along the top-left to bottom-right diagonal. Keep VI sampling separate.
    fn terrain(&self, x: f32, z: f32) -> f32 {
        // Rounding just inside the positive edge can reach the last vertex.
        let grid = ((Vec2::new(x, z) - Vec2::splat(MIN)) / ODM_TILE_SCALE)
            .min(Vec2::splat((ODM_SIZE as f32 - 1.).next_down()));
        let i = grid.x.floor() as usize + ODM_SIZE * grid.y.floor() as usize;
        let Vec2 { x: u, y: v } = grid.fract();
        let h = |i: usize| self.heights[i] as f32;
        let corner = if u > v { h(i + 1) } else { h(i + ODM_SIZE) };
        (h(i) * (1. - u.max(v)) + corner * (u - v).abs() + h(i + ODM_SIZE + 1) * u.min(v)) * ODM_HEIGHT_SCALE
    }

    /// Original placements can rest below the preview's terrain diagonal.
    pub(super) fn placement(&self, mut pos: Vec3) -> Vec3 {
        if (MIN..MAX).contains(&pos.x) && (MIN..MAX).contains(&pos.z) {
            pos.y = pos.y.max(self.terrain(pos.x, pos.z));
        }
        pos
    }

    fn support(&self, pos: Vec3, feet: f32) -> Option<f32> {
        let (x, z) = (pos.x, pos.z);
        if !(MIN..MAX).contains(&x) || !(MIN..MAX).contains(&z) {
            return None;
        }
        let terrain = self.terrain(x, z);
        let floor = self.buildings.floor_height_at(x, z, feet, MAX_STEP_UP);
        // Bridges and docks can provide support over deep water.
        if self.water.is_water_at(x, z) && !floor.is_some_and(|h| h >= terrain) {
            return None;
        }
        let y = terrain.max(floor.unwrap_or(terrain));
        if self
            .buildings
            .ceiling_height_at(x, z, y, y)
            .is_some_and(|ceiling| ceiling - y < EYE + 8.)
        {
            return None;
        }
        Some(y)
    }

    pub fn start(&self, marker: PartyStart) -> Option<Transform> {
        let [x, y, z] = marker.position;
        let mut pos = Vec3::from_array(super::coords::map_position(x, y, z));
        pos.y = self.support(pos, pos.y)? + EYE;
        let yaw = super::coords::map_yaw(marker.direction);
        Some(Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)))
    }

    pub fn land(&self, camera: &mut Transform) -> bool {
        let pos = camera.translation;
        let Some(y) = self.support(pos, pos.y - EYE) else {
            return false;
        };
        camera.translation.y = y + EYE;
        true
    }

    pub fn walk(&self, pos: &mut Vec3, movement: Vec3, dt: f32, fall: &mut f32) {
        // Keep each horizontal probe shorter than the wall radius even
        // during a boosted frame. Re-evaluate stair support after each move.
        let steps = (movement.length() / (RADIUS * 0.5)).ceil().max(1.) as usize;
        let delta = movement / steps as f32;
        let time = dt / steps as f32;
        for _ in 0..steps {
            let feet = pos.y - EYE;
            let next = self.buildings.resolve_movement(*pos, *pos + delta, RADIUS, EYE);
            let Some((mut next, ground)) = [next, *pos].into_iter().find_map(|p| {
                let ground = self.support(p, feet)?;
                (ground <= feet + MAX_STEP_UP).then_some((p, ground))
            }) else {
                break;
            };
            let grounded = *fall == 0.;
            *fall += GRAVITY * time;
            next.y -= *fall * time;
            if next.y <= ground + EYE || (grounded && feet - ground <= MAX_STEP_UP) {
                next.y = ground + EYE;
                *fall = 0.;
            }
            *pos = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::collision::{CollisionTriangle, CollisionWall};
    use openmm_data::odm::ODM_AREA;
    fn flat() -> Ground {
        Ground {
            heights: vec![0; ODM_AREA],
            water: WaterMap {
                cells: vec![false; ODM_AREA],
            },
            buildings: default(),
        }
    }

    #[test]
    fn height_matches_rendered_diagonal_and_stops_at_map_edge() {
        let mut g = flat();
        g.heights[65 * ODM_SIZE + 65] = 8;
        assert_eq!(g.terrain(256., 256.), 128.);
        assert_eq!(g.terrain(128., 384.), 64.);
        assert_eq!(g.terrain(384., 128.), 64.);
        assert_eq!(g.support(Vec3::new(MAX.next_down(), 0., MAX.next_down()), 0.), Some(0.));
        assert!(g.support(Vec3::new(MAX, 0., 0.), 0.).is_none());
    }

    #[test]
    fn boosted_step_slides_along_wall_without_tunneling() {
        let mut g = flat();
        let verts = [
            Vec3::new(0., 0., -200.),
            Vec3::new(0., 300., -200.),
            Vec3::new(0., 300., 200.),
            Vec3::new(0., 0., 200.),
        ];
        g.buildings.walls.push(CollisionWall::new(Vec3::X, 0., &verts));
        g.buildings.build_grid();
        let mut pos = Vec3::new(70., EYE, 0.);
        g.walk(&mut pos, Vec3::new(-160., 0., 80.), 0.1, &mut 0.);
        assert!((pos - Vec3::new(RADIUS, EYE, 80.)).length() < 0.01);
    }

    #[test]
    fn installed_islands_start_on_foot_and_allow_forward_motion() {
        use openmm_data::games::{Game, Installation};
        for game in [Game::Mm7, Game::Mm8] {
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            let map = Installation::locate(game, &root)
                .unwrap()
                .maps()
                .unwrap()
                .load(game.edition().first_map)
                .unwrap();
            let marker = map.party_start.unwrap();
            let g = Ground::new(map);
            assert!(!g.buildings.walls.is_empty());
            let start = g.start(marker).unwrap();
            let mut pos = start.translation;
            let mut fall = 0.;
            for _ in 0..30 {
                g.walk(&mut pos, start.forward() * 16., 1. / 30., &mut fall);
            }
            assert!(pos.distance(start.translation) > 400., "{game:?}: {pos}");
            assert_eq!(pos.y - EYE, g.support(pos, pos.y - EYE).unwrap());
        }
    }

    #[test]
    fn landing_requires_solid_ground_or_a_bridge() {
        let mut g = flat();
        g.water.cells.fill(true);
        let mut t = Transform::from_xyz(0., 500., 0.);
        assert!(!g.land(&mut t));
        g.buildings.floors.push(CollisionTriangle::new(
            Vec3::new(-100., 32., -100.),
            Vec3::new(0., 32., 100.),
            Vec3::new(100., 32., -100.),
        ));
        g.buildings.build_grid();
        assert!(g.land(&mut t));
        assert_eq!(t.translation.y, 32. + EYE);
    }
}
