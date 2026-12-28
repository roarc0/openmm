//! Runtime texture replacement for outdoor BSP faces, driven by EVT events.

use bevy::ecs::message::{Message, MessageReader};
use bevy::prelude::*;

use crate::mm6::assets::GameAssets;

/// Marker on each outdoor BSP model sub-mesh entity — tracks which model and faces it represents.
#[derive(Component)]
pub struct BspSubMesh {
    pub root: Entity,
    /// Index of the BSP model this sub-mesh belongs to (index into `PreparedWorld::models`).
    pub model_index: u32,
    /// Face indices (into the BSPModel::faces array) that contributed to this sub-mesh.
    pub face_indices: Vec<u32>,
    /// Current texture name on this sub-mesh.
    pub texture_name: String,
}

/// Message to swap the texture on an outdoor BSP model face at runtime.
#[derive(Message)]
pub struct ApplyTextureOutdoors {
    pub model: u32,
    pub facet: u32,
    pub texture_name: String,
}

/// Handle `ApplyTextureOutdoors` messages — swap the material on the matching BSP sub-mesh entity.
pub(super) fn apply_texture_outdoors(
    root: Res<super::continent::Root>,
    mut events: MessageReader<ApplyTextureOutdoors>,
    mut query: Query<(&mut BspSubMesh, &mut MeshMaterial3d<StandardMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<crate::shared::model_textures::ModelTextures>,
    game_assets: Res<GameAssets>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    for ev in events.read() {
        let Some((mut sub, mut mat_handle)) = query
            .iter_mut()
            .find(|(sub, _)| sub.root == root.0 && sub.model_index == ev.model && sub.face_indices.contains(&ev.facet))
        else {
            warn!(
                "SetTextureOutdoors: no sub-mesh found for model={} facet={}",
                ev.model, ev.facet
            );
            continue;
        };

        // Reuse an existing cached material if this texture has been swapped
        // in before; otherwise build one, cache it, and reuse next time.
        let handle = if let Some(h) = cache.swaps.get(&ev.texture_name) {
            h.clone()
        } else {
            let Some(img) = game_assets.lod().bitmap(&ev.texture_name) else {
                warn!("SetTextureOutdoors: texture '{}' not found in LOD", ev.texture_name);
                continue;
            };
            let image = crate::mm6::assets::dynamic_to_bevy_image(img);
            let tex_handle = cache.get(&mut images, &ev.texture_name, &image, &cfg, false);

            let new_mat = StandardMaterial {
                base_color: Color::srgb(1.8, 1.8, 1.8),
                base_color_texture: Some(tex_handle),
                alpha_mode: AlphaMode::Opaque,
                cull_mode: None,
                double_sided: true,
                perceptual_roughness: 0.85,
                reflectance: 0.2,
                specular_tint: Color::srgb(1.0, 0.95, 0.85),
                metallic: 0.0,
                emissive: crate::mm6::prepare::loading::texture_emissive(&ev.texture_name),
                ..default()
            };
            let h = materials.add(new_mat);
            cache.swaps.insert(ev.texture_name.clone(), h.clone());
            h
        };

        // A cached replacement may have sat unused during a lighting change.
        if let Some((unlit, color)) = materials.get(&mat_handle.0).map(|m| (m.unlit, m.base_color))
            && let Some(mut replacement) = materials.get_mut(&handle)
        {
            replacement.unlit = unlit;
            replacement.base_color = color;
        }
        mat_handle.0 = handle;
        sub.texture_name = ev.texture_name.clone();

        info!(
            "SetTextureOutdoors: model={} facet={} → '{}'",
            ev.model, ev.facet, ev.texture_name
        );
    }
}
