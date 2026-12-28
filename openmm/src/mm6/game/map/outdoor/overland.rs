//! Paid-in-food outdoor walks use the same modal shell as EVT entrances.
//! A pending offer belongs to the panel, so Escape drops it without payment.
use super::OdmName;
use crate::mm6::{
    GameState,
    assets::GameAssets,
    game::{
        events::{
            reactions::{Kind, Reaction},
            rest,
        },
        player::party::Party,
        save::ActiveSave,
        state::{GameTime, WorldState},
        ui::{HouseProfile, UiMode, UiState},
    },
    prepare::loading::LoadRequest,
};
use bevy::prelude::*;
use openmm_data::{
    assets::global_text::Label,
    utils::{MapName, time::MINS_PER_DAY},
};

pub(crate) struct Journey {
    pub(super) target: OdmName,
    pub(super) arrival: Vec3,
    pub(super) yaw: f32,
    pub(super) days: u8,
    pub(crate) confirmed: bool,
}

impl Journey {
    pub(super) fn panel(self, world: &WorldState, assets: &GameAssets, images: &mut Assets<Image>) -> HouseProfile {
        let data = assets.data();
        let destination = MapName::Outdoor(self.target.clone()).filename();
        let name = data
            .mapstats
            .get(&destination)
            .map(|row| row.name.clone())
            .unwrap_or(destination);
        let source = world
            .map
            .display_name
            .clone()
            .unwrap_or_else(|| world.map.name.filename());
        let duration = data
            .text
            .get(Label::JourneyTime)
            .unwrap_or("%d days to %s")
            .replace("%d", &self.days.to_string())
            .replace("%s", &name);
        let question = data
            .text
            .get(Label::LeaveMapQuestion)
            .unwrap_or("Leave %s?")
            .replace("%s", &source);
        let food = data.text.get(Label::Food).unwrap_or("Food");
        let notice = format!(
            "{duration}\n\n{food}: {} / {}\n\n{question}",
            world.game_vars.food, self.days
        );
        HouseProfile {
            name,
            notice,
            portrait: assets.load_icon("outside", images),
            journey: Some(self),
            ..default()
        }
    }

    pub(super) fn depart(
        self,
        commands: &mut Commands,
        world: &mut WorldState,
        save: &mut ActiveSave,
        state: &mut NextState<GameState>,
    ) {
        world.map.map_x = self.target.x;
        world.map.map_y = self.target.y;
        world.map.name = MapName::Outdoor(self.target);
        world.player.position = self.arrival;
        world.player.yaw = self.yaw;
        save.spawn_position = self.arrival;
        save.spawn_yaw = self.yaw;
        save.update_map(&world.map.name);
        commands.insert_resource(LoadRequest {
            map_name: world.map.name.clone(),
            spawn_position: None,
            spawn_yaw: None,
        });
        state.set(GameState::Loading);
    }
}

/// State shared by a confirmed journey and an open-world fallback load.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Crossing<'w> {
    pub world: ResMut<'w, WorldState>,
    pub save: ResMut<'w, ActiveSave>,
    pub state: ResMut<'w, NextState<GameState>>,
    pub request: Option<Res<'w, LoadRequest>>,
}

pub(super) fn confirm(
    mut commands: Commands,
    ui: Res<UiState>,
    mut panel: ResMut<HouseProfile>,
    Crossing {
        mut world,
        mut save,
        mut state,
        request,
    }: Crossing,
    mut clock: ResMut<GameTime>,
    (mut party, mut reactions): (ResMut<Party>, MessageWriter<Reaction>),
    assets: Res<GameAssets>,
) {
    if request.is_some() || ui.mode != UiMode::Transition || !panel.journey.as_ref().is_some_and(|j| j.confirmed) {
        return;
    }
    let trip = panel.journey.take().unwrap();
    crate::mm6::game::save::write::autosave::departing(
        &mut commands,
        &save,
        &world,
        &party,
        &clock,
        &MapName::Outdoor(trip.target.clone()),
    );
    let cost = i32::from(trip.days);
    let supplied = world.game_vars.food >= cost;
    world.game_vars.food = (world.game_vars.food.saturating_sub(cost)).max(0);
    save.party.food = world.game_vars.food;
    // 0x42c15b always rests the party first. Even a second hungry trip
    // starts from zero days awake before 0x42c1b5 or 0x42c1fe adds one.
    let minutes = u32::from(trip.days) * MINS_PER_DAY as u32;
    rest::advance_with_rest(&mut party, &mut save, &mut clock, &assets, minutes);
    if !supplied {
        // VI 0x42C192 and 0x42C1DB check each member before setting weakness.
        for (member, m) in party.members.iter().enumerate() {
            if m.conditions & 2 == 0 {
                reactions.write(Reaction {
                    member,
                    kind: Kind::Animation(25),
                });
            }
        }
        rest::fatigue::travel_shortage(&mut party, &mut save, &mut world, &assets, clock.total_minutes());
    }
    trip.depart(&mut commands, &mut world, &mut save, &mut state);
}

#[test]
#[ignore = "requires installed MM6 maps and new.lod"]
fn overland_cancel_confirm_and_shortage() {
    use crate::mm6::{
        game::player::Player,
        system::config::{GameConfig, Profile},
    };
    use bevy::ecs::system::RunSystemOnce;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = World::new();
    w.init_resource::<Assets<Image>>();
    w.init_resource::<GameTime>();
    w.init_resource::<NextState<GameState>>();
    w.init_resource::<UiState>();
    w.init_resource::<Party>();
    w.init_resource::<Messages<Reaction>>();
    w.init_resource::<WorldState>();
    w.insert_resource(save);
    w.insert_resource(assets);
    let edge = super::PLAY_WIDTH / 2.;
    let player = w.spawn((Player, Transform::default())).id();
    for (profile, food) in [(Profile::Classic, 7), (Profile::Modern, 2), (Profile::Modern, 0)] {
        let mut cfg = GameConfig::default();
        cfg.apply_profile(profile);
        w.insert_resource(cfg);
        w.init_resource::<crate::mm6::game::player::PlayerSettings>();
        let slot = crate::mm6::game::save::write::autosave::Probe::install(&mut w);
        let source = MapName::Outdoor(OdmName::default());
        let target = MapName::Outdoor("oute2".parse().unwrap());
        w.resource_mut::<ActiveSave>().update_map(&source);
        w.resource_mut::<WorldState>().map.name = source.clone();
        w.resource_mut::<WorldState>().game_vars.food = food;
        let before = w.resource::<GameTime>().total_minutes();
        w.resource_mut::<Party>().members[0].hp = 1;
        for accept in [false, true] {
            w.get_mut::<Transform>(player).unwrap().translation.z = -edge - 1.;
            super::cross_for_test(&mut w);
            assert_eq!(w.resource::<UiState>().mode, UiMode::Transition);
            assert!(w.resource::<HouseProfile>().portrait.is_some());
            assert!(w.resource::<HouseProfile>().notice.contains(&format!("{food} / 5")));
            assert!(w.get::<Transform>(player).unwrap().translation.z > -edge);
            assert!(!w.contains_resource::<LoadRequest>());
            w.resource_mut::<HouseProfile>().journey.as_mut().unwrap().confirmed = accept;
            w.run_system_once(confirm).unwrap();
            w.run_system_once(confirm).unwrap();
            let speakers = w
                .resource_mut::<Messages<Reaction>>()
                .drain()
                .map(|event| {
                    assert!(matches!(event.kind, Kind::Animation(25)));
                    event.member
                })
                .collect::<Vec<_>>();
            assert_eq!(speakers, if accept && food < 5 { vec![0, 1, 2, 3] } else { vec![] });
            w.remove_resource::<HouseProfile>();
            w.resource_mut::<UiState>().mode = UiMode::World;
            if !accept {
                assert!(!slot.0.exists());
                assert_eq!(w.resource::<GameTime>().total_minutes(), before);
                assert_eq!(w.resource::<Party>().members[0].hp, 1);
                assert_eq!(w.resource::<WorldState>().game_vars.food, food);
                assert_eq!(w.resource::<WorldState>().map.name, source);
                super::cross_for_test(&mut w);
                assert!(!w.contains_resource::<HouseProfile>());
            }
        }
        let saved = slot.read();
        assert_eq!(saved.map_name, source);
        assert_eq!(saved.party.food, food);
        assert_eq!(saved.party.characters[0].hp, 1);
        assert_eq!(saved.party.ticks() / 256, before);
        assert_eq!(w.remove_resource::<LoadRequest>().unwrap().map_name, target);
        assert_eq!(w.resource::<WorldState>().game_vars.food, (food - 5).max(0));
        assert_eq!(w.resource::<GameTime>().total_minutes(), before + 5 * MINS_PER_DAY);
        assert!(!w.resource::<GameTime>().fatigue_due());
        let leader = &w.resource::<Party>().members[0];
        assert_eq!(leader.hp, leader.max_hp);
        assert_eq!(w.resource::<ActiveSave>().party.days_awake(), u8::from(food < 5));
        if food < 5 {
            assert!(w.resource::<Party>().members.iter().all(|m| m.conditions & 2 != 0));
        }
    }
}
