//! State of one house visit. RON renders these bindings; the event handlers
//! own game state mutations.
use crate::mm6::screens::PropertySource;
use bevy::prelude::*;
use openmm_data::save::inventory::{ItemService, PackItem};
use openmm_data::{
    assets::global_text::{GlobalText, Label},
    save::inventory::Stock,
};

#[derive(Clone, Copy)]
pub(crate) enum Service {
    Bank(bool),
    Browse(Stock),
    Food { days: i32, price: i32 },
    Travel { route: usize, price: i32 },
    EnterMap,
    FixPrices,
    Train,
    Pack(ItemService),
    Room(i32),
    Study(usize),
    Heal,
    Donate,
    Drink,
    Tip,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Quote {
    Price(i32),
    NoServiceNeeded,
    WrongShop,
}

pub(crate) struct PackOffer {
    pub image: Handle<Image>,
    pub item: PackItem,
    pub quote: Quote,
    pub name: String,
}
pub(crate) struct Offer {
    pub image: Handle<Image>,
    pub name: String,
    pub size: (usize, usize),
    pub value: i32,
    pub id: u16,
}
#[derive(Default)]
pub(crate) enum Page {
    #[default]
    Main,
    Amount {
        deposit: bool,
        digits: String,
    },
    Pack {
        service: ItemService,
        items: Vec<Option<PackOffer>>,
        recipient: usize,
    },
    Goods {
        stock: Stock,
        offers: Vec<Option<Offer>>,
    },
}
/// Keep the house modal while the passenger speaks, then hand off to EVT.
pub(crate) struct Departure {
    pub ready_at: std::time::Duration,
    pub event: openmm_data::evt::GameEvent,
}

/// Active building's display metadata for screen element bindings.
/// Inserted by handle_speak_in_house, removed by interaction_input on exit.
#[derive(Resource, Default)]
pub struct HouseProfile {
    pub id: u32,
    pub(crate) trained: bool,
    pub(crate) departure: Option<Departure>,
    pub(crate) journey: Option<crate::mm6::game::map::outdoor::Journey>,
    pub(crate) passage: Option<crate::mm6::game::events::event_handlers::Passage>,
    /// 0x43c445 resets these four bytes on house entry.
    pub(crate) donations: [u8; 4],
    pub(crate) direct_dialogue: bool,
    pub(crate) serving: bool,
    pub(crate) traded: bool,
    pub(crate) notice: String,
    pub(crate) reply: Option<String>,
    pub balance: i32,
    pub(crate) page: Page,
    pub(crate) services: Vec<ServiceRow>,
    pub(crate) balance_label: String,
    pub(crate) amount_label: String,

    pub movie: Option<String>,
    pub panel: Option<Handle<Image>>,
    pub portrait: Option<Handle<Image>>,
    pub residents: Vec<(i32, String)>,
    pub name: String,
    pub owner_name: String,
    pub(crate) proprietor_caption: String,
    pub title: String,
}

pub(crate) struct ServiceRow {
    pub action: Service,
    pub label: String,
}

pub(crate) struct Person<'a> {
    pub npc_id: Option<i32>,
    pub name: &'a str,
}

impl HouseProfile {
    // A house record can name a clerk who is already in NPCData (Town Hall).
    fn has_proprietor(&self) -> bool {
        !self.services.is_empty()
            || (!self.owner_name.is_empty() && (self.portrait.is_some() || !self.notice.is_empty()))
    }

    pub(crate) fn picker_count(&self) -> usize {
        if self.serving || self.residents.is_empty() || !matches!(self.page, Page::Main) {
            return 0;
        }
        (self.residents.len() + usize::from(self.has_proprietor())).min(6)
    }

    pub(crate) fn person(&self, index: usize) -> Option<Person<'_>> {
        if index >= self.picker_count() {
            return None;
        }
        let Some(slot) = index.checked_sub(usize::from(self.has_proprietor())) else {
            return Some(Person {
                npc_id: None,
                name: &self.owner_name,
            });
        };
        let (id, name) = &self.residents[slot];
        Some(Person {
            npc_id: Some(*id),
            name,
        })
    }

    /// The proprietor opens services in place. Residents start a dialogue.
    pub(crate) fn select_person(&mut self, index: usize) -> Option<i32> {
        let npc = self.person(index)?.npc_id;
        self.serving = npc.is_none();
        npc
    }

    pub(crate) fn sole_resident(&self) -> Option<i32> {
        match self.residents.as_slice() {
            [(id, _)] if !self.has_proprietor() => Some(*id),
            _ => None,
        }
    }
    pub(crate) fn add_service(&mut self, action: Service, label: String) {
        self.services.push(ServiceRow { action, label });
    }

    pub(crate) fn refresh_residents(
        &mut self,
        table: Option<&openmm_data::StreetNpcs>,
        vars: &crate::mm6::game::state::state::GameVariables,
    ) {
        self.residents = table
            .into_iter()
            .flat_map(|t| t.npcs.values())
            .filter(|npc| {
                vars.npc_locations
                    .get(&(npc.id as i32))
                    .copied()
                    .unwrap_or(npc.location_id)
                    == self.id as i32
            })
            .map(|npc| (npc.id as i32, npc.name.clone()))
            .collect();
        self.residents.sort_by_key(|r| r.0);
    }

    pub(crate) fn init_services(&mut self, screen: &str, text: &GlobalText) {
        let actions: &[(Service, Label)] = match screen {
            "bank" => &[
                (Service::Bank(true), Label::Deposit),
                (Service::Bank(false), Label::Withdraw),
            ],
            "weapon_shop" | "armor_shop" | "magic_shop" => &[
                (Service::Browse(Stock::Standard), Label::Buy),
                (Service::Browse(Stock::Special), Label::Special),
                (Service::Pack(ItemService::Sell), Label::Sell),
                (Service::Pack(ItemService::Identify), Label::Identify),
                (Service::Pack(ItemService::Repair), Label::Repair),
            ],
            "general_store" => &[
                (Service::Browse(Stock::Standard), Label::Buy),
                (Service::Pack(ItemService::Sell), Label::SellShort),
            ],
            "guild" if (119..=140).contains(&self.id) => &[(Service::Browse(Stock::Guild), Label::BuySpells)],
            _ => &[],
        };
        self.services.clear();
        for &(action, label) in actions {
            self.add_service(action, text.get(label).unwrap_or_default().into());
        }
        if screen == "bank" {
            self.balance_label = text.get(Label::Balance).unwrap_or_default().into();
            self.amount_label = text.get(Label::Amount).unwrap_or_default().into();
        }
    }
    pub fn back(&mut self) -> bool {
        if matches!(self.page, Page::Main) {
            if !std::mem::take(&mut self.serving) {
                return false;
            }
            self.reply = None;
            return true;
        }
        self.page = Page::Main;
        true
    }
    pub(crate) fn offer(&self, index: usize) -> Option<&Offer> {
        if let Page::Goods { offers, .. } = &self.page {
            offers.get(index)?.as_ref()
        } else {
            None
        }
    }
}
impl PropertySource for HouseProfile {
    fn source_name(&self) -> &str {
        "house"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        let indexed = |prefix: &str| path.strip_prefix(prefix)?.parse::<usize>().ok();
        if let Some(i) = indexed("resident_") {
            return self.person(i).map(|p| p.name.to_owned());
        }
        if self.picker_count() > 0 && !matches!(path, "" | "name" | "title" | "owner") {
            return None;
        }
        if let Some(i) = indexed("service_") {
            return match &self.page {
                Page::Main => self.services.get(i).map(|row| row.label.clone()),
                Page::Amount { deposit, .. } if i == 0 => self
                    .services
                    .get(usize::from(!deposit))
                    .map(|row| format!("{}\n{}", row.label, self.amount_label)),
                _ => None,
            };
        }
        match path {
            "reply" => self.reply.clone(),
            "notice" => Some(self.notice.clone()),
            "balance" if !self.balance_label.is_empty() => Some(format!("{}: {}", self.balance_label, self.balance)),
            "amount" => {
                if let Page::Amount { digits, .. } = &self.page {
                    Some(format!("{digits}_"))
                } else {
                    None
                }
            }
            "" | "name" => Some(self.name.clone()),
            "proprietor" => Some(self.proprietor_caption.clone()),
            "owner" => Some(self.owner_name.clone()),
            "title" => Some(self.title.clone()),

            _ => None,
        }
    }
}

#[test]
fn one_resident_without_a_proprietor_goes_directly_to_dialogue() {
    let mut profile = HouseProfile {
        residents: vec![(7, "Resident".into())],
        ..default()
    };
    assert_eq!(profile.sole_resident(), Some(7));
    profile.services.push(ServiceRow {
        action: Service::Bank(true),
        label: "Deposit".into(),
    });
    assert_eq!(profile.sole_resident(), None);
    assert_eq!(profile.person(0).unwrap().npc_id, None);
    assert_eq!(profile.person(1).unwrap().npc_id, Some(7));
    assert!(profile.resolve("service_0").is_none());
    assert_eq!(profile.select_person(0), None);
    assert!(profile.person(1).is_none());
    assert_eq!(profile.resolve("service_0").as_deref(), Some("Deposit"));
    assert!(profile.back());
    assert_eq!(profile.person(1).unwrap().npc_id, Some(7));
    assert!(!profile.back());
    profile.services.clear();
    profile.residents.push((8, "Other".into()));
    assert_eq!(profile.sole_resident(), None);
}
