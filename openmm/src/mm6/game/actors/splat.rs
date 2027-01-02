//! One-shot overlays follow the victim's billboard, including during recoil and death.
use super::{
    Actor,
    damage::{ActorHit, CombatProfile, PartyHit},
    projectile::{Frame, VisualAssets},
};
use crate::mm6::assets::GameAssets;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct Splat {
    id: i16,
    age: f32,
}

pub(super) fn on_hit(
    event: On<ActorHit>,
    actors: Query<(&Actor, Option<&CombatProfile>)>,
    assets: Res<GameAssets>,
    mut commands: Commands,
) {
    // VI 0x431441 uses resisted melee damage. 0x431AE1 reads the spell
    // damage slot, left at zero for bows and blasters.
    let (main, elements) = match event.hit {
        PartyHit::Weapon {
            ranged,
            physical,
            overlays,
            ..
        } => ((!ranged).then_some((905, physical)), overlays),
        PartyHit::SpellProjectile(n) => (Some((904, n)), [None; 2]),
        PartyHit::Direct(_) | PartyHit::Deflection => return,
    };
    let Ok((actor, profile)) = actors.get(event.victim) else {
        return;
    };
    let data = assets.data();
    let hits = &data.interface.hits;
    let id = profile.map_or(0, |p| p.0.monster_id);
    let half = actor.sprite_half_height;
    let height = id
        .checked_sub(1)
        .and_then(|i| data.monlist.get(usize::from(i)))
        .map_or(2. * half, |m| f32::from(m.height));
    let y = hits.height(id, height) - half;
    let base = main.and_then(|(id, n)| hits.scale(n).map(|s| (id, s)));
    for (layer, (id, scale)) in base
        .into_iter()
        .chain(elements.into_iter().flatten().map(|id| (id, 1.)))
        .enumerate()
    {
        commands.spawn((
            ChildOf(event.victim),
            Splat { id, age: 0. },
            Transform::from_xyz(0., y, 1. + layer as f32).with_scale(Vec3::splat(scale)),
        ));
    }
}

pub(super) fn render(
    mut commands: Commands,
    time: Res<Time>,
    mut splats: Query<(Entity, &mut Splat, Option<&Mesh3d>)>,
    assets: Res<GameAssets>,
    mut cache: Local<HashMap<i16, Vec<Frame>>>,
    mut art: VisualAssets,
) {
    for (entity, mut splat, previous) in &mut splats {
        let frames = cache.entry(splat.id).or_insert_with(|| {
            let data = assets.data();
            data.interface
                .hits
                .art
                .frames(splat.id, &data.dsft)
                .unwrap_or_default()
                .iter()
                .map(|f| art.frame(&assets, f, false))
                .collect::<Option<_>>()
                .unwrap_or_default()
        });
        // 0x435E73 and 0x444130: eight 128 Hz ticks per frame unit, inclusive boundary.
        let phase = (splat.age * 16.) as usize;
        splat.age += time.delta_secs();
        if phase >= frames.iter().map(|f| f.ticks).sum() {
            commands.entity(entity).despawn();
            continue;
        }
        let mut tick = phase.saturating_sub(1);
        for frame in frames.iter() {
            if tick < frame.ticks {
                frame.show(&mut commands, entity, previous);
                break;
            }
            tick -= frame.ticks;
        }
    }
}

#[test]
#[ignore = "installed MM6 monster, overlay and palette tables"]
fn a_hit_can_splat_without_a_second_flinch_and_expires() {
    use crate::mm6::game::{
        actors::encounter_tests::{add, setup},
        sound::effects::PlayOnceSoundEvent,
        sprites::material::SpriteMaterial,
    };
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    w.init_resource::<Assets<Image>>();
    w.init_resource::<Assets<Mesh>>();
    w.init_resource::<Assets<SpriteMaterial>>();
    let id = add(&mut w, "Goblin", 100.);
    w.get_mut::<Actor>(id).unwrap().sound_ids[2] = 77;
    let hp = w.get::<Actor>(id).unwrap().hp;
    let hit = |w: &mut World, cause| {
        w.run_system_once(
            move |mut commands: Commands, mut actors: Query<(&mut Actor, &CombatProfile)>| {
                let (mut actor, profile) = actors.get_mut(id).unwrap();
                actor.take_party_hit(id, cause, Some(profile), &mut commands)
            },
        )
        .unwrap()
    };
    let melee = |n| PartyHit::Weapon {
        ranged: false,
        physical: n,
        extra: 0,
        overlays: [None; 2],
    };
    assert!(!hit(&mut w, melee(0)));
    assert!(w.get::<Children>(id).is_none());
    assert!(hit(&mut w, melee(1)));
    assert!(!hit(&mut w, PartyHit::SpellProjectile(2)));
    assert!(!hit(
        &mut w,
        PartyHit::Weapon {
            ranged: true,
            physical: 0,
            extra: 1,
            overlays: [Some(901), None]
        }
    ));
    assert_eq!(w.get::<Actor>(id).unwrap().hp, hp - 4);
    assert_eq!(w.resource::<Messages<PlayOnceSoundEvent>>().len(), 1);
    let mut ids = w.query::<&Splat>().iter(&w).map(|s| s.id).collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, [901, 904, 905]);
    w.run_system_once(render).unwrap();
    let rendered = |w: &mut World| w.query_filtered::<&Mesh3d, With<Splat>>().iter(w).count();
    assert_eq!(rendered(&mut w), 3);
    for _ in 0..8 {
        w.run_system_once(render).unwrap();
    }
    assert_eq!(rendered(&mut w), 1);
    for _ in 0..4 {
        w.run_system_once(render).unwrap();
    }
    assert!(w.get::<Children>(id).is_none());
}
