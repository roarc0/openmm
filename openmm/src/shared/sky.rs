use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
/// Build a flat horizontal plane mesh for the sky.
/// Coordinates are relative to the camera. The underside faces the player.
pub(crate) fn build_sky_plane(size: f32, uv_repeat: f32) -> Mesh {
    let half = size / 2.0;
    let height = SKY_HEIGHT_ABOVE_CAMERA;
    let positions = vec![
        [-half, height, -half],
        [half, height, -half],
        [half, height, half],
        [-half, height, half],
    ];
    let normals = vec![[0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0], [0.0, -1.0, 0.0]];
    let uvs = vec![[0.0, 0.0], [uv_repeat, 0.0], [uv_repeat, uv_repeat], [0.0, uv_repeat]];
    let indices = vec![0u32, 1, 2, 0, 2, 3];

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Keep the sky plane centered on the camera, always a fixed height above.
pub(crate) const SKY_HEIGHT_ABOVE_CAMERA: f32 = 3000.0;
pub(crate) const SKY_SIZE: f32 = 300000.0;
pub(crate) const SKY_UV_REPEAT: f32 = 12.0;
