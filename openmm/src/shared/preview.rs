//! Read-only outdoor inspection. No MM6 save, simulation, or screen systems run here.
use super::{engine::EngineConfigPlugin, textures::*, walking::Ground, world};
use crate::system::config::GameConfig;
use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};
use openmm_data::{
    games::{Installation, outdoor::Outdoor},
    odm::ODM_SIZE,
    terrain::{Diagonal, vertex},
};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    path::PathBuf,
};

#[derive(Resource)]
struct PreviewRoot(PathBuf);

pub(crate) fn install(app: &mut App, cfg: GameConfig, path: String) {
    let root = std::env::var_os(cfg.game.env_var())
        .map(PathBuf::from)
        .unwrap_or_else(|| path.into());
    app.insert_resource(cfg)
        .insert_resource(PreviewRoot(root))
        .add_plugins(EngineConfigPlugin)
        .insert_resource(ClearColor(Color::srgb(0.58, 0.77, 0.94)))
        .add_systems(Startup, setup)
        .add_systems(Update, (navigate, follow_sky).chain());
}

struct Scene {
    map: Outdoor,
    textures: HashMap<String, Image>,
}
impl Scene {
    fn load(cfg: &GameConfig, root: &std::path::Path) -> Result<Self, Box<dyn Error>> {
        if cfg.save.is_some() || cfg.editor {
            return Err("VII and VIII support read-only outdoor maps. Remove --save and --editor.".into());
        }
        let game = cfg.game;
        let source = Installation::locate(game, root)?;
        let map = source
            .maps()?
            .load(cfg.map.as_deref().unwrap_or(game.edition().first_map))?;
        let bitmaps = source.open("bitmaps")?;
        let terrain: HashSet<_> = map.tiles.iter().map(|&id| map.textures[id as usize].as_str()).collect();
        let mut names = terrain.clone();
        names.insert("sky01");
        names.extend(world::model_texture_names(&map.models));
        let mut textures = HashMap::new();
        let mut missing = Vec::new();
        let bitmap = |name: &str| {
            bitmaps
                .member(name)
                .and_then(|b| openmm_data::Image::try_from(b).ok())
                .and_then(|img| img.to_image_buffer().ok())
                .map(|img| img.into_rgba8())
        };
        let water = bitmap("wtrtyl");
        for name in names {
            if let Some(mut pixels) = bitmap(name) {
                if terrain.contains(name)
                    && let Some(water) = &water
                {
                    openmm_data::games::outdoor::fill_water(&mut pixels, water);
                }
                let mut image = rgba8_to_bevy_image(pixels);
                image.sampler = repeat_linear_sampler();
                textures.insert(name.to_string(), filtered_image(image));
            } else {
                missing.push(name);
            }
        }
        info!(
            "{} {} • {} models • {} bitmaps",
            game.edition().title,
            map.name,
            map.models.len(),
            textures.len()
        );
        if !missing.is_empty() {
            warn!("Unavailable bitmaps: {missing:?}");
        }
        Ok(Self { map, textures })
    }
}

#[derive(Default)]
struct Batch {
    positions: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    normals: Vec<[f32; 3]>,
}

fn terrain(map: &Outdoor, batches: &mut HashMap<String, Batch>) {
    let point = |x: usize, y: usize| Vec3::from_array(vertex(&map.heights, x as i32, y as i32));
    for y in 0..ODM_SIZE - 1 {
        for x in 0..ODM_SIZE - 1 {
            let name = &map.textures[map.tiles[y * ODM_SIZE + x] as usize];
            let batch = batches.entry(name.clone()).or_default();
            let corners = [point(x, y), point(x + 1, y), point(x, y + 1), point(x + 1, y + 1)];
            let coords = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
            for [a, b, c] in Diagonal::TopLeft.triangles() {
                let normal = (corners[b] - corners[a]).cross(corners[c] - corners[a]).normalize();
                for i in [a, b, c] {
                    batch.positions.push(corners[i].to_array());
                    batch.uvs.push(coords[i]);
                    batch.normals.push(normal.to_array());
                }
            }
        }
    }
}

#[derive(Component)]
struct Viewer {
    overview: Transform,
    start: Option<Transform>,
    flying: bool,
    fall: f32,
}

#[derive(Component)]
struct Controls;
const WALK: &str = "Walk   WASD move | Shift run | F fly | Home reset | Esc exit";
const FLY: &str = "Fly   WASD move | Q/E height | Shift fast | F land | Home | Esc";
const BLOCKED: &str = "Cannot land here. Fly over solid ground and press F.";

fn setup(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    root: Res<PreviewRoot>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut windows: Query<&mut Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let Scene { map, mut textures } = match Scene::load(&cfg, &root.0) {
        Ok(scene) => scene,
        Err(e) => {
            error!("Cannot open {}: {e}", cfg.game.edition().title);
            exit.write(AppExit::error());
            return;
        }
    };
    let title = format!("{} / {}", cfg.game.edition().title, map.name);
    for mut window in &mut windows {
        window.title = format!("OpenMM • {title}");
    }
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
        let colors = batch
            .normals
            .iter()
            .map(|n| {
                let i = 0.48 + 0.58 * Vec3::from_array(*n).dot(sun).max(0.);
                [i, i, i, 1.0]
            })
            .collect::<Vec<_>>();
        let mesh = world::build_textured_mesh(batch.positions, batch.normals, batch.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors);
        let Some(image) = textures.remove(&name) else {
            continue;
        };
        let material = StandardMaterial {
            base_color_texture: Some(images.add(image)),
            unlit: true,
            cull_mode: None,
            ..default()
        };
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(material))));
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
    if let Some(sky) = textures.remove("sky01") {
        commands.spawn((
            Mesh3d(meshes.add(super::sky::build_sky_plane(140000., 6.))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(images.add(sky)),
                unlit: true,
                cull_mode: None,
                ..default()
            })),
            Sky,
        ));
    }
    let label = format!("{title}   [{}]\nRight-drag or arrows to look", map.file);
    let marker = map.party_start;
    let ground = Ground::new(map);
    let start = marker.and_then(|m| ground.start(m));
    let home = start.unwrap_or(overview);
    let flying = start.is_none();
    info!("Preview start at {:?}, flying={flying}", home.translation);
    commands.insert_resource(ground);
    commands.spawn((
        Camera3d::default(),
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
            overview,
            start,
            flying,
            fall: 0.,
        },
    ));
    commands
        .spawn((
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
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    let axis = |p, n| (keys.pressed(p) as i32 - keys.pressed(n) as i32) as f32;
    let Some(ground) = ground else {
        return;
    };
    for (mut camera, mut viewer) in &mut cameras {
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
