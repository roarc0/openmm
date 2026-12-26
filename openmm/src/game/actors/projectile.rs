//! Shared free-flight simulation for arrows, monster missiles and player spells.
//! A shot retains a launch direction, never a homing reference to a victim.
use super::{Actor, damage, strike};
use crate::{
    GameState,
    assets::{GameAssets, rgba8_to_bevy_image},
    game::{
        InGame,
        events::casting::impact,
        map::{
            collision::{BuildingColliders, TerrainHeightMap, sample_terrain_height},
            indoor::OccluderFaces,
        },
        player::{Player, PlayerSettings},
        sound::effects::PlayUiSoundEvent,
        sprites::{
            Billboard,
            material::{SpriteMaterial, unlit_billboard_material},
        },
        ui::UiState,
    },
    screens::runtime::ScreenLayers,
};
use bevy::prelude::*;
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

pub(super) struct ProjectilePlugin;
impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Arrival>().add_systems(
            Update,
            (
                advance,
                (damage::landed, impact::landed, strike::landed, super::trap::landed),
                render.run_if(resource_exists::<Assets<SpriteMaterial>>),
            )
                .chain()
                .run_if(in_state(GameState::Game))
                .run_if(active),
        );
    }
}
fn active(ui: Res<UiState>, layers: Res<ScreenLayers>) -> bool {
    strike::available(ui.mode, layers.top_modal_id())
}

#[derive(Clone, Copy)]
pub(crate) enum Payload {
    Monster(Missile, i16),
    Trap(openmm_data::assets::spells::trap::Bolt),
    Spell(impact::Shot),
    Arrow(strike::Blow),
}

#[derive(Message, Clone, Copy)]
pub(crate) struct Arrival {
    pub payload: Payload,
    pub target: Option<Entity>,
    pub point: Vec3,
}

#[derive(Component)]
struct Flight {
    heading: Vec3,
    remaining: f32,
    payload: Payload,
}
#[derive(Component)]
struct Visual {
    id: i16,
    incoming: bool,
    age: f32,
}

pub(crate) fn launch(commands: &mut Commands, data: &GameData, id: i16, from: Vec3, to: Vec3, payload: Payload) {
    let Some(obj) = data.projectiles.get(id) else { return };
    let delta = to - from;
    commands.spawn((
        InGame,
        Transform::from_translation(from),
        Flight {
            heading: delta.normalize_or_zero(),
            remaining: delta.length().min(f32::from(obj.speed) * obj.seconds()),
            payload,
        },
        Visual {
            id,
            incoming: matches!(payload, Payload::Monster(..) | Payload::Trap(_)),
            age: 0.,
        },
    ));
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

fn advance(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    settings: Res<PlayerSettings>,
    mut shots: Query<(Entity, &mut Transform, &mut Visual, Option<&mut Flight>)>,
    actors: Query<(Entity, &Actor, &GlobalTransform)>,
    player: Query<&Transform, (With<Player>, Without<Visual>)>,
    mut walls: Option<ResMut<OccluderFaces>>,
    terrain: Option<Res<TerrainHeightMap>>,
    buildings: Option<Res<BuildingColliders>>,
    mut arrived: MessageWriter<Arrival>,
    mut sounds: Option<MessageWriter<PlayUiSoundEvent>>,
) {
    let table = &assets.data().projectiles;
    for (entity, mut tf, mut visual, flight) in &mut shots {
        let Some(obj) = table.get(visual.id) else {
            commands.entity(entity).despawn();
            continue;
        };
        visual.age += time.delta_secs();
        let Some(mut f) = flight else {
            if visual.age >= obj.seconds() {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let start = tf.translation;
        let step = f.remaining.min(f32::from(obj.speed) * time.delta_secs());
        let mut length = step;
        if let Some(walls) = &mut walls
            && step > 0.
        {
            length = walls.min_hit_t_max(start, f.heading, step).clamp(0., step);
        }
        if let Some(terrain) = &terrain {
            if let Some(buildings) = &buildings {
                length = buildings.wall_hit(start, f.heading, length);
            }
            let samples = (length / 64.).ceil() as usize;
            for k in 1..=samples {
                let t = length * k as f32 / samples as f32;
                let p = start + f.heading * t;
                if p.y < sample_terrain_height(&terrain.heights, p.x, p.z) {
                    length = t;
                    f.remaining = t;
                    break;
                }
            }
        }
        let mut target = None;
        let mut party_hit = false;
        let radius = f32::from(obj.radius);
        if visual.incoming {
            if let Ok(p) = player.single()
                && let Some(t) = contact(start, f.heading, p.translation, settings.collision_radius + radius)
                && t <= length
            {
                party_hit = true;
                length = t;
            }
        } else {
            for (id, actor, at) in &actors {
                if !actor.hostile || actor.hp <= 0 {
                    continue;
                }
                if let Some(t) = contact(start, f.heading, at.translation(), actor.collision_radius + radius)
                    && t <= length
                {
                    length = t;
                    target = Some(id);
                }
            }
        }
        tf.translation += length * f.heading;
        f.remaining -= length;
        if !party_hit && target.is_none() && length >= step && f.remaining > 0. {
            continue;
        }
        if (party_hit || target.is_some())
            && let Some(sound_id) = obj.impact_sound()
            && let Some(output) = sounds.as_mut()
        {
            output.write(PlayUiSoundEvent { sound_id });
        }
        if party_hit || !visual.incoming || matches!(f.payload,Payload::Trap(b) if b.radius().is_some()) {
            arrived.write(Arrival {
                payload: f.payload,
                target,
                point: tf.translation,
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

struct Frame {
    mesh: Handle<Mesh>,
    material: Handle<SpriteMaterial>,
    ticks: usize,
}
type Art = HashMap<(i16, bool), Vec<Frame>>;
fn render(
    mut commands: Commands,
    visuals: Query<(Entity, &Visual, Option<&Mesh3d>)>,
    assets: Res<GameAssets>,
    mut cache: Local<Art>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
) {
    let data = assets.data();
    for (entity, v, previous) in &visuals {
        let Some(obj) = data.projectiles.get(v.id) else {
            continue;
        };
        let frames = cache.entry((v.id, v.incoming)).or_insert_with(|| {
            obj.frames(&data.dsft)
                .iter()
                .filter_map(|f| {
                    let name = f.projectile_sprite(v.incoming)?;
                    let rgba = assets
                        .lod()
                        .sprite_with_palette(&name, f.palette_id as u16)?
                        .into_rgba8();
                    let scale = f.projectile_scale();
                    let mesh = meshes.add(Rectangle::new(
                        rgba.width() as f32 * scale,
                        rgba.height() as f32 * scale,
                    ));
                    let tex = images.add(rgba8_to_bevy_image(rgba));
                    let material = materials.add(unlit_billboard_material(tex, f.is_luminous()));
                    Some(Frame {
                        mesh,
                        material,
                        ticks: f.time.max(1) as usize,
                    })
                })
                .collect()
        });
        let mut tick = (v.age * 32.) as usize % frames.iter().map(|f| f.ticks).sum::<usize>().max(1);
        for f in frames.iter() {
            if tick < f.ticks {
                if previous.is_none_or(|m| m.0 != f.mesh) {
                    commands.entity(entity).insert((
                        Mesh3d(f.mesh.clone()),
                        MeshMaterial3d(f.material.clone()),
                        Billboard,
                    ));
                }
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
    use crate::game::{
        events::reactions::Reaction,
        player::party::Party,
        save::{ActiveSave, slots::new_game_template},
        state::GameTime,
    };
    use openmm_data::evt::GameEvent;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    let mut party = Party::default();
    for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
        m.hp = 50;
        m.conditions = 0;
        c.hp = 50;
        c.resistances.fill(0);
        c.resistance_bonuses.fill(0);
        c.base_stats.fill(13);
        c.stat_bonuses.fill(0);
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
        .add_systems(Update, (advance, super::trap::landed).chain());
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
    let characters = &app.world().resource::<ActiveSave>().party.characters;
    assert!(characters.iter().all(|c| (32..=47).contains(&c.hp)));
    assert_eq!(characters.each_ref().map(|c| (c.sp, c.recovery_delay)), before);
    assert_eq!(app.world().resource::<Messages<Reaction>>().len(), 4);
}
