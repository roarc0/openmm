import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_bindings::material,
    pbr_functions::apply_pbr_lighting,
    forward_io::VertexOutput,
    mesh_view_bindings::globals,
    pbr_types::{PbrInput, STANDARD_MATERIAL_FLAGS_UNLIT_BIT},
};
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import bevy_pbr::decal::clustered::apply_decals;

// Water texture bound at slots 100-101 (extension bind group)
@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var water_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101)
var water_sampler: sampler;

// Water mask (R8): white = water, black = terrain. Nearest-filtered.
@group(constants::MATERIAL_BIND_GROUP) @binding(102)
var water_mask_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103)
var water_mask_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(104)
var<uniform> reflective_overlay: u32;

// One layer per terrain tile, from half resolution down to a single texel.
@group(constants::MATERIAL_BIND_GROUP) @binding(105)
var terrain_mips: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106)
var terrain_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(107)
var<uniform> distance_filter: f32;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    // Get standard PBR input (includes base_color from the atlas texture)
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // Sample the water mask at the same UV as the terrain atlas.
    // The mask uses nearest filtering so water edges stay sharp.
    let mask_val = textureSample(water_mask_texture, water_mask_sampler, in.uv).r;

    // Take derivatives before branching. The native atlas has one replicated
    // texel on either side of a tile. Never filter across those slot boundaries.
    let atlas_size = vec2<f32>(textureDimensions(water_mask_texture));
    let texel = in.uv * atlas_size;
    let dx = dpdx(texel);
    let dy = dpdy(texel);
    let footprint = max(length(dx), length(dy));
    if distance_filter > 0.0 && mask_val <= 0.5 && footprint > 1.0 {
        let side = f32(textureDimensions(terrain_mips).x) * 2.0;
        let slot = side + 2.0;
        let tile = floor(texel / slot);
        let layer = i32(tile.y * round(atlas_size.x / slot) + tile.x);
        let uv = (texel - tile * slot - 1.0) / side;
        let filtered = textureSampleGrad(terrain_mips, terrain_sampler, uv, layer, dx / side, dy / side);
        // Preserve more detail on mid-distance roads in Modern. Distant
        // tiles still use the full mip chain and Classic keeps its old blend.
        let full_filter = select(2.0, 3.0, distance_filter == 1.0);
        pbr_input.material.base_color = mix(pbr_input.material.base_color,
            filtered * material.base_color, distance_filter * smoothstep(1.0, full_filter, footprint));
    }

    // Keep an opaque depth/color sample for reflection rays, without
    // lighting and animating another water surface underneath the overlay.
    if reflective_overlay != 0u && mask_val > 0.5 {
        return pbr_input.material.base_color;
    }
    if mask_val <= 0.5 {
        apply_decals(&pbr_input);
    }
    if mask_val > 0.5 {
        let t = globals.time;

        // World-position UVs for seamless water tiling
        var water_uv = in.world_position.xz * 0.002;

        // Scroll
        water_uv.x += t * 0.03;
        water_uv.y += t * 0.021;

        // Wave distortion
        water_uv.x += sin(water_uv.y * 6.0 + t * 2.0) * 0.015;
        water_uv.y += cos(water_uv.x * 5.0 + t * 1.5) * 0.015;

        // Repeat in the sampler so derivatives stay continuous across tile edges.
        if distance_filter < 1.0 {
            pbr_input.material.base_color = textureSampleLevel(water_texture, water_sampler, water_uv, 0.0) * material.base_color;
        } else {
            pbr_input.material.base_color = textureSampleBias(water_texture, water_sampler, water_uv, -1.0);
        }
    }

    var out_color: vec4<f32>;

    // When unlit, skip PBR lighting — display raw texture color (Basic lighting)
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        out_color = pbr_input.material.base_color;
    } else {
        out_color = apply_pbr_lighting(pbr_input);
    }

    // Apply fog, tonemapping, and other post-processing
    out_color = main_pass_post_lighting_processing(pbr_input, out_color);

    return out_color;
}
