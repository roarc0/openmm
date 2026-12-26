import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals, fog, lights},
    view_transformations::{ndc_to_uv, depth_ndc_to_view_z},
};
@if(DEPTH_PREPASS && VIEW_TRANSMISSION_TEXTURE)
import bevy_pbr::{
    prepass::utils::prepass_depth,
    render::mesh_view_bindings::{view_transmission_texture, view_transmission_sampler},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var mask: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var mask_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sky: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var sky_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var<uniform> projection: vec4<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(5) var bed: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var bed_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var<uniform> bed_layer: i32;

// Superimpose long swells and short crosswind ripples in world space.
// Fade the smallest waves first to avoid shimmering at the horizon.
fn wave_normal(p: vec2<f32>, distance_to_eye: f32) -> vec3<f32> {
    let t = globals.time;
    let swell = sin(dot(p, vec2(0.018, 0.011)) + t * 1.17);
    let crosswind = cos(dot(p, vec2(-0.027, 0.038)) - t * 1.52);
    var detail = vec2(0.0);
    if distance_to_eye < 3200.0 {
        detail = vec2(sin(dot(p, vec2(0.11, 0.074)) + t * 2.8 + swell),
                      cos(dot(p, vec2(-0.082, 0.15)) - t * 3.2 + crosswind));
    }
    let slope = vec2(0.041, 0.025) * swell + vec2(-0.022, 0.031) * crosswind
        + detail * 0.014 * (1.0 - smoothstep(300.0, 1500.0, distance_to_eye));
    let roughness = 0.78 - 0.67 * smoothstep(450.0, 2800.0, distance_to_eye);
    return normalize(vec3(slope.x, 1.0, slope.y) * vec3(roughness, 1.0, roughness));
}

fn reflected_sky(p: vec3<f32>, ray: vec3<f32>, sun: vec4<f32>) -> vec3<f32> {
    // Intersect the same camera-relative moving cloud plane as sky.wesl.
    let offset = p - view.world_position.xyz;
    let hit = offset.xz + ray.xz * (projection.x - offset.y) / max(ray.y, 0.01);
    let uv = hit * projection.y + projection.zz + globals.time * vec2(0.003, 0.001);
    let clouds = textureSampleLevel(sky, sky_sampler, uv, 0.0).rgb;
    var color = mix(fog.base_color.rgb, clouds, smoothstep(0.0, 0.15, ray.y));
    if sun.w > 0.5 && sun.y > 0.0 && ray.y > 0.0 {
        let alignment = clamp(dot(sun.xyz, ray), 0.0, 1.0);
        color += vec3(1.0, 0.89, 0.69) * (2.5 * pow(alignment, 850.0) + 0.16 * pow(alignment, 40.0));
    }
    return color;
}

@if(DEPTH_PREPASS && VIEW_TRANSMISSION_TEXTURE)
fn trace_scene(p: vec3<f32>, ray: vec3<f32>, background: vec3<f32>) -> vec3<f32> {
    // Exponential steps cover nearby pool walls as well as distant coastlines.
    // Skip the surface itself and reject silhouettes far in front of the ray.
    // Project once per ray. Clip coordinates stay linear until division by w.
    let origin = view.clip_from_world * vec4(p, 1.0);
    let direction = view.clip_from_world * vec4(ray, 0.0);
    var travel = 12.0;
    for (var i = 0; i < 36; i++) {
        let clip = origin + direction * travel;
        if clip.w <= 0.0 { break; }
        let ndc = clip.xyz / clip.w;
        let uv = ndc_to_uv(ndc.xy);
        let edge = min(uv, 1.0 - uv);
        if min(edge.x, edge.y) <= 0.0 || ndc.z <= 0.0 || ndc.z >= 1.0 { break; }
        // Both textures cover the full target, including HUD and letterbox margins.
        let pixel = view.viewport.xy + uv * view.viewport.zw;
        let depth = prepass_depth(vec4(pixel, 0.0, 1.0), 0u);
        if depth > ndc.z {
            let behind = depth_ndc_to_view_z(depth) - depth_ndc_to_view_z(ndc.z);
            let thickness = 6.0 + travel * 0.20;
            if behind < thickness {
                let scene_uv = pixel / vec2<f32>(textureDimensions(view_transmission_texture));
                let color = textureSampleLevel(view_transmission_texture, view_transmission_sampler, scene_uv, 0.0).rgb;
                let confidence = smoothstep(0.0, 0.06, min(edge.x, edge.y))
                    * (1.0 - smoothstep(0.65, 1.0, behind / thickness));
                return mix(background, color, confidence);
            }
            break;
        }
        travel *= 1.21;
    }
    return background;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if textureSample(mask, mask_sampler, in.uv).r < 0.5 { discard; }
    let p = in.world_position.xyz;
    let to_eye = view.world_position.xyz - p;
    let distance_to_eye = length(to_eye);
    if distance_to_eye >= fog.be.y { return vec4(fog.base_color.rgb, 1.0); }
    let eye = to_eye / max(distance_to_eye, 0.001);
    let n = wave_normal(p.xz, distance_to_eye);
    let ray = reflect(-eye, n);
    var sun = vec4(0.0);
    if lights.n_directional_lights > 0u {
        sun = vec4(lights.directional_lights[0].direction_to_light, lights.directional_lights[0].sun_disk_intensity);
    }
    var reflected = reflected_sky(p, ray, sun);
    @if(DEPTH_PREPASS && VIEW_TRANSMISSION_TEXTURE)
    if ray.y > 0.0 {
        reflected = trace_scene(p + vec3(0.0, 1.5, 0.0), ray, reflected);
    }
    let fresnel = 0.02 + 0.98 * pow(1.0 - clamp(dot(eye, n), 0.0, 1.0), 5.0);
    let daylight = smoothstep(0.0, 0.25, sun.y);
    var body = mix(vec3(0.003, 0.012, 0.021), vec3(0.006, 0.100, 0.128), daylight);
    // ODM water is a mask at terrain height. Project the refracted view
    // onto a shallow virtual floor, using the map's own filtered ground tile.
    if bed_layer >= 0 && distance_to_eye < 2200.0 {
        let through = refract(-eye, n, 0.75);
        let bottom = p.xz + through.xz * (96.0 / max(-through.y, 0.25));
        let lod = max(0.0, log2(max(distance_to_eye, 1.0) / 1400.0));
        let ground = textureSampleLevel(bed, bed_sampler, abs(fract(bottom / 768.0) * 2.0 - 1.0), bed_layer, lod).rgb;
        let clarity = smoothstep(0.09, 0.55, eye.y) * (1.0 - smoothstep(700.0, 2200.0, distance_to_eye));
        // Red light falls off fastest in water.
        let tint = vec3(0.40, 1.10, 1.14) * mix(0.07, 1.0, daylight);
        // Short ripples concentrate light into broken bands on the bed.
        let drift = bottom * 0.052 + n.xz * 16.0;
        let bands = sin(drift.x + 0.7 * globals.time) + cos(drift.y - 0.9 * globals.time);
        let light = 0.91 + 0.54 * exp(-12.0 * bands * bands);
        body = mix(body, mix(ground, ground.rrr, 0.24) * tint * light, 0.68 * clarity);
    }
    let water = mix(body, reflected, 0.13 + 0.87 * fresnel);
    let haze = clamp((distance_to_eye - fog.be.x) / max(fog.be.y - fog.be.x, 1.0), 0.0, 1.0);
    return vec4(mix(water, fog.base_color.rgb, haze), 1.0);
}
