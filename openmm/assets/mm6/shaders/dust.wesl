import bevy_pbr::render::mesh_view_bindings::view;

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> lamps: array<vec4<f32>, 2>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1)
var<uniform> seconds: f32;

struct Mote {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) glow: f32,
}

@vertex
fn vertex(@location(0) position: vec3<f32>) -> Mote {
    let lamp = lamps[u32(position.z) % 2u];
    let seed = floor(position.z * 0.5) + 1.0 + fract(dot(lamp.xyz, vec3(0.13,0.07,0.03)));
    let r = fract(sin(seed * vec3(12.9898, 78.233, 37.719)) * 43758.5453);
    let phase = seconds * 0.024543693 * (6.0 + floor(r.z * 8.0)) + seed;
    let height = fract(r.y + seconds * (3.0 + floor(r.x * 5.0)) / 256.0);
    let offset = vec3((r.x - 0.5) * 360.0 + sin(phase) * 15.0,
                      (height - 0.5) * 330.0, (r.z - 0.5) * 360.0 + cos(phase) * 12.0);
    let center = lamp.xyz + offset;
    let dist = distance(center, view.world_position);
    let glow = lamp.w * (1.0 - smoothstep(25.0, 165.0, length(offset))) *
        smoothstep(45.0, 135.0, dist) * (1.0 - smoothstep(450.0, 1100.0, dist));
    var clip = view.clip_from_world * vec4(center, 1.0);
    let radius = clamp(520.0 / max(dist, 1.0), 0.8, 2.8) * view.viewport.w / 720.0;
    clip = vec4(clip.xy + position.xy * radius * 2.0 * clip.w / view.viewport.zw, clip.zw);
    return Mote(clip, position.xy, glow);
}

@fragment
fn fragment(mote: Mote) -> @location(0) vec4<f32> {
    return vec4(1.0, 0.79, 0.49, 0.55 * mote.glow * (1.0 - smoothstep(0.0, 1.0, length(mote.corner))));
}
