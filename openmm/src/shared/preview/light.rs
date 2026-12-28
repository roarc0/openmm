//! Preview time is local to the map and never writes a party or save.
use super::{Page, SkyMaterial, Viewer, water::Surface};
use crate::{
    shared::sun::{ambient_from_time, sprite_tint_from_time, sun_from_time},
    system::config::GameConfig,
};
use bevy::light::SunDisk;
use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
use openmm_data::utils::time::{MINS_PER_DAY, TICKS_PER_MINUTE, TICKS_PER_REAL_SECOND};

#[derive(Resource)]
pub(super) struct Clock {
    pub enhanced: bool,
    pub smooth_textures: bool,
    pub tint: Vec<Handle<StandardMaterial>>,
    pub water: Vec<Handle<Surface>>,
    pub sky: Option<Handle<SkyMaterial>>,
    lamps: Vec<Lamp>,
    last_eye: Option<Vec3>,
    last_frame: u64,
    minute: f32,
    last: Option<u64>,
}

impl Clock {
    pub fn new(cfg: &GameConfig, commands: &mut Commands) -> Self {
        let enhanced = cfg.dynamic_lighting();
        if enhanced {
            commands.spawn((
                DirectionalLight::default(),
                SunDisk::OFF,
                CascadeShadowConfigBuilder {
                    num_cascades: 2,
                    maximum_distance: 10000.,
                    first_cascade_far_bound: 1600.,
                    ..default()
                }
                .build(),
                DespawnOnExit(Page::Outdoor),
            ));
        }
        Self {
            enhanced,
            smooth_textures: cfg.smooth_textures(),
            tint: Vec::new(),
            water: Vec::new(),
            sky: None,
            lamps: vec![],
            last_eye: None,
            last_frame: 0,
            minute: 720.,
            last: None,
        }
    }
}

pub(super) fn update(
    mut clock: Option<ResMut<Clock>>,
    cfg: Res<GameConfig>,
    (time, keys): (Res<Time>, Res<ButtonInput<KeyCode>>),
    mut sun: Query<(&mut DirectionalLight, &mut Transform, &mut SunDisk)>,
    mut camera: Query<(&mut AmbientLight, &mut DistanceFog), With<Viewer>>,
    (mut skies, mut surfaces): (ResMut<Assets<SkyMaterial>>, ResMut<Assets<Surface>>),
    (mut materials, mut clear): (ResMut<Assets<StandardMaterial>>, ResMut<ClearColor>),
) {
    let Some(clock) = clock.as_deref_mut() else {
        return;
    };
    if !cfg.fixed_sun {
        clock.minute = (clock.minute + time.delta_secs() * TICKS_PER_REAL_SECOND as f32 / TICKS_PER_MINUTE as f32)
            % MINS_PER_DAY as f32;
        if keys.just_pressed(KeyCode::KeyT) {
            clock.minute = if (360.0..1200.0).contains(&clock.minute) {
                0.
            } else {
                720.
            };
        }
    }
    let minute = clock.minute as u64;
    if clock.last == Some(minute) {
        return;
    }
    clock.last = Some(minute);
    let tod = minute as f32 / MINS_PER_DAY as f32;
    let day = openmm_data::utils::time::daylight(tod);
    let tint = sprite_tint_from_time(tod).mix(&Color::srgb(0.41, 0.48, 0.65), 1. - day);
    let (cloud, haze) = if clock.enhanced {
        cfg.weather_cover(minute)
    } else {
        (0., 0.)
    };
    if let Some(mut sky) = clock.sky.as_ref().and_then(|h| skies.get_mut(h)) {
        sky.atmosphere = Vec4::new(cloud, day, (1. - day) * (1. - cloud), 0.);
        sky.moon = crate::shared::sky::moon_sample(minute);
    }
    for handle in &clock.water {
        if let Some(mut surface) = surfaces.get_mut(handle) {
            surface.base.base_color = tint;
        }
    }
    if let Ok((mut light, mut transform, mut disk)) = sun.single_mut() {
        *disk = if cfg.visible_sun && cloud < 1. && day > 0. {
            SunDisk::EARTH
        } else {
            SunDisk::OFF
        };
        let (pose, color, lux) = sun_from_time(tod);
        *transform = pose;
        light.color = color;
        light.illuminance = lux * (1. - cloud * 0.6);
        light.shadow_maps_enabled = cfg.shadows && light.illuminance > 0.;
    }
    if let Ok((mut ambient, mut fog)) = camera.single_mut() {
        (ambient.color, ambient.brightness) = ambient_from_time(tod);
        // These maps use StandardMaterial without VI's custom shader fill.
        ambient.color = ambient.color.mix(&Color::srgb(0.41, 0.48, 0.65), 1. - day);
        ambient.brightness *= 5. + 8. * (1. - day);
        let sky = Color::srgb(0.58, 0.77, 0.94).mix(&Color::srgb(0.68, 0.7, 0.74), cloud);
        fog.color = Color::srgb(0.045, 0.06, 0.115).mix(&sky, day);
        fog.falloff = bevy::pbr::FogFalloff::Linear {
            start: 9000. - 7200. * haze,
            end: 33000. - 21000. * haze,
        };
        clear.0 = fog.color;
    }
    for handle in &clock.tint {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.base_color = tint;
        }
    }
}

// Limit the number of clustered lights even on heavily decorated maps.
// Only re-rank when the viewer has moved. Steady sources need no animation.
const MAX_LIGHTS: usize = 8;
#[derive(Clone, Copy)]
struct Lamp {
    position: Vec3,
    range: f32,
    color: Color,
    animated: bool,
    phase: f32,
}
#[derive(Component)]
pub(super) struct Slot(usize);

impl Clock {
    pub fn add_lamp(
        &mut self,
        commands: &mut Commands,
        base: Vec3,
        source: openmm_data::games::presentation::LightSource,
    ) {
        if !self.enhanced {
            return;
        }
        if self.lamps.len() < MAX_LIGHTS {
            commands.spawn((
                Slot(self.lamps.len()),
                PointLight {
                    intensity: 0.,
                    shadow_maps_enabled: false,
                    ..default()
                },
                DespawnOnExit(Page::Outdoor),
            ));
        }
        let [r, g, b] = source.rgb;
        let color = if source.rgb == [0; 3] {
            Color::srgb(1., 0.72, 0.36)
        } else {
            Color::srgb_u8(r, g, b)
        };
        self.lamps.push(Lamp {
            position: base + Vec3::Y * source.height.max(32) as f32,
            color,
            animated: source.animated,
            range: (source.radius as f32 * 3.).min(1500.),
            phase: (base.x * 0.137 - base.z * 0.031).rem_euclid(std::f32::consts::TAU),
        });
    }
}
pub(super) fn illuminate(
    clock: Option<ResMut<Clock>>,
    cfg: Res<GameConfig>,
    time: Res<Time>,
    viewer: Query<&Transform, With<Viewer>>,
    mut slots: Query<(&Slot, &mut Transform, &mut PointLight), Without<Viewer>>,
) {
    let (Some(mut clock), Ok(eye)) = (clock, viewer.single()) else {
        return;
    };
    if clock.lamps.is_empty() {
        return;
    }
    let pos = eye.translation;
    let moved = clock.last_eye.is_none_or(|p| pos.distance_squared(p) > 64. * 64.);
    let frame = (time.elapsed_secs_f64() * 16.) as u64;
    if moved {
        clock.last_eye = Some(pos);
        clock
            .lamps
            .sort_unstable_by_key(|lamp| ((pos.distance(lamp.position) - lamp.range).max(0.)) as u32);
    } else if !cfg.flicker || clock.last_frame == frame {
        return;
    }
    clock.last_frame = frame;
    for (slot, mut transform, mut light) in &mut slots {
        let lamp = clock.lamps[slot.0];
        if moved {
            transform.translation = lamp.position;
            light.range = lamp.range;
            light.color = lamp.color;
        }
        if !moved && !lamp.animated {
            continue;
        }
        let flicker = if cfg.flicker && lamp.animated {
            crate::shared::sun::flame_variation(frame, lamp.phase, 3.)
        } else {
            0.
        };
        let intensity = lamp.range.powi(2) * 24. * (1. + flicker);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
}
