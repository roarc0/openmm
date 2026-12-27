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
    visit(&mut app, "hive.blv");
    app.add_message::<KillActorEvent>()
        .add_systems(PostUpdate, monster_die_system);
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
