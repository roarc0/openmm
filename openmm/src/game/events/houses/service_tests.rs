use super::*;

fn service_app() -> App {
    let data = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::from_file(crate::game::save::slots::new_game_template()).unwrap();
    let mut app = App::new();
    app.insert_resource(data)
        .insert_resource(save)
        .insert_resource(Time::<()>::default())
        .init_resource::<WorldState>()
        .init_resource::<Party>()
        .init_resource::<EventQueue>()
        .init_resource::<Assets<Image>>()
        .init_resource::<GameTime>()
        .init_resource::<UiState>()
        .add_message::<HouseAction>()
        .add_message::<Reaction>()
        .add_systems(Update, handle);
    app
}
fn enter(app: &mut App, id: u32, screen: &str) {
    let world = app.world_mut();
    world.resource_mut::<UiState>().mode = UiMode::Building;
    let data = world.resource::<GameAssets>();
    let mut profile = HouseProfile { id, ..default() };
    profile.init_services(screen, &data.data().text);
    add_services(
        &mut profile,
        screen,
        data,
        &world.resource::<WorldState>().game_vars,
        world.resource::<Party>(),
        Some(world.resource::<GameTime>()),
        world.resource::<ActiveSave>(),
    );
    world.insert_resource(profile);
}
fn click(app: &mut App, index: usize) {
    app.world_mut().write_message(HouseAction::Choose(index));
    app.update();
}

#[test]
#[ignore = "requires installed MM6 data"]
fn native_services_use_the_live_world_and_existing_transition_queue() {
    let mut app = service_app();
    enter(&mut app, 113, "bank");
    click(&mut app, 0);
    for command in [HouseAction::Digit(5), HouseAction::Digit(0), HouseAction::Confirm] {
        app.world_mut().write_message(command);
    }
    app.update();
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.gold, vars.bank_gold), (150, 50));
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 0;
    enter(&mut app, 92, "tavern");
    click(&mut app, 0);
    let vars = &app.world().resource::<WorldState>().game_vars;
    assert_eq!((vars.food, vars.gold), (6, 148));
    click(&mut app, 0);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 148);
    let mut clock = app.world_mut().resource_mut::<GameTime>();
    while clock.day_of_week() != 0 {
        clock.advance_hours(24.);
    }
    let before = clock.total_minutes();
    enter(&mut app, 48, "travel");
    click(&mut app, 0);
    let world = app.world_mut();
    let vars = &world.resource::<WorldState>().game_vars;
    assert_eq!(vars.gold, 123);
    assert_eq!(world.resource::<GameTime>().total_minutes(), before + 2 * 24 * 60);
    assert_eq!(world.resource::<UiState>().mode, UiMode::World);
    let event = world.resource_mut::<EventQueue>().pop().unwrap();
    assert!(
        matches!(&event.steps[0].event,GameEvent::MoveToMap{map_name,x:14317,y:2696,z:96,direction:1024,..} if map_name=="outd3.odm")
    );

    let member = &mut world.resource_mut::<Party>().members[0];
    member.hp = 1;
    member.conditions = 1;
    world.resource_mut::<WorldState>().game_vars.gold = 10000;
    enter(&mut app, 69, "temple");
    click(&mut app, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.reputation, 200);
    click(&mut app, 1);
    let member = &app.world().resource::<Party>().members[0];
    assert_eq!((member.hp, member.conditions), (member.max_hp, 0));
    let after = app.world().resource::<ActiveSave>().party.gold;
    assert!(after < 10000);
    click(&mut app, 1);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after);
    enter(&mut app, 92, "tavern");
    let before = app.world().resource::<GameTime>().total_minutes();
    click(&mut app, 1);
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after - 3);
    assert!(app.world().resource::<GameTime>().total_minutes() > before);
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::World);
    enter(&mut app, 42, "general_store");
    click(&mut app, 1);
    let Page::Pack { items, .. } = &app.world().resource::<HouseProfile>().page else {
        panic!()
    };
    let (slot, price) = items
        .iter()
        .enumerate()
        .find_map(|(i, row)| Some((i, row.as_ref()?.price)))
        .unwrap();
    for _ in 0..2 {
        app.world_mut().write_message(HouseAction::ServiceItem(slot));
        app.update();
    }
    assert_eq!(app.world().resource::<ActiveSave>().party.gold, after - 3 + price);
    assert!(
        app.world().resource::<ActiveSave>().party.characters[0]
            .pack_item(slot)
            .is_none()
    );
    enter(&mut app, 137, "guild");
    let data = app.world().resource::<GameAssets>();
    let services = &data.data().houses.as_ref().unwrap().services;
    let offer = services.membership(381).unwrap();
    assert_eq!((services.guild_award(137), offer.award, offer.fee), (Some(64), 64, 100));
}

#[test]
#[ignore = "installed New Sorpigal training and boat services"]
fn training_charges_once_per_level_and_travel_rechecks_departure() {
    let mut app = service_app();
    app.world_mut().resource_mut::<GameTime>().set_clock("04:59");
    let before = app.world().resource::<GameTime>().total_minutes();
    let mut party = app.world_mut().resource_mut::<Party>();
    let member = &mut party.members[0];
    member.level = 14;
    member.experience = required_xp(15);
    member.class = crate::game::player::party::class::Class::from_id(0).unwrap();
    member.set_skill(openmm_data::enums::EvtVariable::SKILL_MERCHANT, 0);
    let points = member.skill_points;
    enter(&mut app, 79, "training");
    click(&mut app, 0);
    assert_eq!(app.world().resource::<Party>().members[0].level, 15);
    assert_eq!(app.world().resource::<Party>().members[0].skill_points, points + 6);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 60);
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 1000;
    click(&mut app, 0);
    assert_eq!(app.world().resource::<Party>().members[0].level, 15);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 1000);
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), before + 10321);
    let mut clock = app.world_mut().resource_mut::<GameTime>();
    while clock.day_of_week() != 1 {
        clock.advance_minutes(1440);
    }
    enter(&mut app, 57, "travel");
    assert_eq!(app.world().resource::<HouseProfile>().services.len(), 1);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1440);
    let now = app.world().resource::<GameTime>().total_minutes();
    click(&mut app, 0);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 1000);
    assert_eq!(app.world().resource::<GameTime>().total_minutes(), now);
    assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
}

#[test]
#[ignore = "installed New Sorpigal weapon and spell shops"]
fn browsing_keeps_purchases_sold_until_the_first_minute_past_refill() {
    let mut app = service_app();
    app.world_mut().resource_mut::<ActiveSave>().party.start_campaign();
    app.world_mut().resource_mut::<WorldState>().game_vars.gold = 10000;
    app.world_mut().resource_mut::<GameTime>().set_clock("09:00");
    let browse = |app: &mut App| {
        enter(app, 1, "weapon_shop");
        click(app, 0);
        let Page::Goods { offers, .. } = &app.world().resource::<HouseProfile>().page else {
            panic!("missing shop rack")
        };
        offers[0].as_ref().map(|offer| offer.id)
    };
    let id = browse(&mut app).unwrap();
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert!(
        app.world().resource::<ActiveSave>().party.characters[0]
            .item_ids()
            .any(|n| n == id)
    );
    assert_eq!(browse(&mut app), None);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(2 * 1440);
    assert_eq!(browse(&mut app), None);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    assert!(browse(&mut app).is_some());
    let gold = app.world().resource::<WorldState>().game_vars.gold;
    enter(&mut app, 137, "guild");
    click(&mut app, 0);
    let book = app
        .world()
        .resource::<ActiveSave>()
        .party
        .shop_item(137, Stock::Guild, 0)
        .unwrap();
    assert!((300..344).contains(&book));
    app.world_mut().write_message(HouseAction::Buy(0));
    app.update();
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, gold);
    assert_eq!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .shop_item(137, Stock::Guild, 0),
        Some(book)
    );
}
