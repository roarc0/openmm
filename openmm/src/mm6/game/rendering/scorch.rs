//! Burns left by fire on walls and ground. MM6 has no surface marks, so this
//! is purely cosmetic and never touches combat, saves or random rolls.
use bevy::{asset::RenderAssetUsages, light::ClusteredDecal, prelude::*};
use std::collections::VecDeque;

use crate::mm6::{GameState, assets::rgba8_to_bevy_image, game::InGame};
use crate::system::config::GameConfig;

/// Fire reached a surface.
#[derive(Message, Clone, Copy)]
pub(crate) struct Scorch {
    pub at: Vec3,
    pub normal: Vec3,
}

pub struct ScorchPlugin;

impl Plugin for ScorchPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Scorch>().add_systems(
            Update,
            (burn, cool)
                .chain()
                .after(crate::mm6::game::actors::projectile::FlightSet)
                .run_if(in_state(GameState::Game)),
        );
    }
}

const SIZE: f32 = 190.;
/// Covers slopes, since terrain contacts report a level surface.
const REACH: f32 = 120.;
const SECONDS: f32 = 45.;
/// Every decal costs time in each pixel it may touch.
const CAPACITY: usize = 24;
const SHADES: usize = 6;

#[derive(Component)]
struct Mark {
    age: f32,
    shade: usize,
}

/// Holds for half its life, then steps through paler copies of one image.
fn shade(age: f32) -> Option<usize> {
    let fade = (age / SECONDS * 2. - 1.).max(0.);
    (fade < 1.).then_some((fade * SHADES as f32) as usize)
}

fn soot(shade: usize) -> Image {
    const SIDE: u32 = 64;
    let strength = 1. - shade as f32 / SHADES as f32;
    let pixels = image::RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let p = (Vec2::new(x as f32, y as f32) + 0.5) / SIDE as f32 * 2. - 1.;
        let angle = p.to_angle();
        // Uneven rays keep the outline from reading as a disc.
        let edge = 0.72 + 0.10 * (angle * 5.).sin() + 0.08 * (angle * 11. + 1.7).sin() + 0.05 * (angle * 23.).cos();
        let cover = (1. - p.length() / edge).clamp(0., 1.).powf(0.7);
        image::Rgba([16, 11, 8, (cover * strength * 215.) as u8])
    });
    let mut image = rgba8_to_bevy_image(pixels);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image
}

fn pose(scorch: Scorch) -> Transform {
    let normal = scorch.normal.normalize_or(Vec3::Y);
    // Vary the turn by position, without consuming a random roll.
    let turn = (scorch.at.x * 0.37 + scorch.at.z * 0.71 + scorch.at.y * 0.13) % std::f32::consts::TAU;
    let mut transform = Transform::from_translation(scorch.at)
        .looking_to(-normal, normal.any_orthonormal_vector())
        .with_scale(Vec3::new(SIZE, SIZE, REACH));
    transform.rotate_axis(Dir3::new(normal).unwrap_or(Dir3::Y), turn);
    transform
}

fn burn(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    mut hits: MessageReader<Scorch>,
    mut images: ResMut<Assets<Image>>,
    mut shades: Local<Vec<Handle<Image>>>,
    mut order: Local<VecDeque<Entity>>,
) {
    for &hit in hits.read() {
        if !cfg.scorch_marks {
            continue;
        }
        if shades.is_empty() {
            shades.extend((0..SHADES).map(|i| images.add(soot(i))));
        }
        if order.len() == CAPACITY
            && let Some(oldest) = order.pop_front()
        {
            commands.entity(oldest).try_despawn();
        }
        order.push_back(
            commands
                .spawn((
                    Name::new("scorch"),
                    Mark { age: 0., shade: 0 },
                    ClusteredDecal {
                        base_color_texture: Some(shades[0].clone()),
                        ..default()
                    },
                    Shades(shades.clone()),
                    pose(hit),
                    InGame,
                ))
                .id(),
        );
    }
}

#[derive(Component)]
struct Shades(Vec<Handle<Image>>);

fn cool(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    time: Res<Time>,
    mut marks: Query<(Entity, &mut Mark, &mut ClusteredDecal, &Shades)>,
) {
    for (id, mut mark, mut decal, shades) in &mut marks {
        mark.age += time.delta_secs();
        let Some(next) = shade(mark.age).filter(|_| cfg.scorch_marks) else {
            commands.entity(id).try_despawn();
            continue;
        };
        if next != mark.shade {
            mark.shade = next;
            decal.base_color_texture = Some(shades.0[next].clone());
        }
    }
}

#[test]
fn marks_face_the_surface_and_fade_once() {
    for normal in [Vec3::Y, Vec3::X, Vec3::NEG_Z, Vec3::new(1., 1., 0.).normalize()] {
        let at = Vec3::new(40., 7., -90.);
        let pose = pose(Scorch { at, normal });
        assert!(pose.forward().abs_diff_eq(-normal, 1e-4), "{normal}");
        assert!(pose.translation.abs_diff_eq(at, 1e-4));
    }
    assert_eq!(shade(0.), Some(0));
    assert_eq!(shade(SECONDS * 0.49), Some(0));
    assert_eq!(shade(SECONDS * 0.99), Some(SHADES - 1));
    assert_eq!(shade(SECONDS), None);
}

#[test]
fn oldest_mark_makes_room_and_the_setting_clears_them() {
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .init_resource::<Time>()
        .init_resource::<Assets<Image>>()
        .add_message::<Scorch>()
        .add_systems(Update, (burn, cool).chain());
    app.world_mut().resource_mut::<GameConfig>().scorch_marks = true;
    for i in 0..CAPACITY + 5 {
        app.world_mut().write_message(Scorch {
            at: Vec3::X * i as f32,
            normal: Vec3::Y,
        });
    }
    app.update();
    let mut marks = app.world_mut().query::<(&Mark, &Transform)>();
    assert_eq!(marks.iter(app.world()).count(), CAPACITY);
    assert!(marks.iter(app.world()).all(|(_, t)| t.translation.x >= 5.));
    app.world_mut().resource_mut::<GameConfig>().scorch_marks = false;
    app.update();
    assert_eq!(marks.iter(app.world()).count(), 0);
}
