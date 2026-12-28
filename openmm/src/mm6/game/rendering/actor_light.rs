//! Warm light for actor billboards. MeshTag carries one quantized intensity
//! per instance, independent of animation frame and shared sprite materials.
use super::flame::Flame;
use crate::mm6::{
    game::{
        actors::Actor,
        map::indoor::{IndoorLight, OccluderFaces},
        player::PartyTorch,
        state::GameTime,
    },
    system::config::GameConfig,
};
use bevy::{mesh::MeshTag, prelude::*};

type Torch = Or<(With<Flame>, With<PartyTorch>, With<IndoorLight>)>;

// A local accent, not another full lighting pass. Limit very large fires
// to the same reach as the party torch and fade smoothly to zero.
fn contribution(distance_sq: f32, intensity: f32, range: f32) -> f32 {
    let radius = range.min(1500.);
    if intensity <= 0. || radius <= 0. || distance_sq >= radius * radius {
        return 0.;
    }
    let falloff = 1. - distance_sq / (radius * radius);
    falloff * falloff * intensity / (intensity + 200. * distance_sq + 8_000_000.)
}

pub(super) fn illuminate(
    cfg: Res<GameConfig>,
    clock: Res<GameTime>,
    mut last: Local<Option<u64>>,
    lights: Query<(&PointLight, &GlobalTransform, &InheritedVisibility), Torch>,
    mut actors: Query<(&GlobalTransform, &ViewVisibility, &mut MeshTag), With<Actor>>,
    mut walls: Option<ResMut<OccluderFaces>>,
) {
    if !cfg.dynamic_lighting() {
        if last.take().is_some() {
            for (_, _, mut tag) in &mut actors {
                if tag.value != 0 {
                    tag.value = 0;
                }
            }
        }
        return;
    }
    let tick = super::flame::sample(&clock);
    if *last == Some(tick) && !cfg.is_changed() {
        return;
    }
    *last = Some(tick);

    for (actor, visible, mut tag) in &mut actors {
        if !visible.get() {
            continue;
        }
        let center = actor.translation();
        // Keep only the two strongest candidates before querying geometry.
        let mut best = [(0., Vec3::ZERO); 2];
        for (light, transform, inherited) in &lights {
            if !inherited.get() {
                continue;
            }
            let pos = transform.translation();
            let strength = contribution(center.distance_squared(pos), light.intensity, light.range);
            if strength > best[1].0 {
                best[1] = (strength, pos);
                if strength > best[0].0 {
                    best.swap(0, 1);
                }
            }
        }
        let mut total: f32 = 0.;
        for (weight, pos) in best {
            if weight < 1. / 255. {
                break;
            }
            if !walls.as_deref_mut().is_some_and(|w| w.blocked(center, pos)) {
                total += weight;
            }
        }
        let next = (total.min(1.) * 255.).round() as u32;
        if tag.value != next {
            tag.value = next;
        }
    }
}

#[test]
fn actor_light_fades_out_at_the_range_and_ignores_disabled_lights() {
    let light = |distance: f32| contribution(distance.powi(2), 50_000_000., 800.);
    assert!(light(200.) > light(500.) && light(500.) > 0.);
    assert_eq!(light(800.), 0.);
    assert_eq!(contribution(0., 0., 800.), 0.);
    assert_eq!(contribution(0., 1., 0.), 0.);
}

#[test]
fn light_respects_walls_and_clears_on_a_live_switch_to_classic() {
    use crate::mm6::game::{
        actors::{ActorParams, MonsterAiType},
        map::indoor::OccluderFaceInfo,
    };
    let mut app = App::new();
    app.init_resource::<GameTime>()
        .insert_resource(GameConfig {
            lighting: "enhanced".into(),
            ..default()
        })
        .add_systems(Update, illuminate);
    let actor = Actor::new(ActorParams {
        name: "Test".into(),
        hp: 1000,
        move_speed: 0.,
        position: Vec3::ZERO,
        hostile: true,
        sound_ids: [0; 4],
        tether_distance: 0.,
        attack_range: 1.,
        ddm_id: -1,
        group_id: 0,
        aggro_range: 0.,
        recovery_secs: 0.,
        sprite_half_height: 80.,
        collision_radius: 30.,
        can_fly: false,
        ai_type: MonsterAiType::Normal,
    });
    let id = app
        .world_mut()
        .spawn((
            actor,
            GlobalTransform::IDENTITY,
            ViewVisibility::VISIBLE,
            MeshTag::new(0),
        ))
        .id();
    app.world_mut().spawn((
        PartyTorch,
        PointLight {
            intensity: 1e8,
            range: 500.,
            ..default()
        },
        GlobalTransform::from_xyz(0., 0., 200.),
        InheritedVisibility::VISIBLE,
    ));
    let value = |app: &App| app.world().get::<MeshTag>(id).unwrap().value;
    app.update();
    assert!(value(&app) > 0);
    app.insert_resource(OccluderFaces::new(vec![OccluderFaceInfo {
        normal: Vec3::NEG_Z,
        plane_dist: -100.,
        vertices: vec![
            Vec3::new(-50., -50., 100.),
            Vec3::new(-50., 50., 100.),
            Vec3::new(50., 50., 100.),
            Vec3::new(50., -50., 100.),
        ],
    }]));
    app.world_mut().resource_mut::<GameTime>().advance_hours(1.);
    app.update();
    assert_eq!(value(&app), 0);
    app.world_mut().remove_resource::<OccluderFaces>();
    app.world_mut().resource_mut::<GameConfig>().lighting = "classic+".into();
    app.world_mut().resource_mut::<GameTime>().advance_hours(1.);
    app.update();
    assert!(value(&app) > 0);
    app.world_mut().resource_mut::<GameConfig>().lighting = "classic".into();
    app.update();
    assert_eq!(value(&app), 0);
}
