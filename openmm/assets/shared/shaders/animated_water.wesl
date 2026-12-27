import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_bindings::material,
    forward_io::VertexOutput,
    mesh_view_bindings::globals,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var frames: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var waves: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var shore: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var shore_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> rate: f32;

@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> lava: u32;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    var p = pbr_input_from_standard_material(in, front);
    let modern = (p.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u;
    let t = globals.time;
    let count = textureNumLayers(frames);
    let frame = u32(t * rate) % count;
    var uv = in.uv;
    if modern {
        // Integer cycles across a tile keep adjacent shores phase aligned.
        uv += 0.012 * sin(uv.yx * 6.283185 + vec2<f32>(t, -1.3*t));
    }
    var water = textureSample(frames, waves, uv, i32(frame)).rgb;
    if modern {
        let next = textureSample(frames, waves, uv, i32((frame+1u)%count)).rgb;
        water = mix(water, next, fract(t*rate));
    }
    if textureSample(shore, shore_sampler, in.uv).r > 0.5 {
        if lava != 0u {
            // Keep the glowing surface independent of the sun and night tint.
            return main_pass_post_lighting_processing(p, vec4<f32>(water, 1.0));
        }
        p.material.base_color = vec4<f32>(water * material.base_color.rgb, 1.0);
        p.material.perceptual_roughness = 0.36;
        p.material.reflectance = vec3<f32>(0.38);
    }
    var color = p.material.base_color;
    if modern {
        color = apply_pbr_lighting(p);
    }
    return main_pass_post_lighting_processing(p, color);
}
