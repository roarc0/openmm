//! Read-only outdoor inspection. No MM6 save, simulation, or screen systems run here.
use crate::{game::map::model_textures::filtered_image, system::config::GameConfig};
use bevy::{asset::RenderAssetUsages, input::mouse::AccumulatedMouseMotion, mesh::PrimitiveTopology, prelude::*};
use openmm_data::{
    games::{Game, Installation, outdoor::Outdoor},
    odm::{ODM_HEIGHT_SCALE, ODM_SIZE, ODM_TILE_SCALE},
};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    path::PathBuf,
};

pub(crate) struct PreviewPlugin;
impl Plugin for PreviewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.58, 0.77, 0.94)))
            .add_systems(Startup, setup)
            .add_systems(Update, (fly, follow_sky).chain());
    }
}

struct Scene {
    map: Outdoor,
    textures: HashMap<String, Image>,
}
impl Scene {
    fn load(cfg: &GameConfig) -> Result<Self, Box<dyn Error>> {
        if cfg.save.is_some() || cfg.editor {
            return Err("VII and VIII support read-only outdoor maps. Remove --save and --editor.".into());
        }
        let game = cfg.game;
        let path = match game {
            Game::Mm7 => &cfg.path_mm7,
            Game::Mm8 => &cfg.path_mm8,
            Game::Mm6 => unreachable!(),
        };
        let root = std::env::var_os(game.env_var())
            .map(PathBuf::from)
            .unwrap_or_else(|| path.into());
        let source = Installation::locate(game, &root)?;
        let map = source
            .maps()?
            .load(cfg.map.as_deref().unwrap_or(game.edition().first_map))?;
        let bitmaps = source.open("bitmaps")?;
        let terrain: HashSet<_> = map.tiles.iter().map(|&id| map.textures[id as usize].as_str()).collect();
        let mut names = terrain.clone();
        names.insert("sky01");
        for model in &map.models {
            names.extend(
                model
                    .texture_names
                    .iter()
                    .zip(&model.faces)
                    .filter(|(name, face)| !name.is_empty() && face.vertices_count >= 3 && !face.is_invisible())
                    .map(|(name, _)| name.as_str()),
            );
        }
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
                let mut image = crate::assets::rgba8_to_bevy_image(pixels);
                image.sampler = crate::assets::repeat_linear_sampler();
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
    let vertex = |x: usize, y: usize| {
        Vec3::new(
            (x as f32 - 64.) * ODM_TILE_SCALE,
            map.heights[y * ODM_SIZE + x] as f32 * ODM_HEIGHT_SCALE,
            (y as f32 - 64.) * ODM_TILE_SCALE,
        )
    };
    for y in 0..ODM_SIZE - 1 {
        for x in 0..ODM_SIZE - 1 {
            let name = &map.textures[map.tiles[y * ODM_SIZE + x] as usize];
            let batch = batches.entry(name.clone()).or_default();
            let corners = [vertex(x, y), vertex(x + 1, y), vertex(x, y + 1), vertex(x + 1, y + 1)];
            let coords = [[0., 0.], [1., 0.], [0., 1.], [1., 1.]];
            for [a, b, c] in [[0, 2, 3], [0, 3, 1]] {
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
struct Flight {
    home: Transform,
}

fn setup(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut windows: Query<&mut Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let Scene { map, mut textures } = match Scene::load(&cfg) {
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
    let sizes = textures
        .iter()
        .map(|(key, img)| (key.clone(), (img.width(), img.height())))
        .collect();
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
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, batch.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, batch.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, batch.normals);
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
        *pos += Vec3::new(x as f32, z as f32, -(y as f32));
        *count += 1;
    }
    let target = areas
        .values()
        .max_by_key(|(_, n)| *n)
        .map(|(pos, n)| *pos / (*n as f32))
        .unwrap_or_default();
    let home = Transform::from_translation(target + Vec3::new(-2100., 2070., 4200.)).looking_at(target, Vec3::Y);
    if let Some(sky) = textures.remove("sky01") {
        commands.spawn((
            Mesh3d(meshes.add(crate::game::rendering::sky::build_sky_plane(140000., 6.))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(images.add(sky)),
                unlit: true,
                cull_mode: None,
                ..default()
            })),
            Sky,
        ));
    }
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
        Flight { home },
    ));
    let label = format!(
        "{title}   [{}]\nWASD fly | Q/E height | Right drag to look | Shift boost | Home reset | Esc exit",
        map.file
    );
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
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
        });
}

#[derive(Component)]
struct Sky;

fn follow_sky(camera: Query<&Transform, With<Flight>>, mut sky: Query<&mut Transform, (With<Sky>, Without<Flight>)>) {
    if let Ok(camera) = camera.single()
        && let Ok(mut sky) = sky.single_mut()
    {
        sky.translation = camera.translation;
    }
}

fn fly(
    mut cameras: Query<(&mut Transform, &Flight)>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    let axis = |p, n| (keys.pressed(p) as i32 - keys.pressed(n) as i32) as f32;
    for (mut camera, flight) in &mut cameras {
        if keys.just_pressed(KeyCode::Home) {
            *camera = flight.home;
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
        let dir = camera.forward() * axis(KeyCode::KeyW, KeyCode::KeyS)
            + camera.right() * axis(KeyCode::KeyD, KeyCode::KeyA)
            + Vec3::Y * axis(KeyCode::KeyE, KeyCode::KeyQ);
        let speed = if keys.pressed(KeyCode::ShiftLeft) { 6500. } else { 1700. };
        camera.translation += dir.normalize_or_zero() * dt * speed;
    }
}
