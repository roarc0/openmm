use bevy::{
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Face},
    shader::ShaderRef,
};

use crate::mm6::{game::InGame, prepare::loading::PreparedWorld};

/// Type alias for the full terrain material (StandardMaterial + water extension).
pub type TerrainMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>;

/// Extension to StandardMaterial that replaces cyan marker pixels with
/// animated water. All PBR lighting, fog, shadows come from StandardMaterial.
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct WaterExtension {
    #[texture(100)]
    #[sampler(101)]
    pub water_texture: Handle<Image>,
    /// R8 mask: white = water pixel, black = terrain. Uses nearest filtering
    /// so water boundaries stay sharp even when the terrain atlas is linear-filtered.
    #[texture(102)]
    #[sampler(103)]
    pub water_mask: Handle<Image>,
    /// The reflective pass supplies water color when attached.
    #[uniform(104)]
    pub reflective_overlay: u32,
    #[texture(105, dimension = "2d_array")]
    #[sampler(106)]
    pub terrain_mips: Handle<Image>,
}

impl MaterialExtension for WaterExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/water.wesl".into()
    }
}

/// Spawns the terrain entity. If `terrain_materials` is provided, uses the
/// specialized `TerrainMaterial` (water shader). Otherwise falls back to a
/// plain `StandardMaterial` so terrain still renders when the
/// `TerrainMaterial` plugin is disabled.
pub fn spawn_terrain(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    terrain_materials: Option<&mut Assets<TerrainMaterial>>,
    terrain_mesh: Mesh,
    terrain_tex_handle: Handle<Image>,
    extension: WaterExtension,
) -> Entity {
    let mut terrain_entity = commands.spawn((
        Name::new("odm"),
        Mesh3d(meshes.add(terrain_mesh)),
        Transform::default(),
        Visibility::default(),
        InGame,
    ));

    if let Some(tm) = terrain_materials {
        let terrain_mat_handle = tm.add(TerrainMaterial {
            base: StandardMaterial {
                base_color_texture: Some(terrain_tex_handle),
                perceptual_roughness: 0.95,
                reflectance: 0.1,
                metallic: 0.0,
                cull_mode: Some(Face::Back),
                ..default()
            },
            extension,
        });
        terrain_entity.insert(MeshMaterial3d(terrain_mat_handle));
    } else {
        let terrain_mat_handle = materials.add(StandardMaterial {
            base_color_texture: Some(terrain_tex_handle),
            perceptual_roughness: 0.95,
            reflectance: 0.1,
            metallic: 0.0,
            cull_mode: Some(Face::Back),
            ..default()
        });
        terrain_entity.insert(MeshMaterial3d(terrain_mat_handle));
    }

    terrain_entity.id()
}

/// Builds clone'd terrain/water/water-mask images with the right samplers and uploads them.
pub(super) fn prepare_terrain_textures(
    prepared: &mut PreparedWorld,
    images: &mut Assets<Image>,
    cfg: &crate::system::config::GameConfig,
) -> (Handle<Image>, WaterExtension) {
    let mut terrain_texture = prepared.terrain_texture.clone();
    // Cyan markers have been replaced with neutral color by extract_water_mask(),
    // so the atlas can safely use linear filtering without cyan bleed.
    terrain_texture.sampler = crate::mm6::assets::sampler_for_filtering(&cfg.terrain_filtering);
    let terrain_mips = images.add(
        prepared
            .textures
            .as_mut()
            .and_then(|t| t.mips.take())
            .unwrap_or_else(|| super::terrain_mips::build(&terrain_texture)),
    );
    let terrain_tex_handle = images.add(terrain_texture);

    // Water mask: R8 texture with nearest filtering for sharp water boundaries
    let water_mask_handle = if let Some(ref mask) = prepared.water_mask {
        let mut m = mask.clone();
        if cfg.reflective_water && prepared.textures.is_none() {
            let width = m.width() as usize;
            if let Some(data) = &mut m.data {
                use openmm_data::image::{ATLAS_TILE_PAD, ATLAS_TILE_SIZE};
                feather_shore(data, width, (ATLAS_TILE_SIZE + 2 * ATLAS_TILE_PAD) as usize);
            }
        }
        m.sampler = crate::mm6::assets::nearest_sampler();
        images.add(m)
    } else {
        images.add(Image::default())
    };

    // Water texture uses same filtering as terrain for visual consistency
    let mut water_sampler = crate::mm6::assets::sampler_for_filtering(&cfg.terrain_filtering);
    if let bevy::image::ImageSampler::Descriptor(sampler) = &mut water_sampler {
        sampler.mipmap_filter = bevy::image::ImageFilterMode::Linear;
    }
    let water_tex_handle = if let Some(ref water_tex) = prepared.water_texture {
        let mut water = water_tex.clone();
        water.sampler = water_sampler;
        images.add(water)
    } else {
        images.add(Image::default())
    };

    (
        terrain_tex_handle,
        WaterExtension {
            water_texture: water_tex_handle,
            water_mask: water_mask_handle,
            reflective_overlay: 0,
            terrain_mips,
        },
    )
}

/// Keep dry pixels at 0 and water above the original 0.5 cutoff. Encode
/// distance to the dry edge in the remaining bits of the same R8 mask.
/// Sweep each padded slot separately so adjacent atlas tiles never leak in.
pub(crate) fn feather_shore(mask: &mut [u8], width: usize, slot: usize) {
    for strip in mask.chunks_exact_mut(width * slot) {
        for left in (0..width).step_by(slot) {
            if !strip
                .chunks_exact(width)
                .any(|row| row[left..left + slot].contains(&255))
            {
                continue;
            }
            for reverse in [false, true] {
                let mut previous = vec![255u8; slot];
                for y in 0..slot {
                    let row = if reverse { slot - 1 - y } else { y };
                    let start = row * width + left;
                    let mut side = 255u8;
                    for x in 0..slot {
                        let col = if reverse { slot - 1 - x } else { x };
                        let pixel = &mut strip[start + col];
                        if *pixel != 0 {
                            *pixel = (*pixel).min(side.min(previous[col]).saturating_add(12));
                        }
                        side = (*pixel).max(128);
                        previous[col] = side;
                    }
                }
            }
        }
    }
}

#[test]
fn shoreline_fades_inside_each_tile_without_changing_coverage() {
    let mut mask = vec![255; 8 * 4];
    mask[3] = 0;
    feather_shore(&mut mask, 8, 4);
    assert_eq!(&mask[..5], &[164, 152, 140, 0, 255]);
    assert_eq!(mask[11], 140);
    assert_eq!(mask[27], 164);
    assert!(mask.iter().enumerate().all(|(i, &v)| (v > 127) == (i != 3)));
}
