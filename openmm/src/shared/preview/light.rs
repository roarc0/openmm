//! Preview time is local to the map and never writes a party or save.
use super::{Page, Viewer};
use crate::{
    shared::sun::{ambient_from_time, sprite_tint_from_time, sun_from_time},
    system::config::GameConfig,
};
use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
use openmm_data::utils::time::{MINS_PER_DAY, TICKS_PER_MINUTE, TICKS_PER_REAL_SECOND};

#[derive(Resource)]
pub(super) struct Clock {
    pub enhanced: bool,
    pub tint: Vec<Handle<StandardMaterial>>,
    minute: f32,
    last: Option<u64>,
}

impl Clock {
    pub fn new(cfg: &GameConfig, commands: &mut Commands) -> Self {
        let enhanced = cfg.lighting == "enhanced";
        if enhanced {
            commands.spawn((
                DirectionalLight::default(),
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
            tint: Vec::new(),
            minute: 720.,
            last: None,
        }
    }
}

pub(super) fn update(
    mut clock: Option<ResMut<Clock>>,
    cfg: Res<GameConfig>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform)>,
    mut camera: Query<(&mut AmbientLight, &mut DistanceFog), With<Viewer>>,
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
        cfg.weather.cover(minute)
    } else {
        (0., 0.)
    };
    if let Ok((mut light, mut transform)) = sun.single_mut() {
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
