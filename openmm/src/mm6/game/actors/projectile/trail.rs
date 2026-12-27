//! 462D0B dispatches DOBJLIST trails. 4348E0 cycles through 100 particles
//! with a 256..319 tick lifetime. Sample at a fixed cadence so a fast renderer
//! doesn't fill the entire ring with one missile.
use super::*;
use openmm_data::assets::dobjlist::ObjectDesc;
use std::collections::VecDeque;

const CAPACITY: usize = 100;
const RATE: f32 = 32.;

#[derive(Resource, Default)]
pub(super) struct Trails(VecDeque<Particle>);

struct Particle {
    at: Vec3,
    color: [u8; 3],
    lifetime: f32,
    age: f32,
    entity: Option<Entity>,
    drift: Vec3,
}

impl Trails {
    pub(super) fn emit(
        &mut self,
        commands: &mut Commands,
        object: &ObjectDesc,
        start: Vec3,
        end: Vec3,
        previous_age: f32,
        age: f32,
    ) {
        let dt = age - previous_age;
        if dt <= 0. || !object.flags.contains(Flags::TRAIL_PARTICLES) || start == end {
            return;
        }
        let first = (previous_age * RATE).floor();
        let last = (age * RATE).floor();
        for tick in first as u32 + 1..=last as u32 {
            if self.0.len() == CAPACITY
                && let Some(entity) = self.0.pop_front().and_then(|p| p.entity)
            {
                commands.entity(entity).try_despawn();
            }
            let t = ((tick as f32 / RATE - previous_age) / dt).clamp(0., 1.);
            // Cosmetic variation stays independent of combat rolls.
            let seed = tick.wrapping_mul(2654435761) ^ start.lerp(end, t).x.to_bits().rotate_left(11);
            let spread = |shift: u32| ((seed >> shift) % 5) as f32 - 2.;
            let mut at = start.lerp(end, t);
            if object.flags.contains(Flags::TRAIL_LINE) {
                let side = (end - start).cross(Vec3::Y).normalize_or_zero();
                at += side * f32::from(object.radius) * if tick % 2 == 0 { 1. } else { -1. };
            } else if object.flags.contains(Flags::TRAIL_FIRE) {
                at += Vec3::new(spread(8), spread(16), spread(24)) * f32::from(object.radius) * 0.5;
            }
            self.0.push_back(Particle {
                at,
                color: [object.particle_r, object.particle_g, object.particle_b],
                lifetime: (256. + (seed & 63) as f32) / 128.,
                age: 0.,
                entity: None,
                drift: Vec3::new(spread(6), 6. + spread(12), spread(18)) * RATE,
            });
        }
    }
}

#[derive(Default)]
pub(super) struct Art {
    mesh: Handle<Mesh>,
    glow: Handle<Image>,
    materials: HashMap<[u8; 3], Handle<SpriteMaterial>>,
}

pub(super) fn render(
    mut commands: Commands,
    time: Res<Time>,
    mut trails: ResMut<Trails>,
    mut art: Local<Art>,
    VisualAssets {
        mut meshes,
        mut images,
        mut materials,
    }: VisualAssets,
    mut transforms: Query<&mut Transform>,
) {
    trails.0.retain_mut(|p| {
        if let Some(entity) = p.entity {
            let Ok(mut tf) = transforms.get_mut(entity) else {
                return false;
            };
            p.age += time.delta_secs();
            if p.age >= p.lifetime {
                commands.entity(entity).try_despawn();
                return false;
            }
            tf.translation = p.at + p.drift * p.age;
            tf.scale = Vec3::splat(1. - p.age / p.lifetime);
        } else {
            if art.materials.is_empty() {
                art.mesh = meshes.add(Rectangle::new(8., 8.));
                art.glow = images.add(rgba8_to_bevy_image(glow([255; 3])));
            }
            let texture = art.glow.clone();
            let material = art
                .materials
                .entry(p.color)
                .or_insert_with(|| {
                    let mut m = unlit_billboard_material(texture, true);
                    m.base.alpha_mode = AlphaMode::Add;
                    m.base.base_color = Color::srgb_u8(p.color[0], p.color[1], p.color[2]);
                    materials.add(m)
                })
                .clone();
            p.entity = Some(
                commands
                    .spawn((
                        InGame,
                        Transform::from_translation(p.at),
                        Billboard,
                        Mesh3d(art.mesh.clone()),
                        MeshMaterial3d(material),
                        bevy::light::NotShadowCaster,
                        bevy::light::NotShadowReceiver,
                    ))
                    .id(),
            );
        }
        true
    });
}

#[test]
#[ignore = "installed MM6 fireball descriptor"]
fn fireball_trails_sample_by_time_and_recycle() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fire = assets.data().projectiles.get(1050).unwrap();
    let mut world = World::new();
    for fps in [15, 60, 144] {
        let mut trails = Trails::default();
        for frame in 0..fps {
            let from = frame as f32 / fps as f32;
            let to = (frame + 1) as f32 / fps as f32;
            trails.emit(&mut world.commands(), fire, Vec3::X * from, Vec3::X * to, from, to);
        }
        assert_eq!(trails.0.len(), 32);
        for (i, p) in trails.0.iter().enumerate() {
            assert_eq!(p.color, [255, 0, 0]);
            assert!((p.at.x - (i + 1) as f32 / RATE).abs() < 0.0001);
        }
        trails.emit(&mut world.commands(), fire, Vec3::ZERO, Vec3::X, 1., 5.);
        assert_eq!(trails.0.len(), CAPACITY);
    }
}
