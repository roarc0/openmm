//! Commands for native house services. Scripted dialogue still uses GLOBAL.EVT.
use crate::game::{
    events::EventQueue,
    player::party::{Party, member::PartyMember},
    sound::effects::PlayUiSoundEvent,
    state::GameTime,
};
use crate::{
    assets::GameAssets,
    game::{
        save::ActiveSave,
        state::{WorldState, state::GameVariables},
        ui::{
            HouseProfile, UiMode, UiState,
            house::{Offer, Page, Service},
        },
    },
};
use bevy::prelude::*;
use openmm_data::assets::house_services::{HEAL_SOUND, can_treat, donation_reputation};
use openmm_data::{assets::global_text::Label, save::inventory::Stock};
use openmm_data::{assets::twodevents::HouseCue, enums::EvtVariable, evt::GameEvent};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bank_clamps_the_request_to_the_available_balance() {
        let mut vars = GameVariables {
            gold: 20,
            bank_gold: 0,
            ..default()
        };
        assert!(bank(&mut vars, true, 100));
        assert_eq!((vars.gold, vars.bank_gold), (0, 20));
        assert!(bank(&mut vars, false, 100));
        assert_eq!((vars.gold, vars.bank_gold), (20, 0));
    }
    #[test]
    fn bank_never_creates_gold_or_partially_commits() {
        let mut a = 100;
        let mut b = 50;
        assert!(transfer(&mut a, &mut b, 70));
        assert_eq!((a, b), (30, 120));
        for n in [-1, 0, 31] {
            assert!(!transfer(&mut a, &mut b, n));
        }
        assert_eq!((a, b), (30, 120));
        assert!(transfer(&mut b, &mut a, 70));
        assert_eq!((a, b), (100, 50));
        b = i32::MAX;
        assert!(!transfer(&mut a, &mut b, 1));
        assert_eq!((a, b), (100, i32::MAX));
    }
}

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HouseAction {
    Choose(usize),
    Digit(u8),
    Erase,
    Confirm,
    Inspect(usize),
    Buy(usize),
}

fn transfer(from: &mut i32, to: &mut i32, n: i32) -> bool {
    if n <= 0 || n > *from {
        return false;
    }
    let Some(new) = to.checked_add(n) else {
        return false;
    };
    *from -= n;
    *to = new;
    true
}

fn bank(vars: &mut GameVariables, deposit: bool, n: i32) -> bool {
    let GameVariables { gold, bank_gold, .. } = vars;
    if deposit {
        transfer(gold, bank_gold, n.min(*gold))
    } else {
        transfer(bank_gold, gold, n.min(*bank_gold))
    }
}

fn stock_page(
    house: &HouseProfile,
    save: &ActiveSave,
    stock: Stock,
    assets: &GameAssets,
    images: &mut Assets<Image>,
) -> Page {
    let offers = (0..Stock::SLOTS)
        .map(|slot| {
            let id = save.party.shop_item(house.id, stock, slot)?;
            let item = assets.data().items_table.as_ref()?.get(id)?;
            let mut icon = crate::assets::dynamic_to_bevy_image(assets.lod().item_icon(&item.pic_file)?);
            icon.sampler = bevy::image::ImageSampler::nearest();
            let image = images.add(icon);
            let size = images.get(&image)?.size();
            // Base quote. Enchantment values and Merchant discounts are not yet modeled.
            let price = (item.value as f32 * house.multiplier) as i32;
            if price <= 0 {
                return None;
            }
            Some(Offer {
                image,
                size: Stock::footprint(size.x, size.y),
                name: item.name.clone(),
                price,
                id,
            })
        })
        .collect();
    Page::Goods {
        stock,
        offers,
        recipient: 0,
        names: save.party.characters.each_ref().map(|c| c.name.clone()),
    }
}

pub(crate) fn handle(
    mut commands: MessageReader<HouseAction>,
    mut party: ResMut<Party>,
    mut clock: ResMut<GameTime>,
    mut queue: ResMut<EventQueue>,
    mut sfx: Option<MessageWriter<PlayUiSoundEvent>>,
    mut teardown: Commands,
    profile: Option<ResMut<HouseProfile>>,
    mut state: ResMut<WorldState>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
) {
    let Some(mut house) = profile else {
        commands.clear();
        return;
    };
    if ui.mode != UiMode::Building {
        commands.clear();
        return;
    }
    let Some(db) = assets.data().houses.as_ref() else {
        return;
    };
    let Some(entry) = db.houses.get(&house.id) else {
        return;
    };
    let play = |cue, sfx: &mut Option<MessageWriter<PlayUiSoundEvent>>| {
        if let Some(sound_id) = db.movies.get(&entry.picture_id).and_then(|movie| movie.cue(cue))
            && assets
                .dsounds()
                .is_some_and(|table| table.get_by_id(sound_id).is_some())
            && let Some(writer) = sfx.as_mut()
        {
            writer.write(PlayUiSoundEvent { sound_id });
        }
    };
    let label = |key| assets.data().text.get(key).unwrap_or_default();
    let mut status = |text: &str| ui.footer.set_status(text, 3., time.elapsed_secs_f64());
    for action in commands.read() {
        let house_id = house.id;
        match *action {
            HouseAction::Choose(index) if matches!(house.page, Page::Main) => {
                let Some(service) = house
                    .services
                    .get(index)
                    .filter(|row| !row.label.is_empty())
                    .map(|row| row.action)
                else {
                    continue;
                };
                match service {
                    Service::Heal(i) => {
                        let member = &mut party.members[i];
                        let saved = &mut save.party.characters[i];
                        let Some(price) = healing_price(entry, member, saved) else {
                            continue;
                        };
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::Insufficient, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        member.hp = member.max_hp.max(member.hp);
                        member.sp = member.max_sp.max(member.sp);
                        member.conditions = 0;
                        saved.hp = member.hp.into();
                        saved.sp = member.sp.into();
                        saved.clear_conditions();
                        house.services[index].label.clear();
                        status(label(Label::Healed));
                        if let Some(writer) = sfx.as_mut() {
                            writer.write(PlayUiSoundEvent { sound_id: HEAL_SOUND });
                        }
                    }
                    Service::Donate => {
                        let price = entry.val as i32;
                        if price <= 0 || state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::Insufficient, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        state.game_vars.reputation = donation_reputation(house_id, state.game_vars.reputation);
                        save.party.reputation = state.game_vars.reputation;
                        status(label(Label::Thanks));
                        play(HouseCue::Success, &mut sfx);
                    }
                    Service::Food { days, price } => {
                        if state.game_vars.food >= days {
                            status(label(Label::Full));
                            continue;
                        }
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::Insufficient, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        state.game_vars.food = days;
                        save.party.food = days;
                        play(HouseCue::Food, &mut sfx);
                    }
                    Service::Train(i) => {
                        let Some(member) = party.members.get_mut(i) else {
                            continue;
                        };
                        let Some(limit) = db.services.training_limit(house_id) else {
                            continue;
                        };
                        if u16::from(member.level) >= limit || member.level == u8::MAX {
                            status(label(Label::TrainingLimit));
                            continue;
                        }
                        let missing = required_xp(member.level).saturating_sub(member.experience);
                        if missing > 0 {
                            status(
                                &label(Label::NeedExperience)
                                    .replacen("%d", &missing.to_string(), 1)
                                    .replacen("%d", &(member.level + 1).to_string(), 1),
                            );
                            continue;
                        }
                        let price = entry.training_cost(
                            member.level,
                            member.class.tier(),
                            member.get_skill(EvtVariable::SKILL_MERCHANT),
                        );
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::Insufficient, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        member.level += 1;
                        member.skill_points += 5 + i32::from(member.level) / 10;
                        let saved = &mut save.party.characters[i];
                        saved.level = i16::from(member.level);
                        member.refresh_maxima(assets.data().growth.as_ref(), saved);
                        member.hp = member.hp.max(member.max_hp);
                        member.sp = member.sp.max(member.max_sp);
                        saved.skill_points = member.skill_points;
                        saved.hp = i32::from(member.hp);
                        saved.sp = i32::from(member.sp);
                        if !house.trained {
                            let hours = training_hours(clock.hour(), clock.minute());
                            clock.advance_hours(hours);
                            house.trained = true;
                        }
                        house.services[index].label = training_label(member, entry, limit, &assets);
                        play(HouseCue::Success, &mut sfx);
                    }
                    Service::Travel { route, price } => {
                        let Some(destination) = db.services.routes(house_id).get(route) else {
                            continue;
                        };
                        if !destination.offered(clock.day_of_week(), |bit| state.game_vars.has_qbit(bit))
                            || openmm_data::utils::MapName::try_from(destination.map.as_str()).is_err()
                        {
                            continue;
                        }
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            continue;
                        }
                        state.game_vars.gold -= price;
                        save.party.gold = state.game_vars.gold;
                        clock.advance_hours(f32::from(destination.days) * 24.);
                        let [x, y, z] = destination.xyz;
                        queue.clear();
                        queue.push_single(GameEvent::MoveToMap {
                            x,
                            y,
                            z,
                            direction: destination.heading,
                            map_name: destination.map.clone(),
                        });
                        ui.mode = UiMode::World;
                        teardown.remove_resource::<HouseProfile>();
                        teardown.remove_resource::<crate::game::ui::BuildingScreen>();
                        teardown.remove_resource::<crate::game::ui::OverlayImage>();
                        return;
                    }
                    Service::Bank(deposit) => {
                        house.page = Page::Amount {
                            deposit,
                            digits: String::new(),
                        }
                    }
                    Service::Browse(stock) => {
                        house.page = stock_page(&house, &save, stock, &assets, &mut images);
                        status(label(if stock == Stock::Special {
                            Label::SelectSpecial
                        } else {
                            Label::SelectItem
                        }));
                    }
                }
            }
            HouseAction::Digit(n) if n < 10 => {
                if let Page::Amount { digits, .. } = &mut house.page {
                    let next = format!("{digits}{n}");
                    if let Ok(value) = next.parse::<i32>() {
                        *digits = value.to_string();
                    }
                }
            }
            HouseAction::Erase => {
                if let Page::Amount { digits, .. } = &mut house.page {
                    digits.pop();
                }
            }
            HouseAction::Confirm => {
                if let Page::Amount { deposit, digits } = &house.page {
                    let n = digits.parse().unwrap_or_default();
                    if n <= 0 {
                        continue;
                    }
                    let balance = if *deposit {
                        state.game_vars.gold
                    } else {
                        state.game_vars.bank_gold
                    };
                    if bank(&mut state.game_vars, *deposit, n) {
                        if n > balance {
                            play(HouseCue::Success, &mut sfx);
                        }
                        house.page = Page::Main;
                    } else {
                        status(label(Label::Insufficient));
                    }
                }
            }
            HouseAction::Choose(index) => {
                if let Page::Goods { recipient, names, .. } = &mut house.page
                    && index < names.len()
                {
                    *recipient = index;
                }
            }
            HouseAction::Buy(slot) | HouseAction::Inspect(slot) => {
                let Page::Goods {
                    stock,
                    offers,
                    recipient,
                    ..
                } = &mut house.page
                else {
                    continue;
                };
                let Some(offer) = offers.get(slot).and_then(Option::as_ref) else {
                    continue;
                };
                if matches!(action, HouseAction::Inspect(_)) {
                    status(&format!("{}   {} {}", offer.name, offer.price, label(Label::Gold)));
                    continue;
                }
                if state.game_vars.gold < offer.price {
                    status(label(Label::Insufficient));
                    continue;
                }
                if save.party.shop_item(house_id, *stock, slot) != Some(offer.id) {
                    continue;
                }
                if save
                    .party
                    .take_stock(house_id, *stock, slot, *recipient, offer.size)
                    .is_none()
                {
                    status(label(Label::Full));
                    continue;
                }
                state.game_vars.gold -= offer.price;
                state.game_vars.give_item(i32::from(offer.id), 1);
                status(&format!("{}   −{} {}", offer.name, offer.price, label(Label::Gold)));
                offers[slot] = None;
            }
            _ => continue,
        }
        house.balance = state.game_vars.bank_gold;
        save.party.gold = state.game_vars.gold;
        save.party.bank_gold = state.game_vars.bank_gold;
    }
}

#[test]
fn training_costs_a_week_and_ends_at_nine() {
    assert_eq!(required_xp(1), 1000);
    assert_eq!(required_xp(9), 45000);
    assert_eq!(training_hours(12, 30), 188.5);
    assert_eq!(training_hours(4, 0), 173.);
}

fn required_xp(level: u8) -> i64 {
    let n = i64::from(level);
    n * (n + 1) * 500
}

// MM6 adds 172 hours to the wait until the next 5am, once per visit.
fn training_hours(hour: u32, minute: u32) -> f32 {
    let next = if hour < 5 { 5 } else { 29 };
    (172 + next - hour) as f32 - minute as f32 / 60.
}

fn training_label(
    member: &PartyMember,
    entry: &openmm_data::assets::twodevents::HouseEntry,
    limit: u16,
    assets: &GameAssets,
) -> String {
    let text = &assets.data().text;
    if u16::from(member.level) >= limit || member.level == u8::MAX || member.experience < required_xp(member.level) {
        return member.name.clone();
    }
    let price = entry.training_cost(
        member.level,
        member.class.tier(),
        member.get_skill(EvtVariable::SKILL_MERCHANT),
    );
    format!(
        "{}  {} {}",
        member.name,
        price,
        text.get(Label::Gold).unwrap_or_default()
    )
}

fn healing_price(
    entry: &openmm_data::assets::twodevents::HouseEntry,
    member: &PartyMember,
    saved: &openmm_data::save::character::SaveCharacter,
) -> Option<i32> {
    let injured = member.hp < member.max_hp || member.sp < member.max_sp || member.conditions != 0;
    (injured && can_treat(entry.id, member.conditions))
        .then(|| ((entry.val * saved.healing_factor(member.conditions) as f32) as i32).max(1))
}

pub(super) fn add_services(
    profile: &mut HouseProfile,
    screen: &str,
    assets: &GameAssets,
    vars: &GameVariables,
    party: &Party,
    clock: Option<&GameTime>,
    save: &ActiveSave,
) {
    let data = assets.data();
    let Some(db) = data.houses.as_ref() else {
        return;
    };
    let Some(entry) = db.houses.get(&profile.id) else {
        return;
    };
    let label = |key| data.text.get(key).unwrap_or_default();
    let merchant = party.members[0].get_skill(EvtVariable::SKILL_MERCHANT);
    match screen {
        "temple" => {
            profile.add_service(
                Service::Donate,
                format!("{} {} {}", label(Label::Donate), entry.val as i32, label(Label::Gold)),
            );
            for (i, (member, saved)) in party.members.iter().zip(&save.party.characters).enumerate() {
                if let Some(price) = healing_price(entry, member, saved) {
                    profile.add_service(
                        Service::Heal(i),
                        format!(
                            "{} {} {} {}",
                            label(Label::Heal),
                            member.name,
                            price,
                            label(Label::Gold)
                        ),
                    );
                }
            }
        }
        "tavern" => {
            let (days, price) = entry.food_offer(merchant);
            profile.add_service(
                Service::Food { days, price },
                label(Label::FillPacks)
                    .replacen("%d", &days.to_string(), 1)
                    .replacen("%d", &price.to_string(), 1),
            );
        }
        "training" => {
            let Some(limit) = db.services.training_limit(entry.id) else {
                return;
            };
            profile.notice = label(Label::Train).into();
            for (index, member) in party.members.iter().enumerate() {
                profile.add_service(Service::Train(index), training_label(member, entry, limit, assets));
            }
        }
        "travel" => {
            let Some(clock) = clock else {
                return;
            };
            let price = entry.fare(merchant);
            for (index, route) in db.services.routes(entry.id).iter().enumerate() {
                if !route.offered(clock.day_of_week(), |bit| vars.has_qbit(bit)) {
                    continue;
                }
                let Some(map) = data.mapstats.get(&route.map) else {
                    continue;
                };
                profile.add_service(
                    Service::Travel { route: index, price },
                    label(Label::Route)
                        .replacen("%d", &route.days.to_string(), 1)
                        .replace("%s", &map.name),
                );
            }
            profile.notice = if profile.services.is_empty() {
                label(Label::NoRoute).into()
            } else {
                label(Label::Fare).replace("%d", &price.to_string())
            };
        }
        _ => {}
    }
}

#[test]
#[ignore = "requires installed MM6 data"]
fn native_services_use_the_live_world_and_existing_transition_queue() {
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
        .add_systems(Update, handle);
    let enter = |app: &mut App, id: u32, screen: &str| {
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
    };
    let click = |app: &mut App, index| {
        app.world_mut().write_message(HouseAction::Choose(index));
        app.update();
    };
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
        matches!(&event.steps[0].event,GameEvent::MoveToMap{map_name,x:14317,y:2696,z:96,direction:1024} if map_name=="outd3.odm")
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
}
