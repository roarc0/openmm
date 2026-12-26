//! Keep shop quotes and backpack mutations bound to the same party member.
use super::houses::HouseAction;
use crate::{
    assets::GameAssets,
    game::{
        player::party::Party,
        save::ActiveSave,
        state::state::GameVariables,
        ui::house::{PackOffer, Page},
    },
};
use bevy::prelude::*;
use openmm_data::{
    assets::{global_text::Label, house_services::service_price, twodevents::HouseEntry},
    enums::EvtVariable,
    save::{character::SaveCharacter, inventory::ItemService},
};

pub(super) fn pack_page(
    service: ItemService,
    recipient: usize,
    entry: &HouseEntry,
    save: &ActiveSave,
    party: &Party,
    assets: &GameAssets,
    images: &mut Assets<Image>,
) -> Page {
    let merchant = party.members[recipient].get_skill(EvtVariable::SKILL_MERCHANT);
    let character = &save.party.characters[recipient];
    let items = (0..SaveCharacter::PACK_CELLS)
        .map(|cell| {
            let item = character.pack_item(cell)?;
            let info = assets.data().items_table.as_ref()?.get(item.id)?;
            if !entry.accepts_item(info) || !item.accepts(service) {
                return None;
            }
            let mut icon = crate::assets::dynamic_to_bevy_image(assets.lod().item_icon(&info.pic_file)?);
            icon.sampler = bevy::image::ImageSampler::nearest();
            let name = if item.identified() || info.not_identified_name.is_empty() {
                info.name.clone()
            } else {
                info.not_identified_name.clone()
            };
            let price = if service == ItemService::Sell && item.broken() {
                1
            } else {
                service_price(service, info.value as i32, entry.val, merchant)
            };
            Some(PackOffer {
                image: images.add(icon),
                item,
                price,
                name,
            })
        })
        .collect();
    Page::Pack {
        service,
        items,
        recipient,
        names: save.party.characters.each_ref().map(|c| c.name.clone()),
    }
}

pub(super) fn transact(
    page: &mut Page,
    action: HouseAction,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
    assets: &GameAssets,
) -> Option<(String, bool)> {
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
    let price = offer.price;
    let text = &assets.data().text;
    let message = format!(
        "{}   {} {}",
        offer.name,
        price,
        text.get(Label::Gold).unwrap_or_default()
    );
    if !commit {
        return Some((message, false));
    }
    let selling = *service == ItemService::Sell;
    let next = if selling {
        vars.gold.checked_add(price)?
    } else {
        if vars.gold < price {
            return Some((text.get(Label::Insufficient)?.into(), false));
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
    *slot = None;
    Some((message, true))
}
