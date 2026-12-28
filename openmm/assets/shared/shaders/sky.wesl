import bevy_pbr::render::{
    view_transformations,
    mesh_view_bindings::{fog, globals, lights},
    mesh_view_bindings::view,
};

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) world_position: vec3<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> atmosphere: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1)
var sky_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2)
var sky_sampler: sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(3)
var<uniform> moon: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4)
var<uniform> sky_top: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5)
var<uniform> horizon: vec4<f32>;

@vertex
fn vertex(vertex: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_position = view.world_position.xyz + vertex.position;
    out.clip_position = view_transformations::position_world_to_clip(world_position);
    out.uv = vertex.uv + globals.time * vec2(0.003, 0.001);
    out.world_position = world_position;
    return out;
}

// Distance fog hides whole buildings before its end. Raise the same haze up
// the sky behind them, or their fogged outlines stand out against it.
fn horizon_fade(height: f32) -> f32 {
    // Clear weather keeps the narrow band below 0.15.
    let top = clamp(1800.0 / max(fog.be.y, 1.0) - 0.065, 0.0, 0.7);
    return smoothstep(top, 0.15 + 2.0 * top, height);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var color = textureSample(sky_texture, sky_sampler, in.uv);

    let cloud = atmosphere.x;
    let tint = mix(vec3<f32>(0.035,0.055,0.12),vec3<f32>(1.0),atmosphere.y);
    let grey = dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    color = vec4<f32>(mix(color.rgb, grey * vec3<f32>(0.48, 0.53, 0.6), cloud) * tint, color.a);

    // Fade sky to transparent near the horizon.
    // Use the viewing angle: steeper = overhead (full opacity),
    // shallow = horizon (fade to transparent, ClearColor/fog shows through).
    let cam_pos = view.world_position.xyz;
    let to_frag = in.world_position - cam_pos;
    let dir = normalize(to_frag);

    // dir.y > 0 means looking up. Fade out when dir.y is small (near horizon).
    let fade = horizon_fade(abs(dir.y));
    color.a = fade;

    // Classic uses the software sky ramp at night, transitioning to
    // the map's original cloud texture during the morning hour.
    if horizon.a > 0.5 {
        let ramp = mix(horizon.rgb, sky_top.rgb, clamp(dir.y * 1.65, 0.0, 1.0));
        return vec4(mix(ramp, color.rgb, atmosphere.y), fade);
    }

    // World-space stars stay fixed as the cloud texture scrolls past.
    // Stereographic projection avoids a seam on the sky hemisphere.
    if atmosphere.z > 0.0 && dir.y > 0.0 {
        let grid = 50.0 * dir.xz / (1.0 + dir.y);
        let cell = floor(grid);
        var seed = fract(cell.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
        seed += vec3<f32>(dot(seed, seed.yzx + vec3<f32>(33.33)));
        let noise = fract((seed.xxy + seed.yzz) * seed.zyx);
        let delta = fract(grid) - (0.15 + noise.xy * 0.7);
        let point = 1.0 - smoothstep(0.0, 0.045 + 0.085 * noise.z, length(delta));
        let visibility = atmosphere.z * smoothstep(0.07, 0.4, dir.y) * (1.0 - smoothstep(0.1, 0.4, grey));
        let star = point * visibility * smoothstep(0.80, 1.0, noise.z);
        color += vec4<f32>(0.55, 0.7, 1.0, 0.0) * star;
    }

    // Shade a small sphere in the sky pass. The terminator follows the
    // calendar, while the scrolling texture masks both the disc and halo.
    let alignment = dot(dir, moon.xyz);
    if atmosphere.z > 0.0 && alignment > 0.99 && moon.y > 0.0 {
        let right = normalize(cross(moon.xyz, vec3<f32>(0.0, 1.0, 0.0)));
        let up = cross(right, moon.xyz);
        let uv = vec2<f32>(dot(dir, right), dot(dir, up)) / 0.038;
        let r2 = dot(uv, uv);
        let normal = vec3<f32>(uv, sqrt(max(1.0-r2, 0.0)));
        let light = vec3<f32>(-sin(moon.w), 0.0, cos(moon.w));
        let phase = max(dot(normal, light), 0.0);
        let disc = 1.0 - smoothstep(0.90, 1.04, r2);
        let halo = 0.055 * exp(-0.36*r2) * (1.0 + light.z);
        let visibility = atmosphere.z * (1.0 - smoothstep(0.09, 0.55, grey));
        let silver = vec3<f32>(0.73, 0.83, 1.0);
        let surface = vec3<f32>(0.005,0.008,0.024) + silver * sqrt(phase);
        color = vec4<f32>(mix(color.rgb + silver * halo * visibility, surface, disc * visibility), color.a);
    }

    // Visible sun disc — locked to the same direction the directional light uses,
    // so the disc on screen matches where shadows say the sun is.
    // Only draw when the sun is above the horizon and the fragment is on the
    // upper hemisphere of the sky plane (dir.y > 0).
    if lights.n_directional_lights == 0u { return color; }
    let sun = lights.directional_lights[0].direction_to_light;
    if lights.directional_lights[0].sun_disk_intensity > 0.0 && sun.y > 0.0 && dir.y > 0.0 {
        let d = dot(dir, sun);
        // Tight disc + soft halo. Tuned for a small MM6-ish sun.
        let disc = smoothstep(0.9995, 0.9999, d);
        let halo = smoothstep(0.985, 1.0, d) * 0.35;
        // Warm at horizon, white at zenith.
        let sun_color = vec3<f32>(1.0, 0.85 + 0.15 * sun.y, 0.65 + 0.35 * sun.y);
        let sun_rgb = sun_color * (disc + halo);
        color = vec4<f32>(max(color.rgb, sun_rgb), max(color.a, (disc + halo) * fade));
    }

    return color;
}
