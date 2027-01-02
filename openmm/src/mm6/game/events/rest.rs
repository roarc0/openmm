//! One rest session, advanced in six-minute presentation steps like 0x41d330.
mod ambush;
pub(crate) mod fatigue;
use super::reactions::{Cue, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::{
            Actor,
            combat::{ActorDead, DyingTimer},
        },
        map::collision::{BuildingColliders, MAX_STEP_UP, WaterMap},
        player::{Player, PlayerPhysics, PlayerSettings, party::Party},
        save::ActiveSave,
        state::{GameTime, WorldState},
        ui::{UiMode, UiState},
    },
    prepare::loading::PreparedWorld,
    screens::{
        PropertyRegistry, PropertySource,
        runtime::{ScreenActions, ScreenLayers},
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::{
    assets::global_text::Label,
    save::{party::defeat::ASLEEP, rest},
};

#[cfg(test)]
fn rest_app() -> App {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    // These controls assume no equipment or fatigue carried over from Quick Start.
    save.party.start_campaign();
    let mut party = Party::default();
    party.members[1].hp = 1;
    let mut app = App::new();
    let mut layers = ScreenLayers::default();
    let screen = ron::from_str(include_str!("../../../../assets/mm6/screens/ingame_menu_rest.ron")).unwrap();
    layers.order.push(PANEL.into());
    layers.screens.insert(PANEL.into(), screen);
    app.insert_resource(layers)
        .insert_resource(assets)
        .insert_resource(save)
        .insert_resource(party)
        .insert_resource(Time::<()>::default())
        .init_resource::<UiState>()
        .init_resource::<WorldState>()
        .init_resource::<PropertyRegistry>()
        .init_resource::<GameTime>()
        .init_resource::<PlayerSettings>()
        .add_message::<Command>()
        .add_message::<Reaction>()
        .add_message::<ScreenActions>()
        .add_systems(Update, (handle, fatigue::update).chain());
    app.world_mut().spawn((
        Player,
        Transform::default(),
        PlayerPhysics {
            on_ground: true,
            ..default()
        },
    ));
    app
}

#[test]
#[ignore = "uses installed rest screen and party template"]
fn waiting_with_food_does_not_progress_illness_or_drain_vitals() {
    let mut app = rest_app();
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 2;
    let illnesses = [1 << 6, 1 << 7, 1 << 10, 1 << 11];
    let mut party = app.world_mut().resource_mut::<Party>();
    for (m, mask) in party.members.iter_mut().zip(illnesses) {
        m.conditions = mask;
        m.hp = 18;
        m.sp = 9;
    }
    for day in 1..=2 {
        app.world_mut().write_message(Command::Dawn);
        app.update();
        app.world_mut().write_message(Command::Exit);
        app.update();
        let save = &app.world().resource::<ActiveSave>().party;
        assert_eq!(save.days_awake(), day);
        for (m, mask) in app.world().resource::<Party>().members.iter().zip(illnesses) {
            let weak = if day == 2 { 2 } else { 0 };
            assert_eq!((m.conditions, m.hp, m.sp), (mask | weak, 18, 9));
        }
    }
}

#[test]
#[ignore = "uses installed rest screen and party template"]
fn short_wait_is_free_sleep_charges_once_and_long_waits_cause_weakness() {
    let mut app = rest_app();
    let before = app.world().resource::<GameTime>().total_minutes();
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 1;
    app.world_mut().write_message(Command::Five);
    app.update();
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), before + 5);
    assert_eq!(app.world().resource::<Party>().members[1].hp, 1);
    app.world_mut().write_message(Command::Heal);
    app.update();
    assert_eq!(app.world().resource::<WorldState>().game_vars.food, 1);
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 5;
    app.world_mut().write_message(Command::Heal);
    app.world_mut().write_message(Command::Heal);
    app.update();
    assert!(
        app.world()
            .resource::<Party>()
            .members
            .iter()
            .all(|m| m.conditions & ASLEEP != 0)
    );
    app.world_mut().write_message(Command::Exit);
    app.update();
    assert!(
        app.world()
            .resource::<Party>()
            .members
            .iter()
            .all(|m| m.conditions & ASLEEP == 0)
    );
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), before + 485);
    assert_eq!(app.world().resource::<WorldState>().game_vars.food, 3);
    let member = &app.world().resource::<Party>().members[1];
    assert_eq!(member.hp, member.max_hp);
    // Waiting through two more mornings without sleep incurs the daily ration.
    for _ in 0..2 {
        app.world_mut().write_message(Command::Dawn);
        app.update();
        app.world_mut().write_message(Command::Exit);
        app.update();
    }
    assert_eq!(app.world().resource::<WorldState>().game_vars.food, 2);
    assert!(
        app.world()
            .resource::<Party>()
            .members
            .iter()
            .all(|m| m.conditions & 2 != 0)
    );
}

#[test]
#[ignore = "uses installed rest screen and party template"]
fn waiting_heals_only_regeneration_wearers_once_per_clock_step() {
    use openmm_data::save::character::SaveCharacter;
    let waited = |command, leave_early: bool| {
        let mut app = rest_app();
        // A ring of Regeneration in the first inventory record, worn by member 1.
        let c = &mut app.world_mut().resource_mut::<ActiveSave>().party.characters[1];
        let mut raw = c.to_bytes().to_vec();
        raw[0x1428 + 10 * 4] = 1;
        raw[0x144] = 120;
        raw[0x144 + 12] = 37;
        *c = SaveCharacter::parse(&raw);
        for m in &mut app.world_mut().resource_mut::<Party>().members {
            (m.hp, m.max_hp) = (1, 100);
        }
        app.world_mut().write_message(command);
        if leave_early {
            app.update();
            app.world_mut().write_message(Command::Exit);
        } else {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs(1));
        }
        app.update();
        app.world().resource::<Party>().members.each_ref().map(|m| m.hp)
    };
    assert_eq!(waited(Command::Five, false), [1, 2, 1, 1]);
    assert_eq!(waited(Command::Hour, false), [1, 11, 1, 1]);
    // Leaving early advances the rest of the hour in one clock update.
    assert_eq!(waited(Command::Hour, true), [1, 2, 1, 1]);
}

const PANEL: &str = "ingame_menu_rest";

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(crate) enum Command {
    Open,
    Heal,
    Dawn,
    Hour,
    Five,
    Exit,
}

#[test]
fn sleep_is_bounded_by_duration_and_independent_of_fps() {
    for fps in [20, 60, 144] {
        let mut s = Session {
            remaining: rest::HEAL_MINUTES,
            ..default()
        };
        let mut total = 0;
        for _ in 0..fps {
            total += s.step(1. / fps as f64, false);
        }
        assert_eq!(total, 360);
        for _ in 0..(fps * 5) {
            total += s.step(1. / fps as f64, false);
        }
        assert_eq!(total, 480);
        assert_eq!(s.step(100., false), 0);
    }
    let mut s = Session {
        remaining: 7,
        ..default()
    };
    assert_eq!(s.step(0., false), 0);
    assert_eq!(s.step(1. / 60., false), 6);
    assert_eq!(s.step(1. / 60., false), 1);
    assert_eq!(s.step(1. / 60., false), 0);
}
impl Session {
    fn step(&mut self, delta: f64, finish: bool) -> u32 {
        if self.remaining == 0 {
            return 0;
        }
        // 0x41DE79 steps once per draw. Use a fixed 60 Hz presentation clock.
        self.frames += delta * 60.;
        let frames = (self.frames + 1e-8).floor() as u32;
        self.frames -= f64::from(frames);
        let minutes = if finish {
            self.remaining
        } else {
            self.remaining.min(frames.saturating_mul(rest::STEP))
        };
        self.remaining -= minutes;
        minutes
    }
}
#[derive(Default)]
pub(crate) struct Session {
    frames: f64,
    remaining: u32,
    sleeping: bool,
}

type CampActors<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        &'static Actor,
        Option<&'static crate::mm6::game::actors::damage::CombatProfile>,
    ),
    (Without<ActorDead>, Without<DyingTimer>),
>;

#[derive(SystemParam)]
pub(crate) struct Site<'w, 's> {
    map: Option<Res<'w, PreparedWorld>>,
    water: Option<Res<'w, WaterMap>>,
    buildings: Option<Res<'w, BuildingColliders>>,
    settings: Res<'w, PlayerSettings>,
    player: Query<'w, 's, (&'static Transform, &'static PlayerPhysics), With<Player>>,
    sounds: crate::mm6::game::sound::effects::Feedback<'w>,
    enemies: CampActors<'w, 's>,
    occupied: Query<'w, 's, (), With<Actor>>,
}
impl Site<'_, '_> {
    fn cost(&self, flying: bool) -> Result<i32, Label> {
        let (tf, physics) = self.player.single().map_err(|_| Label::RestHere)?;
        let feet = tf.translation - Vec3::Y * self.settings.eye_height;
        let structure = self
            .buildings
            .as_ref()
            .and_then(|b| b.floor_height_at(feet.x, feet.z, feet.y, MAX_STEP_UP))
            .is_some();
        if flying
            || !physics.on_ground
            || (!structure && self.water.as_ref().is_some_and(|w| w.is_water_at(feet.x, feet.z)))
        {
            return Err(Label::RestHere);
        }
        if self.enemies.iter().any(|(t, a, _)| {
            a.hostile
                && a.hp > 0
                && rest::near_enemy(
                    (t.translation - Vec3::Y * a.sprite_half_height - feet)
                        .abs()
                        .as_uvec3()
                        .to_array(),
                    self.map.is_none(),
                )
        }) {
            return Err(Label::RestEnemies);
        }
        Ok(rest::food(
            self.map
                .as_ref()
                .filter(|_| !structure)
                .and_then(|map| map.terrain_at(feet.x, feet.z)),
        ))
    }
}

struct Panel(std::collections::HashMap<&'static str, String>);
impl PropertySource for Panel {
    fn source_name(&self) -> &str {
        "rest"
    }
    fn resolve(&self, path: &str) -> Option<String> {
        self.0.get(path).cloned()
    }
}

/// MM6.exe 0x496180, shared by training, scheduled transport and overland
/// travel. The call at 0x4962C7 restores the whole party before any shortage.
pub(crate) fn advance_with_rest(
    party: &mut Party,
    save: &mut ActiveSave,
    clock: &mut GameTime,
    assets: &GameAssets,
    minutes: u32,
) {
    clock.advance_rested(minutes);
    clock.finish_sleep();
    save.party.reset_hire_actions();
    restore(party, save, clock.total_minutes(), assets.data().growth.as_ref());
}

pub(crate) fn restore(
    party: &mut Party,
    save: &mut ActiveSave,
    now: u64,
    growth: Option<&openmm_data::assets::progression::Growth>,
) {
    save.party.end_rest_buffs();
    for (member, c) in party.members.iter_mut().zip(&mut save.party.characters) {
        member.attr_bonuses = c.stat_bonuses;
        member.resistance_bonuses = c.resistance_bonuses;
        if let Some((hp, sp)) = growth.and_then(|table| table.live_maxima(c, rest::after_sleep(member.conditions), now))
        {
            member.max_hp = hp;
            member.max_sp = sp;
        }
        if let Some((hp, sp, mask)) = c.rest(member.conditions, member.max_hp, member.max_sp, now) {
            member.hp = hp;
            member.sp = sp;
            member.conditions = mask;
        }
    }
}

fn set_sleeping(party: &mut Party, save: &mut ActiveSave, now: u64, sleeping: bool) {
    for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
        if sleeping {
            m.conditions |= ASLEEP;
        } else {
            m.conditions &= !ASLEEP;
        }
        c.sync_conditions(m.conditions, now);
    }
}

pub(crate) fn handle(
    mut commands: MessageReader<Command>,
    mut session: Local<Session>,
    layers: Res<ScreenLayers>,
    mut site: Site,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut world: ResMut<WorldState>,
    mut clock: ResMut<GameTime>,
    mut ui: ResMut<UiState>,
    mut registry: ResMut<PropertyRegistry>,
    assets: Res<GameAssets>,
    time: Res<Time>,
    mut actions: MessageWriter<ScreenActions>,
    mut reactions: MessageWriter<Reaction>,
) {
    let visible = layers.input_screen(PANEL).is_some();
    if !visible {
        if session.sleeping {
            set_sleeping(&mut party, &mut save, clock.total_minutes(), false);
        }
        *session = Session::default();
    }
    if commands.is_empty() && session.remaining == 0 {
        return;
    }
    let text = |key| assets.data().text.get(key).unwrap_or_default();
    let mut close = false;
    for &cmd in commands.read() {
        if cmd == Command::Exit && visible {
            close = true;
            break;
        }
        if cmd == Command::Open && ui.mode == UiMode::TurnBattle {
            ui.footer
                .set_status(text(Label::RestBattle), 2., time.elapsed_secs_f64());
            continue;
        }
        if cmd == Command::Open {
            if layers.has_modal() || ui.mode != UiMode::World {
                continue;
            }
        } else if !visible {
            continue;
        }
        if session.remaining > 0 {
            ui.footer.set_status(text(Label::RestBusy), 2., time.elapsed_secs_f64());
            continue;
        }
        let cost = match site.cost(world.player.fly_mode) {
            Ok(n) => save.party.camp_cost(&save.npcs, n),
            Err(key) => {
                ui.footer.set_status(text(key), 2., time.elapsed_secs_f64());
                reactions.write(Reaction::house(party.active, Cue::CannotRest));
                continue;
            }
        };
        if cmd == Command::Open {
            use openmm_data::assets::global_text::Label::*;
            let mut panel = Panel(
                [
                    ("heal", RestHeal),
                    ("exit", RestExit),
                    ("wait", Wait),
                    ("dawn", WaitDawn),
                    ("hour", WaitHour),
                    ("five", WaitFive),
                    ("day", Day),
                    ("month", Month),
                    ("year", Year),
                ]
                .into_iter()
                .map(|(key, label)| (key, text(label).into()))
                .collect(),
            );
            panel.0.insert("cost", cost.to_string());
            registry.register(Box::new(panel));
            ui.footer.dismiss_status();
            actions.write(ScreenActions {
                actions: vec![format!("ShowScreen(\"{PANEL}\")")],
            });
            continue;
        }
        session.frames = 0.;
        session.remaining = match cmd {
            Command::Dawn => rest::until_dawn(clock.hour(), clock.minute()),
            Command::Hour => 60,
            Command::Five => 5,
            Command::Heal => {
                if world.game_vars.food < cost {
                    ui.footer.set_status(text(Label::RestFood), 2., time.elapsed_secs_f64());
                    continue;
                }
                if let Some(camp) = site.roll_camp(&assets, &world, &clock) {
                    ambush::interrupt(
                        camp,
                        &mut party,
                        &mut save,
                        &mut clock,
                        world.map.name.filename(),
                        &mut site.sounds,
                    );
                    ui.footer
                        .set_status(text(Label::RestAmbush), 2., time.elapsed_secs_f64());
                    actions.write(ScreenActions {
                        actions: vec!["CloseWindow()".into()],
                    });
                    return;
                }
                world.game_vars.food -= cost;
                save.party.food = world.game_vars.food;
                // 0x42C864 restores the party before advancing the sleep clock.
                restore(
                    &mut party,
                    &mut save,
                    clock.total_minutes(),
                    assets.data().growth.as_ref(),
                );
                set_sleeping(&mut party, &mut save, clock.total_minutes(), true);
                session.sleeping = true;
                rest::HEAL_MINUTES
            }
            _ => continue,
        };
        ui.footer.dismiss_status();
    }
    if session.remaining > 0 {
        let instant = session.remaining < rest::STEP && session.frames == 0.;
        let finish = close || instant;
        let mut minutes = session.step(time.delta_secs_f64(), finish);
        // 0x41D330 updates the clock once per step. Leaving early (0x42BB92)
        // passes the remaining time in a single update.
        while minutes > 0 {
            let step = if finish { minutes } else { minutes.min(rest::STEP) };
            clock.advance_minutes(step);
            minutes -= step;
        }
        if session.remaining == 0 {
            set_sleeping(&mut party, &mut save, clock.total_minutes(), false);
            for c in &mut save.party.characters {
                c.recovery_delay = 0;
            }
            if session.sleeping {
                close = true;
                clock.finish_sleep();
                session.sleeping = false;
            }
        }
    }
    if close {
        ui.footer.dismiss_status();
        actions.write(ScreenActions {
            actions: vec!["CloseWindow()".into()],
        });
    }
}
