use bevy::prelude::*;

use crate::mm6::game::map::coords::mm6_fixed_normal_to_bevy;
use crate::mm6::prepare::loading::PreparedWorld;

use super::bsp_water::{BasinStone, BspWaterExtension, BspWaterMaterial, is_bsp_water_texture};
use super::texture_swap::BspSubMesh;

/// Spawn BSP buildings as children of the terrain entity.
///
/// Sub-meshes whose texture name matches [`is_bsp_water_texture`] (currently
/// `WtrTyl`) are spawned with [`BspWaterMaterial`] so they get the same
/// scroll+wave animation as terrain water; every other sub-mesh stays on
/// plain `StandardMaterial`. `bsp_water_materials` is optional so the
/// outdoor plugin still works when the water-material plugin is disabled —
/// those faces just render as static in that case.
#[allow(clippy::too_many_arguments)]
pub fn spawn_bsp_models(
    commands: &mut Commands,
    terrain_entity_id: Entity,
    prepared: &mut PreparedWorld,
    textures: &mut crate::shared::model_textures::ModelTextures,
    limit: usize,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    mut bsp_water_materials: Option<&mut Assets<BspWaterMaterial>>,
    images: &mut Assets<Image>,
    cfg: &crate::system::config::GameConfig,
) {
    let model_sampler = crate::mm6::assets::sampler_for_filtering(&cfg.models_filtering);
    // Whole models preserve face bindings. Match the original ODM indices
    // even after earlier batches have drained the front of the queue.
    let first = prepared.map.bsp_models.len() - prepared.models.len();
    let count = batch_size(prepared.models.iter().map(|m| m.sub_meshes.len()), limit);
    commands.entity(terrain_entity_id).with_children(|parent| {
        for (offset, model) in prepared.models.drain(..count).enumerate() {
            let mut model_entity = parent.spawn((
                Name::new(format!("model_{}", model.name)),
                Transform::default(),
                Visibility::default(),
            ));

            // These basins end at the water plane. Reuse their cobbles as a virtual floor.
            let stone = model
                .sub_meshes
                .iter()
                .find(|sub| sub.texture_name.eq_ignore_ascii_case("RblBW"))
                .and_then(|sub| sub.texture.as_ref())
                .cloned();
            model_entity.with_children(|model_parent| {
                for sub in model.sub_meshes {
                    let mut mat = sub.material;
                    // Streaming batches can arrive after the initial mode switch.
                    if cfg.dynamic_lighting() {
                        use crate::mm6::game::rendering::lighting::Surface;
                        let surface = if is_bsp_water_texture(&sub.texture_name) {
                            Surface::Pool
                        } else {
                            Surface::Model
                        };
                        mat.base_color = surface.color(cfg, 1.);
                    }
                    if let Some(tex) = sub.texture {
                        mat.base_color_texture = Some(if is_bsp_water_texture(&sub.texture_name) {
                            let mut img = std::sync::Arc::unwrap_or_clone(tex);
                            img.sampler = model_sampler.clone();
                            images.add(img)
                        } else {
                            textures.get(images, &sub.texture_name, &tex, cfg, false)
                        });
                    }
                    let mesh_handle = meshes.add(sub.mesh);
                    let sub_marker = BspSubMesh {
                        root: terrain_entity_id,
                        model_index: (first + offset) as u32,
                        face_indices: sub.face_indices,
                        texture_name: sub.texture_name.clone(),
                    };
                    if is_bsp_water_texture(&sub.texture_name)
                        && let Some(water_mats) = bsp_water_materials.as_deref_mut()
                    {
                        let water_mat = water_mats.add(BspWaterMaterial {
                            base: mat,
                            extension: BspWaterExtension::default(),
                        });
                        let mut pool = model_parent.spawn((Mesh3d(mesh_handle), MeshMaterial3d(water_mat), sub_marker));
                        if let Some(tex) = &stone {
                            pool.insert(BasinStone(textures.get(images, "RblBW", tex, cfg, false)));
                        }
                    } else {
                        model_parent.spawn((Mesh3d(mesh_handle), MeshMaterial3d(materials.add(mat)), sub_marker));
                    }
                }
            });
        }
    });
}

/// Build outdoor clickable + occluder faces from BSP model geometry.
pub fn spawn_bsp_clickable_faces(commands: &mut Commands, prepared: &PreparedWorld) {
    let mut outdoor_clickable = Vec::new();
    let mut outdoor_occluders = Vec::new();
    for model in &prepared.map.bsp_models {
        for face in &model.faces {
            if face.vertices_count < 3 || face.is_invisible() {
                continue;
            }
            let vc = face.vertices_count as usize;
            let verts: Vec<Vec3> = (0..vc)
                .filter_map(|i| {
                    let idx = face.vertices_ids[i] as usize;
                    model.vertices.get(idx).map(|v| Vec3::from(*v))
                })
                .collect();
            if verts.len() < 3 {
                continue;
            }
            let normal = Vec3::from(mm6_fixed_normal_to_bevy(face.plane.normal));
            let plane_dist = normal.dot(verts[0]);
            // All visible faces are clickable — faces without events show "Nothing here".
            outdoor_clickable.push(crate::mm6::game::interaction::clickable::FaceInfo {
                event_id: face.cog_trigger_id,
                normal,
                plane_dist,
                vertices: verts.clone(),
            });
            outdoor_occluders.push(crate::mm6::game::map::indoor::OccluderFaceInfo {
                normal,
                plane_dist,
                vertices: verts,
            });
        }
    }
    commands.insert_resource(crate::mm6::game::interaction::clickable::Faces {
        faces: outdoor_clickable,
    });
    if !outdoor_occluders.is_empty() {
        commands.insert_resource(crate::mm6::game::map::indoor::OccluderFaces::new(outdoor_occluders));
    }
}

pub(super) const BACKGROUND_MESHES: usize = 96;

fn batch_size(counts: impl Iterator<Item = usize>, mut remaining: usize) -> usize {
    let mut count = 0;
    for n in counts {
        if count > 0 && n > remaining {
            break;
        }
        count += 1;
        remaining = remaining.saturating_sub(n);
    }
    count
}

pub(super) fn resume_models(
    mut commands: Commands,
    root: Res<super::continent::Root>,
    mut prepared: ResMut<PreparedWorld>,
    mut textures: ResMut<crate::shared::model_textures::ModelTextures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut water: Option<ResMut<Assets<BspWaterMaterial>>>,
    mut images: ResMut<Assets<Image>>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    spawn_bsp_models(
        &mut commands,
        root.0,
        &mut prepared,
        &mut textures,
        BACKGROUND_MESHES,
        &mut meshes,
        &mut materials,
        water.as_deref_mut(),
        &mut images,
        &cfg,
    );
}

#[test]
fn batches_keep_models_whole_and_always_progress() {
    assert_eq!(batch_size([4, 3, 5].into_iter(), 7), 2);
    assert_eq!(batch_size([9, 3].into_iter(), 7), 1);
    assert_eq!(batch_size([0, 3].into_iter(), 7), 2);
    assert_eq!(batch_size([].into_iter(), 7), 0);
}
