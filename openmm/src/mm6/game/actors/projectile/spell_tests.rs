use super::*;
use crate::mm6::game::actors::{encounter_tests::add, splat};

#[test]
#[ignore = "installed MM6 Destroy Undead book and living target"]
fn destroy_undead_casts_at_living_targets_but_does_not_hurt_them() {
    use crate::mm6::game::{
        events::casting::{Command, learned_spell},
        player::party::Party,
    };
    // Living blocker, clear lane, reversed order, and each victim alone.
    for (living_at, skeleton_at, harms_skeleton) in [
        (Some((0., 400.)), Some(750.), false),
        (Some((200., 400.)), Some(750.), true),
        (Some((0., 750.)), Some(400.), true),
        (None, Some(400.), true),
        (Some((0., 400.)), None, false),
    ] {
        let mut app = learned_spell(19, 381, 82, 100);
        app.init_resource::<PlayerSettings>()
            .add_message::<Arrival>()
            .add_observer(splat::on_hit);
        let w = app.world_mut();
        w.spawn((Player, Transform::default()));
        let mut spawn = |name, x, distance: f32| {
            let id = add(w, name, 0.);
            let hp = w.get::<Actor>(id).unwrap().hp;
            w.entity_mut(id)
                .insert(GlobalTransform::from_translation(Vec3::new(x, 0., -distance)));
            (id, hp)
        };
        let living = living_at.map(|(x, z)| spawn("PeasantF1", x, z));
        let skeleton = skeleton_at.map(|z| spawn("Skeleton", 0., z));
        w.write_message(Command::Begin { caster: 0, id: 82 });
        app.update();
        let w = app.world_mut();
        assert_eq!(w.resource::<Party>().members[0].sp, 60);
        let Payload::Spell(shot) = w.query::<&Flight>().single(w).unwrap().payload else {
            panic!()
        };
        w.resource_mut::<Party>().active = 1;
        assert_eq!(shot.kill_reaction(100, 19).unwrap().member, 0);
        assert!(shot.kill_reaction(100, 20).is_none());
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(200));
        app.add_systems(Update, (advance, impact::landed).chain());
        app.update();
        let w = app.world_mut();
        if let Some((id, hp)) = living {
            assert_eq!(w.get::<Actor>(id).unwrap().hp, hp);
        }
        assert_eq!(w.query::<&Visual>().single(w).unwrap().id, 8041);
        assert_eq!(w.query::<&splat::Splat>().iter(w).count(), usize::from(harms_skeleton));
        if let Some((id, hp)) = skeleton {
            assert_eq!(w.get::<Actor>(id).unwrap().hp < hp, harms_skeleton);
        }
    }
}

#[test]
#[ignore = "installed MM6 area spells and explosion sprites"]
fn visible_spells_burst_once_per_actor_within_depth() {
    use crate::mm6::game::{
        events::{casting::learned_spell, reactions::Reaction},
        player::{
            PlayerCamera,
            party::{Party, creation::SplitMix64},
        },
        save::ActiveSave,
        state::GameTime,
    };
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::assets::spells::casting::Effect;
    for (skill, id, burst) in [(12, 10, 1091), (19, 84, 8071), (20, 96, 9071)] {
        let mut app = learned_spell(skill, 299 + id as u16, id, 200);
        app.init_resource::<PlayerSettings>().add_observer(splat::on_hit);
        let w = app.world_mut();
        w.spawn((Player, Transform::default()));
        w.spawn((PlayerCamera, Camera::default(), GlobalTransform::IDENTITY));
        for z in [-500., -1000., -4300., 500.] {
            let actor = add(w, "PeasantF1", 0.);
            w.get_mut::<Actor>(actor).unwrap().hostile = z != -1000.;
            w.entity_mut(actor)
                .insert(GlobalTransform::from_translation(Vec3::Z * z));
        }
        w.run_system_once(
            move |mut context: impact::Impact,
                  assets: Res<GameAssets>,
                  mut party: ResMut<Party>,
                  mut save: ResMut<ActiveSave>,
                  clock: Res<GameTime>,
                  mut reactions: MessageWriter<Reaction>| {
                let data = assets.data();
                let spell = data.spells_table.as_ref().unwrap().get(id as u16).unwrap();
                let Some(Effect::Attack(attack)) = data.casting.prepare(&save.party.characters[0], id).unwrap().effect
                else {
                    panic!()
                };
                assert!(attack.allowed(true, 12) || id == 96);
                context
                    .apply(
                        attack,
                        spell,
                        None,
                        &mut party,
                        &mut save,
                        data,
                        &clock,
                        &mut SplitMix64::seeded(),
                        &mut reactions,
                    )
                    .unwrap();
            },
        )
        .unwrap();
        let mut positions = vec![];
        for (visual, tf) in w.query::<(&Visual, &Transform)>().iter(w) {
            assert_eq!(visual.id, burst);
            positions.push(tf.translation.z as i32);
        }
        positions.sort();
        assert_eq!(positions, [-1000, -500]);
        if id == 96 {
            assert_eq!(
                w.query::<&splat::Splat>().iter(w).count(),
                0,
                "Moon Ray damages directly"
            );
        }
        let data = w.resource::<GameAssets>().data();
        assert!(!data.projectiles.get(burst).unwrap().frames(&data.dsft).is_empty());
    }
}

#[test]
#[ignore = "installed MM6 missile spellbooks"]
fn direct_missiles_use_the_native_launch_height() {
    use crate::mm6::game::events::casting::{Command, learned_spell};
    for (skill, id, height) in [(12, 4, 64.), (14, 30, 96.), (15, 39, 96.), (18, 76, 96.), (20, 90, 96.)] {
        let mut app = learned_spell(skill, 299 + id as u16, id, 200);
        let w = app.world_mut();
        w.spawn((Player, Transform::from_xyz(0., 160., 0.)));
        w.write_message(Command::Begin { caster: 0, id });
        app.update();
        let w = app.world_mut();
        assert_eq!(
            w.query_filtered::<&Transform, With<Flight>>()
                .single(w)
                .unwrap()
                .translation
                .y,
            height,
            "spell {id}"
        );
    }
}

#[test]
#[ignore = "installed D02 Sparks, actors and damage tables"]
fn temple_sparks_hit_one_active_member_and_stop_at_monsters() {
    use crate::mm6::game::{
        actors::encounter_tests::{add, setup},
        player::party::Party,
        save::ActiveSave,
    };
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::{
        assets::spells::trap::EventSpell,
        save::character::{CHARACTER_SIZE, SaveCharacter},
    };
    let mut w = setup();
    w.init_resource::<Messages<Arrival>>();
    let data = w.resource::<GameAssets>().data();
    let Some((_, EventSpell::Bolt(bolt))) = data.casting.event_spell(15, 0, 10) else {
        panic!()
    };
    assert_eq!(
        data.spells_table
            .as_ref()
            .unwrap()
            .get(bolt.id)
            .unwrap()
            .resistance
            .to_ascii_lowercase(),
        "elec"
    );
    let id = data.projectiles.spell(bolt.id).unwrap();
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.birth_year = 1140;
    w.resource_mut::<ActiveSave>().party.characters[3] = c;
    let flags = [1 << 2, 1 << 12, 1 << 13, 0];
    for (m, mask) in w.resource_mut::<Party>().members.iter_mut().zip(flags) {
        m.conditions = mask;
        m.hp = 100;
    }
    let shoot = |w: &mut World, height: f32| {
        let start = Vec3::new(-200., height - 160., 0.);
        spawn_flight(
            &mut w.commands(),
            id,
            start,
            Vec3::X * 1000.,
            f32::INFINITY,
            Payload::Trap(bolt),
        );
        w.flush();
        for _ in 0..10 {
            w.run_system_once(advance).unwrap();
            w.run_system_once(super::super::trap::landed).unwrap();
            w.resource_mut::<Messages<Arrival>>().clear();
        }
        w.resource::<Party>().members.each_ref().map(|m| m.hp)
    };
    assert_eq!(shoot(&mut w, 300.), [100; 4]);
    assert_eq!(shoot(&mut w, 40.), [100, 100, 100, 88]);
    let blocker = add(&mut w, "Goblin", -120.);
    w.entity_mut(blocker).insert(GlobalTransform::from_xyz(-120., 0., 0.));
    let hp = w.get::<Actor>(blocker).unwrap().hp;
    assert_eq!(shoot(&mut w, 40.), [100, 100, 100, 88]);
    assert_eq!(w.get::<Actor>(blocker).unwrap().hp, hp);
    w.despawn(blocker);
    w.resource_mut::<Party>().members[3].conditions = 1 << 12;
    assert_eq!(shoot(&mut w, 40.), [100, 100, 100, 88]);
}
