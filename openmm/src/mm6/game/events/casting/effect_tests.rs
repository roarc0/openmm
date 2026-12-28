//! Exercise learned spells through the same command and portrait paths as the HUD.
use super::*;
use crate::mm6::{
    game::{
        actors::{ActorParams, MonsterAiMode, MonsterAiType, combat::ActorDead, damage::CombatProfile},
        player::{Player, PlayerCamera},
        sprites::AnimationState,
    },
    screens::{Screen, ScreenKind},
};
use bevy::camera::CameraProjection;
use openmm_data::save::{buffs::PartyBuff, character::RECOVERY_PER_SECOND};

fn learned(id: usize) -> App {
    learned_spell(12 + (id - 1) / 11, 299 + id as u16, id, 300)
}

fn cast(app: &mut App, id: usize, target: Option<usize>) {
    app.world_mut().write_message(Command::Begin { caster: 0, id });
    app.update();
    if let Some(index) = target {
        assert_eq!(app.world().resource::<Party>().members[0].sp, 300);
        let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
        let mut screen = Screen::new("spell_target");
        screen.kind = ScreenKind::Modal;
        layers.screens.insert("spell_target".into(), screen);
        layers.order.push("spell_target".into());
        app.world_mut().write_message(Command::Target(index));
        app.update();
    }
    assert!(app.world().resource::<Party>().members[0].sp < 300, "spell {id}");
}

#[test]
#[ignore = "installed MM6 spellbooks and spell tables"]
fn learned_party_buffs_expire_on_the_expected_minute() {
    for (id, kind, duration) in [
        (12, PartyBuff::Eye, 180),
        (16, PartyBuff::FeatherFall, 15),
        (50, PartyBuff::GuardianAngel, 180),
    ] {
        let mut app = learned(id);
        let now = app.world().resource::<GameTime>().total_minutes();
        cast(&mut app, id, None);
        let party = &app.world().resource::<ActiveSave>().party;
        assert_eq!(party.buff(kind, now + duration - 1).unwrap().mastery, 1);
        assert!(party.buff(kind, now + duration).is_none());
    }
}

#[test]
#[ignore = "installed MM6 spellbooks and spell tables"]
fn cure_wounds_heals_only_the_selected_portrait() {
    let mut app = learned(71);
    let patient = &mut app.world_mut().resource_mut::<Party>().members[1];
    patient.hp = 2;
    patient.max_hp = 50;
    app.world_mut().resource_mut::<ActiveSave>().party.characters[1].hp = 2;
    cast(&mut app, 71, Some(1));
    let members = &app.world().resource::<Party>().members;
    assert_eq!((members[0].hp, members[1].hp), (10, 13));
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[1].hp, 13);
}

#[test]
#[ignore = "installed MM6 spellbooks and spell tables"]
fn learned_cures_clear_the_matching_condition_and_apply_revival_penalties() {
    let poison = 1 << 6;
    for (id, bit) in [
        (23, 2),
        (40, 15),
        (49, 0),
        (53, 14),
        (55, 16),
        (57, 3),
        (60, 12),
        (64, 5),
    ] {
        let mut app = learned(id);
        let now = app.world().resource::<GameTime>().total_minutes();
        let mask = poison | (1 << bit);
        let revive = matches!(id, 53 | 55);
        for i in [1, 2] {
            let member = &mut app.world_mut().resource_mut::<Party>().members[i];
            member.conditions = mask;
            member.hp = if revive { 0 } else { 10 };
            let saved = &mut app.world_mut().resource_mut::<ActiveSave>().party.characters[i];
            saved.hp = if revive { 0 } else { 10 };
            saved.sync_conditions(mask, now);
        }
        cast(&mut app, id, (id != 23).then_some(1));
        let members = &app.world().resource::<Party>().members;
        let expected = if revive || id == 64 { poison | 2 } else { poison };
        assert_eq!(members[1].conditions, expected, "spell {id}");
        assert_eq!(
            members[2].conditions,
            if id == 23 { poison } else { mask },
            "spell {id}"
        );
        if revive {
            assert_eq!(members[1].hp, 1);
            assert_eq!(app.world().resource::<ActiveSave>().party.characters[1].hp, 1);
        }
    }
}

#[test]
#[ignore = "uses installed MM6 spell books"]
fn expired_revival_weakens_without_reviving_or_erasing_other_conditions() {
    for (id, bit) in [(53, 14), (55, 16), (64, 5)] {
        let mut app = learned(id);
        let mask = (1 << bit) | (1 << 6);
        let world = app.world_mut();
        let now = world.resource::<GameTime>().total_minutes();
        let member = &mut world.resource_mut::<Party>().members[1];
        member.conditions = mask;
        member.hp = 0;
        let saved = &mut world.resource_mut::<ActiveSave>().party.characters[1];
        saved.sync_conditions(mask, now - 9);
        saved.hp = 0;
        cast(&mut app, id, Some(1));
        let member = &app.world().resource::<Party>().members[1];
        let saved = &app.world().resource::<ActiveSave>().party.characters[1];
        assert_eq!((member.hp, member.conditions), (0, mask | 2), "spell {id}");
        assert_eq!((saved.hp, saved.condition_mask()), (0, mask | 2));
    }
}

#[test]
#[ignore = "uses installed MM6 Spirit Magic books"]
fn revival_spells_only_remove_their_own_condition() {
    for (id, other) in [(53, 16), (55, 14)] {
        let mut app = learned(id);
        let world = app.world_mut();
        let mask = (1 << 14) | (1 << 16);
        let now = world.resource::<GameTime>().total_minutes();
        let member = &mut world.resource_mut::<Party>().members[1];
        member.conditions = mask;
        member.hp = 0;
        let saved = &mut world.resource_mut::<ActiveSave>().party.characters[1];
        saved.sync_conditions(mask, now);
        saved.hp = 0;
        cast(&mut app, id, Some(1));
        let member = &app.world().resource::<Party>().members[1];
        let saved = &app.world().resource::<ActiveSave>().party.characters[1];
        assert_eq!((member.hp, member.conditions), (0, (1 << other) | 2), "spell {id}");
        assert_eq!((saved.hp, saved.condition_mask()), (0, member.conditions));
    }
}

fn victim(app: &mut App) -> Entity {
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    app.world_mut().spawn((Player, Transform::default()));
    let position = Vec3::new(0., 0., -200.);
    let actor = Actor::new(ActorParams {
        name: "Test".into(),
        hp: 20,
        move_speed: 0.,
        position,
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
    app.world_mut()
        .spawn((
            actor,
            GlobalTransform::from_translation(position),
            CombatProfile(default()),
            MonsterAiMode::Wander,
            AnimationState::Idle,
        ))
        .id()
}

#[test]
#[ignore = "installed MM6 spellbooks and spell tables"]
fn stun_adds_recovery_and_pushes_away_from_the_caster() {
    let mut app = learned(34);
    let entity = victim(&mut app);
    let before = app.world().get::<Actor>(entity).unwrap().attack_timer;
    cast(&mut app, 34, None);
    let actor = app.world().get::<Actor>(entity).unwrap();
    assert_eq!(actor.attack_timer, before + 16. / RECOVERY_PER_SECOND);
    assert_eq!(actor.knockback, Vec3::NEG_Z * 500.);
}

#[test]
#[ignore = "installed MM6 spellbooks and spell tables"]
fn reanimate_restores_a_visible_corpse_and_clears_its_dead_state() {
    let mut app = learned(89);
    let entity = victim(&mut app);
    app.world_mut()
        .entity_mut(entity)
        .insert((ActorDead, AnimationState::Dead, MonsterAiMode::Aggro));
    let mut actor = app.world_mut().get_mut::<Actor>(entity).unwrap();
    actor.hp = 0;
    actor.attack_timer = 2.;
    cast(&mut app, 89, None);
    let actor = app.world().get::<Actor>(entity).unwrap();
    assert_eq!(actor.hp, 20);
    assert_eq!(actor.attack_timer, 0.);
    assert!(app.world().get::<ActorDead>(entity).is_none());
    assert_eq!(app.world().get::<MonsterAiMode>(entity), Some(&MonsterAiMode::Wander));
    assert!(matches!(
        app.world().get::<AnimationState>(entity),
        Some(AnimationState::Idle)
    ));
}

#[test]
#[ignore = "installed MM6 spellbooks, executable and projectile tables"]
fn static_charge_debits_the_executable_cost_at_each_mastery() {
    use crate::mm6::game::actors::projectile::Flight;
    for (flags, initial, remaining, launches) in [
        (0, 300, 298, 1),
        (64, 300, 298, 1),
        (128, 300, 300, 1),
        (64, 1, 1, 0),
        (64, 2, 0, 1),
        (64, 7, 5, 1),
    ] {
        let mut app = learned_spell(13, 312, 13, initial);
        let world = app.world_mut();
        world.resource_mut::<ActiveSave>().party.characters[0].skills[13] = 5 | flags;
        world.spawn((Player, Transform::default()));
        world.write_message(Command::Begin { caster: 0, id: 13 });
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&Flight>().iter(world).count(), launches);
        assert_eq!(world.resource::<Party>().members[0].sp, remaining);
        assert_eq!(
            world.resource::<ActiveSave>().party.characters[0].sp,
            i32::from(remaining)
        );
    }
}

#[test]
#[ignore = "installed MM6 spellbooks and monster tables"]
fn reanimate_prevents_another_gold_roll() {
    use crate::mm6::game::{actors::loot::Corpses, save::actors::Origin, state::WorldState};
    use bevy::ecs::system::RunSystemOnce;
    for raised in [false, true] {
        let mut app = learned(89);
        app.init_resource::<WorldState>();
        let entity = victim(&mut app);
        let combat = app
            .world()
            .resource::<GameAssets>()
            .data()
            .monsters
            .get("Goblin", 1)
            .unwrap()
            .combat();
        app.world_mut().entity_mut(entity).insert((
            ActorDead,
            AnimationState::Dead,
            Origin::Placed(0),
            Transform::default(),
            CombatProfile(combat),
        ));
        app.world_mut().get_mut::<Actor>(entity).unwrap().hp = 0;
        if raised {
            cast(&mut app, 89, None);
            assert!(app.world().get::<ActorDead>(entity).is_none());
            app.world_mut().get_mut::<Actor>(entity).unwrap().hp = 0;
            app.world_mut()
                .entity_mut(entity)
                .insert((ActorDead, AnimationState::Dead));
        }
        let world = app.world_mut();
        let before = world.resource::<WorldState>().game_vars.gold;
        world
            .run_system_once(
                move |mut bodies: Corpses,
                      mut commands: Commands,
                      assets: Res<GameAssets>,
                      mut save: ResMut<ActiveSave>,
                      mut state: ResMut<WorldState>,
                      party: Res<Party>| {
                    bodies
                        .search(entity, &mut commands, &assets, &mut save, &mut state, &party)
                        .unwrap();
                },
            )
            .unwrap();
        let gold = world.resource::<WorldState>().game_vars.gold - before;
        if raised {
            assert_eq!(gold, 0);
        } else {
            assert!((4..=16).contains(&gold));
        }
    }
}
