//! One camera-facing quad per decoration, with geometry and animation
//! textures shared between every placement of a decoration type.
use super::{Page, Viewer, light::Clock};
use crate::shared::{coords::map_position, textures::rgba8_to_bevy_image};
use bevy::{light::NotShadowCaster, prelude::*};
use openmm_data::games::{outdoor::Decoration, presentation::Scenery};
use std::collections::HashMap;

struct Frame {
    material: Handle<StandardMaterial>,
    scale: Vec3,
    lift: f32,
    duration: f32,
}
#[derive(Component)]
pub(super) struct Billboard {
    frames: std::sync::Arc<[Frame]>,
    current: usize,
    remaining: f32,
    base: f32,
}

pub(super) fn spawn(
    items: &[Decoration],
    scene: Scenery,
    commands: &mut Commands,
    clock: &mut Clock,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) {
    let quad = meshes.add(Rectangle::new(1., 1.));
    let mut groups = HashMap::<u16, std::sync::Arc<[Frame]>>::new();
    if !scene.missing.is_empty() {
        warn!("Missing decoration sprites: {:?}", scene.missing);
    }
    for (id, frames) in scene.groups {
        let frames = frames
            .into_iter()
            .map(|frame| {
                let scale = Vec3::new(
                    frame.pixels.width() as f32 * frame.scale,
                    frame.pixels.height() as f32 * frame.scale,
                    1.,
                );
                let mut image = rgba8_to_bevy_image(frame.pixels);
                image.sampler = if clock.enhanced {
                    bevy::image::ImageSampler::linear()
                } else {
                    bevy::image::ImageSampler::nearest()
                };
                let material = materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(image)),
                    alpha_mode: AlphaMode::Mask(0.5),
                    unlit: true,
                    cull_mode: None,
                    ..default()
                });
                if !frame.luminous {
                    clock.tint.push(material.clone());
                }
                Frame {
                    material,
                    scale,
                    lift: if frame.centered { 0. } else { scale.y * 0.5 },
                    duration: frame.seconds,
                }
            })
            .collect::<Vec<_>>();
        groups.insert(id, frames.into());
    }
    let mut count = 0;
    for item in items {
        let Some(frames) = groups.get(&item.id) else { continue };
        let [x, y, z] = item.position;
        let base = Vec3::from_array(map_position(x, y, z));
        if let Some(&source) = scene.lights.get(&item.id) {
            clock.add_lamp(commands, base, source);
        }
        let frame = &frames[0];
        commands.spawn((
            Mesh3d(quad.clone()),
            MeshMaterial3d(frame.material.clone()),
            Transform::from_translation(base + Vec3::Y * frame.lift).with_scale(frame.scale),
            Billboard {
                frames: frames.clone(),
                current: 0,
                remaining: frame.duration,
                base: base.y,
            },
            NotShadowCaster,
            DespawnOnExit(Page::Outdoor),
        ));
        count += 1;
    }
    info!("{count} decorations from {} sprite groups", groups.len());
}

pub(super) fn update(
    camera: Query<&Transform, With<Viewer>>,
    mut sprites: Query<(&mut Transform, &mut Billboard, &mut MeshMaterial3d<StandardMaterial>), Without<Viewer>>,
    time: Res<Time>,
) {
    let Ok(camera) = camera.single() else { return };
    let rotation = Quat::from_rotation_y(camera.rotation.to_euler(EulerRot::YXZ).0);
    for (mut transform, mut sprite, mut material) in &mut sprites {
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        if sprite.frames.len() == 1 {
            continue;
        }
        sprite.remaining -= time.delta_secs();
        if sprite.remaining > 0. {
            continue;
        }
        while sprite.remaining <= 0. {
            sprite.current = (sprite.current + 1) % sprite.frames.len();
            sprite.remaining += sprite.frames[sprite.current].duration;
        }
        let frame = &sprite.frames[sprite.current];
        material.0 = frame.material.clone();
        transform.scale = frame.scale;
        transform.translation.y = sprite.base + frame.lift;
    }
}
