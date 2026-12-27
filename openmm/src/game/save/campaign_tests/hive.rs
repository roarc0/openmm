//! Exercise the combat -> Hive -> EVT -> native checkpoint path.
use super::*;
use crate::game::{
    actors::{KillActorEvent, combat::monster_die_system},
    events::hive::Boss,
    map::indoor,
    player::Player,
    spawn::SpawnCtx,
    ui::Ending,
};
use openmm_data::{blv::Blv, dlv::Dlv};

pub(super) fn enter(mut app: App) -> App {
    app.add_message::<KillActorEvent>()
        .add_systems(PostUpdate, monster_die_system);
    spawn_bosses(app)
}

fn spawn_bosses(mut app: App) -> App {
    visit(&mut app, "hive.blv");
    let game = app.world().resource::<GameAssets>();
    let blv = Blv::load(game.assets(), "hive.blv").unwrap();
    let dlv = Dlv::new(game.assets(), "hive.blv", blv.door_count, blv.doors_data_size).unwrap();
    let roster =
        openmm_data::assets::Actors::from_raw_actors(game.assets(), "hive.blv", &dlv.actors, None, game.data())
            .unwrap();
    assert_eq!(roster.get_actors().len(), 2);
    let mut ctx = SpawnCtx {
        actors: None,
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
        &mut Commands::new(&mut queue, app.world()),
        &mut ctx,
        app.world().resource(),
        Some(&roster),
        None,
    );
    queue.apply(app.world_mut());
    let world = app.world_mut();
    let mut bosses = world.query::<(
        &Boss,
        &crate::game::actors::Actor,
        &crate::game::actors::damage::CombatProfile,
    )>();
    assert_eq!(bosses.iter(world).count(), 2);
    for (boss, actor, profile) in bosses.iter(world) {
        assert!(actor.hostile && actor.aggro_range > 0.);
        assert_eq!(profile.0.experience, 11000);
        if *boss == Boss::Queen {
            assert!(profile.0.spell.is_some());
        }
    }
    app.insert_resource(indoor::build_blv_doors(&dlv.doors));
    app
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

/// Stage the party within striking distance. Use the normal attack, recovery,
/// death and reward systems. The focused tests above inject duplicate deaths
/// to check idempotence separately.
pub(super) fn battle(app: App) -> App {
    use crate::game::{
        actors::{Actor, combat::ActorCombatPlugin},
        player::party::turns::{self, Round},
        save::actors::LiveActors,
    };
    use crate::screens::runtime::{ScreenActions, ScreenLayers};
    use bevy::ecs::system::RunSystemOnce;

    let mut app = spawn_bosses(app);
    crate::game::actors::projectile::party_flights(&mut app);
    app.add_plugins(ActorCombatPlugin)
        .insert_resource(State::new(GameState::Game))
        .init_resource::<crate::system::config::GameConfig>()
        .init_resource::<Round>()
        .add_message::<turns::Command>()
        .add_message::<ScreenActions>()
        .add_systems(Update, turns::update);
    let w = app.world_mut();
    w.insert_resource(ScreenLayers::default());
    w.resource_mut::<UiState>().mode = UiMode::World;
    let player = w.spawn((Player, Transform::default())).id();
    for (pos, mut global) in w
        .query_filtered::<(&Transform, &mut GlobalTransform), With<Actor>>()
        .iter_mut(w)
    {
        *global = GlobalTransform::from(*pos);
    }
    for boss in [Boss::Reactor, Boss::Queen] {
        let w = app.world_mut();
        let (target, _, pos) = w
            .query::<(Entity, &Boss, &Transform)>()
            .iter(w)
            .find(|(_, b, _)| **b == boss)
            .unwrap();
        let at = pos.translation;
        let height = w.resource::<PlayerSettings>().eye_height;
        let actor = w.get::<Actor>(target).unwrap();
        let eye = at + Vec3::new(0., height - actor.sprite_half_height, actor.collision_radius + 80.);
        *w.get_mut::<Transform>(player).unwrap() = Transform::from_translation(eye).looking_at(at, Vec3::Y);
        let before = w.resource::<Party>().members.each_ref().map(|m| m.experience);
        for _ in 0..10000 {
            let w = app.world_mut();
            if w.get::<Actor>(target).unwrap().hp == 0 {
                break;
            }
            w.resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(250));
            w.write_message(turns::Command::Attack(Some(target)));
            app.update();
        }
        let w = app.world_mut();
        assert_eq!(w.get::<Actor>(target).unwrap().hp, 0, "boss survived");
        w.run_system_once(
            |mut save: ResMut<ActiveSave>, world: Res<WorldState>, actors: LiveActors| {
                save.session.actors.record(&world.map.name, &actors);
            },
        )
        .unwrap();
        reload(&mut app);
        let party = app.world().resource::<Party>();
        assert!(party.members.iter().zip(before).any(|(m, xp)| m.experience > xp));
    }
    app.world_mut().remove_resource::<State<GameState>>();
    app
}
