//! CPU-side preparation for world meshes. Gameplay supplies the materials
//! and owns entities, collision, interactive faces and map transitions.
use super::textures::{dynamic_to_bevy_image, repeat_sampler};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use openmm_data::{bsp_model::BSPModel, odm::OdmData};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct PreparedModel {
    /// Sub-meshes, one per unique texture in the BSP model.
    pub sub_meshes: Vec<PreparedSubMesh>,
    /// BSP model name (e.g. "TavFrntW", "ArmoryW", "GenStorE").
    pub name: String,
}

pub struct PreparedSubMesh {
    pub mesh: Mesh,
    pub material: StandardMaterial,
    pub texture: Option<Arc<Image>>,
    /// Texture name used by this sub-mesh.
    pub texture_name: String,
    /// Original face indices (into BSPModel::faces) that contributed to this sub-mesh.
    pub face_indices: Vec<u32>,
}

pub(crate) fn terrain_mesh(odm_data: OdmData) -> Mesh {
    let mut mesh = build_textured_mesh(odm_data.positions, odm_data.normals, odm_data.uvs);
    mesh.insert_indices(Indices::U32(odm_data.indices));
    mesh
}

/// Terrain and model materials use vertex normals for lighting and shadow bias.
/// Add tangents only for materials that sample a tangent-space map.
pub(crate) fn build_textured_mesh(positions: Vec<[f32; 3]>, normals: Vec<[f32; 3]>, uvs: Vec<[f32; 2]>) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);

    mesh
}

pub(crate) fn model_texture_names(models: &[BSPModel]) -> impl Iterator<Item = &str> {
    models
        .iter()
        .flat_map(|m| m.texture_names.iter().zip(&m.faces))
        .filter(|(name, face)| !name.is_empty() && face.vertices_count >= 3 && !face.is_invisible())
        .map(|(name, _)| name.as_str())
}

/// Decode each named bitmap once per map. UV normalization and mesh
/// preparation use the same image, including on animated door faces.
pub(crate) fn load_model_textures<'a>(
    names: impl IntoIterator<Item = &'a str>,
    mut decode: impl FnMut(&str) -> Option<image::DynamicImage>,
) -> HashMap<String, Arc<Image>> {
    let mut seen = HashSet::new();
    names
        .into_iter()
        .filter(|name| !name.is_empty() && seen.insert(*name))
        .filter_map(|name| {
            let mut image = dynamic_to_bevy_image(decode(name)?);
            image.sampler = repeat_sampler();
            Some((name.to_owned(), Arc::new(image)))
        })
        .collect()
}

pub(crate) fn texture_sizes<T: std::borrow::Borrow<Image>>(
    textures: &HashMap<String, T>,
) -> HashMap<String, (u32, u32)> {
    textures
        .iter()
        .map(|(key, img)| {
            let img = img.borrow();
            (key.clone(), (img.width(), img.height()))
        })
        .collect()
}

pub(crate) fn prepare_models(
    models: &[BSPModel],
    textures: &HashMap<String, Arc<Image>>,
    material: impl Fn(&str) -> StandardMaterial,
) -> Vec<PreparedModel> {
    let sizes = texture_sizes(textures);
    models
        .iter()
        .map(|model| PreparedModel {
            name: model.header.name.clone(),
            sub_meshes: model
                .textured_meshes(&sizes)
                .into_iter()
                .map(|tm| PreparedSubMesh {
                    mesh: build_textured_mesh(tm.positions, tm.normals, tm.uvs),
                    texture: textures.get(&tm.texture_name).cloned(),
                    material: material(&tm.texture_name),
                    texture_name: tm.texture_name,
                    face_indices: tm.face_indices,
                })
                .collect(),
        })
        .collect()
}

#[test]
fn repeated_surfaces_decode_once_and_keep_original_dimensions() {
    let mut requests = Vec::new();
    let textures = load_model_textures(["stone", "", "missing", "stone", "missing"], |name| {
        requests.push(name.to_owned());
        (name == "stone").then(|| image::DynamicImage::new_rgba8(32, 16))
    });
    assert_eq!(requests, ["stone", "missing"]);
    assert_eq!(
        texture_sizes(&textures),
        HashMap::from([("stone".to_owned(), (32, 16))])
    );
}

#[test]
fn terrain_upload_preserves_indexed_lighting_inputs() {
    let normals = vec![[0., 1., 0.]; 4];
    let mesh = terrain_mesh(OdmData {
        positions: vec![[0., 0., 0.], [1., 0., 0.], [0., 0., 1.], [1., 0., 1.]],
        normals: normals.clone(),
        indices: vec![0, 2, 3, 0, 3, 1],
        uvs: vec![[0., 0.], [1., 0.], [0., 1.], [1., 1.]],
    });
    assert_eq!(mesh.count_vertices(), 4);
    assert_eq!(mesh.indices().unwrap().len(), 6);
    assert_eq!(
        mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().as_float3().unwrap(),
        normals
    );
    assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0));
    assert!(!mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
}
