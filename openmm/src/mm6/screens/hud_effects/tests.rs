use super::*;
use crate::mm6::game::ui::UiMode;

fn hud_app() -> App {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::new_campaign(&assets).unwrap();
    let mut app = App::new();
    let mut images = Assets::default();
    spawn(
        &mut app.world_mut().commands(),
        &ScreenLayer("ingame".into()),
        &mut UiAssets::default(),
        &assets,
        &mut images,
        &GameConfig::default(),
    );
    app.world_mut().flush();
    app.insert_resource(save)
        .insert_resource(images)
        .init_resource::<GameTime>()
        .init_resource::<UiState>()
        .init_resource::<ScreenLayers>()
        .init_resource::<WorldState>()
        .init_resource::<Time>()
        .add_systems(Update, update);
    app
}

#[test]
#[ignore = "installed MM6 HUD artwork and party template"]
fn hud_effects_follow_counters_and_saved_buffs() {
    let mut app = hud_app();
    let mut save = app.world_mut().remove_resource::<ActiveSave>().unwrap();
    let clock = GameTime::default();
    let mut effects = app.world_mut().query::<&Effect>();
    assert_eq!(effects.iter(app.world()).count(), 12);
    for effect in effects.iter(app.world()) {
        match effect.animation.source {
            Source::Panel(kind) | Source::World(kind) => save.party.grant_buff(kind, 2, clock.total_minutes() + 1, 0),
            Source::Food | Source::Gold => {
                assert_eq!((effect.frames.len(), effect.animation.ticks()), (6, 48));
                assert_eq!(effect.animation.frame(8), Some(0));
                assert_eq!(effect.animation.frame(16), Some(1));
            }
        }
    }
    app.insert_resource(save);
    let mut visible = app.world_mut().query::<(&Visibility, &ImageNode)>();
    let mut count = |app: &App| {
        visible
            .iter(app.world())
            .filter(|(v, i)| **v != Visibility::Hidden && app.world().resource::<Assets<Image>>().contains(&i.image))
            .count()
    };
    app.update();
    assert_eq!(count(&app), 10);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::Building;
    app.update();
    assert_eq!(count(&app), 7);
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.world_mut().resource_mut::<GameTime>().advance_hours(1.);
    app.update();
    assert_eq!(count(&app), 0);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold += 1;
    app.update();
    assert_eq!(count(&app), 1);
}

#[test]
fn counter_changes_restart_the_flash_without_flashing_on_load() {
    let mut flash = Flash::default();
    assert_eq!(flash.elapsed(20, 0, 48), None);
    assert_eq!(flash.elapsed(21, 2, 48), Some(0));
    assert_eq!(flash.elapsed(21, 12, 48), Some(10));
    assert_eq!(flash.elapsed(19, 14, 48), Some(0));
    assert_eq!(flash.elapsed(19, 62, 48), None);
}

#[test]
#[ignore = "installed MM6 HUD artwork and party template"]
fn water_walk_has_one_indicator_and_only_animates_on_water() {
    use crate::mm6::game::{
        map::collision::WaterMap,
        player::{Player, PlayerPhysics, PlayerSettings, party::Party, update_water_walking},
    };
    use std::time::Duration;
    let mut app = hud_app();
    let now = app.world().resource::<GameTime>().total_minutes();
    app.world_mut()
        .resource_mut::<ActiveSave>()
        .party
        .grant_buff(PartyBuff::WaterWalk, 2, now + 120, 0);
    let mut party = Party::default();
    party.members[0].sp = 1;
    app.insert_resource(party)
        .insert_resource(WaterMap {
            cells: vec![false; 128 * 128],
        })
        .init_resource::<PlayerSettings>()
        .init_resource::<WaterWalking>()
        .add_systems(Update, update_water_walking.before(update));
    app.world_mut().spawn((
        Player,
        Transform::default(),
        PlayerPhysics {
            on_ground: true,
            ..default()
        },
    ));
    let mut query = app.world_mut().query::<(&Effect, &Visibility, &ImageNode)>();
    let mut step = |app: &mut App, on_water: bool, expected: WaterWalking| {
        app.world_mut().resource_mut::<WaterMap>().cells.fill(on_water);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(375));
        app.update();
        assert_eq!(*app.world().resource::<WaterWalking>(), expected);
        let mut boots = query
            .iter(app.world())
            .filter(|(effect, _, _)| effect.animation.source == Source::World(PartyBuff::WaterWalk));
        let (_, vis, image) = boots.next().unwrap();
        assert!(boots.next().is_none());
        assert_eq!(*vis, Visibility::Inherited);
        image.image.clone()
    };
    let idle = step(&mut app, false, WaterWalking::Ready);
    let moving = step(&mut app, true, WaterWalking::Walking);
    assert_ne!(moving, idle);
    assert_eq!(step(&mut app, false, WaterWalking::Ready), moving);
    app.world_mut().resource_mut::<GameTime>().advance_hours(0.5);
    assert_eq!(step(&mut app, true, WaterWalking::Inactive), moving);
    assert_eq!(app.world().resource::<Party>().members[0].sp, 0);
}

#[test]
#[ignore = "installed MM6 HUD artwork and party template"]
fn fly_animation_pauses_on_landing_and_resets_on_expiry() {
    let mut app = hud_app();
    let now = app.world().resource::<GameTime>().total_minutes();
    app.world_mut()
        .resource_mut::<ActiveSave>()
        .party
        .grant_buff(PartyBuff::Fly, 2, now + 1, 0);
    let mut query = app.world_mut().query::<(&Effect, &Visibility, &ImageNode)>();
    let mut step = |app: &mut App, flying: bool| {
        app.world_mut().resource_mut::<WorldState>().game_vars.flying = flying;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(150));
        app.update();
        let (_, v, i) = query
            .iter(app.world())
            .find(|(e, _, _)| e.animation.source == Source::World(PartyBuff::Fly))
            .unwrap();
        (*v == Visibility::Inherited).then(|| i.image.clone())
    };
    let idle = step(&mut app, false).unwrap();
    let flying = step(&mut app, true).unwrap();
    assert_ne!(idle, flying);
    assert_eq!(step(&mut app, false), Some(flying));
    app.world_mut().resource_mut::<GameTime>().advance_hours(1.);
    assert_eq!(step(&mut app, false), None);
    app.world_mut()
        .resource_mut::<ActiveSave>()
        .party
        .grant_buff(PartyBuff::Fly, 2, now + 120, 0);
    assert_eq!(step(&mut app, false), Some(idle));
}
