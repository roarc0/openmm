//! Exercise the actual fixed schedule with profiles from the installed game.
use super::*;
use crate::mm6::{
    GameState,
    assets::GameAssets,
    game::{
        events::reactions::Reaction,
        map::indoor::{OccluderFaceInfo, OccluderFaces},
        player::{
            Player, PlayerSettings,
            party::{
                Party,
                turns::{self, Round, Step},
            },
        },
        save::{ActiveSave, slots::new_game_template},
        sound::effects::{PlayOnceSoundEvent, PlayUiSoundEvent, SoundSource},
        sprites::{AnimationState, WorldEntity},
        state::{
            GameTime,
            tick::{GameTickConfig, GameTickSet},
        },
        ui::{UiMode, UiState},
    },
    screens::{
        Screen, ScreenKind,
        runtime::{ScreenActions, ScreenLayers},
    },
    system::config::GameConfig,
};

use openmm_data::assets::monsters::behavior::MELEE;

pub(super) fn setup() -> World {
    setup_app(false)
}

fn setup_app(interactions: bool) -> World {
    let mut app = App::new();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 1000;
        m.conditions = 0;
    }
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    for c in &mut save.party.characters {
        c.recovery_delay = 0;
    }
    app.add_plugins((ai::MonsterAiPlugin, combat::ActorCombatPlugin))
        .insert_resource(State::new(GameState::Game))
        .init_resource::<Time>()
        .init_resource::<PlayerSettings>()
        .init_resource::<GameTickConfig>()
        .init_resource::<GameConfig>()
        .init_resource::<UiState>()
        .init_resource::<GameTime>()
        .init_resource::<Round>()
        .init_resource::<ScreenLayers>()
        .add_message::<ScreenActions>()
        .add_message::<turns::Command>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_message::<PlayOnceSoundEvent>()
        .insert_resource(save)
        .insert_resource(party)
        .insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .add_systems(Update, turns::update)
        .add_systems(FixedUpdate, turns::fixed_step.before(GameTickSet));
    if interactions {
        use crate::mm6::game::{
            events::EventQueue, interaction::InteractionPlugin, map::spatial_index::SpatialIndexPlugin,
            state::WorldState,
        };
        app.init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<EventQueue>()
            .init_resource::<WorldState>()
            .add_plugins((SpatialIndexPlugin, InteractionPlugin));
    }
    #[cfg(feature = "shuffle")]
    if let Some(seed) = crate::system::shuffle::seed() {
        crate::system::shuffle::apply(app.world_mut(), seed);
    }
    let mut w = std::mem::take(app.world_mut());
    #[cfg(feature = "perf_log")]
    w.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(1. / 32.));
    w.spawn((Player, Transform::default()));
    w
}
pub(super) fn add(w: &mut World, name: &str, x: f32) -> Entity {
    let stats = w.resource::<GameAssets>().data().monsters.get(name, 1).unwrap();
    let profile = stats.combat();
    let pos = Vec3::X * x;
    let mut actor = Actor::new(ActorParams {
        name: name.into(),
        hp: stats.hp,
        move_speed: stats.speed.into(),
        position: pos,
        hostile: true,
        sound_ids: [0; 4],
        tether_distance: profile.patrol,
        attack_range: MELEE + 32.,
        ddm_id: -1,
        group_id: 0,
        aggro_range: stats.aggro_range(),
        recovery_secs: stats.recovery_secs(),
        sprite_half_height: w.resource::<PlayerSettings>().eye_height,
        collision_radius: 32.,
        can_fly: false,
        ai_type: MonsterAiType::from_table(&stats.ai_type),
    });
    actor.missile_user = profile.primary_missile();
    w.spawn((
        actor,
        damage::CombatProfile(profile),
        WorldEntity,
        MonsterAiMode::Wander,
        AnimationState::Idle,
        Transform::from_translation(pos),
    ))
    .id()
}
#[test]
#[ignore = "uses the installed MM6 melee and ranged attack profiles"]
fn live_encounter_sight_melee_and_ranged_recovery() {
    let mut w = setup();
    let group: Vec<_> = (0..5).map(|i| add(&mut w, "Goblin", 200. + i as f32)).collect();
    let archer = add(&mut w, "Archer", 800.);
    let far = add(&mut w, "Goblin", 1200.);
    w.insert_resource(OccluderFaces::new(vec![OccluderFaceInfo {
        normal: Vec3::X,
        plane_dist: 100.,
        vertices: [(-500., -500.), (500., -500.), (500., 500.), (-500., 500.)]
            .map(|(y, z)| Vec3::new(100., y, z))
            .to_vec(),
    }]));
    w.run_schedule(FixedUpdate);
    for &id in &group {
        assert_eq!(w.get::<Actor>(id).unwrap().attack_timer, 0.);
        assert_eq!(*w.get::<MonsterAiMode>(id).unwrap(), MonsterAiMode::Wander);
    }
    w.remove_resource::<OccluderFaces>();
    for tick in 1..=8 {
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
    }
    for id in group {
        assert!(w.get::<Actor>(id).unwrap().attack_timer > 0.);
    }
    assert_eq!(w.get::<Actor>(far).unwrap().attack_timer, 0.);
    assert!(w.get::<Transform>(far).unwrap().translation.x < 1200.);
    assert_eq!(w.get::<Transform>(archer).unwrap().translation.x, 800.);
    let actor = w.get::<Actor>(archer).unwrap();
    let profile = w.get::<damage::CombatProfile>(archer).unwrap().0;
    assert!(
        profile.animation_ticks[0] > 0 && profile.animation_ticks[2] > 0,
        "{:?}",
        profile.animation_ticks
    );
    let remaining = actor.attack_anim_remaining;
    if remaining > 0. {
        assert_eq!(w.query::<&projectile::Flight>().iter(&w).count(), 0);
        for _ in 0..(remaining * 32.).ceil() as usize {
            w.run_schedule(FixedUpdate);
        }
    }
    assert_eq!(w.query::<&projectile::Flight>().iter(&w).count(), 1);
}

#[test]
#[ignore = "installed MM6 archer profile"]
fn ridge_cover_blocks_enemy_acquisition_and_interrupts_release() {
    use crate::mm6::game::map::collision::TerrainHeightMap;
    use openmm_data::odm::ODM_SIZE;
    let mut w = setup();
    let archer = add(&mut w, "Archer", 400.);
    w.get_mut::<Actor>(archer).unwrap().move_speed = 0.;
    w.get_mut::<Transform>(archer).unwrap().translation.y = 192.;
    let player = w.query_filtered::<Entity, With<Player>>().single(&w).unwrap();
    let behind = Vec3::new(-400., 192., 0.);
    w.get_mut::<Transform>(player).unwrap().translation = behind;
    let mut heights = vec![0; ODM_SIZE * ODM_SIZE];
    heights[64 * ODM_SIZE + 64] = 8;
    w.insert_resource(TerrainHeightMap { heights });
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(archer), Some(&MonsterAiMode::Wander));
    assert!(w.get::<Actor>(archer).unwrap().sight_blocked);

    // Expose the party, then duck behind the ridge before the shot leaves.
    w.get_mut::<Transform>(player).unwrap().translation.y = 448.;
    for tick in 1..=8 {
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
        if w.get::<Actor>(archer).unwrap().winding.is_some() {
            break;
        }
    }
    assert!(w.get::<Actor>(archer).unwrap().winding.is_some());
    w.get_mut::<Transform>(player).unwrap().translation = behind;
    for _ in 0..96 {
        w.run_schedule(FixedUpdate);
        if w.get::<Actor>(archer).unwrap().winding.is_none() {
            break;
        }
    }
    assert!(w.get::<Actor>(archer).unwrap().winding.is_none());
    assert_eq!(w.query::<&projectile::Flight>().iter(&w).count(), 0);
}

#[test]
#[ignore = "installed MM6 Goblin profile"]
fn turn_detection_promotes_visible_monsters_at_the_integer_radius() {
    let mut w = setup();
    let diagonal = add(&mut w, "Goblin", 780.);
    let edge = add(&mut w, "Goblin", 1056.);
    for id in [diagonal, edge] {
        let mut actor = w.get_mut::<Actor>(id).unwrap();
        actor.aggro_range = 1024.;
        actor.move_speed = 0.;
    }
    // 780 + floor(11 * 780 / 32) - 32 = 1016, while sqrt gives 1071.
    w.get_mut::<Transform>(diagonal).unwrap().translation.z = 780.;
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(diagonal), Some(&MonsterAiMode::Aggro));
    assert!(!w.get::<Actor>(diagonal).unwrap().at_full_hostility());
    let mut layer = Screen::new("turnbattle");
    layer.kind = ScreenKind::Modal;
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.screens.insert("turnbattle".into(), layer);
    layers.order.push("turnbattle".into());
    w.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    w.run_schedule(Update);
    w.run_schedule(FixedUpdate);
    assert!(matches!(w.resource::<Round>().step, Step::Move(_)));
    assert!(w.get::<Actor>(diagonal).unwrap().at_full_hostility());
    assert_eq!(w.get::<MonsterAiMode>(diagonal), Some(&MonsterAiMode::Aggro));
    assert!(!w.get::<Actor>(edge).unwrap().at_full_hostility());
    assert_eq!(w.get::<MonsterAiMode>(edge), Some(&MonsterAiMode::Wander));
    w.get_mut::<Transform>(edge).unwrap().translation.x = 1055.;
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(edge).unwrap().at_full_hostility());
    w.get_mut::<Transform>(edge).unwrap().translation.x = 5300.;
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(edge), Some(&MonsterAiMode::Wander));
    w.get_mut::<Transform>(edge).unwrap().translation.x = 1800.;
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(edge), Some(&MonsterAiMode::Aggro));
}

// Quick Start can leave Recovery gear in new.lod. These timelines assume
// every member spends exactly one point of recovery per initiative tick.
fn normal_recovery_encounter() -> World {
    let mut w = setup();
    let assets = w.resource::<GameAssets>();
    let mut save = ActiveSave::new_campaign(assets).unwrap();
    save.finish_creation(assets, true).unwrap();
    assert!(save.party.characters.iter().all(|c| !c.gear_bonuses().recovery));
    w.insert_resource(save);
    w
}

#[test]
#[ignore = "uses installed MM6 equipment and monster recovery"]
fn recovery_ring_advances_only_its_wearer_on_a_goblin_tie() {
    let mut w = normal_recovery_encounter();
    let wearer = strike::equipped(w.resource(), 120, 17);
    w.resource_mut::<ActiveSave>().party.characters[1] = wearer;
    let id = add(&mut w, "Goblin", 200.);
    enter_turns(&mut w, 3);
    w.get_mut::<Actor>(id).unwrap().attack_timer = 2. / 128.;
    w.run_schedule(FixedUpdate);
    let delays = w
        .resource::<ActiveSave>()
        .party
        .characters
        .each_ref()
        .map(|c| c.recovery_delay);
    assert_eq!(delays, [1, 0, 1, 1]);
    assert_eq!(w.resource::<Party>().active, 1);
    assert!(w.get::<Actor>(id).unwrap().winding.is_none());
}

#[test]
#[ignore = "uses the installed MM6 party equipment and monster recovery"]
fn turn_encounter_stops_for_input_and_resumes_after_pass() {
    let mut w = normal_recovery_encounter();
    let id = add(&mut w, "Goblin", 200.);
    let mut layer = Screen::new("turnbattle");
    layer.kind = ScreenKind::Modal;
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.screens.insert("turnbattle".into(), layer);
    layers.order.push("turnbattle".into());
    w.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    w.run_schedule(Update);
    let delays = |w: &World| {
        w.resource::<ActiveSave>()
            .party
            .characters
            .each_ref()
            .map(|c| c.recovery_delay)
    };
    let ready = |w: &World| w.resource::<Round>().awaiting_input(w.resource(), w.resource());
    assert!(!ready(&w));
    let opening = delays(&w);
    assert_eq!(*opening.iter().min().unwrap(), 2);
    for _ in 0..16 {
        w.run_schedule(FixedUpdate);
    }
    assert_eq!(delays(&w), opening);
    assert_eq!(w.resource::<Round>().step, Step::Move(4));
    // A party member wins the tie. The goblin then acts before the next member.
    w.get_mut::<Actor>(id).unwrap().attack_timer = 2. / 128.;
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(id).unwrap().winding.is_none());
    w.run_schedule(Update);
    let first = w.resource::<Party>().active;
    let ready = delays(&w);
    assert_eq!(ready[first], 0);
    assert!(w.resource::<Round>().awaiting_input(w.resource(), w.resource()));
    for _ in 0..12 {
        w.run_schedule(FixedUpdate);
    }
    assert_eq!(delays(&w), ready);
    assert_eq!(w.resource::<Round>().step, Step::Waiting);
    w.write_message(turns::Command::Pass);
    w.run_schedule(Update);
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(id).unwrap().winding.is_some());
    for _ in 0..100 {
        w.run_schedule(FixedUpdate);
        if w.resource::<Round>().awaiting_input(w.resource(), w.resource()) {
            break;
        }
    }
    assert!(w.resource::<Round>().awaiting_input(w.resource(), w.resource()));
    assert_ne!(w.resource::<Party>().active, first);
    assert!(w.get::<Actor>(id).unwrap().winding.is_none());
    assert!(delays(&w)[first] > 0);
    assert!(w.get::<Actor>(id).unwrap().attack_timer > 0.3);
}

#[test]
#[ignore = "uses the installed MM6 attack groups and party"]
fn leaving_queued_impact_radius_before_release_avoids_the_blow() {
    let mut w = setup();
    let goblin = add(&mut w, "Goblin", 150.);
    w.run_schedule(FixedUpdate);
    let hp = |w: &World| w.resource::<Party>().members.each_ref().map(|m| m.hp);
    assert_eq!(hp(&w), [1000; 4]);
    let actor = w.get::<Actor>(goblin).unwrap();
    assert!(actor.winding.is_some());
    let duration = actor.attack_anim_remaining;
    w.query_filtered::<&mut Transform, With<Player>>()
        .single_mut(&mut w)
        .unwrap()
        .translation
        .x = -5400.;
    for tick in 1..=(duration * 32.).ceil() as u32 + 4 {
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
    }
    assert!(w.get::<Actor>(goblin).unwrap().winding.is_none());
    assert_eq!(hp(&w), [1000; 4]);
}

#[test]
#[ignore = "uses the installed party and turn battle schedule"]
fn simultaneous_turns_start_at_left_and_pass_in_portrait_order() {
    let mut w = setup();
    let mut layer = Screen::new("turnbattle");
    layer.kind = ScreenKind::Modal;
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers.screens.insert("turnbattle".into(), layer);
    layers.order.push("turnbattle".into());
    w.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    w.resource_mut::<Party>().active = 3;
    w.run_schedule(Update);
    for c in &mut w.resource_mut::<ActiveSave>().party.characters {
        c.recovery_delay = 2;
    }
    for _ in 0..17 {
        w.run_schedule(FixedUpdate);
    }
    for index in 0..4 {
        assert_eq!(w.resource::<Party>().active, index);
        w.write_message(turns::Command::Pass);
        w.run_schedule(Update);
    }
}

#[test]
#[ignore = "uses the installed monster profile and fixed AI schedule"]
fn a_long_chase_step_cannot_skip_a_thin_door() {
    use crate::mm6::game::map::{collision::CollisionWall, indoor::DoorColliders};
    let mut w = setup();
    let id = add(&mut w, "Goblin", 600.);
    w.get_mut::<Actor>(id).unwrap().move_speed = 500.;
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(750));
    *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    let wall = CollisionWall::new(
        Vec3::X,
        400.,
        &[
            Vec3::new(400., -500., -2000.),
            Vec3::new(400., 500., 2000.),
            Vec3::new(400., 500., -2000.),
        ],
    );
    w.insert_resource(DoorColliders {
        walls: vec![wall],
        ..default()
    });
    w.run_schedule(FixedUpdate);
    let at = w.get::<Transform>(id).unwrap().translation;
    assert!(at.x >= 432. && at.x < 600., "{at:?}");
    assert!(at.z.abs() > 1., "blocked actor should sidestep");
}

#[test]
#[ignore = "uses the installed monster profile and fixed AI schedule"]
fn pursuit_waits_for_head_clearance_under_lifting_doors() {
    use crate::mm6::game::map::{
        collision::{CollisionTriangle, CollisionWall},
        indoor::DoorColliders,
    };
    // The test actor's center is y=0. Either the vertical gate or its
    // horizontal underside alone must stop it until the whole body fits.
    let gate = |y: f32, underside: bool| {
        let a = Vec3::new(400., y, -2000.);
        let b = a.with_z(2000.);
        let mut doors = DoorColliders::default();
        if underside {
            doors
                .dynamic_ceilings
                .push(CollisionTriangle::new(a, b, a - 32. * Vec3::X));
        } else {
            doors
                .walls
                .push(CollisionWall::new(Vec3::X, 400., &[a, b, a + 500. * Vec3::Y]));
        }
        doors
    };
    for underside in [false, true] {
        let mut w = setup();
        let id = add(&mut w, "Goblin", 600.);
        let height = w.get::<Actor>(id).unwrap().sprite_half_height;
        w.get_mut::<Actor>(id).unwrap().move_speed = 500.;
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(750));
        *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
        w.insert_resource(gate(height - 1., underside));
        w.run_schedule(FixedUpdate);
        let at = w.get::<Transform>(id).unwrap().translation;
        assert!(at.x >= 432. && at.x < 600., "{at:?} underside {underside}");
        w.insert_resource(gate(height + 1., underside));
        w.run_schedule(FixedUpdate);
        assert!(w.get::<Transform>(id).unwrap().translation.x < 400.);
    }
}

#[test]
#[ignore = "uses the installed MM6 peasant profiles"]
fn faction_alert_hit_and_death_do_not_chain_or_charge_for_witnesses() {
    use crate::mm6::game::state::WorldState;
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    w.init_resource::<WorldState>();
    let victim = add(&mut w, "PeasantF1", 0.);
    let neighbor = add(&mut w, "PeasantM1", 4095.);
    let outside = add(&mut w, "PeasantF2", 4096.);
    let unrelated = add(&mut w, "Goblin", 20.);
    let frozen = add(&mut w, "PeasantF2", 100.);
    w.get_mut::<Actor>(frozen).unwrap().effects.paralyze_until(u64::MAX);
    for id in [victim, neighbor, outside, unrelated, frozen] {
        w.get_mut::<Actor>(id).unwrap().set_hostile(false);
    }
    w.get_mut::<Actor>(neighbor).unwrap().group_id = 71;
    w.run_system_once(move |mut commands: Commands, mut actors: Query<&mut Actor>| {
        actors
            .get_mut(victim)
            .unwrap()
            .take_party_hit(victim, damage::PartyHit::Direct(1), None, &mut commands);
    })
    .unwrap();
    let alerted = |w: &World, id| w.get::<Actor>(id).unwrap().at_full_hostility();
    assert!(alerted(&w, victim) && alerted(&w, neighbor));
    assert!(!alerted(&w, outside) && !alerted(&w, unrelated));
    w.write_message(KillActorEvent(neighbor));
    w.run_schedule(PostUpdate);
    assert!(alerted(&w, outside));
    assert!(!alerted(&w, unrelated) && !alerted(&w, frozen));
    assert_eq!(w.resource::<WorldState>().game_vars.reputation, -50);
}

fn dead_end() -> (World, Entity) {
    use crate::mm6::game::map::{collision::CollisionWall, indoor::DoorColliders};
    let mut w = setup();
    let id = add(&mut w, "Goblin", 700.);
    *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    let wall = |normal: Vec3, a: Vec3, b: Vec3| {
        CollisionWall::new(
            normal,
            normal.dot(a),
            &[a - 500. * Vec3::Y, b + 500. * Vec3::Y, b - 500. * Vec3::Y],
        )
    };
    let a = Vec3::new(500., 0., -150.);
    let b = Vec3::new(500., 0., 150.);
    w.insert_resource(DoorColliders {
        walls: vec![
            wall(Vec3::X, a, b),
            wall(Vec3::Z, a, a + 400. * Vec3::X),
            wall(Vec3::Z, b, b + 400. * Vec3::X),
        ],
        ..default()
    });
    (w, id)
}

#[test]
#[ignore = "uses the installed MM6 goblin profile"]
fn opening_a_door_shortens_an_active_detour() {
    use crate::mm6::game::map::indoor::DoorColliders;
    let (mut w, id) = dead_end();
    let x = |w: &World| w.get::<Transform>(id).unwrap().translation.x;
    let mut reached_wall = false;
    for _ in 0..100 {
        w.run_schedule(FixedUpdate);
        reached_wall |= x(&w) < 550.;
        if reached_wall && x(&w) > 610. {
            break;
        }
    }
    assert!(reached_wall && x(&w) > 610.);
    w.resource_mut::<DoorColliders>().walls.remove(0);
    for _ in 0..48 {
        w.run_schedule(FixedUpdate);
    }
    assert!(x(&w) < 500., "still following the detour at {}", x(&w));
}

#[test]
#[ignore = "uses the installed MM6 goblin profile"]
fn pursuit_backs_out_of_a_dead_end_before_closing_to_melee() {
    let (mut w, id) = dead_end();
    let mut escaped = false;
    for _ in 0..500 {
        w.run_schedule(FixedUpdate);
        let at = w.get::<Transform>(id).unwrap().translation;
        escaped |= at.x >= 932.;
        if !escaped {
            assert!(at.x >= 532. && at.z.abs() <= 118.01, "cut through wall at {at:?}");
        }
        if at.xz().length() < 340. {
            assert!(escaped);
            return;
        }
    }
    panic!(
        "failed to reach party, last position {:?}",
        w.get::<Transform>(id).unwrap().translation
    );
}

#[test]
#[ignore = "uses the installed MM6 goblin profile"]
fn a_second_strike_during_flight_makes_the_monster_turn_and_fight() {
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    let id = add(&mut w, "Goblin", 700.);
    {
        let mut actor = w.get_mut::<Actor>(id).unwrap();
        actor.hp = 100;
        actor.max_hp = 100;
        actor.ai_type = MonsterAiType::Normal;
    }
    let hit = |w: &mut World, damage| {
        w.run_system_once(move |mut commands: Commands, mut actors: Query<&mut Actor>| {
            actors
                .get_mut(id)
                .unwrap()
                .take_party_hit(id, damage::PartyHit::Direct(damage), None, &mut commands);
        })
        .unwrap()
    };
    hit(&mut w, 90);
    w.run_schedule(FixedUpdate);
    let at = w.get::<Transform>(id).unwrap().translation.x;
    assert!(w.get::<Actor>(id).unwrap().fleeing && at > 700.);
    hit(&mut w, 0);
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<Actor>(id).unwrap().hp, 10);
    assert_eq!(w.get::<MonsterAiMode>(id), Some(&MonsterAiMode::Aggro));
    assert!(w.get::<Transform>(id).unwrap().translation.x < at);
}

#[test]
#[ignore = "uses the installed MM6 hit sequence"]
fn recoil_pauses_pursuit_without_restarting_or_cancelling_a_windup() {
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    let id = add(&mut w, "Goblin", 700.);
    w.get_mut::<Actor>(id).unwrap().sound_ids = [0, 0, 77, 0];
    w.get_mut::<Actor>(id).unwrap().decision_delay = 1.;
    let hit = |w: &mut World| {
        w.run_system_once(
            move |mut commands: Commands, mut actors: Query<(&mut Actor, &damage::CombatProfile)>| {
                let (mut actor, profile) = actors.get_mut(id).unwrap();
                actor.take_party_hit(id, damage::PartyHit::Direct(1), Some(profile), &mut commands)
            },
        )
        .unwrap()
    };
    assert!(hit(&mut w));
    let duration = w.get::<Actor>(id).unwrap().hit_remaining;
    assert_eq!(w.get::<Actor>(id).unwrap().decision_delay, 0.);
    assert!(duration > 1. / 32.);
    assert_eq!(w.get::<AnimationState>(id), Some(&AnimationState::Hit));
    w.run_schedule(FixedUpdate);
    assert!(!hit(&mut w));
    let cues: Vec<_> = w
        .resource_mut::<Messages<PlayOnceSoundEvent>>()
        .drain()
        .map(|cue| (cue.source, cue.sound_id))
        .collect();
    assert_eq!(cues, [(SoundSource::Actor(id), 77)]);
    assert!(w.get::<Actor>(id).unwrap().hit_remaining < duration);
    assert_eq!(w.get::<Transform>(id).unwrap().translation.x, 700.);
    for _ in 0..(duration * 32.).ceil() as usize + 2 {
        w.run_schedule(FixedUpdate);
    }
    assert!(w.get::<Transform>(id).unwrap().translation.x < 700.);
    let mut actor = w.get_mut::<Actor>(id).unwrap();
    actor.winding = Some(openmm_data::assets::monsters::combat::Choice::Primary);
    actor.attack_anim_remaining = 0.25;
    assert!(!hit(&mut w));
    let actor = w.get::<Actor>(id).unwrap();
    assert!(actor.winding.is_some() && actor.hit_remaining == 0.);
}

#[test]
#[ignore = "uses the installed MM6 goblin profile"]
fn pursuit_changes_floors_via_a_ramp_in_both_directions() {
    use crate::mm6::game::map::collision::{BuildingColliders, CollisionTriangle};
    let mut w = setup();
    let id = add(&mut w, "Goblin", 0.);
    *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    let mut scene = BuildingColliders::default();
    let eye = w.resource::<PlayerSettings>().eye_height;
    let mut strip = |x1: f32, x2: f32, z1: f32, z2: f32, h1: f32, h2: f32| {
        let a = Vec3::new(x1, h1 - eye, z1);
        let b = Vec3::new(x2, h2 - eye, z1);
        let c = b.with_z(z2);
        let d = a.with_z(z2);
        scene
            .floors
            .extend([CollisionTriangle::new(a, b, c), CollisionTriangle::new(a, c, d)]);
    };
    strip(-48., 384., -48., 48., 0., 0.);
    strip(384., 768., -48., 48., 0., 384.);
    strip(768., 856., -48., 240., 384., 384.);
    strip(-48., 768., 144., 240., 384., 384.);
    strip(-48., 48., -48., 144., 384., 384.);
    scene.build_grid();
    w.insert_resource(scene);
    for (from, to) in [(0., 384.), (384., 0.)] {
        w.get_mut::<Transform>(id).unwrap().translation = Vec3::Y * from;
        w.query_filtered::<&mut Transform, With<Player>>()
            .single_mut(&mut w)
            .unwrap()
            .translation = Vec3::Y * to;
        let mut crossed = false;
        let mut used_ramp = false;
        for _ in 0..600 {
            w.run_schedule(FixedUpdate);
            let at = w.get::<Transform>(id).unwrap().translation;
            // floor_height_at accepts up to 16 units at triangle seams.
            crossed |= at.x >= 768. - 16. && (65.0..128.0).contains(&at.z);
            used_ramp |= (160.0..224.0).contains(&at.y);
            if at.y > 1. && at.y < 383. {
                assert!((at.y - (at.x - 384.)).abs() < 1., "left ramp at {at:?}");
            }
            if (at.y - to).abs() < 1. && at.xz().length() < 340. {
                break;
            }
        }
        let at = w.get::<Transform>(id).unwrap().translation;
        assert!(
            crossed && used_ramp && (at.y - to).abs() < 1. && at.xz().length() < 340.,
            "from {from}, crossed {crossed}, used ramp {used_ramp}, ended at {at:?}"
        );
    }
}

#[test]
#[ignore = "uses the installed monster profile and fixed AI schedule"]
fn a_stun_impulse_cannot_skip_a_thin_door() {
    use crate::mm6::game::map::{collision::CollisionWall, indoor::DoorColliders};
    let mut w = setup();
    let id = add(&mut w, "Goblin", 480.);
    {
        let mut actor = w.get_mut::<Actor>(id).unwrap();
        actor.hit_remaining = 5.;
        actor.knockback = -Vec3::X * 500.;
    }
    *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    let wall = CollisionWall::new(
        Vec3::X,
        400.,
        &[
            Vec3::new(400., -500., -2000.),
            Vec3::new(400., 500., 2000.),
            Vec3::new(400., 500., -2000.),
        ],
    );
    w.insert_resource(DoorColliders {
        walls: vec![wall],
        ..default()
    });
    for _ in 0..12 {
        w.run_schedule(FixedUpdate);
    }
    let at = w.get::<Transform>(id).unwrap().translation;
    assert!(at.x >= 432. && at.x < 480., "{at:?}");
    assert_eq!(w.get::<Actor>(id).unwrap().knockback, Vec3::ZERO);
}

#[test]
#[ignore = "installed MM6 monster profiles"]
fn flying_pursuit_changes_height_over_water_and_respects_ceilings() {
    use crate::mm6::game::map::collision::{BuildingColliders, CollisionTriangle, WaterMap};
    let mut w = setup();
    let id = add(&mut w, "Goblin", 0.);
    let height = {
        let mut actor = w.get_mut::<Actor>(id).unwrap();
        actor.can_fly = true;
        actor.move_speed = 160.;
        actor.sprite_half_height
    };
    *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    w.get_mut::<Transform>(id).unwrap().translation.y = -600.;
    w.insert_resource(WaterMap {
        cells: vec![true; 128 * 128],
    });
    let y = -585. + height;
    let mut room = BuildingColliders::default();
    room.ceilings.push(CollisionTriangle::new(
        Vec3::new(-200., y, -200.),
        Vec3::new(0., y, 200.),
        Vec3::new(200., y, -200.),
    ));
    room.build_grid();
    w.insert_resource(room);
    for expected in [-590., -585., -585.] {
        w.run_schedule(FixedUpdate);
        assert!((w.get::<Transform>(id).unwrap().translation.y - expected).abs() < 0.01);
    }
}

#[test]
#[ignore = "installed MM6 monster profiles"]
fn pursuit_escapes_a_dead_end_for_a_distant_party() {
    let (mut w, id) = dead_end();
    let mut player = w.query_filtered::<&mut Transform, With<Player>>();
    player.single_mut(&mut w).unwrap().translation.x = -3000.;
    w.resource_mut::<GameTickConfig>().close_range_sq = 5000_f32.powi(2);
    for _ in 0..500 {
        w.run_schedule(FixedUpdate);
        if w.get::<Transform>(id).unwrap().translation.x < 300. {
            return;
        }
    }
    panic!("failed to escape: {:?}", w.get::<Transform>(id).unwrap().translation);
}

#[test]
#[ignore = "installed MM6 Ring of Fire book and peasant profiles"]
fn ring_of_fire_provokes_exposed_bystanders_but_respects_cover_and_paralysis() {
    use crate::mm6::{game::events::casting::Command, game::events::casting::learned_spell};
    let mut app = learned_spell(12, 306, 7, 30);
    app.init_resource::<PlayerSettings>();
    let w = app.world_mut();
    w.spawn((Player, Transform::default()));
    let mut bystander = |x: f32| {
        let id = add(w, "PeasantF1", x);
        let mut entity = w.entity_mut(id);
        entity.remove::<damage::CombatProfile>();
        entity.insert(GlobalTransform::from_translation(Vec3::X * x));
        let mut actor = entity.get_mut::<Actor>().unwrap();
        actor.hostile = false;
        actor.hp = 100;
        actor.max_hp = 100;
        id
    };
    let exposed = bystander(100.);
    let hidden = bystander(300.);
    let frozen = bystander(-100.);
    let far = bystander(-700.);
    w.get_mut::<Actor>(frozen).unwrap().effects.paralyze_until(u64::MAX / 2);
    w.insert_resource(OccluderFaces::new(vec![OccluderFaceInfo {
        normal: Vec3::X,
        plane_dist: 200.,
        vertices: [(-300., -300.), (300., -300.), (300., 300.), (-300., 300.)]
            .map(|(y, z)| Vec3::new(200., y, z))
            .to_vec(),
    }]));
    w.write_message(Command::Begin { caster: 0, id: 7 });
    app.update();
    let w = app.world();
    let hit = w.get::<Actor>(exposed).unwrap();
    assert!(hit.hostile && hit.hp < 100);
    for id in [hidden, frozen, far] {
        let actor = w.get::<Actor>(id).unwrap();
        assert!(!actor.hostile && actor.hp == 100, "{id:?}");
    }
}

#[test]
#[ignore = "uses installed MM6 party and actor records"]
fn ctrl_portrait_swaps_whole_records_and_yell_scatters_only_nearby_bystanders() {
    let mut w = setup();
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ControlRight);
    w.insert_resource(keys);
    let party = w.resource::<Party>();
    let original = party.members[0].name.clone();
    let saved = w.resource::<ActiveSave>().party.characters[0].name.clone();
    w.resource_mut::<ActiveSave>().party.characters[0].experience = 123456;
    w.write_message(turns::Command::Portrait(2));
    w.run_schedule(Update);
    let party = w.resource::<Party>();
    assert_eq!(party.active, 2);
    assert_eq!(party.members[2].name, original);
    let save = w.resource::<ActiveSave>();
    assert_eq!(save.party.characters[2].name, saved);
    assert_eq!(save.party.characters[2].experience, 123456);

    let near = add(&mut w, "Goblin", 200.);
    let far = add(&mut w, "Goblin", 512.);
    let hostile = add(&mut w, "Goblin", 200.);
    for id in [near, far] {
        w.get_mut::<Actor>(id).unwrap().set_hostile(false);
    }
    w.write_message(turns::Command::Yell);
    w.run_schedule(Update);
    assert!(w.get::<Actor>(near).unwrap().wander_target.x > 200.);
    for id in [far, hostile] {
        assert_eq!(*w.get::<AnimationState>(id).unwrap(), AnimationState::Idle);
    }
}

#[test]
#[ignore = "uses the installed goblin attack profile"]
fn goblin_melee_uses_native_diagonal_rounding() {
    let mut w = setup();
    // With radius 32 the last melee centre distance is 339. An extra
    // 18 units sideways leaves remainder 324, while 19 gives 361.
    let near = add(&mut w, "Goblin", 339.);
    let far = add(&mut w, "Goblin", 339.);
    for (id, z) in [(near, 18.), (far, 19.)] {
        w.get_mut::<Transform>(id).unwrap().translation.z = z;
        w.get_mut::<Actor>(id).unwrap().move_speed = 0.;
        *w.get_mut::<MonsterAiMode>(id).unwrap() = MonsterAiMode::Aggro;
    }
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(near).unwrap().attack_timer > 0.);
    assert_eq!(w.get::<Actor>(far).unwrap().attack_timer, 0.);
}

#[test]
#[ignore = "uses the installed MM6 monster profiles"]
fn native_spell_resumes_remaining_windup_and_releases_once() {
    use openmm_data::assets::{AIState, monsters::combat::Choice, provider::actors::SavedAction};
    let mut w = setup();
    let mage = add(&mut w, "Medusa", 800.);
    let profile = w.get::<damage::CombatProfile>(mage).unwrap().0;
    let mut mode = MonsterAiMode::Wander;
    let mut actor = w.get_mut::<Actor>(mage).unwrap();
    actor.resume_native_action(
        SavedAction {
            state: AIState::AttackingRanged3,
            remaining: 21,
            recovery: 234,
        },
        profile,
        &mut mode,
    );
    assert_eq!(mode, MonsterAiMode::Aggro);
    assert_eq!(actor.winding, Some(Choice::Spell));
    w.entity_mut(mage).insert((mode, AnimationState::Attacking));
    for _ in 0..5 {
        w.run_schedule(FixedUpdate);
    }
    let actor = w.get::<Actor>(mage).unwrap();
    assert_eq!(actor.attack_anim_remaining, 1. / 128.);
    assert_eq!(actor.attack_timer, 214. / 128.);
    assert_eq!(w.query::<&projectile::Flight>().iter(&w).count(), 0);
    for _ in 0..2 {
        w.run_schedule(FixedUpdate);
    }
    assert!(w.get::<Actor>(mage).unwrap().winding.is_none());
    assert_eq!(w.query::<&projectile::Flight>().iter(&w).count(), 1);
}

pub(super) fn enter_turns(w: &mut World, delay: i16) {
    let mut layers = w.resource_mut::<ScreenLayers>();
    let layer = crate::mm6::screens::load_screen("turnbattle").unwrap();
    layers.order.push(layer.id.clone());
    layers.screens.insert(layer.id.clone(), layer);
    w.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    w.run_schedule(Update);
    for c in &mut w.resource_mut::<ActiveSave>().party.characters {
        c.recovery_delay = delay;
    }
    for _ in 0..16 {
        w.run_schedule(FixedUpdate);
    }
}

#[test]
#[ignore = "uses installed MM6 actor and character profiles"]
fn tied_enemies_start_together_and_release_on_their_own_animation_ticks() {
    use crate::mm6::game::save::actors::Origin;
    let mut w = setup();
    let later = add(&mut w, "Goblin", 160.);
    let first = add(&mut w, "Goblin", 150.);
    w.entity_mut(first).insert(Origin::Placed(2));
    w.entity_mut(later).insert(Origin::Placed(7));
    enter_turns(&mut w, 2);
    for id in [later, first] {
        w.get_mut::<Actor>(id).unwrap().attack_timer = 1. / 128.;
    }
    w.get_mut::<damage::CombatProfile>(first).unwrap().0.animation_ticks = [8; 4];
    w.get_mut::<damage::CombatProfile>(later).unwrap().0.animation_ticks = [12; 4];
    let now = w.resource::<GameTime>().ticks();
    w.get_mut::<Actor>(later)
        .unwrap()
        .effects
        .control(81, 1, 1, now, Default::default(), || 0);
    for id in [first, later] {
        w.get_mut::<damage::CombatProfile>(id).unwrap().0.recovery = 90;
    }
    let delay = |w: &World| w.resource::<ActiveSave>().party.characters[0].recovery_delay;
    for frame in 0..=3 {
        w.run_schedule(FixedUpdate);
        assert_eq!(delay(&w), 1);
        for (id, duration) in [(first, 8), (later, 12)] {
            let actor = w.get::<Actor>(id).unwrap();
            assert_eq!(actor.winding.is_some(), frame * 4 < duration);
            assert_eq!(
                *w.get::<AnimationState>(id).unwrap() == AnimationState::Attacking,
                frame * 4 < duration
            );
            assert_eq!(
                actor.attack_anim_remaining,
                (duration - frame * 4).max(0i32) as f32 / 128.
            );
        }
    }
    w.run_schedule(FixedUpdate);
    assert!(w.resource::<Round>().awaiting_input(w.resource(), w.resource()));
    for (id, recovery) in [(first, 90.), (later, 180.)] {
        let actor = w.get::<Actor>(id).unwrap();
        assert!(actor.winding.is_none());
        assert_eq!(actor.attack_timer * 128., recovery - 1.);
    }
}

#[test]
#[ignore = "uses installed MM6 movement and death animation data"]
fn pursuit_spends_movement_and_death_finishes_while_choosing() {
    let mut w = normal_recovery_encounter();
    let start = w.resource::<GameTime>().ticks();
    let walker = add(&mut w, "Goblin", 1400.);
    w.get_mut::<Actor>(walker).unwrap().move_speed = 150.;
    let slain = add(&mut w, "Goblin", 800.);
    enter_turns(&mut w, 2);
    for id in [walker, slain] {
        w.get_mut::<Actor>(id).unwrap().attack_timer = 110. / 128.;
    }
    let x = |w: &World| w.get::<Transform>(walker).unwrap().translation.x;
    let after_move = x(&w);
    assert_eq!(after_move, 1400. - 16. * 15.);
    w.run_schedule(FixedUpdate);
    assert!(w.resource::<Round>().awaiting_input(w.resource(), w.resource()));
    w.write_message(KillActorEvent(slain));
    w.run_schedule(PostUpdate);
    assert_eq!(*w.get::<AnimationState>(slain).unwrap(), AnimationState::Dying);
    for _ in 0..128 {
        w.run_schedule(FixedUpdate);
    }
    assert_eq!(*w.get::<AnimationState>(slain).unwrap(), AnimationState::Dead);
    assert!(w.get::<combat::ActorDead>(slain).is_some());
    assert_eq!(x(&w), after_move);
    assert_eq!(w.resource::<GameTime>().ticks() - start, 0);
    for _ in 0..4 {
        w.write_message(turns::Command::Pass);
        w.run_schedule(Update);
    }
    w.run_schedule(FixedUpdate);
    assert_eq!(x(&w), after_move);
    w.run_schedule(FixedUpdate);
    assert_eq!(w.resource::<GameTime>().ticks() - start, 426);
    assert_eq!(x(&w), after_move - 15.);
}

#[test]
#[ignore = "uses the installed MM6 party and goblin profile"]
fn turn_click_targets_hostiles_only_on_a_ready_turn() {
    use crate::mm6::game::{interaction::MonsterInteractable, player::PlayerCamera, sprites::loading::SpriteSheet};
    let mut w = setup_app(true);
    let enemy = add(&mut w, "Goblin", 0.);
    let at = Vec3::NEG_Z * 800.;
    w.entity_mut(enemy).insert((
        Transform::from_translation(at),
        GlobalTransform::from_translation(at),
        Visibility::Inherited,
        MonsterInteractable { name: "Goblin".into() },
        SpriteSheet::new(vec![], vec![(120., 160.)], vec![]),
    ));
    w.spawn((PlayerCamera, Camera::default(), GlobalTransform::IDENTITY));
    enter_turns(&mut w, 2);
    w.get_mut::<Actor>(enemy).unwrap().attack_timer = 3. / 128.;
    let click = |w: &mut World| {
        let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
        mouse.reset_all();
        mouse.press(MouseButton::Left);
        w.run_schedule(Update);
    };
    let delay = |w: &World| w.resource::<ActiveSave>().party.characters[0].recovery_delay;
    click(&mut w);
    assert_eq!(delay(&w), 2);
    w.run_schedule(FixedUpdate);
    assert_eq!(delay(&w), 0);
    w.get_mut::<Actor>(enemy).unwrap().hostile = false;
    click(&mut w);
    assert_eq!(delay(&w), 0);
    w.get_mut::<Actor>(enemy).unwrap().hostile = true;
    click(&mut w);
    assert!(delay(&w) > 0);
}

#[test]
#[ignore = "uses installed MM6 turn and attack profiles"]
fn final_tick_party_tie_precedes_enemy_and_clock_rollover() {
    let mut w = setup();
    let id = add(&mut w, "Goblin", 400.);
    w.get_mut::<Actor>(id).unwrap().move_speed = 150.;
    let start = w.resource::<GameTime>().ticks();
    enter_turns(&mut w, 100);
    assert_eq!(w.get::<Transform>(id).unwrap().translation.x, 295.);
    w.get_mut::<Actor>(id).unwrap().attack_timer = 100. / 128.;
    w.get_mut::<damage::CombatProfile>(id).unwrap().0.animation_ticks = [8; 4];
    w.run_schedule(FixedUpdate);
    for _ in 0..4 {
        assert!(w.resource::<Round>().awaiting_input(w.resource(), w.resource()));
        assert!(w.get::<Actor>(id).unwrap().winding.is_none());
        w.write_message(turns::Command::Pass);
        w.run_schedule(Update);
        w.run_schedule(FixedUpdate);
    }
    assert_eq!(w.get::<Actor>(id).unwrap().attack_anim_remaining, 4. / 128.);
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(id).unwrap().winding.is_none());
    assert_eq!(w.resource::<GameTime>().ticks(), start);
    w.run_schedule(FixedUpdate);
    assert_eq!(w.resource::<GameTime>().ticks(), start + 426);
}

#[test]
#[ignore = "installed MM6 attack profiles and monster voices"]
fn monster_voices_start_once_per_attack_and_death() {
    let mut w = setup();
    let mut voices = Vec::new();
    for (name, x) in [("Bat", 120.), ("Archer", 800.)] {
        let id = add(&mut w, name, x);
        let profile = w.get::<damage::CombatProfile>(id).unwrap().0;
        let slots = w
            .resource::<GameAssets>()
            .data()
            .monlist
            .get(profile.monster_id as usize - 1)
            .unwrap()
            .sound_ids;
        w.get_mut::<Actor>(id).unwrap().sound_ids = slots;
        voices.push((id, slots));
    }
    for tick in 1..=8 {
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
    }
    for &(id, _) in &voices {
        w.write_message(KillActorEvent(id));
    }
    w.run_schedule(PostUpdate);
    let events: Vec<_> = w.resource_mut::<Messages<PlayOnceSoundEvent>>().drain().collect();
    for (id, slots) in voices {
        let heard: Vec<_> = events
            .iter()
            .filter(|e| e.source == SoundSource::Actor(id))
            .map(|e| e.sound_id)
            .collect();
        assert_eq!(heard, [u32::from(slots[0]), u32::from(slots[1])]);
    }
}

#[test]
#[ignore = "installed MM6 goblin profile"]
fn realtime_pursuit_uses_double_walk_speed_up_to_native_cap() {
    for (walk, expected) in [(160., 10.), (800., 31.25)] {
        let mut w = setup();
        let id = add(&mut w, "Goblin", 800.);
        w.get_mut::<Actor>(id).unwrap().move_speed = walk;
        w.run_schedule(FixedUpdate);
        assert_eq!(w.get::<Transform>(id).unwrap().translation.x, 800. - expected);
    }
}

#[test]
#[ignore = "installed MM6 goblin profile"]
fn dungeon_pack_responds_to_contact_before_passing_through_a_neighbor() {
    let mut w = setup();
    let front = add(&mut w, "Goblin", 700.);
    let back = add(&mut w, "Goblin", 775.);
    w.get_mut::<Actor>(back).unwrap().move_speed = 160.;
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Transform>(front).unwrap().translation.x < 700.);
    assert!(w.get::<Actor>(back).unwrap().decision_delay > 0.);
    assert!(w.get::<Transform>(back).unwrap().translation.x >= 775.);
}

#[test]
#[ignore = "installed MM6 goblin profile"]
fn short_draw_distance_does_not_freeze_a_nearby_enemy() {
    let mut w = setup();
    w.resource_mut::<GameConfig>().draw_distance = 100.;
    let id = add(&mut w, "Goblin", 700.);
    w.get_mut::<Actor>(id).unwrap().attack_timer = 1.;
    w.run_schedule(FixedUpdate);
    assert_eq!(*w.get::<MonsterAiMode>(id).unwrap(), MonsterAiMode::Aggro);
    assert!(w.get::<Actor>(id).unwrap().attack_timer < 1.);
    assert!(w.get::<Transform>(id).unwrap().translation.x < 700.);
}

#[test]
#[ignore = "installed MM6 archer profile"]
fn distant_enemy_recovers_without_pursuing_or_attacking() {
    let mut w = setup();
    let id = add(&mut w, "Archer", 12000.);
    w.get_mut::<Actor>(id).unwrap().attack_timer = 0.25;
    for _ in 0..10 {
        w.run_schedule(FixedUpdate);
    }
    let actor = w.get::<Actor>(id).unwrap();
    assert_eq!(actor.attack_timer, 0.);
    assert!(actor.winding.is_none());
    assert_eq!(w.get::<Transform>(id).unwrap().translation.x, 12000.);
}

#[test]
#[ignore = "uses the installed MM6 goblin profile"]
fn morale_waits_until_the_committed_attack_releases() {
    let mut w = setup();
    let id = add(&mut w, "Goblin", 200.);
    w.run_schedule(FixedUpdate);
    {
        let mut actor = w.get_mut::<Actor>(id).unwrap();
        assert!(actor.winding.is_some());
        actor.ai_type = MonsterAiType::Normal;
        actor.max_hp = 100;
        actor.hp = 10;
        actor.attack_anim_remaining = 2. / 32.;
    }
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(id), Some(&MonsterAiMode::Aggro));
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(id).unwrap().winding.is_none());
    w.run_schedule(FixedUpdate);
    assert!(w.get::<Actor>(id).unwrap().fleeing);
}

#[test]
#[ignore = "installed MM6 New Sorpigal geometry and goblin profile"]
fn balcony_pursuit_uses_the_guild_corridor() {
    use crate::mm6::game::map::collision::{TerrainHeightMap, build_outdoor_colliders};
    let mut w = setup();
    let assets = w.resource::<GameAssets>().assets();
    let map = openmm_data::odm::Odm::load(assets, "oute3.odm").unwrap();
    let [x, y, z] = map.spawn_points[52].position;
    w.insert_resource(build_outdoor_colliders(&map.bsp_models));
    w.insert_resource(TerrainHeightMap {
        heights: map.height_map.to_vec(),
    });
    let id = add(&mut w, "Goblin", x as f32);
    let eye = w.resource::<PlayerSettings>().eye_height;
    // The padded goblin sprite is wider than the 128-unit doorway.
    let mut actor = w.get_mut::<Actor>(id).unwrap();
    actor.collision_radius = 88.75;
    actor.sprite_half_height = 144.5;
    actor.attack_range = MELEE + 56.;
    let start = Vec3::new(x as f32, z as f32 + actor.sprite_half_height, -y as f32);
    w.get_mut::<Transform>(id).unwrap().translation = start;
    let player = w.query_filtered::<Entity, With<Player>>().single(&w).unwrap();
    // Acquire the party on the balcony, then follow it down to the street.
    w.get_mut::<Transform>(player).unwrap().translation = Vec3::new(-14100., 832. + eye, 894.);
    w.run_schedule(FixedUpdate);
    assert_eq!(w.get::<MonsterAiMode>(id), Some(&MonsterAiMode::Aggro));
    w.get_mut::<Transform>(player).unwrap().translation = Vec3::new(-13632., 576. + eye, -40.);
    let mut entered = false;
    for tick in 1..=480 {
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
        let at = w.get::<Transform>(id).unwrap().translation;
        if !entered && at.z < 584. {
            assert!((-14296.0..=-14248.0).contains(&at.x), "crossed a solid wall at {at:?}");
            entered = true;
        }
        if at.z < 320. {
            w.get_mut::<Transform>(player).unwrap().translation.z = -400.;
        }
        if at.z < 72. {
            assert!(entered && at.x > -13696. && at.x < -13568. && at.y < 740., "{at:?}");
            return;
        }
    }
    panic!("failed to escape: {:?}", w.get::<Transform>(id).unwrap().translation);
}
