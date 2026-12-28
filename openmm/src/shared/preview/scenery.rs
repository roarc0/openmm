//! Shared camera-facing quads, with one material per frame and viewing angle.
use super::{Ground, Page, Viewer, light::Clock};
use crate::shared::{
    coords::{direction_for_angle, map_position, map_yaw},
    textures::rgba8_to_bevy_image,
};
use bevy::{light::NotShadowCaster, prelude::*};
use openmm_data::games::{population::Visual, presentation::Scenery};
use std::{collections::HashMap, sync::Arc};

struct View {
    material: Handle<StandardMaterial>,
    scale: Vec3,
    lift: f32,
}
struct Frame {
    views: Vec<View>,
    duration: f32,
}

#[derive(Component)]
pub(super) struct Billboard {
    frames: Arc<[Frame]>,
    current: usize,
    remaining: f32,
    base: f32,
    facing: Option<f32>,
    view: (usize, bool),
}

#[derive(Default)]
pub(super) struct Tour {
    views: [Vec<Transform>; 3],
    next: [usize; 3],
}
impl Tour {
    pub fn jump(&mut self, keys: &ButtonInput<KeyCode>) -> Option<Transform> {
        let i = [KeyCode::KeyP, KeyCode::KeyI, KeyCode::KeyM]
            .iter()
            .position(|k| keys.just_pressed(*k))?;
        let view = *self.views[i].get(self.next[i])?;
        self.next[i] = (self.next[i] + 1) % self.views[i].len();
        Some(view)
    }
    pub fn hints(&self) -> String {
        let hints: Vec<_> = self
            .views
            .iter()
            .zip(["P actors", "I items", "M encounters"])
            .filter_map(|(v, label)| (!v.is_empty()).then_some(label))
            .collect();
        if hints.is_empty() {
            String::new()
        } else {
            format!("\n{}", hints.join(" | "))
        }
    }
}

pub(super) fn spawn(
    ground: &Ground,
    scene: Scenery,
    commands: &mut Commands,
    clock: &mut Clock,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Tour {
    let mut tour = Tour::default();
    let quad = meshes.add(Rectangle::new(1., 1.));
    let mut groups = HashMap::<Visual, Arc<[Frame]>>::new();
    if !scene.missing.is_empty() {
        warn!("Missing outdoor sprites: {:?}", scene.missing);
    }
    for (id, frames) in scene.groups {
        let frames = frames
            .into_iter()
            .map(|frame| {
                let views = frame
                    .views
                    .into_iter()
                    .map(|pixels| {
                        let scale = Vec3::new(
                            pixels.width() as f32 * frame.scale,
                            pixels.height() as f32 * frame.scale,
                            1.,
                        );
                        let mut image = rgba8_to_bevy_image(pixels);
                        image.sampler = if clock.smooth_textures {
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
                        View {
                            material,
                            scale,
                            lift: if frame.centered { 0. } else { scale.y * 0.5 },
                        }
                    })
                    .collect();
                Frame {
                    views,
                    duration: frame.seconds,
                }
            })
            .collect::<Vec<_>>();
        groups.insert(id, frames.into());
    }
    let (mut decorations, mut actors, mut objects, mut encounters) = (0, 0, 0, 0);
    for item in scene.placements {
        let Some(frames) = groups.get(&item.visual) else {
            continue;
        };
        let [x, y, z] = item.position;
        let mut base = Vec3::from_array(map_position(x, y, z));
        let facing = match item.visual {
            Visual::Decoration(id) => {
                decorations += 1;
                if let Some(&source) = scene.lights.get(&id) {
                    clock.add_lamp(commands, base, source);
                }
                None
            }
            Visual::Actor(_) => {
                if item.encounter {
                    encounters += 1;
                } else {
                    actors += 1;
                }
                base = ground.placement(base);
                if frames[0].views[0].lift == 0. {
                    base.y += frames[0].views[0].scale.y * 0.5;
                }
                Some(map_yaw(i32::from(item.heading)) + std::f32::consts::PI)
            }
            Visual::Object(_) => {
                objects += 1;
                base = ground.placement(base);
                None
            }
        };
        let frame = &frames[0];
        let first = &frame.views[0];
        if !matches!(item.visual, Visual::Decoration(_)) {
            let category = if item.encounter {
                2
            } else if facing.is_some() {
                0
            } else {
                1
            };
            let size = first.scale.max_element().max(48.);
            let center = base + Vec3::Y * first.lift;
            let direction = Quat::from_rotation_y(facing.unwrap_or(0.)) * Vec3::Z;
            let eye = ground.placement(center + direction * size * 2.4) + Vec3::Y * size * 0.55;
            tour.views[category].push(Transform::from_translation(eye).looking_at(center, Vec3::Y));
        }
        commands.spawn((
            Mesh3d(quad.clone()),
            MeshMaterial3d(first.material.clone()),
            Transform::from_translation(base + Vec3::Y * first.lift).with_scale(first.scale),
            Billboard {
                frames: frames.clone(),
                current: 0,
                remaining: frame.duration,
                base: base.y,
                facing,
                view: (0, false),
            },
            NotShadowCaster,
            DespawnOnExit(Page::Outdoor),
        ));
    }
    info!(
        "{decorations} decorations, {actors} fixed actors, {objects} objects, {encounters} encounter previews from {} sprite groups",
        groups.len()
    );
    tour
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
        let last = sprite.current;
        if sprite.frames.len() > 1 {
            sprite.remaining -= time.delta_secs();
            while sprite.remaining <= 0. {
                sprite.current = (sprite.current + 1) % sprite.frames.len();
                sprite.remaining += sprite.frames[sprite.current].duration;
            }
        }
        let view = if let Some(facing) = sprite.facing {
            let delta = camera.translation - transform.translation;
            direction_for_angle(facing, delta.x.atan2(delta.z))
        } else {
            (0, false)
        };
        if sprite.current == last && sprite.view == view {
            continue;
        }
        sprite.view = view;
        let views = &sprite.frames[sprite.current].views;
        let frame = views.get(view.0).unwrap_or(&views[0]);
        material.0 = frame.material.clone();
        transform.scale = frame.scale;
        if view.1 && views.len() > 1 {
            transform.scale.x *= -1.;
        }
        transform.translation.y = sprite.base + frame.lift;
    }
}
