//! Exercise the combat -> Hive -> EVT -> native checkpoint path.
use super::*;
use crate::mm6::game::{
    actors::{Actor, KillActorEvent, ai::MonsterAiPlugin, combat::monster_die_system, projectile},
    events::hive::Boss,
    map::indoor,
    player::{Player, party::turns},
    save::actors::LiveActors,
    spawn::SpawnCtx,
    state::tick::GameTickConfig,
    ui::Ending,
};
use bevy::ecs::system::RunSystemOnce;
use openmm_data::{blv::Blv, dlv::Dlv};

pub(super) fn enter(mut app: App) -> App {
    app.add_message::<KillActorEvent>()
        .add_systems(PostUpdate, monster_die_system);
    spawn_bosses(app)
}

fn spawn_bosses(mut app: App) -> App {
    visit(&mut app, "hive.blv");
    load_roster(app.world_mut());
    app
}

fn load_roster(world: &mut World) {
    let game = world.resource::<GameAssets>();
    let blv = Blv::load(game.assets(), "hive.blv").unwrap();
    let dlv = Dlv::new(game.assets(), "hive.blv", blv.door_count, blv.doors_data_size).unwrap();
    let roster =
        openmm_data::assets::Actors::from_raw_actors(game.assets(), "hive.blv", &dlv.actors, None, game.data())
            .unwrap();
    assert_eq!(roster.get_actors().len(), 2);
    let mut ctx = SpawnCtx {
        actors: world
            .resource::<ActiveSave>()
            .actors_on(&world.resource::<WorldState>().map.name),
        game_assets: game,
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let mut queue = bevy::ecs::world::CommandQueue::default();
    indoor::spawn_indoor_monsters(
        &mut Commands::new(&mut queue, world),
        &mut ctx,
        world.resource(),
        Some(&roster),
        None,
    );
    queue.apply(world);
    let mut bosses = world.query::<(
        &Boss,
        &crate::mm6::game::actors::Actor,
        &crate::mm6::game::actors::damage::CombatProfile,
    )>();
    let vars = &world.resource::<WorldState>().game_vars;
    for boss in [Boss::Reactor, Boss::Queen] {
        assert_eq!(
            bosses.iter(world).filter(|(b, ..)| **b == boss).count(),
            usize::from(!vars.has_qbit(boss.bit()))
        );
    }
    for (boss, actor, profile) in bosses.iter(world) {
        assert!(actor.hostile && actor.aggro_range > 0.);
        assert_eq!(profile.0.experience, 11000);
        if *boss == Boss::Queen {
            assert!(profile.0.spell.is_some());
        }
    }
    let mut doors = indoor::build_blv_doors(&dlv.doors);
    world
        .resource::<ActiveSave>()
        .restore_doors(&world.resource::<WorldState>().map.name, &mut doors);
    world.insert_resource(doors);
    battle::sync_positions(world);
}
pub(super) fn kill(app: &mut App, boss: Boss) {
    let w = app.world_mut();
    let (e, _) = w.query::<(Entity, &Boss)>().iter(w).find(|(_, b)| **b == boss).unwrap();
    w.write_message(KillActorEvent(e));
    w.write_message(KillActorEvent(e));
    app.update();
}
#[test]
#[ignore = "uses the installed Hive and campaign data"]
fn hive_reactor_and_queen_survive_checkpoints_and_exit_consumes_ritual() {
    let mut app = enter(campaign());
    supply(&mut app, 544);
    let player = app
        .world_mut()
        .spawn((Player, Transform::from_xyz(0., -2100., 0.)))
        .id();
    app.world_mut().resource_mut::<Party>().members[0].conditions = 1 << 14;
    kill(&mut app, Boss::Reactor);
    for (id, action) in openmm_data::assets::provider::monster::hive::DOORS {
        use openmm_data::blv::DoorState;
        let door = app
            .world()
            .resource::<indoor::BlvDoors>()
            .doors
            .iter()
            .find(|d| d.door_id == id)
            .unwrap();
        assert_eq!(matches!(door.state, DoorState::Opening | DoorState::Open), action == 0);
    }
    assert_eq!(
        app.world().get::<Transform>(player).unwrap().translation,
        Vec3::new(3328., -2100., -25920.)
    );
    assert_eq!(app.world().resource::<Party>().members[0].conditions, 0);
    reload(&mut app);
    let world = app.world().resource::<WorldState>();
    let map = world.map.name.to_string();
    assert!(world.game_vars.has_qbit(180));
    assert_eq!(world.game_vars.summons[&map].len(), 16);
    assert_eq!(world.game_vars.item_count(544), 1);
    map_event(&mut app, 60);
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(237));
    kill(&mut app, Boss::Queen);
    app.world_mut().resource_mut::<WorldState>().game_vars.set_qbit(198);
    reload(&mut app);
    map_event(&mut app, 60);
    assert_eq!(
        app.world().resource::<UiState>().mode,
        UiMode::Ending(Ending::start(true))
    );
    reload(&mut app);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert!(vars.has_qbit(202) && vars.has_qbit(237) && !vars.has_qbit(198));
    assert_eq!(vars.summons[&map].len(), 16);
    assert_eq!(vars.item_count(544), 0);
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .characters
            .iter()
            .all(|c| c.has_award(36))
    );
}

#[test]
#[ignore = "uses the installed Hive and campaign data"]
fn hive_missing_ritual_loses_at_reactor_or_exit() {
    for boss in [Boss::Reactor, Boss::Queen] {
        let mut app = enter(campaign());
        kill(&mut app, boss);
        if boss == Boss::Queen {
            map_event(&mut app, 60);
        }
        assert_eq!(
            app.world().resource::<UiState>().mode,
            UiMode::Ending(Ending::start(false))
        );
        let v = &app.world().resource::<WorldState>().game_vars;
        assert!(!v.has_qbit(180) && !v.has_qbit(237));
    }
}

fn boss_id(w: &mut World, boss: Boss) -> Entity {
    w.query::<(Entity, &Boss)>()
        .iter(w)
        .find(|(_, b)| **b == boss)
        .unwrap()
        .0
}

/// Recreate the actors from the saved records. Leaving the same entities
/// alive would hide missing HP, aggression and pending attack data.
fn checkpoint(app: &mut App) {
    let w = app.world_mut();
    w.run_system_once(
        |mut save: ResMut<ActiveSave>, world: Res<WorldState>, actors: LiveActors, doors: Res<indoor::BlvDoors>| {
            save.session.actors.record(&world.map.name, &actors);
            save.record_doors(&world.map.name, &doors);
        },
    )
    .unwrap();
    let ids: Vec<_> = w.query_filtered::<Entity, With<Boss>>().iter(w).collect();
    for id in ids {
        w.despawn(id);
    }
    let (player, &camera) = w
        .query_filtered::<(Entity, &Transform), With<Player>>()
        .single(w)
        .unwrap();
    let height = w.resource::<PlayerSettings>().eye_height;
    reload_at(app, &camera, height);
    let w = app.world_mut();
    let save = w.resource::<ActiveSave>();
    let eye = save.spawn_position + Vec3::Y * height;
    assert!(eye.distance(camera.translation) < 2., "camera moved across Hive reload");
    let yaw = save.spawn_yaw;
    *w.get_mut::<Transform>(player).unwrap() =
        Transform::from_translation(eye).with_rotation(Quat::from_rotation_y(yaw));
    load_roster(w);
}

fn arena(app: App) -> (App, Entity) {
    let mut app = spawn_bosses(app);
    let player = battle::stage(&mut app);
    (app, player)
}

fn face_boss(w: &mut World, player: Entity, boss: Boss) -> Entity {
    let target = boss_id(w, boss);
    battle::face(w, player, target);
    target
}

fn enable_enemies(app: &mut App) {
    app.add_plugins(MonsterAiPlugin).init_resource::<GameTickConfig>();
    #[cfg(feature = "perf_log")]
    app.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
}

fn enemy_frame(w: &mut World, tick: u32) {
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(1. / 32.));
    w.resource_mut::<GameTickConfig>().tick = tick;
    w.run_schedule(FixedUpdate);
    battle::sync_positions(w);
}

/// Keep the same campaign through both fights. The only interruption is a
/// native checkpoint after first blood, once transient shots have landed.
pub(super) fn battle(app: App) -> App {
    let (mut app, player) = arena(app);
    use crate::mm6::game::save::expedition;
    expedition::prepare(app.world_mut());
    let mut walker = expedition::Walker::attach(app.world_mut(), player);
    app.add_plugins(crate::mm6::game::actors::physics::ActorPhysicsPlugin)
        .init_resource::<Assets<Mesh>>()
        .add_systems(FixedUpdate, indoor::door_animation_system);
    enable_enemies(&mut app);
    let mut tick = 0;
    for boss in [Boss::Reactor, Boss::Queen] {
        let start = tick;
        let mut countered = false;
        let mut right = true;
        let w = app.world_mut();
        let mut target = boss_id(w, boss);
        if boss == Boss::Reactor {
            // Stage on the approach floor, one step below the dais. The
            // Reactor's death event alone moves us into the Queen's room.
            let feet = Vec3::new(4416., -2256., -21505.);
            let height = w.resource::<PlayerSettings>().eye_height;
            w.get_mut::<Transform>(player).unwrap().translation = feet + Vec3::Y * height;
        }
        let before = w.resource::<Party>().members.each_ref().map(|m| m.experience);
        let mut resumed = false;
        for _ in 0..32 * 180 {
            let w = app.world_mut();
            let actor = w.get::<Actor>(target).unwrap();
            let (hp, max_hp) = (actor.hp, actor.max_hp);
            let standing = (0..4).filter(|&i| w.resource::<Party>().capable(i)).count();
            assert!(
                standing > 0,
                "{boss:?} wiped the party after {} ticks with {hp} HP left",
                tick - start
            );
            if hp == 0 {
                assert!(
                    w.resource::<WorldState>().game_vars.has_qbit(boss.bit()),
                    "{boss:?} died without completing its quest event"
                );
                println!(
                    "HIVE DUEL {boss:?} boss defeated after {} ticks, {hp} boss HP, {standing} members standing, attack windup observed {countered}",
                    tick - start
                );
                break;
            }
            let saving = !resumed && hp < max_hp;
            if saving && w.query::<&projectile::Flight>().iter(w).next().is_none() {
                let delays = w
                    .resource::<ActiveSave>()
                    .party
                    .characters
                    .each_ref()
                    .map(|c| c.recovery_delay);
                checkpoint(&mut app);
                let w = app.world_mut();
                target = boss_id(w, boss);
                assert_eq!(w.get::<Actor>(target).unwrap().hp, hp);
                assert_eq!(
                    w.resource::<ActiveSave>()
                        .party
                        .characters
                        .each_ref()
                        .map(|c| c.recovery_delay),
                    delays
                );
                resumed = true;
                continue;
            }
            tick += 1;
            enemy_frame(w, tick);
            // Strafe across each approach to evade aimed shots.
            // Re-aim after the movement step, including while draining flights.
            let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            {
                let x = w.get::<Transform>(player).unwrap().translation.x;
                let (left, end) = match boss {
                    Boss::Reactor => (4110., 4722.),
                    Boss::Queen => (2980., 3650.),
                };
                if x < left || x > end {
                    right = x < left;
                }
                let running = w.resource::<WorldState>().player.is_running;
                let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
                if !running {
                    keys.press(KeyCode::ShiftLeft);
                }
                keys.press(KeyCode::ControlLeft);
                keys.press(if right { KeyCode::ArrowRight } else { KeyCode::ArrowLeft });
                w.get_mut::<Transform>(player).unwrap().rotation = Quat::IDENTITY;
            }
            walker.advance(w);
            countered |= w.get::<Actor>(target).unwrap().winding.is_some();
            if saving {
                app.update();
                continue;
            }
            let at = w.get::<Transform>(target).unwrap().translation;
            w.get_mut::<Transform>(player).unwrap().look_at(at, Vec3::Y);
            // The Reactor resists physical attacks. Prefer a ready blaster user
            // through the normal portrait command, leaving other turns to rotation.
            if let Some(i) = w
                .resource::<ActiveSave>()
                .party
                .characters
                .iter()
                .enumerate()
                .find_map(|(i, c)| {
                    (c.recovery_delay <= 0 && c.has_blaster() && w.resource::<Party>().capable(i)).then_some(i)
                })
            {
                w.write_message(turns::Command::Select(i));
            }
            w.write_message(turns::Command::Attack(None));
            app.update();
        }

        assert!(resumed, "no mid-battle checkpoint for {boss:?}");
        assert_eq!(app.world().get::<Actor>(target).unwrap().hp, 0, "boss survived");
        checkpoint(&mut app);
        let party = app.world().resource::<Party>();
        assert!(party.members.iter().zip(before).any(|(m, xp)| m.experience > xp));
    }
    walker.finish(app.world_mut());
    app.world_mut().remove_resource::<State<GameState>>();
    app
}

#[test]
#[ignore = "uses the installed Hive bosses and Quick Start party"]
fn hive_counterattacks_survive_windup_and_party_damage_reloads() {
    for boss in [Boss::Reactor, Boss::Queen] {
        let (mut app, player) = arena(campaign());
        enable_enemies(&mut app);
        let mut target = face_boss(app.world_mut(), player, boss);
        let health = |w: &World| w.resource::<Party>().members.each_ref().map(|m| (m.hp, m.conditions));
        let before = health(app.world());
        let mut resumed = false;
        let mut damaged = false;
        for tick in 1..=32 * 60 {
            let w = app.world_mut();
            enemy_frame(w, tick);
            let actor = w.get::<Actor>(target).unwrap();
            if !resumed && let Some(choice) = actor.winding {
                let remaining = actor.attack_anim_remaining;
                checkpoint(&mut app);
                let w = app.world_mut();
                target = boss_id(w, boss);
                let actor = w.get::<Actor>(target).unwrap();
                assert_eq!(actor.winding, Some(choice));
                assert_eq!(actor.attack_anim_remaining, remaining);
                resumed = true;
            }
            app.update();
            let after = health(app.world());
            if before.iter().zip(after).any(|(old, now)| old.0 > now.0) {
                assert!(resumed, "damage before {boss:?} began an attack");
                checkpoint(&mut app);
                assert_eq!(health(app.world()), after);
                damaged = true;
                break;
            }
        }
        assert!(damaged, "no incoming damage from {boss:?}");
    }
}
