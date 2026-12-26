//! State of one house visit. RON renders these bindings; the event handlers
//! own game state mutations.
use crate::screens::PropertySource;
use bevy::prelude::*;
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
    Train(usize),
    Heal(usize),
    Donate,
}
impl Service {
    fn label(self) -> Label {
        match self {
            Self::Food { .. } => Label::FillPacks,
            Self::Travel { .. } => Label::Route,
            Self::Train(_) => Label::Train,
            Self::Heal(_) => Label::Heal,
            Self::Donate => Label::Donate,
            Self::Bank(true) => Label::Deposit,
            Self::Bank(false) => Label::Withdraw,
            Self::Browse(Stock::Standard) => Label::Buy,
            Self::Browse(Stock::Special) => Label::Special,
            Self::Browse(Stock::Guild) => Label::BuySpells,
        }
    }
}

pub(crate) struct Offer {
    pub image: Handle<Image>,
    pub name: String,
    pub size: (usize, usize),
    pub price: i32,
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
    Goods {
        stock: Stock,
        offers: Vec<Option<Offer>>,
        recipient: usize,
        names: [String; 4],
    },
}
/// Active building's display metadata for screen element bindings.
/// Inserted by handle_speak_in_house, removed by interaction_input on exit.
#[derive(Resource, Default)]
pub struct HouseProfile {
    pub id: u32,
    pub(crate) trained: bool,
    pub(crate) notice: String,
    pub multiplier: f32,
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
    pub title: String,
}

pub(crate) struct ServiceRow {
    pub action: Service,
    pub label: String,
}

impl HouseProfile {
    pub(crate) fn add_service(&mut self, action: Service, label: String) {
        self.services.push(ServiceRow { action, label });
    }

    pub(crate) fn resident(&self, index: usize) -> Option<&(i32, String)> {
        if !matches!(self.page, Page::Main) {
            return None;
        }
        self.residents.get(index.checked_sub(self.services.len())?)
    }

    pub(crate) fn refresh_residents(
        &mut self,
        table: Option<&openmm_data::StreetNpcs>,
        vars: &crate::game::state::state::GameVariables,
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
        let actions = match screen {
            "bank" => vec![Service::Bank(true), Service::Bank(false)],
            "weapon_shop" | "armor_shop" | "magic_shop" => {
                vec![Service::Browse(Stock::Standard), Service::Browse(Stock::Special)]
            }
            "general_store" => vec![Service::Browse(Stock::Standard)],
            _ => Vec::new(),
        };
        self.services.clear();
        for action in actions {
            self.add_service(action, text.get(action.label()).unwrap_or_default().into());
        }
        if screen == "bank" {
            self.balance_label = text.get(Label::Balance).unwrap_or_default().into();
            self.amount_label = text.get(Label::Amount).unwrap_or_default().into();
        }
    }
    pub fn back(&mut self) -> bool {
        if matches!(self.page, Page::Main) {
            return false;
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
        if let Some(i) = indexed("service_") {
            return match &self.page {
                Page::Main => self.services.get(i).map(|row| row.label.clone()),
                Page::Amount { deposit, .. } if i == 0 => {
                    self.services.get(usize::from(!deposit)).map(|row| row.label.clone())
                }
                Page::Goods { names, recipient, .. } => names.get(i).map(|name| {
                    if i == *recipient {
                        format!("> {name} <")
                    } else {
                        name.clone()
                    }
                }),
                _ => None,
            };
        }
        match path {
            "notice" => Some(self.notice.clone()),
            "balance" if !self.balance_label.is_empty() => Some(format!("{}  {}", self.balance_label, self.balance)),
            "amount" => {
                if let Page::Amount { digits, .. } = &self.page {
                    Some(format!("{}  {}_", self.amount_label, digits))
                } else {
                    None
                }
            }
            "" | "name" => Some(self.name.clone()),
            key if key.starts_with("resident_") => self.resident(indexed("resident_")?).map(|(_, name)| name.clone()),
            "owner" => Some(self.owner_name.clone()),
            "title" => Some(self.title.clone()),

            _ => None,
        }
    }
}
