//! Shared free-flight simulation for arrows, monster missiles and player spells.
//! A shot retains a launch direction, never a homing reference to a victim.
pub(crate) mod fan;
pub(crate) mod ground;
pub(crate) mod outdoor;
#[cfg(test)]
mod spell_tests;
mod trail;
#[cfg(test)]
use super::target::CombatCover;
use super::{Actor, damage, strike};
use crate::mm6::{
    GameState,
    assets::{GameAssets, rgba8_to_bevy_image},
    game::{
        InGame,
        events::casting::impact,
        map::{
            collision::{BuildingColliders, TerrainHeightMap},
            indoor::OccluderFaces,
        },
        player::{Player, PlayerSettings},
        rendering::scorch::Scorch,
        sound::effects::{PlayOnceSoundEvent, PlayUiSoundEvent, SoundSource},
        sprites::{
            Billboard,
            material::{SpriteMaterial, unlit_billboard_material},
        },
    },
};
use bevy::prelude::*;
use openmm_data::assets::dobjlist::ObjectDescFlags as Flags;
use openmm_data::{GameData, assets::monsters::combat::Missile};
use std::collections::HashMap;

#[test]
fn sweep_handles_fast_crossing_and_dodging() {
    let hit = |center| contact(Vec3::ZERO, Vec3::X, center, 5.);
    assert_eq!(hit(Vec3::X * 500.), Some(495.));
    assert_eq!(hit(Vec3::X * 500. + Vec3::Y * 6.), None);
    assert_eq!(hit(-Vec3::X * 10.), None);
    assert_eq!(hit(Vec3::ZERO), Some(0.));
}

#[cfg(test)]
pub(crate) fn party_flights(app: &mut App) {
    app.add_message::<Arrival>().add_systems(
        Update,
        (advance, damage::landed, super::trap::landed, strike::landed).chain(),
    );
}

#[cfg(test)]
pub(crate) fn step_traps(world: &mut World) {
    use bevy::ecs::system::RunSystemOnce;
    world.init_resource::<Messages<Arrival>>();
    world
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f64(1. / 32.));
    world.run_system_once(advance).unwrap();
    world.run_system_once(super::trap::landed).unwrap();
    world.resource_mut::<Messages<Arrival>>().clear();
    world.run_system_once(render).unwrap();
}

/// Projectile movement, contact and visuals for this frame.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct FlightSet;

pub(super) struct ProjectilePlugin;
impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<trail::Trails>()
            .add_message::<Arrival>()
            .add_systems(
                Update,
                (
                    ground::place,
                    advance,
                    crate::mm6::game::events::chest::blast::advance,
                    (damage::landed, impact::landed, strike::landed, super::trap::landed),
                    trail::render.run_if(resource_exists::<Assets<SpriteMaterial>>),
                    render.run_if(resource_exists::<Assets<SpriteMaterial>>),
                )
                    .chain()
                    .in_set(FlightSet)
                    .run_if(in_state(GameState::Game))
                    .run_if(crate::mm6::game::ui::combat_view),
            );
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Payload {
    Monster(Missile, i16),
    Object,
    Trap(openmm_data::assets::spells::trap::Bolt),
    Spell(impact::Shot),
    Weapon(strike::Blow),
}

#[derive(Message, Clone, Copy)]
pub(crate) struct Arrival {
    pub payload: Payload,
    pub target: Option<Entity>,
    pub point: Vec3,
}

#[derive(Component)]
pub(crate) struct Flight {
    velocity: Vec3,
    remaining: f32,
    payload: Payload,
}
impl Flight {
    pub(crate) fn combat(&self) -> bool {
        !matches!(self.payload, Payload::Object)
    }
}
#[derive(Component)]
struct Visual {
    id: i16,
    incoming: bool,
    age: f32,
}

pub(crate) fn flash(commands: &mut Commands, id: i16, position: Vec3, age: f32) {
    commands.spawn((
        InGame,
        Transform::from_translation(position),
        Visual {
            id,
            incoming: false,
            age,
        },
    ));
}

#[test]
fn blast_range_includes_party_extent_but_stops_at_cover() {
    use crate::mm6::game::map::indoor::OccluderFaceInfo;
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let eye = Vec3::Y * 64.;
    world
        .run_system_once(move |mut cover: CombatCover| {
            assert!(cover.blast_reaches_party(eye, eye + Vec3::X * 543., 512.));
            assert!(!cover.blast_reaches_party(eye, eye + Vec3::X * 544., 512.));
        })
        .unwrap();
    let floor = OccluderFaceInfo {
        normal: Vec3::Y,
        plane_dist: 0.,
        vertices: [(-200., -200.), (200., -200.), (200., 200.), (-200., 200.)]
            .map(|(x, z)| Vec3::new(x, 0., z))
            .to_vec(),
    };
    world.insert_resource(OccluderFaces::new(vec![floor]));
    world
        .run_system_once(move |mut cover: CombatCover| {
            assert!(!cover.blast_reaches_party(eye, -eye, 512.));
            assert!(cover.blast_reaches_party(eye, eye * 2., 512.));
        })
        .unwrap();
}

#[test]
fn outdoor_ridge_stops_targeting_and_blasts_at_the_projectile_surface() {
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::odm::ODM_SIZE;
    let mut terrain = TerrainHeightMap {
        heights: vec![0; ODM_SIZE * ODM_SIZE],
    };
    terrain.heights[64 * ODM_SIZE + 64] = 8; // Peak at 256 units, 128 at both endpoints.
    let eye = Vec3::new(-256., 192., 0.);
    let far = eye + Vec3::X * 512.;
    let distance = terrain.ray_hit(eye, Vec3::X, 512.).unwrap();
    assert!((distance - 128.).abs() < 0.1);
    let impact = eye + Vec3::X * distance;
    let mut world = World::new();
    world.insert_resource(terrain);
    world
        .run_system_once(move |mut cover: CombatCover| {
            assert!(cover.blocked(eye, far));
            assert!(!cover.blast_reaches_party(eye, far, 512.));
            assert!(cover.blast_reaches_party(eye, impact, 512.));
            assert!(!cover.blast_reaches_party(far, impact, 512.));
            assert!(cover.blast_reaches_party(eye + Vec3::Y * 100., far + Vec3::Y * 100., 512.));
        })
        .unwrap();
}

/// 42A7A0–42A85E shifts the object perpendicular to the shot yaw.
/// Keep velocity parallel to the original aim, even for an untargeted shot.
pub(super) fn party_offset(direction: Vec3, member: usize) -> Vec3 {
    let side = direction.cross(Vec3::Y).normalize_or_zero();
    side * [-24., -8., 8., 24.].get(member).copied().unwrap_or_default()
}

pub(crate) fn launch_party(
    commands: &mut Commands,
    data: &GameData,
    id: i16,
    from: Vec3,
    to: Vec3,
    payload: Payload,
    member: usize,
) {
    let offset = party_offset(to - from, member);
    launch(commands, data, id, from + offset, to + offset, payload);
}

#[test]
fn party_shots_keep_their_lane_independent_of_pitch() {
    for (i, x) in [-24., -8., 8., 24.].into_iter().enumerate() {
        assert_eq!(party_offset(Vec3::new(0., 20., -100.), i), Vec3::X * x);
        assert_eq!(party_offset(Vec3::X, i), Vec3::Z * x);
    }
    assert_eq!(party_offset(Vec3::Y, 3), Vec3::ZERO);
}

pub(crate) fn launch(commands: &mut Commands, data: &GameData, id: i16, from: Vec3, to: Vec3, payload: Payload) {
    let Some(obj) = data.projectiles.get(id) else { return };
    let delta = to - from;
    let distance = if obj.flags.contains(Flags::BOUNCE) {
        f32::INFINITY
    } else {
        delta.length().min(f32::from(obj.speed) * obj.seconds())
    };
    spawn_flight(
        commands,
        id,
        from,
        delta.normalize_or_zero() * f32::from(obj.speed),
        distance,
        payload,
    );
}

/// MM6 0x429A89–0x429B1C. Object flights bounce without targeting actors
/// or the party. Only the countdown deals damage.
pub(crate) fn raise_rocks(
    commands: &mut Commands,
    party: Vec3,
    terrain: Option<&TerrainHeightMap>,
    buildings: Option<&BuildingColliders>,
) {
    let mut rng = crate::mm6::game::player::party::creation::SplitMix64::seeded();
    for _ in 0..50 {
        let x = party.x + rng.index(4096) as f32 - 2048.;
        let z = party.z - rng.index(4096) as f32 + 2048.;
        let floor = terrain.map_or(party.y, |map| {
            crate::shared::collision::probe_ground_height(&map.heights, buildings, x, z)
        });
        let velocity = Vec3::Y * (500. + rng.index(500) as f32);
        spawn_flight(
            commands,
            4070,
            Vec3::new(x, floor + 16., z),
            velocity,
            f32::INFINITY,
            Payload::Object,
        );
    }
}

fn spawn_flight(
    commands: &mut Commands,
    id: i16,
    from: Vec3,
    velocity: Vec3,
    remaining: f32,
    payload: Payload,
) -> Entity {
    commands
        .spawn((
            InGame,
            Transform::from_translation(from),
            Flight {
                velocity,
                remaining,
                payload,
            },
            Visual {
                id,
                incoming: matches!(payload, Payload::Monster(..) | Payload::Trap(_)),
                age: 0.,
            },
        ))
        .id()
}

#[derive(Component)]
pub(crate) struct DropItem {
    pub item: openmm_data::save::inventory::rewards::LootItem,
    pub slot: Option<usize>,
    pub radius: f32,
}

impl DropItem {
    pub(crate) fn hit_distance(&self, origin: Vec3, dir: Vec3, at: Vec3, limit: f32) -> Option<f32> {
        let offset = at - origin;
        let t = dir.dot(offset);
        (t > 0. && t < limit && (offset - dir * t).length_squared() <= self.radius.powi(2)).then_some(t)
    }
}

// 0x42AB34 draws azimuth and elevation independently. The nonrandom
// branch always passes one quarter turn for elevation.
fn direction(random: bool, roll: &mut impl FnMut(usize) -> usize) -> Vec3 {
    if !random {
        return Vec3::Y;
    }
    let unit = std::f32::consts::TAU / 2048.;
    let (sy, cy) = (roll(2048) as f32 * unit).sin_cos();
    let (sp, cp) = ((256 + roll(512) / 2) as f32 * unit).sin_cos();
    Vec3::new(cy * cp, sp, -sy * cp)
}

pub(crate) fn summon(
    commands: &mut Commands,
    event: &openmm_data::evt::GameEvent,
    data: &GameData,
    mut roll: impl FnMut(usize) -> usize,
) {
    let openmm_data::evt::GameEvent::SummonObject {
        object_type,
        x,
        y,
        z,
        speed,
        count,
        random_angle,
    } = *event
    else {
        return;
    };
    let id = object_type as i16;
    let Some(obj) = data.projectiles.get(id) else {
        warn!("SummonObject: missing DOBJLIST entry {id}");
        return;
    };
    let start = crate::mm6::game::map::coords::mm6_position_to_bevy(x, y, z).into();
    let item = if obj.flags.contains(Flags::NO_PICKUP) {
        None
    } else {
        data.items_table
            .as_ref()
            .and_then(|items| items.items.iter().find(|i| i.sprite_index == id as u16 && i.id != 0))
            .map(|i| i.id)
    };
    for _ in 0..count {
        let heading = direction(random_angle != 0, &mut roll);
        let mut entity = commands.spawn((
            InGame,
            Transform::from_translation(start),
            Visual {
                id,
                incoming: false,
                age: 0.,
            },
            Flight {
                velocity: heading * speed as f32,
                remaining: f32::INFINITY,
                payload: Payload::Object,
            },
        ));
        if let Some(item) = item {
            entity.insert(DropItem {
                slot: None,
                item: openmm_data::save::inventory::rewards::LootItem::Fixed(item),
                radius: f32::from(obj.radius),
            });
        }
    }
}

fn contact(start: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let delta = center - start;
    let along = dir.dot(delta);
    let half_sq = radius * radius - (delta - dir * along).length_squared();
    if half_sq < 0. {
        return None;
    }
    let half = half_sq.sqrt();
    (along + half >= 0.).then_some((along - half).max(0.))
}

// MM6 0x460030 and 0x45EE00 test horizontal approach and the target's
// standing height. The missile center sits one radius above its base (0x46262A).
fn trap_contact(start: Vec3, dir: Vec3, length: f32, radius: f32, feet: Vec3, width: f32, height: f32) -> Option<f32> {
    // Reject bodies outside the swept bounds before projecting a steep shot.
    let end = start + length * dir;
    let extent = Vec2::splat(width + radius);
    if feet.xz().cmplt(start.min(end).xz() - extent).any() || feet.xz().cmpgt(start.max(end).xz() + extent).any() {
        return None;
    }
    let offset = feet.xz() - start.xz();
    let along = offset.dot(dir.xz());
    let sideways = offset.perp_dot(dir.xz());
    let chord_sq = (width + radius).powi(2) - sideways.powi(2);
    let center_y = start.y + radius + 1. + along * dir.y;
    if along <= 0. || chord_sq < 0. || !(feet.y..=feet.y + height).contains(&center_y) {
        return None;
    }
    Some((along - chord_sq.sqrt()).max(0.))
}

#[test]
fn steep_trap_shots_cannot_hit_distant_bodies() {
    let dir = Vec3::new(0.01, 1., 0.).normalize();
    assert_eq!(trap_contact(Vec3::ZERO, dir, 32., 8., Vec3::X * 1000., 74., 192.), None);
}

type MovingShots<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Transform,
        &'static mut Visual,
        Option<&'static mut Flight>,
        Has<DropItem>,
        Option<&'static mut outdoor::ArcFlight>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct FlightScene<'w, 's> {
    settings: Res<'w, PlayerSettings>,
    save: Option<Res<'w, crate::mm6::game::save::ActiveSave>>,
    actors: Query<
        'w,
        's,
        (
            Entity,
            &'static mut Actor,
            &'static GlobalTransform,
            Option<&'static damage::CombatProfile>,
        ),
    >,
    player: Query<'w, 's, &'static Transform, (With<Player>, Without<Visual>)>,
    walls: Option<ResMut<'w, OccluderFaces>>,
    terrain: Option<Res<'w, TerrainHeightMap>>,
    buildings: Option<Res<'w, BuildingColliders>>,
    trails: Option<ResMut<'w, trail::Trails>>,
    impacts: Option<MessageWriter<'w, PlayOnceSoundEvent>>,
    scorches: Option<MessageWriter<'w, Scorch>>,
}

// 46293D / 462FE7 halve vertical speed on floors. 462C90 and
// 463009 apply the same fixed-point attenuation after contact.
fn rebound(mut velocity: Vec3, normal: Vec3) -> Vec3 {
    if normal.y > 0.999 {
        let vertical = (-velocity.y * 0.5).floor();
        velocity.y = if vertical >= 10. { vertical } else { 0. };
    } else {
        velocity = velocity.reflect(normal);
    }
    velocity * (0xe484 as f32 / 65536.)
}

fn advance(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut shots: MovingShots,
    scene: FlightScene,
    mut arrived: MessageWriter<Arrival>,
    mut sounds: Option<MessageWriter<PlayUiSoundEvent>>,
) {
    let FlightScene {
        settings,
        save,
        mut actors,
        player,
        mut walls,
        terrain,
        buildings,
        mut trails,
        mut impacts,
        mut scorches,
    } = scene;
    let table = &assets.data().projectiles;
    for (entity, mut tf, mut visual, flight, drop_item, mut arc) in &mut shots {
        let Some(obj) = table.get(visual.id) else {
            commands.entity(entity).despawn();
            continue;
        };
        let previous_age = visual.age;
        visual.age += time.delta_secs();
        let Some(mut f) = flight else {
            if !drop_item && visual.age >= obj.seconds() {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let start = tf.translation;
        let dt = time.delta_secs();
        let scripted = matches!(f.payload, Payload::Object);
        let bouncing = obj.flags.contains(Flags::BOUNCE);
        let ballistic = bouncing || visual.id == 3092;
        if ballistic && visual.age >= obj.seconds() {
            commands.entity(entity).despawn();
            continue;
        }
        // 4625B2 and 462EA4 subtract five velocity units per 128 Hz tick.
        let gravity = if ballistic || arc.is_some() {
            5. * 128.
        } else if scripted && !obj.flags.contains(Flags::NO_GRAVITY) {
            settings.gravity
        } else {
            0.
        };
        let acceleration = Vec3::NEG_Y * gravity;
        let delta = (f.velocity + acceleration * (0.5 * dt)) * dt;
        f.velocity += acceleration * dt;
        let heading = delta.normalize_or_zero();
        let step = delta.length().min(f.remaining);
        if (arc.is_some() || (scripted && obj.flags.contains(Flags::TEMPORARY))) && visual.age >= obj.seconds() {
            f.remaining = 0.;
        }
        let (mut length, mut normal) = if let Some(walls) = &mut walls
            && step > 0.
        {
            walls.surface_hit(start, heading, step)
        } else {
            (step, None)
        };
        if let Some(terrain) = &terrain {
            if let Some(buildings) = &buildings {
                let (t, wall) = buildings.wall_contact(start, heading, length);
                length = t;
                normal = wall.or(normal);
            }
            if let Some(distance) = terrain.ray_hit(start, heading, length) {
                length = distance;
                normal = Some(Vec3::Y);
            }
        }
        let mut target = None;
        let mut party_hit = false;
        let radius = f32::from(obj.radius);
        // Raw EVT objects have no caster or target.
        if matches!(f.payload, Payload::Trap(bolt) if bolt.monster.is_none()) {
            // 0x462818 checks the party first. Only monster-owned shots skip
            // actors. A map bolt stops on an actor without dealing party damage.
            let party_radius = save.as_ref().map_or(0, |s| s.party.projectile_radius());
            let party_radius = if party_radius > 0 {
                party_radius as f32
            } else {
                settings.collision_radius
            };
            if let Ok(p) = player.single()
                && let Some(t) = trap_contact(
                    start,
                    heading,
                    length,
                    radius,
                    p.translation - Vec3::Y * settings.eye_height,
                    party_radius,
                    crate::mm6::game::player::STANDING_HEIGHT,
                )
                && t <= length
            {
                party_hit = true;
                length = t;
            }
            for (id, actor, at, _) in &actors {
                let half = actor.sprite_half_height;
                if actor.hp > 0
                    && let Some(t) = trap_contact(
                        start,
                        heading,
                        length,
                        radius,
                        at.translation() - Vec3::Y * half,
                        actor.reach_radius(),
                        2. * half,
                    )
                    && t < length
                {
                    party_hit = false;
                    length = t;
                    target = Some(id);
                }
            }
        } else if visual.incoming {
            if let Ok(p) = player.single()
                && let Some(t) = contact(start, heading, p.translation, settings.collision_radius + radius)
                && t <= length
            {
                party_hit = true;
                length = t;
            }
        } else if !scripted {
            for (id, actor, at, _) in &actors {
                if arc.as_ref().is_some_and(|flight| flight.ignores(id)) {
                    continue;
                }
                if actor.hp <= 0 || (!actor.hostile && !matches!(f.payload, Payload::Weapon(_) | Payload::Spell(_))) {
                    continue;
                }
                if let Some(t) = contact(start, heading, at.translation(), actor.collision_radius + radius)
                    && t <= length
                {
                    length = t;
                    target = Some(id);
                }
            }
        }
        tf.translation += length * heading;
        if let Some(trails) = trails.as_mut() {
            trails.emit(&mut commands, obj, start, tf.translation, previous_age, visual.age);
        }
        if let (Some(flight), Some(id)) = (arc.as_mut(), target)
            && let Ok((_, mut actor, at, profile)) = actors.get_mut(id)
        {
            flight.deflect(id, tf.translation - at.translation(), &mut f.velocity);
            actor.take_party_hit(id, damage::PartyHit::Deflection, profile, &mut commands);
            continue;
        }
        f.remaining -= length;
        if !party_hit && target.is_none() && f.remaining > 0. {
            if let Some(normal) = normal {
                if bouncing {
                    let normal = if normal.dot(heading) > 0. { -normal } else { normal };
                    f.velocity = rebound(f.velocity, normal);
                    tf.translation += normal * 0.1;
                    continue;
                }
            } else {
                continue;
            }
        }
        if drop_item {
            tf.translation.y += f32::from(obj.height) * 0.5;
            commands.entity(entity).remove::<Flight>();
            continue;
        }
        if let Some(shard) = table.shard(visual.id) {
            // 45CAF6–45CB1E starts half a turn behind the launch yaw,
            // then advances one eighth turn before each of seven launches.
            let forward = heading.with_y(0.).try_normalize().unwrap_or(Vec3::NEG_Z);
            let origin = tf.translation - heading * 0.1;
            for step in -3..=3 {
                let yaw = step as f32 * std::f32::consts::FRAC_PI_4;
                let velocity = Quat::from_rotation_y(yaw) * forward * 1000.;
                spawn_flight(&mut commands, shard.id, origin, velocity, f32::INFINITY, f.payload);
            }
            if let Some(sound_id) = assets.data().casting.ice_blast_sound()
                && let Some(output) = impacts.as_mut()
            {
                output.write(PlayOnceSoundEvent {
                    source: SoundSource::Projectile(entity),
                    sound_id,
                    position: tf.translation,
                });
            }
            commands.entity(entity).despawn();
            continue;
        }
        if obj.flags.contains(Flags::TRAIL_FIRE)
            && !party_hit
            && target.is_none()
            && let Some(normal) = normal
            && let Some(writer) = scorches.as_mut()
        {
            writer.write(Scorch {
                at: tf.translation,
                normal: if normal.dot(heading) > 0. { -normal } else { normal },
            });
        }
        let spell = match f.payload {
            Payload::Spell(shot) => Some(shot.id),
            Payload::Trap(bolt) => Some(bolt.id),
            _ => None,
        };
        if let Some(spell) = spell
            && let Some(sound_id) = assets.data().casting.impact_sound(spell, party_hit || target.is_some())
            && let Some(writer) = impacts.as_mut()
        {
            writer.write(PlayOnceSoundEvent {
                source: SoundSource::Projectile(entity),
                sound_id,
                position: tf.translation,
            });
        }
        // 0x4321DA belongs to the party damage path only.
        if party_hit
            && !matches!(f.payload, Payload::Monster(..))
            && let Some(sound_id) = obj.impact_sound()
            && let Some(output) = sounds.as_mut()
        {
            output.write(PlayUiSoundEvent { sound_id });
        }
        if !scripted && (party_hit || !visual.incoming || matches!(f.payload,Payload::Trap(b) if b.radius().is_some()))
        {
            arrived.write(Arrival {
                payload: f.payload,
                target,
                // Keep the explosion on the incoming side for visibility rays.
                point: if normal.is_some() && target.is_none() && !party_hit {
                    tf.translation - heading * 0.1
                } else {
                    tf.translation
                },
            });
        }
        if let Some(id) = table.impact(visual.id) {
            visual.id = id;
            visual.age = 0.;
            commands.entity(entity).remove::<Flight>();
        } else {
            commands.entity(entity).despawn();
        }
    }
}

fn glow([r, g, b]: [u8; 3]) -> image::RgbaImage {
    image::RgbaImage::from_fn(32, 32, |x, y| {
        let d = Vec2::new(x as f32 - 15.5, y as f32 - 15.5).length() / 16.;
        image::Rgba([r, g, b, (255. * (1. - d).max(0.)) as u8])
    })
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct VisualAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<SpriteMaterial>>,
}

pub(super) struct Frame {
    mesh: Handle<Mesh>,
    material: Handle<SpriteMaterial>,
    pub(super) ticks: usize,
}

impl Frame {
    pub(super) fn show(&self, commands: &mut Commands, entity: Entity, previous: Option<&Mesh3d>) {
        if previous.is_none_or(|m| m.0 != self.mesh) {
            commands.entity(entity).insert((
                Mesh3d(self.mesh.clone()),
                MeshMaterial3d(self.material.clone()),
                bevy::light::NotShadowCaster,
                bevy::light::NotShadowReceiver,
            ));
        }
    }
}

impl VisualAssets<'_> {
    pub(super) fn frame(
        &mut self,
        assets: &GameAssets,
        f: &openmm_data::assets::dsft::DSFTFrame,
        incoming: bool,
    ) -> Option<Frame> {
        let name = f.projectile_sprite(incoming)?;
        let rgba = assets
            .lod()
            .sprite_with_palette(&name, f.palette_id as u16)?
            .into_rgba8();
        let scale = f.projectile_scale();
        let mesh = self.meshes.add(Rectangle::new(
            rgba.width() as f32 * scale,
            rgba.height() as f32 * scale,
        ));
        let tex = self.images.add(rgba8_to_bevy_image(rgba));
        let material = self.materials.add(unlit_billboard_material(tex, f.is_luminous()));
        Some(Frame {
            mesh,
            material,
            ticks: f.time.max(1) as usize,
        })
    }
}

type Art = HashMap<(i16, bool), Vec<Frame>>;
fn render(
    mut commands: Commands,
    visuals: Query<(Entity, &Visual, Option<&Mesh3d>)>,
    assets: Res<GameAssets>,
    mut cache: Local<Art>,
    mut art: VisualAssets,
) {
    let data = assets.data();
    for (entity, v, previous) in &visuals {
        let Some(obj) = data.projectiles.get(v.id) else {
            continue;
        };
        let frames = cache.entry((v.id, v.incoming)).or_insert_with(|| {
            // Flare has no DSFT art. Its particle color and radius are in DOBJLIST.
            if obj.sft_index == 0
                && obj
                    .flags
                    .contains(openmm_data::assets::dobjlist::ObjectDescFlags::TRAIL_PARTICLES)
            {
                let pixels = glow([obj.particle_r, obj.particle_g, obj.particle_b]);
                let mut mat = unlit_billboard_material(art.images.add(rgba8_to_bevy_image(pixels)), true);
                mat.base.alpha_mode = AlphaMode::Add;
                let size = 2. * f32::from(obj.radius);
                return vec![Frame {
                    mesh: art.meshes.add(Rectangle::new(size, size)),
                    material: art.materials.add(mat),
                    ticks: 1,
                }];
            }
            obj.frames(&data.dsft)
                .iter()
                .filter_map(|f| art.frame(&assets, f, v.incoming))
                .collect()
        });
        let mut tick = (v.age * 32.) as usize % frames.iter().map(|f| f.ticks).sum::<usize>().max(1);
        for f in frames.iter() {
            if tick < f.ticks {
                if previous.is_none() {
                    commands.entity(entity).insert(Billboard);
                }
                f.show(&mut commands, entity, previous);
                break;
            }
            tick -= f.ticks;
        }
    }
}

#[test]
#[ignore = "uses the installed MM6 object, monster and sprite tables"]
fn a_dodge_avoids_damage_and_flights_become_animated_impacts() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let data = assets.data();
    let fire = data.monsters.get("ElemFire", 1).unwrap().combat().missile(99).unwrap();
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    app.insert_resource(time)
        .init_resource::<PlayerSettings>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<SpriteMaterial>>()
        .add_message::<Arrival>()
        .add_systems(Update, (advance, render).chain());
    let world = app.world_mut();
    world.spawn((Player, Transform::default()));
    for y in [0., 1000.] {
        let aim = Vec3::Y * y;
        launch(
            &mut world.commands(),
            data,
            fire.id,
            aim + Vec3::X * 900.,
            aim,
            Payload::Monster(fire, 1),
        );
    }
    world.flush();
    world.insert_resource(assets);
    app.update();
    let world = app.world_mut();
    let mut shots = world.query::<(&Visual, &Transform, &Mesh3d)>();
    assert_eq!(shots.iter(world).count(), 2);
    let mesh = shots.iter(world).next().unwrap().2.0.clone();
    assert_eq!(shots.iter(world).next().unwrap().1.translation.x, 600.);
    assert!(world.resource::<Messages<Arrival>>().is_empty());
    app.update();
    assert_ne!(shots.iter(app.world()).next().unwrap().2.0, mesh);
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<Messages<Arrival>>().len(), 1);
    assert_eq!(shots.iter(world).filter(|(v, _, _)| v.id == 521).count(), 2);
    for _ in 0..20 {
        app.update();
    }
    assert_eq!(shots.iter(app.world()).count(), 0);
}

#[test]
#[ignore = "uses the installed spell, save and projectile data"]
fn dungeon_fireball_waits_for_contact_and_uses_no_party_resources() {
    use crate::mm6::game::{
        events::reactions::Reaction,
        player::party::Party,
        save::{ActiveSave, slots::new_game_template},
        state::GameTime,
    };
    use openmm_data::evt::GameEvent;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    // A template can include worn resistance bonuses. Use unprotected
    // targets so this checks the full 3d6 hit, independent of saving rolls.
    save.party = openmm_data::save::party::SaveParty::parse(&[0; openmm_data::save::party::PARTY_BIN_SIZE]);
    let mut party = Party::default();
    for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
        m.hp = 50;
        m.conditions = 0;
        c.hp = 50;
        c.sp = 15;
        c.recovery_delay = 8;
        c.birth_year = 1140;
        c.base_stats.fill(13);
    }
    let before = save.party.characters.each_ref().map(|c| (c.sp, c.recovery_delay));
    let eye = Vec3::new(-52., 128., 0.);
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(100));
    app.insert_resource(time)
        .init_resource::<GameTime>()
        .init_resource::<PlayerSettings>()
        .add_message::<Arrival>()
        .add_message::<Reaction>()
        .add_message::<PlayOnceSoundEvent>()
        .init_resource::<trail::Trails>()
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<SpriteMaterial>>()
        .add_systems(Update, (advance, super::trap::landed, trail::render).chain());
    let world = app.world_mut();
    world.spawn((Player, Transform::from_translation(eye)));
    // D03.EVT uses an all-zero destination.
    let event = GameEvent::CastSpell {
        spell_id: 6,
        skill_mastery: 0,
        skill_level: 3,
        from_x: -52,
        from_y: 1162,
        from_z: 128,
        to_x: 0,
        to_y: 0,
        to_z: 0,
    };
    assert!(
        super::trap::fire(
            &mut world.commands(),
            &event,
            assets.data(),
            eye,
            &mut party,
            &mut save,
            0
        )
        .is_some()
    );
    world.flush();
    world.insert_resource(save);
    world.insert_resource(party);
    world.insert_resource(assets);
    app.update();
    assert!(app.world().resource::<Party>().members.iter().all(|m| m.hp == 50));
    app.update();
    app.update();
    let mut cues = app.world_mut().resource_mut::<Messages<PlayOnceSoundEvent>>();
    let impacts: Vec<_> = cues.drain().collect();
    assert_eq!(impacts.len(), 1);
    assert_eq!(impacts[0].sound_id, 10051);
    assert!(impacts[0].position.distance(eye) < 100.);
    let characters = &app.world().resource::<ActiveSave>().party.characters;
    assert!(characters.iter().all(|c| (32..=47).contains(&c.hp)));
    assert_eq!(characters.each_ref().map(|c| (c.sp, c.recovery_delay)), before);
    assert_eq!(app.world().resource::<Messages<Reaction>>().len(), 4);
    let mut sparks = app.world_mut().query_filtered::<&Mesh3d, With<Billboard>>();
    assert_eq!(sparks.iter(app.world()).count(), 9);
    for _ in 0..26 {
        app.update();
    }
    assert_eq!(sparks.iter(app.world()).count(), 0);
}

#[test]
#[ignore = "uses the installed MM6 maps, object and item tables"]
fn campaign_object_bursts_use_evt_speeds_and_drop_cd2_items() {
    use openmm_data::evt::GameEvent;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut world = World::new();
    let mut total = 0;
    let mut missing = Vec::new();
    for file in assets.assets().files_in("games").unwrap() {
        let name = file.to_lowercase();
        let Some((stem, "odm" | "blv")) = name.rsplit_once('.') else {
            continue;
        };
        let evt = openmm_data::EvtFile::parse(assets.assets(), stem).unwrap();
        for step in evt.events.values().flatten() {
            if let GameEvent::SummonObject { object_type, .. } = step.event {
                total += 1;
                if assets.data().projectiles.get(object_type as i16).is_none() {
                    missing.push((stem.to_owned(), object_type));
                }
                summon(&mut world.commands(), &step.event, assets.data(), |_| 0);
            }
        }
    }
    world.flush();
    assert_eq!(total, 45);
    assert_eq!(missing, [("znwc".to_string(), 36)]);
    assert_eq!(world.query::<&Flight>().iter(&world).count(), 160);
    let mut drops = world.query::<(&DropItem, &Transform, &Flight)>();
    assert_eq!(drops.iter(&world).count(), 2);
    for (item, tf, f) in drops.iter(&world) {
        assert_eq!(item.item.id(), 1);
        assert_eq!(tf.translation.y, 320.);
        assert_eq!(tf.translation.z, -14144.);
        assert!(matches!(f.payload, Payload::Object) && f.velocity == Vec3::Y * 10.);
    }
    use bevy::ecs::system::RunSystemOnce;
    world.insert_resource(assets);
    world.init_resource::<Assets<Image>>();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<SpriteMaterial>>();
    world.run_system_once(render).unwrap();
    let mut missing = world
        .query_filtered::<&Visual, Without<Mesh3d>>()
        .iter(&world)
        .map(|v| v.id)
        .collect::<Vec<_>>();
    missing.sort_unstable();
    missing.dedup();
    assert!(missing.is_empty(), "{missing:?}");
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    world.insert_resource(time);
    world.init_resource::<PlayerSettings>();
    world.init_resource::<Messages<Arrival>>();
    let straight = world
        .query::<(Entity, &Visual, &Transform, &Flight)>()
        .iter(&world)
        .find(|(_, v, _, f)| v.id == 1050 && matches!(f.payload, Payload::Object) && f.velocity == Vec3::Y * 1000.)
        .map(|(id, _, tf, _)| (id, tf.translation))
        .unwrap();
    world.run_system_once(advance).unwrap();
    assert_eq!(
        world.get::<Transform>(straight.0).unwrap().translation,
        straight.1 + Vec3::Y * 50.
    );
    assert!(world.resource::<Messages<Arrival>>().is_empty());
    let dir = direction(true, &mut |_| 0);
    assert!((dir - Vec3::new(1., 1., 0.).normalize()).length() < 0.0001);
}

#[test]
#[ignore = "uses the installed bow, projectile and peasant combat profile"]
fn untargeted_arrow_can_provoke_a_passing_civilian() {
    use super::{
        MonsterAiMode,
        damage::CombatProfile,
        encounter_tests::{add, setup},
    };
    use crate::mm6::game::{player::party::turns::Command, save::ActiveSave, state::WorldState};
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut w = setup();
    w.init_resource::<WorldState>();
    w.init_resource::<Messages<Arrival>>();
    let game = w.resource::<GameAssets>();
    let mut archer = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    archer.base_stats.fill(13);
    archer.skills.fill(1);
    assert!(archer.receive_item(game.assets(), 42));
    archer
        .equip(
            archer.pack_item(0).unwrap(),
            game.data().items_table.as_ref().unwrap(),
            None,
        )
        .unwrap();
    w.resource_mut::<ActiveSave>().party.characters[0] = archer;
    w.write_message(Command::Attack(None));
    w.run_schedule(Update);
    assert_eq!(w.query::<&Flight>().iter(&w).count(), 1);
    assert!(w.resource::<ActiveSave>().party.characters[0].recovery_delay > 0);
    // Walk into the shot after launch. Omit the armor roll to make contact deterministic.
    let id = add(&mut w, "PeasantF1", 0.);
    let pos = Vec3::new(0., -w.resource::<PlayerSettings>().eye_height * 0.2, -500.);
    let mut entity = w.entity_mut(id);
    let profile = entity.take::<CombatProfile>().unwrap();
    entity.insert((GlobalTransform::from_translation(pos), Transform::from_translation(pos)));
    let mut actor = entity.get_mut::<Actor>().unwrap();
    actor.hostile = false;
    actor.aggro_range = 0.;
    actor.hp = 100;
    actor.max_hp = 100;
    for _ in 0..32 {
        w.run_system_once(advance).unwrap();
        if !w.resource::<Messages<Arrival>>().is_empty() {
            break;
        }
    }
    w.run_system_once(strike::landed).unwrap();
    let actor = w.get::<Actor>(id).unwrap();
    assert!(actor.hostile && actor.hp < 100);
    let sounds: Vec<_> = w
        .resource_mut::<Messages<PlayUiSoundEvent>>()
        .drain()
        .map(|e| e.sound_id)
        .collect();
    assert_eq!(sounds, [71]);
    assert_eq!(w.resource::<WorldState>().game_vars.reputation, -50);
    w.run_system_once(move |mut commands: Commands, mut actors: Query<&mut Actor>| {
        actors
            .get_mut(id)
            .unwrap()
            .take_party_hit(id, damage::PartyHit::Direct(1), None, &mut commands);
    })
    .unwrap();
    assert_eq!(w.resource::<WorldState>().game_vars.reputation, -50);
    w.entity_mut(id).insert(profile);
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(id), Some(&MonsterAiMode::Aggro));
    for _ in 0..96 {
        w.run_schedule(FixedUpdate);
        if w.get::<Actor>(id).unwrap().winding.is_some() {
            break;
        }
    }
    assert!(w.get::<Transform>(id).unwrap().translation.distance(Vec3::ZERO) < 350.);
    assert!(w.get::<Actor>(id).unwrap().winding.is_some());
}

#[test]
#[ignore = "installed MM6 Sparks descriptor and spell tables"]
fn sparks_rebound_without_impact_then_expire() {
    use crate::mm6::game::map::indoor::OccluderFaceInfo;
    use openmm_data::assets::spells::trap::EventSpell;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let data = assets.data();
    let Some((_, EventSpell::Bolt(bolt))) = data.casting.event_spell(15, 0, 3) else {
        panic!()
    };
    let id = data.projectiles.spell(bolt.id).unwrap();
    assert_eq!(id, 2030);
    let obj = data.projectiles.get(id).unwrap();
    assert!(obj.flags.contains(Flags::BOUNCE));
    assert_eq!((obj.speed, obj.seconds()), (1000, 6.));
    assert_eq!(rebound(-Vec3::Y * 19., Vec3::Y), Vec3::ZERO);
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    let mut app = App::new();
    app.insert_resource(time)
        .init_resource::<PlayerSettings>()
        .add_message::<Arrival>()
        .add_systems(Update, advance);
    let floor = OccluderFaceInfo {
        normal: Vec3::Y,
        plane_dist: 0.,
        vertices: [(-200., -200.), (200., -200.), (200., 200.), (-200., 200.)]
            .map(|(x, z)| Vec3::new(x, 0., z))
            .to_vec(),
    };
    app.insert_resource(OccluderFaces::new(vec![floor]));
    let w = app.world_mut();
    launch(
        &mut w.commands(),
        data,
        id,
        Vec3::Y * 25.,
        Vec3::ZERO,
        Payload::Trap(bolt),
    );
    w.flush();
    app.insert_resource(assets);
    app.update();
    let w = app.world_mut();
    let (tf, flight) = w.query::<(&Transform, &Flight)>().single(w).unwrap();
    assert!(tf.translation.y > 0. && tf.translation.y < 1.);
    assert!(flight.velocity.y > 440. && flight.velocity.y < 470.);
    assert!(w.resource::<Messages<Arrival>>().is_empty());
    app.world_mut().remove_resource::<OccluderFaces>();
    app.insert_resource(TerrainHeightMap {
        heights: vec![0; 128 * 128],
    });
    let mut descended = false;
    let mut bounced = false;
    for _ in 0..110 {
        app.update();
        let w = app.world_mut();
        let (tf, flight) = w.query::<(&Transform, &Flight)>().single(w).unwrap();
        assert!(tf.translation.y >= 0.);
        descended |= flight.velocity.y < 0.;
        bounced |= descended && flight.velocity.y > 0.;
        assert!(w.resource::<Messages<Arrival>>().is_empty());
    }
    assert!(bounced);
    for _ in 0..11 {
        app.update();
    }
    let w = app.world_mut();
    assert_eq!(w.query::<&Flight>().iter(w).count(), 0);
    assert!(w.resource::<Messages<Arrival>>().is_empty());
}

#[test]
#[ignore = "installed MM6 Ice Blast and shard descriptors"]
fn ice_blast_splits_on_contact_and_only_shards_deal_damage() {
    use openmm_data::assets::spells::trap::EventSpell;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let data = assets.data();
    let Some((_, EventSpell::Bolt(bolt))) = data.casting.event_spell(32, 0, 3) else {
        panic!()
    };
    let id = data.projectiles.spell(bolt.id).unwrap();
    assert_eq!(id, 3090);
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(50));
    let mut app = App::new();
    app.insert_resource(time)
        .init_resource::<PlayerSettings>()
        .add_message::<Arrival>()
        .add_message::<PlayOnceSoundEvent>()
        .add_systems(Update, advance);
    let w = app.world_mut();
    w.spawn((Player, Transform::default()));
    launch(
        &mut w.commands(),
        data,
        id,
        -Vec3::X * 350.,
        Vec3::ZERO,
        Payload::Trap(bolt),
    );
    w.flush();
    app.insert_resource(assets);
    app.update();
    let w = app.world_mut();
    assert_eq!(w.query::<&Flight>().iter(w).count(), 1);
    app.update();
    let w = app.world_mut();
    assert!(w.resource::<Messages<Arrival>>().is_empty());
    assert_eq!(w.resource::<Messages<PlayOnceSoundEvent>>().len(), 1);
    assert!(matches!(
        w.resource_mut::<Messages<PlayOnceSoundEvent>>()
            .drain()
            .next()
            .unwrap()
            .source,
        SoundSource::Projectile(_)
    ));
    let mut velocities = Vec::new();
    for (flight, visual) in w.query::<(&Flight, &Visual)>().iter(w) {
        assert_eq!(visual.id, 3092);
        assert!((flight.velocity.length() - 1000.).abs() < 0.01);
        assert_eq!(flight.velocity.y, 0.);
        velocities.push(flight.velocity);
    }
    assert_eq!(velocities.len(), 7);
    assert_eq!(velocities.iter().filter(|v| v.x < -1.).count(), 2);
    app.update();
    assert!(!app.world().resource::<Messages<Arrival>>().is_empty());
}

#[test]
#[ignore = "uses installed MM6 archer attacks and missile speeds"]
fn turn_archer_circles_and_advances_initiative_during_flight() {
    use super::encounter_tests::{add, enter_turns, setup};
    use crate::mm6::{game::save::ActiveSave, screens::runtime::ScreenLayers};
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    w.init_resource::<Messages<Arrival>>();
    let archer = add(&mut w, "Archer", 800.);
    enter_turns(&mut w, 2);
    let pos = w.get::<Transform>(archer).unwrap().translation;
    assert!(pos.z.abs() > 1., "near archers circle the party");
    w.get_mut::<Actor>(archer).unwrap().attack_timer = 0.;
    let delay = |w: &World| w.resource::<ActiveSave>().party.characters[0].recovery_delay;
    w.run_schedule(FixedUpdate);
    let remaining = w.get::<Actor>(archer).unwrap().attack_anim_remaining;
    assert!(remaining > 0.);
    let mut layers = w.resource_mut::<ScreenLayers>();
    let book = crate::mm6::screens::load_screen("spellbook").unwrap();
    layers.order.push(book.id.clone());
    layers.screens.insert(book.id.clone(), book);
    for _ in 0..10 {
        w.run_schedule(FixedUpdate);
    }
    assert_eq!(w.get::<Actor>(archer).unwrap().attack_anim_remaining, remaining);
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.order.pop();
    layers.screens.remove("spellbook");
    for _ in 0..100 {
        w.run_schedule(FixedUpdate);
        if w.query::<&Flight>().iter(&w).next().is_some() {
            break;
        }
    }
    assert_eq!(w.query::<&Flight>().iter(&w).count(), 1);
    for _ in 0..100 {
        w.run_schedule(FixedUpdate);
        assert_eq!(delay(&w), 0);
        w.run_system_once(advance).unwrap();
        if w.query::<&Flight>().iter(&w).next().is_none() {
            break;
        }
    }
    assert_eq!(w.resource::<Messages<Arrival>>().len(), 1);
    w.run_system_once(damage::landed).unwrap();
    w.run_schedule(FixedUpdate);
    assert_eq!(delay(&w), 0);
}

#[test]
#[ignore = "installed bow and projectile tables"]
fn master_bow_fires_two_arrows_for_one_recovery() {
    use crate::mm6::game::{player::party::turns::Command, save::ActiveSave, state::WorldState};
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut w = super::encounter_tests::setup();
    w.init_resource::<WorldState>();
    w.init_resource::<Messages<Arrival>>();
    let assets = w.resource::<GameAssets>();
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.skills[5] = 0x88;
    assert!(c.receive_item(assets.assets(), 42));
    c.equip(
        c.pack_item(0).unwrap(),
        assets.data().items_table.as_ref().unwrap(),
        None,
    )
    .unwrap();
    w.resource_mut::<ActiveSave>().party.characters[0] = c;
    w.write_message(Command::Attack(None));
    w.run_schedule(Update);
    assert_eq!(w.query::<&Flight>().iter(&w).count(), 2);
    assert_eq!(w.resource::<ActiveSave>().party.characters[0].recovery_delay, 196);
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(195. / 128.));
    use crate::mm6::game::events::reactions::{Kind, Reaction};
    let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
    assert!(matches!(
        events.as_slice(),
        [Reaction {
            member: 0,
            kind: Kind::Animation(50)
        }]
    ));
    w.write_message(Command::Attack(None));
    w.run_schedule(Update);
    assert_eq!(w.resource::<ActiveSave>().party.characters[0].recovery_delay, 1);
    // Recovery may rotate the active portrait. The original shooter cannot fire again.
    assert!(
        !w.resource_mut::<Messages<Reaction>>()
            .drain()
            .any(|e| e.member == 0 && matches!(e.kind, Kind::Animation(50)))
    );
}

#[test]
#[ignore = "installed bow and projectile tables"]
fn curing_weakness_in_flight_restores_the_full_arrow_roll() {
    use super::encounter_tests::{add, setup};
    use crate::mm6::game::{
        player::party::{Party, turns::Command},
        save::ActiveSave,
        state::WorldState,
    };
    use bevy::ecs::system::RunSystemOnce;

    let mut w = setup();
    w.init_resource::<WorldState>();
    w.init_resource::<Messages<Arrival>>();
    let weak = 1 << 1;
    let mut archer = strike::equipped(w.resource(), 42, 0);
    archer.sync_conditions(weak, 1);
    w.resource_mut::<ActiveSave>().party.characters[0] = archer;
    w.resource_mut::<Party>().members[0].conditions = weak;
    w.write_message(Command::Attack(None));
    w.run_schedule(Update);
    assert_eq!(w.query::<&Flight>().iter(&w).count(), 1);
    assert!(w.resource::<Messages<Arrival>>().is_empty());
    w.resource_scope(|w, mut party: Mut<Party>| {
        let mask = &mut party.members[0].conditions;
        let mut save = w.resource_mut::<ActiveSave>();
        let c = &mut save.party.characters[0];
        c.cure_at_tick(mask, weak, 257, 1);
        assert_eq!((*mask, c.condition_mask()), (0, 0));
    });

    // Remove the armor roll and replay the very same shot with Weakness
    // still active. Two independent bow rolls would obscure the difference.
    let id = add(&mut w, "Goblin", 0.);
    let pos = Vec3::new(0., -w.resource::<PlayerSettings>().eye_height * 0.2, -500.);
    w.entity_mut(id)
        .remove::<damage::CombatProfile>()
        .insert((GlobalTransform::from_translation(pos), Transform::from_translation(pos)));
    for _ in 0..32 {
        w.run_system_once(advance).unwrap();
        if !w.resource::<Messages<Arrival>>().is_empty() {
            break;
        }
    }
    let shots: Vec<_> = w.resource_mut::<Messages<Arrival>>().drain().collect();
    assert_eq!(shots.len(), 1);
    assert_eq!(shots[0].target, Some(id));
    let cured = w.resource::<Party>().members[0].conditions;
    let [full, reduced] = [cured, weak].map(|mask| {
        w.resource_mut::<Party>().members[0].conditions = mask;
        w.resource_mut::<ActiveSave>().party.characters[0].sync_conditions(mask, 1);
        w.get_mut::<Actor>(id).unwrap().hp = 100;
        w.write_message(shots[0]);
        w.run_system_once(strike::landed).unwrap();
        w.resource_mut::<Messages<Arrival>>().clear();
        100 - w.get::<Actor>(id).unwrap().hp
    });
    assert!(full > 0);
    assert_eq!(reduced, full / 2);
}

#[test]
#[ignore = "installed bow and projectile tables"]
fn targeted_volley_keeps_launch_range_when_the_target_moves() {
    use crate::mm6::game::{player::party::turns::Command, save::ActiveSave, state::WorldState};
    let mut w = super::encounter_tests::setup();
    w.init_resource::<WorldState>();
    w.init_resource::<Messages<Arrival>>();
    let mut archer = strike::equipped(w.resource(), 42, 0);
    archer.skills[5] = 0x88;
    w.resource_mut::<ActiveSave>().party.characters[0] = archer;
    let id = super::encounter_tests::add(&mut w, "Goblin", -24.);
    // Align member zero and the target at equal aiming height, 1026 units apart.
    let pos = Transform::from_xyz(-24., -176., -1026.);
    w.entity_mut(id).insert((pos, GlobalTransform::from(pos)));
    w.write_message(Command::Attack(Some(id)));
    w.run_schedule(Update);
    let moved = Transform::from_xyz(-24., -176., -1500.);
    w.entity_mut(id).insert((moved, GlobalTransform::from(moved)));
    let codes = w
        .query::<&Flight>()
        .iter(&w)
        .filter_map(|flight| match &flight.payload {
            Payload::Weapon(blow) => Some(blow.range),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(codes, [2, 2]);
}
