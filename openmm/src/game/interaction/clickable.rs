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
    /// MM6 positions the trap relative to the bounds of the clicked face.
    pub(crate) fn center(&self) -> Vec3 {
        let min = self.vertices.iter().copied().reduce(Vec3::min).unwrap_or_default();
        let max = self.vertices.iter().copied().reduce(Vec3::max).unwrap_or_default();
        (min + max) * 0.5
    }
}
