import bevy_pbr::render::mesh_view_bindings::{globals, view};

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> tint: vec4<f32>;

struct Flake {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) corner: vec2<f32>,
};

@vertex
fn vertex(@location(0) position: vec3<f32>) -> Flake {
    let seed = position.z + 1.0;
    let r = fract(sin(seed * vec3(12.9898, 78.233, 37.719)) * 43758.5453);
    let time = globals.time;
    let center = vec2(r.x + 0.02 * sin(time + seed), r.y - time * (0.12 + r.z * 0.17));
    let radius = (0.55 + r.z) * view.viewport.w / 360.0;
    let clip = fract(center) * 2.0 - 1.0 + position.xy * radius * 2.0 / view.viewport.zw;
    return Flake(vec4(clip, 1.0, 1.0), position.xy);
}

@fragment
fn fragment(flake: Flake) -> @location(0) vec4<f32> {
    let opacity = 1.0 - smoothstep(0.3, 1.0, length(flake.corner));
    return vec4(tint.rgb, tint.a * opacity);
}
