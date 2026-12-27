//! Keep shop quotes and backpack mutations bound to the same party member.
use super::houses::HouseAction;
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::Party,
        save::ActiveSave,
        state::state::GameVariables,
        ui::house::{PackOffer, Page, Quote},
    },
};
use bevy::prelude::*;
use openmm_data::{
    assets::{global_text::Label, house_services::service_price, twodevents::HouseEntry},
    enums::EvtVariable,
    save::{character::SaveCharacter, inventory::ItemService},
};

pub(super) fn refill(save: &mut ActiveSave, vars: &mut GameVariables, assets: &GameAssets, house: u32, ticks: u64) {
    let mut rng = crate::mm6::game::player::party::creation::SplitMix64::seeded();
    if save
        .party
        .refill_shop(assets.assets(), house, ticks, &mut vars.last_store_refill, |n| {
            rng.index(n)
        })
        .is_none()
    {
        warn!("Could not generate stock for house {house}, retaining previous inventory");
    }
}

pub(crate) fn merchant(
    save: &ActiveSave,
    member: &crate::mm6::game::player::party::member::PartyMember,
) -> openmm_data::assets::house_services::Merchant {
    save.party
        .merchant(&save.npcs, member.get_skill(EvtVariable::SKILL_MERCHANT))
}

pub(super) fn pack_page(
    service: ItemService,
    recipient: usize,
    entry: &HouseEntry,
    save: &ActiveSave,
    party: &Party,
    assets: &GameAssets,
    images: &mut Assets<Image>,
) -> Page {
    let merchant = merchant(save, &party.members[recipient]);
    let character = &save.party.characters[recipient];
    let items = (0..SaveCharacter::PACK_CELLS)
        .map(|cell| {
            let item = character.pack_item(cell)?;
            let info = assets.data().items_table.as_ref()?.get(item.id)?;
            let mut icon = crate::mm6::assets::dynamic_to_bevy_image(assets.lod().item_icon(&info.pic_file)?);
            icon.sampler = bevy::image::ImageSampler::nearest();
            let name = if item.identified() || info.not_identified_name.is_empty() {
                info.name.clone()
            } else {
                info.not_identified_name.clone()
            };
            // MM6 checks identified/broken flags before shop type (0x4a55bf, 0x4a576f).
            let quote = if !item.accepts(service) {
                Quote::NoServiceNeeded
            } else if !entry.accepts_item(info) {
                Quote::WrongShop
            } else if service == ItemService::Sell && item.broken() {
                Quote::Price(1)
            } else {
                Quote::Price(service_price(
                    service,
                    character.pack_value(item, assets.assets())?,
                    entry.val,
                    merchant,
                ))
            };
            Some(PackOffer {
                image: images.add(icon),
                item,
                quote,
                name,
            })
        })
        .collect();
    Page::Pack {
        service,
        items,
        recipient,
    }
}

pub(super) enum Transaction {
    Inspect(String),
    NoServiceNeeded,
    WrongShop,
    Insufficient,
    Completed(String),
}

pub(super) fn transact(
    page: &mut Page,
    action: HouseAction,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
    assets: &GameAssets,
) -> Option<Transaction> {
    let Page::Pack {
        service,
        items,
        recipient,
        ..
    } = page
    else {
        return None;
    };
    let (index, commit) = match action {
        HouseAction::ServiceItem(i) => (i, true),
        HouseAction::InspectItem(i) => (i, false),
        _ => return None,
    };
    let slot = items.get_mut(index)?;
    let offer = slot.as_ref()?;
    let item = offer.item;
    if save.party.characters.get(*recipient)?.pack_item(index) != Some(item) {
        return None;
    }
    let price = match offer.quote {
        Quote::Price(n) => n,
        _ if !commit => return Some(Transaction::Inspect(offer.name.clone())),
        Quote::WrongShop => return Some(Transaction::WrongShop),
        Quote::NoServiceNeeded => return Some(Transaction::NoServiceNeeded),
    };
    let text = &assets.data().text;
    let message = format!(
        "{}   {} {}",
        offer.name,
        price,
        text.get(Label::Gold).unwrap_or_default()
    );
    if !commit {
        return Some(Transaction::Inspect(message));
    }
    let selling = *service == ItemService::Sell;
    let next = if selling {
        vars.gold.checked_add(price)?
    } else {
        if vars.gold < price {
            return Some(Transaction::Insufficient);
        }
        vars.gold - price
    };
    if !save.party.characters.get_mut(*recipient)?.service_item(item, *service) {
        return None;
    }
    if selling {
        vars.remove_item(item.id.into(), 1);
    }
    vars.gold = next;
    let done = match service {
        ItemService::Sell => {
            *slot = None;
            message
        }
        ItemService::Repair | ItemService::Identify => {
            let current = save.party.characters[*recipient].pack_item(index)?;
            let offer = slot.as_mut()?;
            offer.item = current;
            offer.quote = Quote::NoServiceNeeded;
            let label = if *service == ItemService::Identify {
                if let Some(info) = assets.data().items_table.as_ref().and_then(|t| t.get(item.id)) {
                    offer.name = info.name.clone();
                }
                Label::Identified
            } else {
                Label::Repaired
            };
            text.get(label).map(str::to_owned).unwrap_or(message)
        }
    };
    Some(Transaction::Completed(done))
}
