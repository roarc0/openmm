//! Commands for native house services. Scripted dialogue still uses GLOBAL.EVT.
pub(crate) mod audio;
pub(crate) mod towns;
use super::reactions::{Cue, Reaction};
use crate::mm6::game::{
    events::EventQueue,
    player::party::{Party, member::PartyMember},
    sound::effects::{Feedback, Speaker},
    state::GameTime,
};
use crate::mm6::{
    assets::GameAssets,
    game::{
        save::ActiveSave,
        state::{WorldState, state::GameVariables},
        ui::{
            HouseProfile, UiMode, UiState,
            house::{Departure, Offer, Page, Service},
        },
    },
    screens::FeedbackSound,
};
use bevy::prelude::*;
use openmm_data::assets::house_services::{can_treat, donation_reputation};
use openmm_data::{assets::global_text::Label, save::inventory::Stock};
use openmm_data::{assets::twodevents::HouseCue, evt::GameEvent};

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
    Offer(u16),
    Accept,
    /// None cycles through portraits, including patients who cannot act.
    Select(Option<usize>),
    ServiceItem(usize),
    InspectItem(usize),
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
            let mut icon = crate::mm6::assets::dynamic_to_bevy_image(assets.lod().item_icon(&item.pic_file)?);
            icon.sampler = bevy::image::ImageSampler::nearest();
            let image = images.add(icon);
            let size = images.get(&image)?.size();
            Some(Offer {
                image,
                size: Stock::footprint(size.x, size.y),
                name: item.name.clone(),
                value: save.party.shop_value(house.id, stock, slot, assets.assets())?,
                id,
            })
        })
        .collect();
    Page::Goods { stock, offers }
}

// Oracle access is a 2DEvents exit, not an inbound MoveToMap in ORACLE.EVT.
// Only this house has a verified indoor destination and Party Start marker.
fn oracle_exit<'a>(
    entry: &openmm_data::assets::twodevents::HouseEntry,
    vars: &GameVariables,
    assets: &'a GameAssets,
) -> Option<&'a openmm_data::assets::mapstats::MapInfo> {
    if entry.id != 170 || entry.quest_restriction <= 0 || !vars.has_qbit(entry.quest_restriction.into()) {
        return None;
    }
    assets.data().mapstats.get_by_index(entry.exit_map.into())
}

pub(crate) fn handle(
    mut commands: MessageReader<HouseAction>,
    mut town: towns::Town,
    mut reactions: MessageWriter<Reaction>,
    mut party: ResMut<Party>,
    mut clock: ResMut<GameTime>,
    mut queue: ResMut<EventQueue>,
    mut sfx: Feedback,
    mut teardown: Commands,
    profile: Option<ResMut<HouseProfile>>,
    npc: Option<ResMut<crate::mm6::game::actors::npc_dialogue::NpcProfile>>,
    mut state: ResMut<WorldState>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
) {
    if !matches!(ui.mode, UiMode::Building | UiMode::NpcDialogue) {
        commands.clear();
        return;
    }
    let mut profile = profile;
    if let Some(house) = profile.as_deref_mut()
        && let Some(departure) = &house.departure
    {
        commands.clear();
        if time.elapsed() >= departure.ready_at {
            queue.clear();
            queue.push_without_autosave(house.departure.take().unwrap().event);
            close_house(&mut ui, &mut teardown);
        }
        return;
    }
    let mut npc = npc;
    for &action in commands.read() {
        let selection = match action {
            HouseAction::Select(target) => Some(target.unwrap_or_else(|| (party.active + 1) % party.members.len())),
            // The bank owns the number keys only during amount entry.
            HouseAction::Digit(n @ 1..=4) if profile.as_ref().is_some_and(|h| matches!(h.page, Page::Main)) => {
                Some(usize::from(n - 1))
            }
            _ => None,
        };
        let action = if let Some(i) = selection {
            if i >= party.members.len() || i == party.active {
                continue;
            }
            party.active = i;
            ui.footer.dismiss_status();
            if let Some(house) = profile.as_deref_mut()
                && let Some(entry) = assets.data().houses.as_ref().and_then(|db| db.houses.get(&house.id))
            {
                let screen = super::events::building_screen_for_type(&entry.building_type);
                house.init_services(screen, &assets.data().text);
                add_services(house, screen, &assets, &state.game_vars, &party, Some(&clock), &save);
                if let Page::Pack { service, .. } = house.page {
                    house.page = super::shop::pack_page(service, i, entry, &save, &party, &assets, &mut images);
                }
            }
            if let Some(person) = npc.as_deref_mut() {
                let speaker = &party.members[i];
                person.select_speaker(&speaker.name, speaker.portrait.is_male());
                if person.refused() {
                    person.street_reply(&assets, &save, &state, &party);
                }
            }
            let Some(topic) = npc.as_ref().and_then(|n| n.offer) else {
                continue;
            };
            HouseAction::Offer(topic)
        } else {
            action
        };
        // Compare per action so two trades in a frame each get their own feedback.
        let before = state.game_vars.gold;
        let settle = |gold: i32, sfx: &mut Feedback| {
            if gold != before {
                sfx.play(FeedbackSound::GoldChanged);
            }
        };
        if ui.mode == UiMode::NpcDialogue {
            if let HouseAction::Offer(id) = action
                && let Some(npc) = npc.as_deref_mut()
                && npc.topics.iter().any(|(topic, _)| *topic == id)
                && npc.native_topic(id)
            {
                if town.visit(
                    id,
                    npc,
                    profile.as_deref(),
                    &mut state,
                    &mut save,
                    &party,
                    &assets,
                    &clock,
                ) {
                    close_house(&mut ui, &mut teardown);
                    teardown.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcProfile>();
                    teardown.remove_resource::<crate::mm6::game::actors::npc_dialogue::NpcPortrait>();
                    break;
                }
                settle(state.game_vars.gold, &mut sfx);
                continue;
            }
            if let Some(npc) = npc.as_deref_mut()
                && let Some(reaction) = super::guild::dialogue(
                    action,
                    npc,
                    &mut save,
                    &mut state.game_vars,
                    &assets,
                    &mut party,
                    clock.total_minutes(),
                )
            {
                reactions.write(reaction);
                settle(state.game_vars.gold, &mut sfx);
            }
            continue;
        }
        let Some(house) = profile.as_deref_mut() else { continue };
        if house.picker_count() > 0 {
            continue;
        }
        let Some(db) = assets.data().houses.as_ref() else {
            return;
        };
        let Some(entry) = db.houses.get(&house.id) else {
            return;
        };
        // A queued click may outlive the character who opened the page.
        let screen = super::events::building_screen_for_type(&entry.building_type);
        if requires_speaker(screen) && !openmm_data::save::character::can_act(party.members[party.active].conditions) {
            continue;
        }
        let movie = db.movies.get(&entry.picture_id);
        let play = |cue, sfx: &mut Feedback| {
            sfx.say(Speaker::Owner, movie.and_then(|m| m.cue(cue)));
        };
        let label = |key| assets.data().text.get(key).unwrap_or_default();
        let mut status = |text: &str| ui.footer.set_status(text, 3., time.elapsed_secs_f64());
        let house_id = house.id;
        match action {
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
                    Service::EnterMap => {
                        let Some(map) = oracle_exit(entry, &state.game_vars, &assets) else {
                            continue;
                        };
                        let Ok(room) = openmm_data::blv::Blv::load(assets.assets(), &map.filename) else {
                            warn!("Cannot load house exit map {}", map.filename);
                            continue;
                        };
                        let Some(start) = room
                            .decorations
                            .iter()
                            .find(|d| d.name.eq_ignore_ascii_case("Party Start"))
                        else {
                            warn!("Missing Party Start in {}", map.filename);
                            continue;
                        };
                        let [x, y, z] = start.position;
                        queue.clear();
                        queue.push_single(GameEvent::MoveToMap {
                            x,
                            y,
                            z,
                            direction: start.yaw,
                            pitch: 0,
                            vertical_speed: 0,
                            house_id: 0,
                            icon: 0,
                            map_name: map.filename.clone(),
                        });
                        close_house(&mut ui, &mut teardown);
                        return;
                    }
                    Service::Study(skill) => {
                        let row = index;
                        let index = party.active;
                        let Some(member) = party.members.get_mut(index) else {
                            continue;
                        };
                        if !openmm_data::save::character::can_act(member.conditions) {
                            status(&unable_to_act(member, &assets));
                            continue;
                        }
                        let saved = &save.party.characters[index];
                        if !db
                            .services
                            .guild_award(house_id)
                            .is_some_and(|id| saved.has_guild_award(id))
                        {
                            if let Some(text) = assets.npctext().and_then(|t| t.get(172)) {
                                status(&text.text);
                            }
                            continue;
                        }
                        let name = assets.data().text.skill_name(skill).unwrap_or_default();
                        if !assets
                            .data()
                            .growth
                            .as_ref()
                            .is_some_and(|g| g.can_learn(member.class.id(), skill))
                        {
                            status(&label(Label::Ineligible).replacen("%s", &member.name, 1).replacen(
                                "%s",
                                member.class.name(),
                                1,
                            ));
                            continue;
                        }
                        if member.skills[skill] != 0 {
                            status(&label(Label::AlreadyKnows).replace("%s", name));
                            continue;
                        }
                        let price = entry.study_price(super::shop::merchant(&save, member));
                        if state.game_vars.gold < price {
                            sfx.say(Speaker::Owner, movie.and_then(|m| m.shop_refusal()));
                            status(label(Label::Insufficient));
                            continue;
                        }
                        state.game_vars.gold -= price;
                        save.party.characters[index].skills[skill] = 1;
                        member.skills[skill] = 1;
                        house.services[row].label.clear();
                        guild_notice(house, member, &assets);
                        reactions.write(Reaction::house(index, Cue::Study));
                    }
                    Service::Pack(service) => {
                        use openmm_data::save::inventory::ItemService;
                        house.page =
                            super::shop::pack_page(service, party.active, entry, &save, &party, &assets, &mut images);
                        status(label(match service {
                            ItemService::Sell => Label::SelectSell,
                            ItemService::Repair => Label::SelectRepair,
                            ItemService::Identify => Label::SelectIdentify,
                        }));
                    }
                    Service::Drink | Service::Tip => {
                        use crate::mm6::game::player::party::creation::SplitMix64;
                        use openmm_data::save::party::tavern::Drink;
                        let i = party.active;
                        if matches!(service, Service::Tip) && !save.party.had_drink(house_id) {
                            status(label(Label::DrinkFirst));
                            continue;
                        }
                        if state.game_vars.gold < 1 {
                            status(label(Label::Insufficient));
                            play(HouseCue::TavernRefusal, &mut sfx);
                            continue;
                        }
                        let mut rng = SplitMix64::seeded();
                        if matches!(service, Service::Drink) {
                            if !save.party.buy_drink(house_id) {
                                continue;
                            }
                            house.reply = None;
                            let result = Drink::roll(|n| rng.index(n));
                            let cue = match result {
                                Drink::Drunk | Drink::Hiccup => Cue::Hiccup,
                                _ => Cue::Drink,
                            };
                            let member = &mut party.members[i];
                            let saved = &mut save.party.characters[i];
                            match result {
                                Drink::Drunk => saved.apply_evt_condition(
                                    &mut member.conditions,
                                    openmm_data::enums::EvtVariable::COND_DRUNK,
                                    false,
                                    clock.ticks(),
                                ),
                                Drink::Bonus(index, amount) => {
                                    member.attr_bonuses[index] = member.attr_bonuses[index].wrapping_add(amount);
                                    saved.stat_bonuses[index] = member.attr_bonuses[index];
                                }
                                _ => {}
                            }
                            member.refresh_maxima(assets.data().growth.as_ref(), saved, clock.total_minutes());
                            status(label(Label::Hiccup));
                            play(HouseCue::Food, &mut sfx);
                            reactions.write(Reaction::house(i, cue));
                        } else {
                            let saved = save.party.tavern_tip(house_id);
                            let Some((slot, news)) = assets.data().news_table.as_ref().and_then(|table| {
                                table.regional(assets.assets(), &state.map.name.filename(), saved, |n| rng.index(n))
                            }) else {
                                continue;
                            };
                            house.reply = Some(news.text.clone());
                            if saved.is_none() {
                                save.party.remember_tip(house_id, slot);
                                reactions.write(Reaction::house(i, Cue::Tip));
                            }
                        }
                        state.game_vars.gold -= 1;
                    }
                    Service::Room(price) => {
                        if state.game_vars.gold < price {
                            play(HouseCue::TavernRefusal, &mut sfx);
                            status(label(Label::Insufficient));
                            continue;
                        }
                        state.game_vars.gold -= price;
                        rest_at_inn(&mut party, &mut save, &mut clock, &assets);
                        play(HouseCue::Room, &mut sfx);
                        ui.footer.dismiss_status();
                        ui.mode = UiMode::World;
                    }
                    Service::Heal => {
                        let i = party.active;
                        let member = &mut party.members[i];
                        let saved = &mut save.party.characters[i];
                        let Some(price) = healing_price(entry, member, saved) else {
                            continue;
                        };
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::TempleRefusal, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        // 0x49E08A clears afflictions before deriving full HP and SP.
                        saved.clear_conditions();
                        if let Some((hp, sp)) = assets
                            .data()
                            .growth
                            .as_ref()
                            .and_then(|table| table.live_maxima(saved, 0, clock.total_minutes()))
                        {
                            member.max_hp = hp;
                            member.max_sp = sp;
                        }
                        member.hp = member.max_hp;
                        member.sp = member.max_sp;
                        member.conditions = 0;
                        saved.hp = member.hp.into();
                        saved.sp = member.sp.into();
                        house.services[index].label.clear();
                        reactions.write(Reaction::house(i, Cue::Heal));
                        status(label(Label::Healed));
                        sfx.play(FeedbackSound::TempleHealed);
                    }
                    Service::Donate => {
                        let price = entry.val as i32;
                        if price <= 0 || state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::TempleRefusal, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        // The Temple of Baa penalty follows the blessing checks at 0x49df33.
                        let base = state.game_vars.reputation;
                        let reputation = save.party.effective_reputation(
                            &save.npcs,
                            openmm_data::assets::house_services::donation_standing(base),
                        );
                        let i = party.active;
                        let count = house.donations[i];
                        house.donations[i] = count.wrapping_add(1);
                        let now = clock.total_minutes();
                        for (sound, effect) in
                            assets
                                .data()
                                .casting
                                .temple_blessings(count, clock.day_of_week(), reputation)
                        {
                            use openmm_data::assets::spells::casting::Effect;
                            match effect {
                                Effect::Buff { kind, minutes, mastery } => {
                                    save.party.grant_buff(kind, mastery, now + minutes, i)
                                }
                                Effect::Boon(boon) => {
                                    boon.apply(
                                        &mut save.party,
                                        None,
                                        party.members.each_ref().map(|m| m.conditions),
                                        now,
                                    );
                                    for (m, c) in party.members.iter_mut().zip(&save.party.characters) {
                                        m.refresh_maxima(assets.data().growth.as_ref(), c, now);
                                    }
                                }
                                _ => continue,
                            }
                            sfx.play_id(Some(sound));
                        }
                        state.game_vars.reputation = donation_reputation(house_id, base);
                        save.party.reputation = state.game_vars.reputation;
                        reactions.write(Reaction::house(party.active, Cue::Donate));
                        status(label(Label::Thanks));
                    }
                    Service::Food { days, price } => {
                        if state.game_vars.food >= days {
                            reactions.write(Reaction::house(party.active, Cue::Full));
                            status(label(Label::Full));
                            continue;
                        }
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::TavernRefusal, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        state.game_vars.food = days;
                        save.party.food = days;
                        play(HouseCue::Food, &mut sfx);
                    }
                    Service::Train => {
                        let i = party.active;
                        let Some(member) = party.members.get_mut(i) else {
                            continue;
                        };
                        let Some(limit) = db.services.training_limit(house_id) else {
                            continue;
                        };
                        let price = match training_price(member, entry, limit, &save) {
                            Ok(price) => price,
                            Err(reason) => {
                                if matches!(reason, TrainingRefusal::Experience(_)) {
                                    play(HouseCue::NeedsExperience, &mut sfx);
                                }
                                status(&reason.text(member, &assets));
                                continue;
                            }
                        };
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::TrainingRefusal, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        reactions.write(Reaction::house(i, Cue::Train));
                        member.level += 1;
                        let points = 5 + i32::from(member.level) / 10;
                        member.skill_points += points;
                        // 0x49a05a reports the points earned this level.
                        status(
                            &label(Label::LevelGained)
                                .replacen("%s", &member.name, 1)
                                .replacen("%lu", &member.level.to_string(), 1)
                                .replacen("%lu", &points.to_string(), 1),
                        );
                        let saved = &mut save.party.characters[i];
                        saved.level = i16::from(member.level);
                        member.refresh_maxima(assets.data().growth.as_ref(), saved, clock.total_minutes());
                        member.hp = member.hp.max(member.max_hp);
                        member.sp = member.sp.max(member.max_sp);
                        saved.skill_points = member.skill_points;
                        saved.hp = i32::from(member.hp);
                        saved.sp = i32::from(member.sp);
                        if !house.trained {
                            let minutes = training_minutes(clock.hour(), clock.minute());
                            super::rest::advance_with_rest(&mut party, &mut save, &mut clock, &assets, minutes);
                            house.trained = true;
                        }
                        house.services[index].label = training_label(&party.members[i], entry, limit, &assets, &save);
                        play(HouseCue::Training, &mut sfx);
                    }
                    Service::FixPrices => {
                        let vars = &mut state.game_vars;
                        let Some(bit) = stable_agreement(house_id, vars) else {
                            continue;
                        };
                        // 0x49d575 sets the local agreement, then checks all nine before
                        // enabling Lady Fleise's GLOBAL.EVT turn-in.
                        vars.set_qbit(bit);
                        if (147..=155).all(|n| vars.has_qbit(n)) {
                            vars.set_qbit(117);
                        }
                        house.reply = assets.npctext().and_then(|t| t.get(136)).map(|r| r.text.clone());
                        house.services[index].label.clear();
                    }
                    Service::Travel { route, price } => {
                        let Some(destination) = db.services.routes(house_id).get(route) else {
                            continue;
                        };
                        let Ok(target) = openmm_data::utils::MapName::try_from(destination.map.as_str()) else {
                            continue;
                        };
                        if !destination.offered(clock.day_of_week(), |bit| state.game_vars.has_qbit(bit)) {
                            continue;
                        }
                        if state.game_vars.gold < price {
                            status(label(Label::Insufficient));
                            play(HouseCue::TravelRefusal, &mut sfx);
                            continue;
                        }
                        state.game_vars.gold -= price;
                        crate::mm6::game::save::write::autosave::departing(
                            &mut teardown,
                            &save,
                            &state,
                            &party,
                            &clock,
                            &target,
                        );
                        play(HouseCue::Departure, &mut sfx);
                        let days = save.party.transport_days(&save.npcs, house_id, destination.days);
                        let minutes = u32::from(days) * 24 * 60;
                        super::rest::advance_with_rest(&mut party, &mut save, &mut clock, &assets, minutes);
                        // MM6 0x49d92f distinguishes a coach from a ship.
                        let cue = if house_id < openmm_data::assets::house_services::FIRST_BOAT {
                            Cue::Coach
                        } else {
                            Cue::Ship
                        };
                        reactions.write(Reaction::house(party.active, cue));
                        let [x, y, z] = destination.xyz;
                        // 0x49d93e / 0x49d958. Let the audio and rendering systems
                        // continue updating during the original departure interval.
                        let delay = if house_id < openmm_data::assets::house_services::FIRST_BOAT {
                            1500
                        } else {
                            2500
                        };
                        house.departure = Some(Departure {
                            ready_at: time.elapsed() + std::time::Duration::from_millis(delay),
                            event: GameEvent::MoveToMap {
                                x,
                                y,
                                z,
                                direction: destination.heading,
                                pitch: 0,
                                vertical_speed: 0,
                                house_id: 0,
                                icon: 0,
                                map_name: destination.map.clone(),
                            },
                        });
                    }
                    Service::Bank(deposit) => {
                        house.page = Page::Amount {
                            deposit,
                            digits: String::new(),
                        }
                    }
                    Service::Browse(stock) => {
                        super::shop::refill(&mut save, &mut state.game_vars, &assets, house_id, clock.ticks());
                        house.page = stock_page(house, &save, stock, &assets, &mut images);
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
                            play(HouseCue::BankLimit, &mut sfx);
                        }
                        if *deposit {
                            reactions.write(Reaction::house(party.active, Cue::Deposit));
                        }
                        house.page = Page::Main;
                    } else {
                        status(label(Label::Insufficient));
                    }
                }
            }
            HouseAction::ServiceItem(_) | HouseAction::InspectItem(_) => {
                use super::shop::Transaction;
                use openmm_data::save::inventory::ItemService::*;
                let Page::Pack { recipient, service, .. } = house.page else {
                    continue;
                };
                if recipient != party.active {
                    continue;
                }
                let Some(result) =
                    super::shop::transact(&mut house.page, action, &mut save, &mut state.game_vars, &assets)
                else {
                    continue;
                };
                match result {
                    Transaction::Inspect(message) => status(&message),
                    Transaction::Insufficient => {
                        status(label(Label::Insufficient));
                        sfx.say(Speaker::Owner, movie.and_then(|m| m.shop_refusal()));
                    }
                    Transaction::WrongShop => {
                        sfx.play(FeedbackSound::ShopRejected);
                        reactions.write(Reaction::house(recipient, Cue::WrongShop));
                    }
                    Transaction::NoServiceNeeded => {
                        reactions.write(Reaction::house(recipient, Cue::NoServiceNeeded));
                    }
                    Transaction::Completed(message) => {
                        status(&message);
                        reactions.write(Reaction::house(
                            recipient,
                            match service {
                                Sell => Cue::Sale,
                                Repair => Cue::Repair,
                                Identify => Cue::Identify,
                            },
                        ));
                        house.traded = true;
                    }
                }
            }
            HouseAction::Buy(slot) | HouseAction::Inspect(slot) => {
                let Page::Goods { stock, offers } = &mut house.page else {
                    continue;
                };
                let Some(offer) = offers.get(slot).and_then(Option::as_ref) else {
                    continue;
                };
                let merchant = super::shop::merchant(&save, &party.members[party.active]);
                let price = openmm_data::assets::house_services::purchase_price(offer.value, entry.val, merchant);
                if matches!(action, HouseAction::Inspect(_)) {
                    status(&format!("{}   {} {}", offer.name, price, label(Label::Gold)));
                    continue;
                }
                if *stock == Stock::Guild
                    && !db
                        .services
                        .guild_award(house_id)
                        .is_some_and(|id| save.party.characters[party.active].has_guild_award(id))
                {
                    if let Some(text) = assets.npctext().and_then(|t| t.get(172)) {
                        status(&text.text);
                    }
                    continue;
                }
                if state.game_vars.gold < price {
                    sfx.say(Speaker::Owner, movie.and_then(|m| m.shop_refusal()));
                    status(label(Label::Insufficient));
                    continue;
                }
                if save.party.shop_item(house_id, *stock, slot) != Some(offer.id)
                    || save.party.shop_value(house_id, *stock, slot, assets.assets()) != Some(offer.value)
                {
                    continue;
                }
                if save
                    .party
                    .take_stock(house_id, *stock, slot, party.active, offer.size)
                    .is_none()
                {
                    reactions.write(Reaction::house(party.active, Cue::CantCarry));
                    status(label(Label::Full));
                    continue;
                }
                state.game_vars.gold -= price;
                state.game_vars.give_item(i32::from(offer.id), 1);
                status(&format!("{}   −{} {}", offer.name, price, label(Label::Gold)));
                reactions.write(Reaction::house(party.active, Cue::Purchase));
                offers[slot] = None;
                house.traded = true;
            }
            _ => continue,
        }
        settle(state.game_vars.gold, &mut sfx);
        house.balance = state.game_vars.bank_gold;
        save.party.gold = state.game_vars.gold;
        save.party.bank_gold = state.game_vars.bank_gold;
        if ui.mode == UiMode::World {
            close_house(&mut ui, &mut teardown);
            return;
        }
        if house.departure.is_some() {
            return;
        }
    }
}

fn close_house(ui: &mut UiState, teardown: &mut Commands) {
    ui.mode = UiMode::World;
    teardown.remove_resource::<HouseProfile>();
    teardown.remove_resource::<crate::mm6::game::ui::BuildingScreen>();
    teardown.remove_resource::<crate::mm6::game::ui::OverlayImage>();
}

#[test]
fn training_costs_a_week_and_ends_at_nine() {
    assert_eq!(training_minutes(4, 59), 10321);
    assert_eq!(training_minutes(5, 0), 11760);
    assert_eq!(required_xp(1), 1000);
    assert_eq!(required_xp(9), 45000);
    assert_eq!(training_minutes(12, 30), 11310);
    assert_eq!(training_minutes(4, 0), 10380);
}

pub(crate) fn required_xp(level: u8) -> i64 {
    let n = i64::from(level);
    n * (n + 1) * 500
}

// MM6 adds 172 hours to the wait until the next 5am, once per visit.
fn training_minutes(hour: u32, minute: u32) -> u32 {
    openmm_data::save::rest::until_dawn(hour, minute) + 172 * 60
}

enum TrainingRefusal {
    Incapacitated,
    Limit,
    Experience(i64),
}

impl TrainingRefusal {
    fn text(&self, member: &PartyMember, assets: &GameAssets) -> String {
        let label = |key| assets.data().text.get(key).unwrap_or_default();
        match self {
            Self::Incapacitated => unable_to_act(member, assets),
            Self::Limit => format!("{}\n \n{}", label(Label::TrainingTeacher), label(Label::TrainingLimit)),
            Self::Experience(missing) => label(Label::NeedExperience)
                .replacen("%d", &missing.to_string(), 1)
                .replacen("%d", &(member.level + 1).to_string(), 1),
        }
    }
}

fn training_price(
    member: &PartyMember,
    entry: &openmm_data::assets::twodevents::HouseEntry,
    limit: u16,
    save: &ActiveSave,
) -> Result<i32, TrainingRefusal> {
    // 0x49a211 checks conditions before offering the level.
    if !openmm_data::save::character::can_act(member.conditions) {
        return Err(TrainingRefusal::Incapacitated);
    }
    if u16::from(member.level) >= limit || member.level == u8::MAX {
        return Err(TrainingRefusal::Limit);
    }
    let missing = required_xp(member.level).saturating_sub(member.experience);
    if missing > 0 {
        return Err(TrainingRefusal::Experience(missing));
    }
    Ok(entry.training_cost(member.level, member.class.tier(), super::shop::merchant(save, member)))
}

fn unable_to_act(member: &PartyMember, assets: &GameAssets) -> String {
    let label = |key| assets.data().text.get(key).unwrap_or_default();
    label(Label::NoCondition)
        .replacen("%s", &member.name, 1)
        .replacen("%s", label(Label::DoAnything), 1)
}

fn training_label(
    member: &PartyMember,
    entry: &openmm_data::assets::twodevents::HouseEntry,
    limit: u16,
    assets: &GameAssets,
    save: &ActiveSave,
) -> String {
    match training_price(member, entry, limit, save) {
        Ok(price) => assets
            .data()
            .text
            .get(Label::TrainingCost)
            .unwrap_or_default()
            .replacen("%d", &(member.level + 1).to_string(), 1)
            .replacen("%d", &price.to_string(), 1),
        Err(reason) => reason.text(member, assets),
    }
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

fn guild_notice(house: &mut HouseProfile, member: &PartyMember, assets: &GameAssets) {
    if house.services.iter().all(|row| row.label.is_empty()) {
        let text = &assets.data().text;
        house.notice = format!(
            "{}\n \n{}",
            text.get(Label::Ineligible)
                .unwrap_or_default()
                .replacen("%s", &member.name, 1)
                .replacen("%s", member.class.name(), 1),
            text.get(Label::NothingFurther).unwrap_or_default()
        );
    }
}

// 0x4992aa tests stable type, the accepted quest and house + 99.
fn stable_agreement(id: u32, vars: &GameVariables) -> Option<i32> {
    if !(48..=56).contains(&id) || !vars.has_qbit(116) {
        return None;
    }
    let bit = id as i32 + 99;
    (!vars.has_qbit(bit)).then_some(bit)
}

fn requires_speaker(screen: &str) -> bool {
    matches!(
        screen,
        "weapon_shop" | "armor_shop" | "magic_shop" | "general_store" | "guild" | "travel" | "tavern"
    )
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
    let member = &party.members[party.active];
    let merchant = super::shop::merchant(save, member);
    // MM6 calls 0x4876e0 before drawing shops (0x49a856), guilds
    // (0x49c7fe), transport (0x49d050) and taverns (0x49ede2).
    profile.notice.clear();
    if requires_speaker(screen) && !openmm_data::save::character::can_act(member.conditions) {
        profile.services.clear();
        profile.page = Page::Main;
        profile.notice = unable_to_act(member, assets);
        return;
    }
    match screen {
        "library" => {
            if let Some(map) = oracle_exit(entry, vars, assets) {
                profile.add_service(Service::EnterMap, format!("{} {}", entry.enter_text, map.name));
            }
        }
        "guild" => {
            // 0x49c221 and 0x49ca81 remove the label AND the hit area.
            // Keep the command slots stable across rapid portrait changes.
            let enrolled = db
                .services
                .guild_award(profile.id)
                .is_some_and(|award| save.party.characters[party.active].has_guild_award(award));
            if !enrolled {
                profile.services.clear();
                profile.page = Page::Main;
                profile.notice = assets
                    .npctext()
                    .and_then(|t| t.get(172))
                    .map(|t| t.text.clone())
                    .unwrap_or_default();
                return;
            }
            for skill in entry.guild_skills() {
                let offer = data
                    .text
                    .skill_name(skill)
                    .filter(|_| {
                        member.skills.get(skill) == Some(&0)
                            && data
                                .growth
                                .as_ref()
                                .is_some_and(|g| g.can_learn(member.class.id(), skill))
                    })
                    .map(|name| {
                        format!(
                            "{}  {} {}",
                            label(Label::Study).replace("%s", name),
                            entry.study_price(merchant),
                            label(Label::Gold)
                        )
                    })
                    .unwrap_or_default();
                profile.add_service(Service::Study(skill), offer);
            }
            guild_notice(profile, member, assets);
        }
        "temple" => {
            // 0x49e2a9 formats the optional healing price above the donation choice.
            let heal = healing_price(entry, member, &save.party.characters[party.active])
                .map(|price| format!("{} {} {}", label(Label::Heal), price, label(Label::Gold)))
                .unwrap_or_default();
            profile.add_service(Service::Heal, heal);
            profile.add_service(Service::Donate, label(Label::Donate).into());
        }
        "tavern" => {
            let (days, price) = entry.food_offer(merchant);
            profile.add_service(
                Service::Food { days, price },
                label(Label::FillPacks)
                    .replacen("%d", &days.to_string(), 1)
                    .replacen("%d", &price.to_string(), 1),
            );
            let room = entry.room_price(merchant);
            profile.add_service(Service::Room(room), label(Label::Room).replace("%d", &room.to_string()));
            if (92..=112).contains(&entry.id) {
                profile.add_service(Service::Drink, label(Label::Drink).into());
                profile.add_service(Service::Tip, label(Label::Tip).into());
            }
        }
        "training" => {
            let Some(limit) = db.services.training_limit(entry.id) else {
                return;
            };
            // MM6 0x499d36 selects the active character before reading the hall limit.
            profile.add_service(Service::Train, training_label(member, entry, limit, assets, save));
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
                let days = save.party.transport_days(&save.npcs, entry.id, route.days);
                profile.add_service(
                    Service::Travel { route: index, price },
                    label(Label::Route)
                        .replacen("%d", &days.to_string(), 1)
                        .replace("%s", &map.name),
                );
            }
            profile.notice = if profile.services.is_empty() {
                label(Label::NoRoute).into()
            } else {
                label(Label::Fare).replace("%d", &price.to_string())
            };
            if stable_agreement(entry.id, vars).is_some()
                && let Some(topic) = assets.npctopic().and_then(|t| t.get(99))
            {
                profile.add_service(Service::FixPrices, topic.topic.clone());
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod service_tests;

fn rest_at_inn(party: &mut Party, save: &mut ActiveSave, clock: &mut GameTime, assets: &GameAssets) {
    let until_dawn = openmm_data::save::rest::until_dawn(clock.hour(), clock.minute());
    clock.advance_rested(until_dawn + 4 * 60);
    clock.finish_sleep();
    super::rest::restore(party, save, clock.total_minutes(), assets.data().growth.as_ref());
}
