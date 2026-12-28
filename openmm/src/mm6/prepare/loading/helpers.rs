//! VI material choices for indoor and outdoor loading.
use super::texture_emissive;
use bevy::prelude::*;

/// Standard material for indoor BLV surfaces — matte stone/brick, no sun boost.
pub(crate) fn indoor_material(texture_name: &str) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Opaque,
        // MM6 BSP uses CW winding; from inside the room these are
        // back faces in Bevy's CCW convention. cull_mode:None renders
        // them, and double_sided MUST be false so normals are not
        // flipped — the stored normals already point into the room,
        // which is correct for PBR lighting from interior lights.
        cull_mode: None,
        double_sided: false,
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        metallic: 0.0,
        emissive: texture_emissive(texture_name),
        ..default()
    }
}

/// Standard material for outdoor ODM BSP models — sun-boosted base color
/// with warm specular tint for sunlight atmosphere.
pub(super) fn outdoor_material(texture_name: &str) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(1.8, 1.8, 1.8),
        alpha_mode: AlphaMode::Opaque,
        cull_mode: None,
        double_sided: false,
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        specular_tint: Color::srgb(1.0, 0.95, 0.85),
        metallic: 0.0,
        emissive: texture_emissive(texture_name),
        ..default()
    }
}

#[test]
fn magic_shop_signs_use_surface_lighting() {
    for name in ["Magicpor", "Magicmid", "MAGICRCH"] {
        assert_eq!(outdoor_material(name).emissive, LinearRgba::BLACK, "{name}");
    }
    assert_ne!(outdoor_material("magic_fx").emissive, LinearRgba::BLACK);
}
