//! Defeat owns the transition from gameplay through the loss movie to New Sorpigal.
use crate::mm6::{
    GameState,
    assets::GameAssets,
    game::{
        events::{
            EventQueue,
            reactions::{Kind, Reaction},
        },
        player::{
            MouseLookEnabled, Player, PlayerPhysics, PlayerSettings,
            party::{Party, creation::SplitMix64},
        },
        save::ActiveSave,
        state::{GameTime, WorldState},
        ui::{UiMode, UiState},
    },
    screens::runtime::ScreenLayers,
};
use bevy::prelude::*;
use openmm_data::{
    assets::global_text::Label,
    save::party::defeat::{ASLEEP, CHEATED_DEATH},
};

#[derive(Default, Resource, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    #[default]
    Playing,
    Movie,
    Returning,
}

pub(super) struct DefeatPlugin;
impl Plugin for DefeatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Phase>()
            .add_systems(PostUpdate, check.run_if(in_state(GameState::Game)))
            .add_systems(OnEnter(GameState::Game), arrival)
            .add_systems(OnEnter(GameState::Menu), |mut phase: ResMut<Phase>| {
                *phase = Phase::Playing
            });
    }
}

#[test]
#[ignore = "uses the installed new-game template"]
fn defeated_party_waits_for_the_movie_and_returns_exactly_once() {
    use crate::mm6::{
        game::save::slots::new_game_template,
        screens::{Screen, ScreenKind},
    };
    use crate::system::config::{GameConfig, Profile};
    use openmm_data::evt::GameEvent;
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Custom);
    cfg.open_world = true;
    cfg.modern_hud = true;
    cfg.mouse_look = true;
    cfg.always_run = true;
    cfg.movement_speed = 4.;
    let original = serde_json::to_value(&cfg).unwrap();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 0;
    }
    party.members[1].hp = 3;
    party.members[1].conditions = ASLEEP;
    let mut app = App::new();
    app.insert_resource(cfg)
        .insert_resource(MouseLookEnabled(false))
        .init_resource::<Phase>()
        .init_resource::<PlayerSettings>()
        .init_resource::<UiState>()
        .init_resource::<ScreenLayers>()
        .init_resource::<EventQueue>()
        .init_resource::<WorldState>()
        .init_resource::<GameTime>()
        .insert_resource(party)
        .insert_resource(ActiveSave::from_file(new_game_template()).unwrap())
        .add_systems(PostUpdate, check);
    app.world_mut().resource_mut::<WorldState>().player.is_running = false;
    app.world_mut().resource_mut::<GameTime>().set_paused(true);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[1].conditions, ASLEEP);
    let mut modal = Screen::new("turnbattle");
    modal.kind = ScreenKind::Modal;
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    layers.screens.insert("turnbattle".into(), modal);
    layers.order.push("turnbattle".into());
    app.world_mut().resource_mut::<UiState>().mode = UiMode::TurnBattle;
    app.world_mut().resource_mut::<WorldState>().player.is_running = false;
    app.world_mut().resource_mut::<GameTime>().set_paused(true);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[1].conditions, 0);
    app.world_mut().resource_mut::<Party>().members[1].hp = 0;
    app.update();
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::Defeat);
    app.update();
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
    let start = app.world().resource::<GameTime>().total_minutes();
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
    app.update();
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), start + 7 * 24 * 60);
    assert!(app.world().resource::<Party>().members.iter().all(|m| m.hp > 0));
    let mut queue = app.world_mut().resource_mut::<EventQueue>();
    let recovery = queue.pop().unwrap();
    assert!(recovery.skip_autosave);
    assert!(
        matches!(&recovery.steps[0].event,GameEvent::MoveToMap{map_name,x:-9728,y:-11319,z:160,direction:512,..} if map_name=="oute3.odm")
    );
    assert!(queue.pop().is_none());

    // Simulate the arrival hook after loading the destination map.
    app.insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .init_resource::<Time>()
        .add_message::<Reaction>();
    let window = app
        .world_mut()
        .spawn((
            bevy::window::PrimaryWindow,
            bevy::window::CursorOptions {
                visible: false,
                grab_mode: bevy::window::CursorGrabMode::Confined,
                ..default()
            },
        ))
        .id();
    use bevy::ecs::system::RunSystemOnce;
    app.world_mut().run_system_once(arrival).unwrap();
    assert!(!app.world().resource::<WorldState>().player.is_running);
    assert!(!app.world().resource::<MouseLookEnabled>().0);
    let cursor = app.world().get::<bevy::window::CursorOptions>(window).unwrap();
    assert!(cursor.visible);
    assert_eq!(cursor.grab_mode, bevy::window::CursorGrabMode::None);
    assert!(app.world().resource::<GameTime>().is_paused());
    assert_eq!(
        serde_json::to_value(app.world().resource::<GameConfig>()).unwrap(),
        original
    );

    // In New Sorpigal the same player survives the teleport. Reverse both toggles.
    let mut cfg = app.world_mut().resource_mut::<GameConfig>();
    cfg.always_run = false;
    cfg.mouse_look = false;
    let original = serde_json::to_value(&*cfg).unwrap();
    app.world_mut().resource_mut::<WorldState>().player.is_running = true;
    app.world_mut().resource_mut::<MouseLookEnabled>().0 = true;
    app.world_mut().resource_mut::<WorldState>().player.fly_mode = true;
    app.world_mut().resource_mut::<WorldState>().game_vars.flying = true;
    app.init_resource::<crate::mm6::game::player::air::AirMagic>();
    app.world_mut().resource_mut::<WorldState>().map.name = openmm_data::utils::MapName::try_from("oute3.odm").unwrap();
    let player = app
        .world_mut()
        .spawn((
            Player,
            Transform::default(),
            PlayerPhysics {
                vertical_velocity: -300.,
                on_ground: false,
            },
        ))
        .id();
    let camera = app
        .world_mut()
        .spawn((
            crate::mm6::game::player::PlayerCamera,
            Transform::from_rotation(Quat::from_rotation_x(0.5)),
        ))
        .id();
    app.insert_resource(Phase::Movie);
    app.update();
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
    assert_eq!(*app.world().resource::<Phase>(), Phase::Playing);
    let cfg = app.world().resource::<GameConfig>();
    assert!(cfg.streaming() && cfg.use_modern_hud());
    assert!(app.world().resource::<MouseLookEnabled>().0);
    assert!(!app.world().get::<bevy::window::CursorOptions>(window).unwrap().visible);
    assert!(app.world().resource::<WorldState>().player.is_running);
    assert!(!app.world().resource::<WorldState>().player.fly_mode);
    assert_eq!(serde_json::to_value(cfg).unwrap(), original);
    assert_eq!(app.world().get::<Transform>(camera).unwrap().rotation, Quat::IDENTITY);
    let tf = app.world().get::<Transform>(player).unwrap();
    let eye = app.world().resource::<PlayerSettings>().eye_height;
    assert_eq!(tf.translation, Vec3::new(-9728., 160. + eye, 11319.));
    assert_eq!(app.world().get::<PlayerPhysics>(player).unwrap().vertical_velocity, 0.);
}

fn check(
    mut phase: ResMut<Phase>,
    mut ui: ResMut<UiState>,
    layers: Res<ScreenLayers>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut world: ResMut<WorldState>,
    mut clock: ResMut<GameTime>,
    mut queue: ResMut<EventQueue>,
    mut commands: Commands,
    settings: Res<PlayerSettings>,
    mut player: Query<(&mut Transform, &mut PlayerPhysics), With<Player>>,
) {
    match *phase {
        Phase::Playing => {
            let active = match ui.mode {
                UiMode::World => !layers.has_modal() && layers.screens.contains_key("playing"),
                UiMode::TurnBattle => layers.top_modal_id() == Some("turnbattle"),
                _ => false,
            };
            if !active || (0..party.members.len()).any(|i| party.capable(i)) {
                return;
            }
            // 0x488ad2 wakes the first sleeper before declaring defeat.
            if let Some(i) = party.members.iter().position(|m| m.conditions & ASLEEP != 0) {
                party.members[i].conditions &= !ASLEEP;
                save.party.characters[i].sync_conditions(party.members[i].conditions, clock.total_minutes());
                return;
            }
            queue.clear();
            ui.mode = UiMode::Defeat;
            *phase = Phase::Movie;
        }
        Phase::Movie if ui.mode == UiMode::World => {
            save.party.gold = world.game_vars.gold;
            save.party.set_ticks(clock.ticks());
            let travel = save.party.recover_defeat(party.members.each_ref().map(|m| m.max_hp));
            world.game_vars.gold = save.party.gold;
            world.game_vars.npcs_in_party = 0;
            world.game_vars.hires = default();
            world.game_vars.flying = false;
            for npc in &mut save.npcs {
                if npc.hired {
                    world.game_vars.npc_locations.insert(npc.id, npc.location);
                }
                npc.hired = false;
            }
            let paused = clock.is_paused();
            *clock = GameTime::from_ticks(save.party.ticks());
            clock.set_paused(paused);
            party.active = 0;
            for (member, c) in party.members.iter_mut().zip(&save.party.characters) {
                member.hp = c.hp as i16;
                member.conditions = 0;
            }
            queue.clear();
            *phase = Phase::Returning;
            // MM6 0x453EFD skips the reload if we're already on the recovery map.
            if let openmm_data::evt::GameEvent::MoveToMap { map_name, .. } = &travel
                && world.map.name.filename().eq_ignore_ascii_case(map_name)
                && let Ok((mut transform, mut physics)) = player.single_mut()
            {
                let [x, y, z] = save.party.position;
                save.spawn_position = Vec3::from(crate::mm6::game::map::coords::mm6_position_to_bevy(x, y, z));
                save.spawn_yaw = crate::mm6::game::map::coords::mm6_to_bevy_yaw(save.party.direction);
                transform.translation = save.spawn_position + Vec3::Y * settings.eye_height;
                transform.rotation = Quat::from_rotation_y(save.spawn_yaw);
                *physics = default();
                // No map entry here to clear airborne state or spawn a level camera.
                commands.run_system_cached(crate::mm6::game::player::reset_after_defeat);
                commands.run_system_cached(arrival);
            } else {
                queue.push_without_autosave(travel);
            }
        }
        _ => {}
    }
}

fn arrival(
    mut phase: ResMut<Phase>,
    mut ui: ResMut<UiState>,
    assets: Res<GameAssets>,
    time: Res<Time>,
    mut reactions: MessageWriter<Reaction>,
    mouse: Option<Res<MouseLookEnabled>>,
    mut cursor: Query<&mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
) {
    if *phase == Phase::Returning {
        // The movie releases the cursor. Keep the session's F3 and Caps Lock choices.
        if let Some(mode) = mouse {
            crate::mm6::game::ui::grab_cursor(&mut cursor, mode.0);
        }
        if let Some(text) = assets.data().text.get(Label::CheatedDeath) {
            ui.footer.set_status(text, 2., time.elapsed_secs_f64());
        }
        reactions.write(Reaction {
            member: SplitMix64::seeded().index(4),
            kind: Kind::Animation(CHEATED_DEATH),
        });
    }
    *phase = Phase::Playing;
}
