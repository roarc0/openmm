//! Outdoor player spells travel until terrain, a wall or their lifetime ends.
#[cfg(test)]
use super::{Actor, Arrival, Flight, GameAssets, Player, PlayerSettings, TerrainHeightMap, advance};
use super::{Payload, impact, spawn_flight};
use crate::mm6::game::{map::coords::mm6_to_bevy_pitch, player::party::creation::SplitMix64};
use bevy::prelude::*;
use openmm_data::assets::dobjlist::ObjectDesc;

#[derive(Component)]
pub(super) enum ArcFlight {
    Blossom,
    Shower { last: Option<Entity> },
}

impl ArcFlight {
    pub(super) fn ignores(&self, actor: Entity) -> bool {
        match self {
            Self::Blossom => true,
            Self::Shower { last } => *last == Some(actor),
        }
    }

    // 45C984, 463629 and 46375D. Keep the vertical direction and turn
    // horizontal travel away from the actor. Don't hit it again on exit.
    pub(super) fn deflect(&mut self, actor: Entity, away: Vec3, velocity: &mut Vec3) {
        let Self::Shower { last } = self else { return };
        *last = Some(actor);
        if let Some(dir) = away.with_y(0.).try_normalize() {
            *velocity = (dir * velocity.with_y(0.).length()).with_y(velocity.y);
        }
        *velocity *= 0xe484 as f32 / 65536.;
    }
}

pub(crate) fn shower(
    commands: &mut Commands,
    object: &ObjectDesc,
    center: Vec3,
    count: usize,
    shot: impact::Shot,
    rng: &mut SplitMix64,
) {
    // 423E96 and 424C10. The first shot falls straight down. Later shots
    // vary their direction, not their starting X/Z.
    for i in 0..count {
        let mut spread = || rng.index(1024) as f32 - 512.;
        let (x, z) = if i == 0 { (0., 0.) } else { (spread(), -spread()) };
        let rise = rng.index(1000) as f32;
        let from = center + Vec3::Y * (2500. + rise);
        let velocity = Vec3::new(x, rise - 2500., z).normalize() * f32::from(object.speed);
        let entity = spawn_flight(commands, object.id, from, velocity, f32::INFINITY, Payload::Spell(shot));
        commands.entity(entity).insert(ArcFlight::Shower { last: None });
    }
}

pub(crate) fn blossom(commands: &mut Commands, object: &ObjectDesc, feet: Vec3, forward: Vec3, shot: impact::Shot) {
    // 426615–4266B7 uses one third of the 192-unit body height and
    // half a quadrant above the party's yaw, regardless of camera pitch.
    let from = feet + Vec3::Y * (crate::mm6::game::player::STANDING_HEIGHT / 3.);
    let (sin, cos) = mm6_to_bevy_pitch(256).sin_cos();
    let velocity = (forward * cos + Vec3::Y * sin) * f32::from(object.speed);
    let entity = spawn_flight(commands, object.id, from, velocity, f32::INFINITY, Payload::Spell(shot));
    commands.entity(entity).insert(ArcFlight::Blossom);
}

#[test]
#[ignore = "installed MM6 outdoor spellbooks and projectile descriptors"]
fn outdoor_spells_launch_without_targets_and_burst_on_terrain() {
    use crate::mm6::game::events::casting::{Command, learned_spell};
    use openmm_data::odm::ODM_SIZE;
    for (skill, id, count, speed) in [(12, 9, 8, 1000), (13, 22, 8, 4000), (15, 43, 1, 1500)] {
        let mut app = learned_spell(skill, 299 + id as u16, id, 200);
        app.init_resource::<PlayerSettings>()
            .add_message::<Arrival>()
            .insert_resource(TerrainHeightMap {
                heights: vec![0; ODM_SIZE * ODM_SIZE],
            });
        let w = app.world_mut();
        let data = w.resource::<GameAssets>().data();
        let obj = data
            .projectiles
            .get(data.projectiles.spell(id as u16).unwrap())
            .unwrap();
        assert_eq!((obj.speed, obj.seconds()), (speed, 6.));
        w.spawn((
            Player,
            Transform::from_xyz(0., PlayerSettings::default().eye_height, 0.),
        ));
        w.write_message(Command::Begin { caster: 0, id });
        app.update();
        let w = app.world_mut();
        let mut shots = w.query::<(&Transform, &Flight)>();
        assert_eq!(shots.iter(w).count(), count, "spell {id}");
        for (i, (tf, f)) in shots.iter(w).enumerate() {
            assert!((f.velocity.length() - f32::from(speed)).abs() < 0.01);
            if id == 43 {
                assert_eq!(tf.translation, Vec3::Y * 64.);
                assert!((f.velocity.y + f.velocity.z).abs() < 0.01 && f.velocity.y > 0.);
            } else {
                assert_eq!(tf.translation.with_y(0.), Vec3::NEG_Z * 2048.);
                assert!((2500. ..3500.).contains(&tf.translation.y));
                assert!(f.velocity.y < 0.);
                if i == 0 {
                    assert_eq!(f.velocity.with_y(0.), Vec3::ZERO);
                }
            }
        }
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(25));
        app.add_systems(Update, advance);
        let mut hits = vec![];
        for _ in 0..180 {
            app.update();
            hits.extend(app.world_mut().resource_mut::<Messages<Arrival>>().drain());
        }
        assert_eq!(hits.len(), count);
        assert!(hits.iter().all(|hit| hit.point.y.abs() < 0.2 && hit.target.is_none()));
        if id == 43 {
            // Level ground, 1500 at 45 degrees, 64 above the ground, gravity 640.
            let v = 1500. * std::f32::consts::FRAC_1_SQRT_2;
            let range = v * (v + (v * v + 2. * 640. * 64.).sqrt()) / 640.;
            assert!((hits[0].point.z + range).abs() < 1., "{:?}", hits[0].point);
        }
    }
}

#[test]
#[ignore = "installed MM6 Meteor Shower and monster profile"]
fn targeted_meteor_glances_off_before_ground_damage() {
    use crate::mm6::game::{
        actors::encounter_tests::add,
        events::casting::{Command, learned_spell},
        player::PlayerCamera,
    };
    use bevy::camera::CameraProjection;
    use openmm_data::odm::ODM_SIZE;
    let mut app = learned_spell(12, 308, 9, 200);
    app.init_resource::<PlayerSettings>()
        .add_message::<Arrival>()
        .insert_resource(TerrainHeightMap {
            heights: vec![0; ODM_SIZE * ODM_SIZE],
        });
    let w = app.world_mut();
    let eye = Vec3::Y * 160.;
    w.spawn((Player, Transform::from_translation(eye)));
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection::default().get_clip_from_view();
    w.spawn((PlayerCamera, camera, GlobalTransform::from_translation(eye)));
    let target = add(w, "PeasantF1", 0.);
    let center = eye + Vec3::NEG_Z * 1000.;
    w.entity_mut(target).insert(GlobalTransform::from_translation(center));
    w.write_message(Command::Begin { caster: 0, id: 9 });
    app.update();
    let w = app.world_mut();
    let shots: Vec<_> = w.query_filtered::<Entity, With<Flight>>().iter(w).collect();
    assert_eq!(shots.len(), 8);
    // Isolate the vertical meteor and stage it just above the collision sphere.
    let first = shots[0];
    for other in &shots[1..] {
        w.despawn(*other);
    }
    let from = w.get::<Transform>(first).unwrap().translation;
    assert_eq!(from.with_y(0.), center.with_y(0.));
    assert!((2500. ..3500.).contains(&from.y));
    let hp = w.get::<Actor>(target).unwrap().hp;
    w.get_mut::<Transform>(first).unwrap().translation = center + Vec3::Y * 110.;
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(25));
    app.add_systems(Update, (advance, impact::landed).chain());
    app.update();
    let w = app.world();
    assert_eq!(w.get::<Actor>(target).unwrap().hp, hp);
    assert!(w.resource::<Messages<Arrival>>().is_empty());
    assert!(w.get::<ArcFlight>(first).unwrap().ignores(target));
    assert!((w.get::<Flight>(first).unwrap().velocity.y + 1016. * 0xe484 as f32 / 65536.).abs() < 0.01);
    for _ in 0..15 {
        app.update();
    }
    assert!(app.world().get::<Flight>(first).is_none());
    assert!(app.world().get::<Actor>(target).unwrap().hp < hp);
}

#[test]
fn glancing_keeps_downward_motion_and_turns_away_from_the_actor() {
    let actor = Entity::PLACEHOLDER;
    let mut flight = ArcFlight::Shower { last: None };
    let mut velocity = Vec3::new(30., -1000., 40.);
    flight.deflect(actor, Vec3::new(-8., 50., 0.), &mut velocity);
    assert_eq!(velocity, Vec3::new(-50., -1000., 0.) * (0xe484 as f32 / 65536.));
    assert!(flight.ignores(actor));
    assert!(ArcFlight::Blossom.ignores(actor));
}
