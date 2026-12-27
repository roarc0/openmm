//! Read-only outdoor inspection. No MM6 save, simulation, or screen systems run here.
mod light;
mod menu;
mod scene;
mod scenery;
mod water;

use super::{
    engine::{self, EngineConfigPlugin},
    sky::{self, SkyMaterial},
    walking::Ground,
    water::ReflectiveWater,
    world,
};
use crate::system::config::GameConfig;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use scene::{Batch, Scene, terrain};
use std::{collections::HashMap, path::PathBuf};

#[derive(States, Clone, Copy, Debug, Hash, Eq, PartialEq)]
enum Page {
    Title,
    Outdoor,
}
#[derive(Resource)]
struct PreviewRoot(PathBuf, bool);

pub(crate) fn install(app: &mut App, cfg: GameConfig, path: String) {
    let root = std::env::var_os(cfg.game.env_var())
        .map(PathBuf::from)
        .unwrap_or_else(|| path.into());
    let direct = cfg.map.is_some() || cfg.editor || cfg.save.is_some();
    app.insert_resource(cfg)
        .insert_resource(PreviewRoot(root, direct))
        .add_plugins(EngineConfigPlugin)
        .insert_state(if direct { Page::Outdoor } else { Page::Title })
        .add_systems(OnEnter(Page::Outdoor), setup)
        .add_systems(OnExit(Page::Outdoor), |mut commands: Commands| {
            commands.remove_resource::<Ground>();
            commands.remove_resource::<light::Clock>();
        })
        .add_systems(
            Update,
            (
                navigate,
                toggle_legend,
                follow_sky,
                scenery::update,
                light::update,
                light::illuminate,
            )
                .chain()
                .run_if(in_state(Page::Outdoor)),
        );
    water::register(app);
    app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
    if !direct {
        menu::register(app);
    }
}

#[derive(Component)]
struct Viewer {
    shore: Option<Transform>,
    tour: scenery::Tour,
    lava: Option<Transform>,
    overview: Transform,
    start: Option<Transform>,
    flying: bool,
    fall: f32,
}

#[derive(Component)]
struct Controls;

#[derive(Component)]
struct Legend;
fn toggle_legend(keys: Res<ButtonInput<KeyCode>>, mut legends: Query<&mut Visibility, With<Legend>>) {
    if keys.just_pressed(KeyCode::KeyH) {
        for mut visibility in &mut legends {
            visibility.toggle_inherited_hidden();
        }
    }
}
const WALK: &str = "Walk   WASD move | Shift run | F fly | Home reset | Esc";
const FLY: &str = "Fly   WASD move | Q/E height | Shift fast | F land | Home | Esc";
const BLOCKED: &str = "Cannot land here. Fly over solid ground and press F.";

#[derive(bevy::ecs::system::SystemParam)]
struct SceneAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    skies: ResMut<'w, Assets<SkyMaterial>>,
    surfaces: ResMut<'w, Assets<water::Surface>>,
    reflections: ResMut<'w, Assets<ReflectiveWater>>,
}

fn setup(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    root: Res<PreviewRoot>,
    SceneAssets {
        mut meshes,
        mut images,
        mut materials,
        mut skies,
        mut surfaces,
        mut reflections,
    }: SceneAssets,
    mut windows: Query<&mut Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let Scene {
        map,
        mut textures,
        scenery,
        sky,
        mut water,
        mut lava,
    } = match Scene::load(&cfg, &root.0, &mut images) {
        Ok(scene) => scene,
        Err(e) => {
            error!("Cannot open {}: {e}", cfg.game.edition().title);
            exit.write(AppExit::error());
            return;
        }
    };
    commands.insert_resource(ClearColor(Color::srgb(0.58, 0.77, 0.94)));
    let title = format!("{} / {}", cfg.game.edition().title, map.name);
    for mut window in &mut windows {
        window.title = format!("OpenMM • {title}");
    }
    let mut clock = light::Clock::new(&cfg, &mut commands);
    let sizes = world::texture_sizes(&textures);
    let mut batches = HashMap::<String, Batch>::new();
    terrain(&map, &mut batches);
    for model in &map.models {
        for mesh in model.textured_meshes(&sizes) {
            let batch = batches.entry(mesh.texture_name).or_default();
            batch.positions.extend(mesh.positions);
            batch.uvs.extend(mesh.uvs);
            batch.normals.extend(mesh.normals);
        }
    }
    let sun = Vec3::new(-0.45, 0.82, 0.35).normalize();
    for (name, batch) in batches {
        if batch.positions.is_empty() {
            continue;
        }
        let mut mesh = world::build_textured_mesh(batch.positions, batch.normals, batch.uvs);
        if !clock.enhanced {
            let colors = mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .unwrap()
                .as_float3()
                .unwrap()
                .iter()
                .map(|n| {
                    let i = 0.48 + 0.58 * Vec3::from_array(*n).dot(sun).max(0.);
                    [i, i, i, 1.]
                })
                .collect::<Vec<_>>();
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        }
        let Some(image) = textures.remove(&name) else {
            continue;
        };
        let material = StandardMaterial {
            base_color_texture: Some(images.add(image)),
            unlit: !clock.enhanced,
            perceptual_roughness: 0.95,
            reflectance: 0.1,
            cull_mode: None,
            ..default()
        };
        let mesh = meshes.add(mesh);
        let molten = lava
            .as_mut()
            .and_then(|pool| pool.mask(&name, &mut images).map(|mask| (&pool.mode, mask, true)));
        if let Some((mode, mask, is_lava)) =
            molten.or_else(|| water.mask(&name, &mut images).map(|mask| (&water.mode, mask, false)))
        {
            match mode {
                Some(water::Mode::Animated(anim)) => {
                    let handle = surfaces.add(water::Surface {
                        base: material,
                        extension: anim.waves(mask, is_lava),
                    });
                    if !clock.enhanced {
                        clock.water.push(handle.clone());
                    }
                    commands.spawn((DespawnOnExit(Page::Outdoor), Mesh3d(mesh), MeshMaterial3d(handle)));
                    continue;
                }
                Some(water::Mode::Reflective(template)) => {
                    let surface = reflections.add(ReflectiveWater {
                        mask,
                        ..template.clone()
                    });
                    commands.spawn((
                        DespawnOnExit(Page::Outdoor),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(surface),
                        bevy::light::NotShadowCaster,
                    ));
                }
                None => {}
            }
        }
        let material = materials.add(material);
        if !clock.enhanced {
            clock.tint.push(material.clone());
        }
        commands.spawn((DespawnOnExit(Page::Outdoor), Mesh3d(mesh), MeshMaterial3d(material)));
    }
    let mut areas = std::collections::BTreeMap::new();
    for model in &map.models {
        let [x, y, z] = model.header.position;
        let (pos, count) = areas
            .entry((x.div_euclid(5000), y.div_euclid(5000)))
            .or_insert((Vec3::ZERO, 0));
        *pos += Vec3::from_array(super::coords::map_position(x, y, z));
        *count += 1;
    }
    let target = areas
        .values()
        .max_by_key(|(_, n)| *n)
        .map(|(pos, n)| *pos / (*n as f32))
        .unwrap_or_default();
    let overview = Transform::from_translation(target + Vec3::new(-2100., 2070., 4200.)).looking_at(target, Vec3::Y);
    if let Some(sky_texture) = sky {
        let mut entity = commands.spawn((
            Mesh3d(meshes.add(sky::build_sky_plane(sky::SKY_SIZE, sky::SKY_UV_REPEAT))),
            bevy::light::NotShadowCaster,
            bevy::light::NotShadowReceiver,
            DespawnOnExit(Page::Outdoor),
            Sky,
        ));
        if clock.enhanced {
            let handle = skies.add(SkyMaterial {
                sky_texture,
                atmosphere: Vec4::Y,
                moon: Vec4::ZERO,
                sky_top: Vec4::ZERO,
                horizon: Vec4::ZERO,
            });
            clock.sky = Some(handle.clone());
            entity.insert(MeshMaterial3d(handle));
        } else {
            let material = materials.add(StandardMaterial {
                base_color_texture: Some(sky_texture),
                unlit: true,
                cull_mode: None,
                ..default()
            });
            clock.tint.push(material.clone());
            entity.insert(MeshMaterial3d(material));
        }
    }

    let shore = water::shoreline(
        &map,
        &water.surface,
        map.party_start
            .map(|p| {
                let [x, y, z] = p.position;
                Vec3::from_array(super::coords::map_position(x, y, z))
            })
            .unwrap_or(target),
    );
    let lava = lava
        .as_ref()
        .and_then(|pool| water::shoreline(&map, &pool.surface, target));
    let heat = if lava.is_some() { " | L lava" } else { "" };
    let beach = if shore.is_some() { " | B shore" } else { "" };
    let toggle = if cfg.fixed_sun { "" } else { " | T day/night" };
    let mut label = format!(
        "{title}   [{}]\nRight-drag or arrows to look{toggle}{beach}{heat} | H hide",
        map.file
    );
    let marker = map.party_start;
    let ground = Ground::new(map);
    let start = marker.and_then(|m| ground.start(m));
    let home = start.unwrap_or(overview);
    let flying = start.is_none();
    info!("Preview start at {:?}, flying={flying}", home.translation);
    let tour = scenery::spawn(
        &ground,
        scenery,
        &mut commands,
        &mut clock,
        &mut meshes,
        &mut images,
        &mut materials,
    );
    label.push_str(&tour.hints());
    commands.insert_resource(clock);
    commands.insert_resource(ground);
    let mut camera = commands.spawn((
        DespawnOnExit(Page::Outdoor),
        Camera3d::default(),
        AmbientLight::default(),
        engine::camera_msaa(&cfg),
        Projection::Perspective(PerspectiveProjection {
            near: 8.,
            far: 95000.,
            ..default()
        }),
        bevy::core_pipeline::tonemapping::Tonemapping::Linear,
        DistanceFog {
            color: Color::srgb(0.58, 0.77, 0.94),
            falloff: bevy::pbr::FogFalloff::Linear {
                start: 9000.,
                end: 33000.,
            },
            ..default()
        },
        home,
        Viewer {
            shore,
            tour,
            lava,
            overview,
            start,
            flying,
            fall: 0.,
        },
    ));
    if matches!(water.mode, Some(water::Mode::Reflective(_))) {
        camera.insert((
            bevy::pbr::ScreenSpaceTransmission::default(),
            bevy::core_pipeline::prepass::DepthPrepass,
        ));
    }
    if let Some(fxaa) = engine::camera_fxaa(&cfg) {
        camera.insert(fxaa);
    }
    if let Some(taa) = engine::camera_taa(&cfg) {
        camera.insert(taa);
    }
    if let Some(smaa) = engine::camera_smaa(&cfg) {
        camera.insert(smaa);
    }
    commands
        .spawn((
            DespawnOnExit(Page::Outdoor),
            Legend,
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                left: px(12),
                bottom: px(12),
                max_width: percent(95),
                padding: UiRect::axes(px(12), px(9)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.035, 0.045, 0.06, 0.82)),
        ))
        .with_children(|ui| {
            ui.spawn((
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(13.),
                    ..default()
                },
            ));
            ui.spawn((
                Controls,
                Text::new(if flying { FLY } else { WALK }),
                TextFont {
                    font_size: FontSize::Px(13.),
                    ..default()
                },
            ));
        });
}

#[derive(Component)]
struct Sky;

fn follow_sky(camera: Query<&Transform, With<Viewer>>, mut sky: Query<&mut Transform, (With<Sky>, Without<Viewer>)>) {
    if let Ok(camera) = camera.single()
        && let Ok(mut sky) = sky.single_mut()
    {
        sky.translation = camera.translation;
    }
}

fn navigate(
    mut cameras: Query<(&mut Transform, &mut Viewer)>,
    ground: Option<Res<Ground>>,
    mut controls: Query<&mut Text, With<Controls>>,
    keys: Res<ButtonInput<KeyCode>>,
    (mouse, motion): (Res<ButtonInput<MouseButton>>, Res<AccumulatedMouseMotion>),
    time: Res<Time>,
    (mut exit, mut next, root): (MessageWriter<AppExit>, ResMut<NextState<Page>>, Res<PreviewRoot>),
) {
    if keys.just_pressed(KeyCode::Escape) {
        if root.1 {
            exit.write(AppExit::Success);
        } else {
            next.set(Page::Title);
        }
        return;
    }
    let axis = |p, n| (keys.pressed(p) as i32 - keys.pressed(n) as i32) as f32;
    let Some(ground) = ground else {
        return;
    };
    for (mut camera, mut viewer) in &mut cameras {
        let jump = if keys.just_pressed(KeyCode::KeyB) {
            viewer.shore
        } else if keys.just_pressed(KeyCode::KeyL) {
            viewer.lava
        } else {
            viewer.tour.jump(&keys)
        };
        if let Some(view) = jump {
            *camera = view;
            viewer.flying = true;
            viewer.fall = 0.;
            for mut text in &mut controls {
                **text = FLY.into();
            }
        }
        let reset = keys.just_pressed(KeyCode::Home);
        if reset || keys.just_pressed(KeyCode::KeyF) {
            let mut blocked = false;
            if reset {
                *camera = if viewer.flying {
                    viewer.overview
                } else {
                    viewer.start.unwrap_or(viewer.overview)
                };
                if viewer.start.is_none() {
                    viewer.flying = true;
                }
            } else if viewer.flying {
                if ground.land(&mut camera) {
                    viewer.flying = false;
                    viewer.start.get_or_insert(*camera);
                } else {
                    blocked = true;
                }
            } else {
                viewer.flying = true;
            }
            viewer.fall = 0.;
            for mut text in &mut controls {
                **text = if blocked {
                    BLOCKED
                } else if viewer.flying {
                    FLY
                } else {
                    WALK
                }
                .to_owned();
            }
            continue;
        }
        let (yaw, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        let delta = if mouse.pressed(MouseButton::Right) {
            motion.delta * 0.003
        } else {
            Vec2::ZERO
        };
        let dt = time.delta_secs().min(0.1);
        let yaw = yaw - delta.x + axis(KeyCode::ArrowLeft, KeyCode::ArrowRight) * dt * 1.6;
        let pitch = (pitch - delta.y + axis(KeyCode::ArrowUp, KeyCode::ArrowDown) * dt * 1.6).clamp(-1.54, 1.54);
        camera.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.);
        let forward = axis(KeyCode::KeyW, KeyCode::KeyS);
        let right = axis(KeyCode::KeyD, KeyCode::KeyA);
        let boost = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        if viewer.flying {
            let dir =
                camera.forward() * forward + camera.right() * right + Vec3::Y * axis(KeyCode::KeyE, KeyCode::KeyQ);
            camera.translation += dir.normalize_or_zero() * dt * if boost { 6500. } else { 1700. };
        } else {
            let dir = Quat::from_rotation_y(yaw) * Vec3::new(right, 0., -forward).normalize_or_zero();
            let delta = dir * dt * if boost { 1200. } else { 560. };
            ground.walk(&mut camera.translation, delta, dt, &mut viewer.fall);
        }
    }
}
