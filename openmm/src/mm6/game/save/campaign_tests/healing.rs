//! Between expeditions, pay for an inn before treating any remaining afflictions.
use super::*;
use crate::mm6::game::{
    events::{
        events::building_screen_for_type,
        houses::{self, HouseAction},
    },
    ui::{HouseProfile, house::Service},
};
use bevy::ecs::system::RunSystemOnce;
use openmm_data::{evt::GameEvent, save::character::can_act};

fn enter(app: &mut App, screen: &str) {
    let events = app.world().resource::<MapEvents>();
    let evt = events.evt.as_ref().unwrap();
    let houses = &events.houses.as_ref().unwrap().houses;
    let (door, id) = evt
        .events
        .keys()
        .filter_map(|&door| {
            let GameEvent::SpeakInHouse { house_id } = evt.primary_action(door)? else {
                return None;
            };
            let house = houses.get(house_id)?;
            (building_screen_for_type(&house.building_type) == screen).then_some((door, *house_id))
        })
        .min()
        .unwrap_or_else(|| panic!("missing New Sorpigal {screen}"));
    let hour = app.world().resource::<GameTime>().hour();
    let wait = (0..24).find(|h| houses[&id].open_at((hour + h) % 24)).unwrap();
    app.world_mut().resource_mut::<GameTime>().advance_hours(wait as f32);
    map_event(app, door);
    assert!(matches!(app.world().resource::<UiState>().mode, UiMode::Building));
    let mut house = app.world_mut().resource_mut::<HouseProfile>();
    assert_eq!(house.id, id);
    if house.picker_count() > 0 {
        assert_eq!(house.select_person(0), None);
        assert!(house.serving);
    }
}

fn action(app: &mut App, action: HouseAction) {
    let w = app.world_mut();
    w.init_resource::<Messages<HouseAction>>();
    w.resource_mut::<Messages<HouseAction>>().clear();
    w.write_message(action);
    w.run_system_once(houses::handle).unwrap();
    // A standalone system has a fresh message cursor on each call.
    w.resource_mut::<Messages<HouseAction>>().clear();
}

fn injured(app: &App, i: usize) -> bool {
    let m = &app.world().resource::<Party>().members[i];
    m.hp < m.max_hp || m.sp < m.max_sp || m.conditions != 0
}

fn gold(app: &App) -> i32 {
    app.world().resource::<WorldState>().game_vars.gold
}

pub(super) fn prepare(app: &mut App) {
    let party = app.world().resource::<Party>();
    let count = party.members.len();
    if !(0..count).any(|i| injured(app, i)) && app.world().resource::<ActiveSave>().party.days_awake() == 0 {
        return;
    }
    let speaker = party
        .members
        .iter()
        .position(|m| can_act(m.conditions))
        .expect("party defeated before recovery");
    visit(app, "oute3.odm");
    enter(app, "tavern");
    action(app, HouseAction::Select(Some(speaker)));
    let (slot, cost) = app
        .world()
        .resource::<HouseProfile>()
        .services
        .iter()
        .enumerate()
        .find_map(|(i, row)| {
            if let Service::Room(price) = row.action {
                Some((i, price))
            } else {
                None
            }
        })
        .expect("inn must offer a room");
    let before = gold(app);
    if before >= cost {
        action(app, HouseAction::Choose(slot));
        assert_eq!(gold(app), before - cost);
        assert!(matches!(app.world().resource::<UiState>().mode, UiMode::World));
    }
    let patients: Vec<_> = (0..count).filter(|&i| injured(app, i)).collect();
    if !patients.is_empty() {
        enter(app, "temple");
        for i in patients {
            action(app, HouseAction::Select(Some(i)));
            let slot = app
                .world()
                .resource::<HouseProfile>()
                .services
                .iter()
                .position(|row| matches!(row.action, Service::Heal) && !row.label.is_empty())
                .expect("temple cannot treat this condition");
            let funds = gold(app);
            action(app, HouseAction::Choose(slot));
            assert!(
                !injured(app, i) && gold(app) < funds,
                "treatment failed for member {i} with {funds} gold"
            );
        }
        app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    }
    let balance = gold(app);
    reload(app);
    assert_eq!(gold(app), balance);
    assert!(!(0..count).any(|i| injured(app, i)), "recovery lost across checkpoint");
}

#[test]
#[ignore = "requires installed MM6 New Sorpigal EVT, inn and character data"]
fn expedition_pays_for_recovery_once() {
    let mut app = campaign();
    let before = gold(&app);
    let ticks = app.world().resource::<GameTime>().ticks();
    let minutes = app.world().resource::<GameTime>().total_minutes();
    app.world_mut().resource_scope(|w, mut party: Mut<Party>| {
        let mut save = w.resource_mut::<ActiveSave>();
        crate::mm6::game::actors::damage::wound(&mut party, &mut save, 0, 1, ticks);
        // Sleep heals the first portrait but poison on another needs the temple.
        let poison = 1 << 6;
        party.members[2].conditions = poison;
        save.party.characters[2].sync_conditions(poison, minutes);
    });
    assert!(injured(&app, 0) && injured(&app, 2));
    prepare(&mut app);
    assert_eq!(
        app.world().resource::<ActiveSave>().party.characters[2].condition_mask(),
        0
    );
    let paid = gold(&app);
    assert!(paid < before);
    assert!(app.world().resource::<GameTime>().total_minutes() > minutes);
    prepare(&mut app);
    assert_eq!(gold(&app), paid);
}
