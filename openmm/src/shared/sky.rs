use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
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

/// Custom unlit material for the sky with time-scrolling UVs.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub atmosphere: Vec4,
    #[uniform(3)]
    pub moon: Vec4,
    #[uniform(4)]
    pub sky_top: Vec4,
    #[uniform(5)]
    pub horizon: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub sky_texture: Handle<Image>,
}

impl Material for SkyMaterial {
    fn vertex_shader() -> ShaderRef {
        "shared/shaders/sky.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shared/shaders/sky.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

/// Height, UV scale and center UV for intersecting the sky plane in reflections.
pub(crate) const SKY_PROJECTION: Vec4 = Vec4::new(
    SKY_HEIGHT_ABOVE_CAMERA,
    SKY_UV_REPEAT / SKY_SIZE,
    SKY_UV_REPEAT * 0.5,
    0.0,
);

/// An artistic orbit, full at the epoch, one lunation per MM6 month.
/// xyz aims the disc across the sky. w is the phase angle in radians.
pub(crate) fn moon_sample(minutes: u64) -> Vec4 {
    use openmm_data::utils::time::{DAYS_PER_MONTH, MINS_PER_DAY};
    use std::f32::consts::TAU;
    let month = MINS_PER_DAY * DAYS_PER_MONTH;
    let phase = TAU * (minutes % month) as f32 / month as f32;
    let hour_angle = TAU * (minutes % MINS_PER_DAY) as f32 / MINS_PER_DAY as f32;
    let (east, alt) = hour_angle.sin_cos();
    let axis = Vec3::new(-0.81, 0., -0.59);
    let tangent = Vec3::new(-axis.z, 0., axis.x);
    (axis * 0.88 + tangent * east + Vec3::Y * alt * 0.47)
        .normalize()
        .extend(phase)
}
