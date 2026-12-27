//! Spend campaign rewards through the same portrait and service actions as the building UI.
use super::*;
use crate::mm6::game::{
    events::{
        houses::{self, HouseAction},
        shop,
    },
    ui::{BuildingScreen, HouseProfile, OverlayImage, house::Service},
};
use bevy::ecs::system::RunSystemOnce;
use openmm_data::evt::GameEvent;

fn enter(app: &mut App, house_id: u32, map: &str) {
    visit(app, map);
    let w = app.world_mut();
    w.remove_resource::<NpcProfile>();
    w.resource_mut::<UiState>().mode = UiMode::World;
    let entry = &w.resource::<GameAssets>().data().houses.as_ref().unwrap().houses[&house_id];
    let hour = w.resource::<GameTime>().hour();
    let wait = (0..24).find(|n| entry.open_at((hour + n) % 24)).unwrap();
    w.resource_mut::<GameTime>().advance_minutes(wait * 60);
    w.resource_mut::<EventQueue>()
        .push_single(GameEvent::SpeakInHouse { house_id });
    app.update();
    assert_eq!(app.world().resource::<HouseProfile>().id, house_id);
}

fn train_one(w: &mut World, i: usize, house: u32) -> bool {
    let member = &w.resource::<Party>().members[i];
    let conditions = member.conditions;
    let level = member.level;
    let points = member.skill_points;
    let gold = w.resource::<WorldState>().game_vars.gold;
    let db = w.resource::<GameAssets>().data().houses.as_ref().unwrap();
    let price = db.houses[&house].training_cost(level, member.class.tier(), shop::merchant(w.resource(), member));
    if price > gold {
        return false;
    }

    // Each run_system_once creates a new reader. Never replay a previous portrait's purchase.
    w.resource_mut::<Messages<HouseAction>>().clear();
    w.write_message(HouseAction::Select(Some(i)));
    w.run_system_once(houses::handle).unwrap();
    let Some(slot) = w
        .resource::<HouseProfile>()
        .services
        .iter()
        .position(|row| matches!(row.action, Service::Train))
    else {
        return false;
    };
    w.resource_mut::<Messages<HouseAction>>().clear();
    let first_week = !w.resource::<HouseProfile>().trained;
    w.write_message(HouseAction::Choose(slot));
    w.run_system_once(houses::handle).unwrap();
    let member = &w.resource::<Party>().members[i];
    let balance = w.resource::<WorldState>().game_vars.gold;
    if member.level == level {
        assert_eq!(balance, gold);
        return false;
    }
    assert_eq!(member.level, level + 1);
    assert_eq!(balance, gold - price);
    assert_eq!(member.skill_points, points + 5 + i32::from(member.level) / 10);
    // Only the first purchase advances a week. Poison, disease and insanity
    // from earlier encounters can limit what the overnight rest restores.
    let saved = &w.resource::<ActiveSave>().party.characters[i];
    let now = w.resource::<GameTime>().total_minutes();
    if first_week && let Some(expected) = saved.clone().rest(conditions, member.max_hp, member.max_sp, now) {
        assert_eq!((member.hp, member.sp, member.conditions), expected);
    } else {
        assert!(member.hp >= member.max_hp && member.sp >= member.max_sp);
    }
    assert_eq!((saved.hp, saved.sp), (i32::from(member.hp), i32::from(member.sp)));
    true
}

pub(super) fn train(app: &mut App) {
    let stats = |w: &World| {
        w.resource::<Party>()
            .members
            .each_ref()
            .map(|m| (m.level, m.skill_points, m.hp, m.sp, m.experience))
    };
    let before = stats(app.world());
    let purse = app.world().resource::<WorldState>().game_vars.gold;
    // Visit cheaper halls first. Skip halls whose executable cap cannot improve on the last one.
    let mut halls = [(79, "oute3.odm"), (81, "outd1.odm"), (85, "outd3.odm")];
    let db = app.world().resource::<GameAssets>().data().houses.as_ref().unwrap();
    halls.sort_by(|(a, _), (b, _)| db.houses[a].val.total_cmp(&db.houses[b].val));
    let mut previous = 0;
    for (house, map) in halls {
        let w = app.world();
        let db = w.resource::<GameAssets>().data().houses.as_ref().unwrap();
        let cap = db.services.training_limit(house).unwrap();
        if cap <= previous || !w.resource::<Party>().members.iter().any(|m| u16::from(m.level) < cap) {
            continue;
        }
        enter(app, house, map);
        let w = app.world_mut();
        // One level per portrait per round so one character cannot exhaust the purse.
        loop {
            let mut gained = false;
            for i in 0..before.len() {
                gained |= train_one(w, i, house);
            }
            if !gained {
                break;
            }
        }
        w.resource_mut::<Messages<HouseAction>>().clear();
        w.remove_resource::<HouseProfile>();
        w.remove_resource::<BuildingScreen>();
        w.remove_resource::<OverlayImage>();
        w.resource_mut::<UiState>().mode = UiMode::World;
        if w.resource::<Party>().members.iter().all(|m| u16::from(m.level) < cap) {
            break;
        }
        previous = cap;
    }
    let trained = stats(app.world());
    let balance = app.world().resource::<WorldState>().game_vars.gold;
    println!("CAMPAIGN training {before:?} -> {trained:?}, gold {purse} -> {balance}");
    assert_eq!(before.map(|s| s.4), trained.map(|s| s.4));
    assert!(balance < purse);
    reload(app);
    assert_eq!(stats(app.world()), trained);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, balance);
}
