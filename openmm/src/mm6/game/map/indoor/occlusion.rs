//! Shared sight and projectile rays. Only the small door grid changes during motion.
use crate::mm6::game::interaction::raycast::{point_in_polygon, ray_plane_intersect};
use bevy::prelude::*;
/// Info about a single solid face used for ray occlusion.
pub struct OccluderFaceInfo {
    pub normal: Vec3,
    pub plane_dist: f32,
    pub vertices: Vec<Vec3>,
}

/// XZ cell size for the occluder spatial grid. 512 units = 1 MM6 tile.
/// Matches `MAX_INTERACT_RANGE` so a ray of that length crosses at most
/// a 3x3 block of cells.
const OCCLUDER_CELL_SIZE: f32 = 512.0;

/// Resource holding all solid face geometry for ray-occlusion tests.
///
/// Present for both outdoor (BSP model faces) and indoor (BLV wall/floor/ceiling faces)
/// maps. Used by hover and interact systems to gate hits — an NPC or decoration
/// behind a building wall should not be targetable.
///
/// Faces are spatially indexed by XZ cell so `min_hit_t` only tests faces
/// overlapping the ray's swept area instead of brute-forcing all 2000+ faces.
#[derive(Resource, Default)]
pub struct OccluderFaces {
    fixed: FaceGrid,
    panels: FaceGrid,
}

impl OccluderFaces {
    pub fn new(faces: Vec<OccluderFaceInfo>) -> Self {
        Self {
            fixed: FaceGrid::new(faces),
            ..default()
        }
    }

    #[cfg(any(test, feature = "perf_log"))]
    pub(crate) fn face_count(&self) -> usize {
        self.fixed.faces.len() + self.panels.faces.len()
    }

    pub(super) fn set_panels(&mut self, faces: Vec<OccluderFaceInfo>) {
        self.panels = FaceGrid::new(faces);
    }

    pub fn min_hit_t_max(&mut self, origin: Vec3, dir: Vec3, max_t: f32) -> f32 {
        self.surface_hit(origin, dir, max_t).0
    }

    pub(crate) fn surface_hit(&mut self, origin: Vec3, dir: Vec3, max_t: f32) -> (f32, Option<Vec3>) {
        let (limit, normal) = self.fixed.trace(origin, dir, max_t, true);
        let (distance, panel) = self.panels.trace(origin, dir, limit, false);
        let n = panel
            .map(|i| self.panels.faces[i].normal)
            .or_else(|| normal.map(|i| self.fixed.faces[i].normal));
        (distance, n)
    }

    /// Index into the prepared static geometry. A moving panel hides the face behind it.
    pub(crate) fn visible_face(&mut self, origin: Vec3, dir: Vec3, max_t: f32) -> Option<usize> {
        // The grid visits the cells in a ray's bounds. Keep short indoor rays cheap.
        let mut limit = max_t.min(1024.);
        loop {
            let (distance, face) = self.fixed.trace(origin, dir, limit, true);
            if self.panels.trace(origin, dir, distance, false).1.is_some() {
                return None;
            }
            if face.is_some() || limit >= max_t {
                return face;
            }
            limit = (limit * 2.).min(max_t);
        }
    }

    pub(crate) fn blocked(&mut self, from: Vec3, to: Vec3) -> bool {
        let delta = to - from;
        let length = delta.length();
        if length == 0. {
            return false;
        }
        // Cover is two-sided. A monster can stand behind a single wall
        // polygon at the D01 stair bend. Keep camera picking one-sided.
        let dir = delta / length;
        self.fixed.trace(from, dir, length, false).1.is_some()
            || self.panels.trace(from, dir, length, false).1.is_some()
    }
}

#[derive(Default)]
struct FaceGrid {
    faces: Vec<OccluderFaceInfo>,
    /// XZ grid: cell key -> list of face indices into `faces`.
    grid: bevy::platform::collections::HashMap<(i32, i32), Vec<u32>>,
    /// Per-face generation stamp for dedup without per-frame allocation.
    /// Incremented each `min_hit_t_max` call; a face is "tested" if
    /// `tested_gen[i] == current_gen`.
    tested_gen: Vec<u32>,
    current_gen: u32,
}

impl FaceGrid {
    /// Create from a face list and build the spatial grid.
    pub fn new(faces: Vec<OccluderFaceInfo>) -> Self {
        let len = faces.len();
        let mut s = Self {
            faces,
            grid: Default::default(),
            tested_gen: vec![0; len],
            current_gen: 1,
        };
        s.build_grid();
        s
    }

    /// Build the spatial grid from the face list. Call once at map load.
    fn build_grid(&mut self) {
        self.grid.clear();
        for (i, face) in self.faces.iter().enumerate() {
            // Compute XZ AABB of this face.
            let (mut min_x, mut max_x, mut min_z, mut max_z) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for v in &face.vertices {
                min_x = min_x.min(v.x);
                max_x = max_x.max(v.x);
                min_z = min_z.min(v.z);
                max_z = max_z.max(v.z);
            }
            // Insert into every cell the AABB overlaps.
            let cx0 = (min_x / OCCLUDER_CELL_SIZE).floor() as i32;
            let cx1 = (max_x / OCCLUDER_CELL_SIZE).floor() as i32;
            let cz0 = (min_z / OCCLUDER_CELL_SIZE).floor() as i32;
            let cz1 = (max_z / OCCLUDER_CELL_SIZE).floor() as i32;
            for cx in cx0..=cx1 {
                for cz in cz0..=cz1 {
                    self.grid.entry((cx, cz)).or_default().push(i as u32);
                }
            }
        }
    }

    // Static geometry is oriented. A thin sliding panel blocks from either side.
    fn trace(&mut self, origin: Vec3, dir: Vec3, max_t: f32, cull_backfaces: bool) -> (f32, Option<usize>) {
        if self.faces.is_empty() {
            return (max_t, None);
        }
        // Collect the set of cells the ray passes through within max_t.
        let end = origin + dir * max_t.min(10000.0);
        let cx0 = (origin.x.min(end.x) / OCCLUDER_CELL_SIZE).floor() as i32;
        let cx1 = (origin.x.max(end.x) / OCCLUDER_CELL_SIZE).floor() as i32;
        let cz0 = (origin.z.min(end.z) / OCCLUDER_CELL_SIZE).floor() as i32;
        let cz1 = (origin.z.max(end.z) / OCCLUDER_CELL_SIZE).floor() as i32;

        let mut min_t = max_t;
        let mut nearest = None;
        // Bump generation counter for dedup — no per-frame allocation needed.
        self.current_gen = self.current_gen.wrapping_add(1);
        if self.current_gen == 0 {
            // Wraparound: reset all stamps so 0 != current_gen.
            self.tested_gen.fill(0);
            self.current_gen = 1;
        }
        let cur_gen = self.current_gen;

        for cx in cx0..=cx1 {
            for cz in cz0..=cz1 {
                let Some(indices) = self.grid.get(&(cx, cz)) else {
                    continue;
                };
                for &fi in indices {
                    let fi = fi as usize;
                    if self.tested_gen[fi] == cur_gen {
                        continue;
                    }
                    self.tested_gen[fi] = cur_gen;

                    let face = &self.faces[fi];
                    // Back-face cull: if the ray is going the same direction as the
                    // face normal, we're hitting the back side — skip.
                    if cull_backfaces && face.normal.dot(dir) >= 0.0 {
                        continue;
                    }
                    if let Some(t) = ray_plane_intersect(origin, dir, face.normal, face.plane_dist)
                        && t > 0.0
                        && t < min_t
                    {
                        let hit = origin + dir * t;
                        if point_in_polygon(hit, &face.vertices, face.normal) {
                            min_t = t;
                            nearest = Some(fi);
                        }
                    }
                }
            }
        }
        (min_t, nearest)
    }
}

#[test]
fn indoor_map_samples_the_first_face_and_respects_closed_panels() {
    let wall = |z| OccluderFaceInfo {
        normal: Vec3::Z,
        plane_dist: z,
        vertices: [(-5., -5.), (5., -5.), (5., 5.), (-5., 5.)]
            .map(|(x, y)| Vec3::new(x, y, z))
            .to_vec(),
    };
    let mut walls = OccluderFaces::new(vec![wall(-2300.), wall(-1500.)]);
    assert_eq!(walls.visible_face(Vec3::ZERO, Vec3::NEG_Z, 10000.), Some(1));
    walls.set_panels(vec![wall(-500.)]);
    assert_eq!(walls.face_count(), 3);
    assert_eq!(walls.visible_face(Vec3::ZERO, Vec3::NEG_Z, 10000.), None);
    walls.set_panels(vec![]);
    assert_eq!(walls.face_count(), 2);
    assert_eq!(walls.visible_face(Vec3::ZERO, Vec3::NEG_Z, 10000.), Some(1));
}

#[test]
fn single_wall_blocks_cover_from_both_sides_without_changing_picking() {
    let mut walls = OccluderFaces::new(vec![OccluderFaceInfo {
        normal: Vec3::Z,
        plane_dist: 0.,
        vertices: vec![Vec3::new(-1., -1., 0.), Vec3::new(1., -1., 0.), Vec3::Y],
    }]);
    let front = Vec3::Z;
    let back = -front;
    assert!(walls.blocked(front, back));
    assert!(walls.blocked(back, front));
    assert!(!walls.blocked(back, back * 2.));
    assert!(!walls.blocked(front, front));
    assert_eq!(walls.visible_face(back, front, 2.), None);
    assert_eq!(walls.visible_face(front, back, 2.), Some(0));
}
