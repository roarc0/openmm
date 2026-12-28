import bevy_pbr::render::{
    pbr_bindings::{base_color_texture, base_color_sampler, material},
    mesh_functions::get_tag,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, alpha_discard},
    forward_io::VertexOutput,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;

// Globally-shared day/night tint, updated once per frame on the CPU via
// `sprites::tint_buffer::write_sprite_globals` (render world) and uploaded
// with `queue.write_buffer`. Every sprite material's bind group references
// the same wgpu Buffer — see `sprites/material.rs` for the hand-written
// `AsBindGroup` impl that wires this binding without going through Bevy's
// per-material asset pipeline.
//
// `regular` is the ambient day/night tint that most billboards use; `selflit`
// is a lighter tint applied to torches, campfires, braziers and other light
// sources so they stay grounded in the scene without being dimmed at night.
// Selection is per-material: `SpriteExtension::selflit` is surfaced as
// `AsBindGroup::Data = u32` and turned into the `SPRITE_SELFLIT` shader def
// in `MaterialExtension::specialize`, producing two pipeline variants.
struct SpriteGlobals {
    regular: vec4<f32>,
    selflit: vec4<f32>,
    distance_filter: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
var<uniform> sprite_globals: SpriteGlobals;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

@if(SPRITE_SELFLIT)
    let tint = sprite_globals.selflit;
@else
    var tint = sprite_globals.regular;

@if(!SPRITE_SELFLIT) {
    // Only actors carry a nonzero tag. Add light in linear color before
    // multiplying by the sprite's albedo, without changing its cutout or opacity.
    let warmth = f32(get_tag(in.instance_index)) / 255.0;
    tint += vec4<f32>(0.32, 0.175, 0.065, 0.0) * warmth;
}

    var smooth_edges = false;
    var distant = 0.0;
@if(SPRITE_COVERAGE) {
    smooth_edges = sprite_globals.distance_filter > 0.0;
    if smooth_edges {
        // Average four quadrants of a screen pixel only when the sprite shrinks.
        // Match the standard material and shadow pass for trimmed frames.
        let uv = (material.uv_transform * vec3<f32>(in.uv, 1.0)).xy;
        let dx = dpdx(uv);
        let dy = dpdy(uv);
        let size = vec2<f32>(textureDimensions(base_color_texture));
        distant = sprite_globals.distance_filter * smoothstep(1.0, 2.0, max(length(dx * size), length(dy * size)));
        if distant > 0.0 {
            let a = (dx + dy) * 0.25;
            let b = (dx - dy) * 0.25;
            let filtered = 0.25 * (
                textureSampleLevel(base_color_texture, base_color_sampler, uv + a, 0.0) +
                textureSampleLevel(base_color_texture, base_color_sampler, uv - a, 0.0) +
                textureSampleLevel(base_color_texture, base_color_sampler, uv + b, 0.0) +
                textureSampleLevel(base_color_texture, base_color_sampler, uv - b, 0.0));
            pbr_input.material.base_color = mix(pbr_input.material.base_color, filtered * material.base_color, distant);
        }
    }
}

    // Sprites are unlit (billboard normals always face the camera, making directional
    // lighting flicker with camera rotation). Tint simulates ambient day/night variation.
    pbr_input.material.base_color *= tint;
    // Retain the original mask for Classic and for passes without MSAA.
    if smooth_edges {
        // Keep the 0.5 silhouette, narrowing the transition on magnified sprites.
        let alpha = pbr_input.material.base_color.a;
        let width = mix(clamp(fwidth(alpha), 0.2, 1.0), 1.0, distant);
        let coverage = clamp((alpha - 0.5) / width + 0.5, 0.0, 1.0);
        if coverage <= 0.0 {
            discard;
        }
        pbr_input.material.base_color.a = coverage;
    } else {
        pbr_input.material.base_color = alpha_discard(
            pbr_input.material.flags, pbr_input.material.alpha_cutoff, pbr_input.material.base_color);
    }

    var out_color: vec4<f32>;
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        out_color = pbr_input.material.base_color;
    } else {
        out_color = apply_pbr_lighting(pbr_input);
    }

    out_color = main_pass_post_lighting_processing(pbr_input, out_color);
    if smooth_edges {
        out_color.a = pbr_input.material.base_color.a;
    }
    return out_color;
}
