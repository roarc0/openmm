use bevy::math::Vec3;
use bevy::prelude::*;

/// Info about a single clickable indoor face.
pub struct FaceInfo {
    pub event_id: u16,
    pub normal: Vec3,
    pub plane_dist: f32,
    pub vertices: Vec<Vec3>,
}

/// Resource holding all clickable face data for the current map.
#[derive(Resource)]
pub struct Faces {
    pub faces: Vec<FaceInfo>,
}

impl FaceInfo {
    /// MM6 0x420880 rejects packed depth >= 512. The face may also be
    /// its own occluder, so allow a small plane tolerance.
    pub(crate) fn hit_distance(&self, origin: Vec3, ray: Vec3, limit: f32) -> Option<f32> {
        use super::raycast::{point_in_polygon, ray_plane_intersect};
        let t = ray_plane_intersect(origin, ray, self.normal, self.plane_dist)?;
        let hit = origin + ray * t;
        (t < super::MAX_INTERACT_RANGE && t <= limit + 0.01 && point_in_polygon(hit, &self.vertices, self.normal))
            .then_some(t)
    }

    /// MM6 positions the trap relative to the bounds of the clicked face.
    pub(crate) fn center(&self) -> Vec3 {
        let min = self.vertices.iter().copied().reduce(Vec3::min).unwrap_or_default();
        let max = self.vertices.iter().copied().reduce(Vec3::max).unwrap_or_default();
        (min + max) * 0.5
    }
}
