//! MM6 executable data used by the native house menus.
//! Offsets are relative to the installed MM6 image, as in HouseMovies.
use super::twodevents::HouseEntry;
use crate::Assets;
use std::collections::HashMap;
pub mod lesson;
pub(crate) mod stock;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merchant_rank_and_service_floor() {
        assert_eq!(purchase_price(100, 1.5, 1), 135);
        assert_eq!(purchase_price(100, 1.1, 0x85), 100);
        assert_eq!(purchase_price(0, 1.0, 0), 1);
        assert_eq!(discount(100, 0), 100);
        assert_eq!(discount(100, 1), 90);
        assert_eq!(discount(100, 0x44), 77);
        assert_eq!(discount(100, 0x84), 73);
        assert_eq!(discount(100, 0xbf), 33);
    }
    #[test]
    #[ignore = "requires MM6 executable and Games.lod"]
    fn new_sorpigal_services() {
        let Some(assets) = crate::assets::test_lod() else {
            return;
        };
        let db = assets.data().houses.as_ref().unwrap();
        let table = &db.services;
        assert_eq!(table.training_limit(79), Some(15));
        assert_eq!(table.training_limit(82), Some(u16::MAX));
        let routes = table.routes(48);
        assert_eq!(routes.len(), 1);
        let trip = &routes[0];
        assert_eq!(
            (&*trip.map, trip.days, trip.xyz, trip.heading),
            ("outd3.odm", 2, [14317, 2696, 96], 1024)
        );
        assert!(trip.offered(0, |_| false) && !trip.offered(1, |_| true));
        let gated = &table.routes(49)[1];
        assert!(!gated.offered(1, |_| false) && gated.offered(1, |q| q == 178));
        assert_eq!(db.houses[&48].fare(0), 25);
        assert_eq!(db.houses[&57].fare(0), 100);
        assert_eq!(db.houses[&59].fare(0), 0);
        assert_eq!(db.houses[&92].food_offer(0), (6, 2));
    }
}

const FIRST_STABLE: u32 = 48;
pub const FIRST_BOAT: u32 = 57;
const FREE_BOAT: u32 = 59;
const ENTERPRISE: u32 = 68;
// OUTC2 event 52 reaches the ordinary boat dispatch. The selector at
// 0x49d13b and purchase at 0x49d6fd alias the first weapon table bytes.
// Preserve these observed indices without treating arbitrary stock as routes.
const ENTERPRISE_SLOTS: [u8; 3] = [1, 0, 20];
const SLOT_BASE: usize = 0xc43a0;
const SLOTS: usize = 3;
const ROUTE_BASE: usize = 0xc3f20;
const ROUTE_SIZE: usize = 32;
const ROUTE_COUNT: usize = 36;
const TRAINING_BASE: usize = 0xc3de2;
const TRAINERS: std::ops::RangeInclusive<u32> = 79..=88;

#[derive(Clone, Debug)]
pub struct Route {
    pub map: String,
    pub days: u8,
    pub xyz: [i32; 3],
    pub heading: i32,
    weekdays: [u8; 7],
    quest: i32,
}

impl Route {
    pub fn offered(&self, weekday: u32, has_bit: impl FnOnce(i32) -> bool) -> bool {
        self.weekdays.get(weekday as usize) == Some(&1) && (self.quest == 0 || has_bit(self.quest))
    }
    fn parse(row: &[u8], files: &[String]) -> Option<Self> {
        if row.len() != ROUTE_SIZE || row[9] != 0 || row[8] == 0 || row[1..8].iter().any(|d| *d > 1) {
            return None;
        }
        let map = files.get(row[0].checked_sub(1)? as usize)?.to_lowercase();
        if !map.ends_with(".odm") && !map.ends_with(".blv") {
            return None;
        }
        let field = |offset: usize| i32::from_le_bytes(row[offset..offset + 4].try_into().unwrap());
        Some(Self {
            map,
            weekdays: row[1..8].try_into().ok()?,
            days: row[8],
            xyz: [field(12), field(16), field(20)],
            heading: field(24),
            quest: field(28),
        })
    }
}

#[derive(Default)]
pub struct HouseServices {
    pub lost_items: Vec<(u16, u16)>,
    pub arena_positions: Vec<[i32; 3]>,
    pub(crate) stock: stock::StockTables,
    awards: HashMap<u32, u8>,
    fees: Vec<i32>,
    routes: HashMap<u32, Vec<Route>>,
    limits: HashMap<u32, u16>,
}

impl HouseServices {
    pub fn routes(&self, house: u32) -> &[Route] {
        self.routes.get(&house).map_or(&[], Vec::as_slice)
    }
    pub fn training_limit(&self, house: u32) -> Option<u16> {
        self.limits.get(&house).copied()
    }
    pub(super) fn load(data: &[u8], assets: &Assets) -> Self {
        let mut table = Self {
            stock: stock::StockTables::read(data),
            ..Self::default()
        };
        table.load_guilds(data);
        // MM6.exe 0x496611 walks 25 pairs of 16-bit quest and item IDs.
        if let Some(rows) = data.get(0xc3dac..0xc3dac + 25 * 4) {
            for &[a, b, c, d] in rows.as_chunks::<4>().0 {
                let (bit, id) = (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]));
                if !(1..512).contains(&bit) || !(1..=580).contains(&id) {
                    table.lost_items.clear();
                    break;
                }
                table.lost_items.push((bit, id));
            }
        }
        // Twenty XY pairs in native map coordinates. A missing table disables entry.
        if let Some(rows) = data.get(0xc4810..0xc4810 + 20 * 8) {
            for point in rows.as_chunks::<8>().0 {
                let x = i32::from_le_bytes(point[..4].try_into().unwrap());
                let y = i32::from_le_bytes(point[4..].try_into().unwrap());
                if !(1..=32767).contains(&x) || !(1..=32767).contains(&y) {
                    table.arena_positions.clear();
                    break;
                }
                table.arena_positions.push([x, y, 1]);
            }
        }
        for id in TRAINERS {
            let at = TRAINING_BASE + id as usize * 2;
            if let Some(word) = data.get(at..at + 2) {
                table.limits.insert(id, u16::from_le_bytes([word[0], word[1]]));
            }
        }
        let Some(files) = assets.files_in("games") else {
            return table;
        };
        for id in FIRST_STABLE..=ENTERPRISE {
            let start = SLOT_BASE + (id - FIRST_STABLE) as usize * SLOTS;
            let indices = if id == ENTERPRISE {
                &ENTERPRISE_SLOTS[..]
            } else if let Some(slots) = data.get(start..start + SLOTS) {
                slots
            } else {
                break;
            };
            for (slot, &index) in indices.iter().enumerate() {
                if indices[..slot].contains(&index) || index as usize >= ROUTE_COUNT {
                    continue;
                }
                let at = ROUTE_BASE + index as usize * ROUTE_SIZE;
                if let Some(row) = data.get(at..at + ROUTE_SIZE)
                    && let Some(route) = Route::parse(row, &files)
                {
                    table.routes.entry(id).or_default().push(route);
                }
            }
        }
        table
    }
}

/// Effective Merchant percentage, including followers. MM6 0x485340
/// reads the skill and the professions, without a reputation adjustment.
#[derive(Clone, Copy)]
pub struct Merchant(i32);

impl From<u8> for Merchant {
    fn from(skill: u8) -> Self {
        Self(merchant_percent(skill, 0))
    }
}

impl crate::save::SaveParty {
    pub fn merchant(&self, npcs: &[crate::save::npc::SavedNpc], skill: u8) -> Merchant {
        let bonus = [(20, 4), (21, 6), (48, 3), (49, 4), (50, 8)]
            .into_iter()
            .filter(|&(id, _)| self.has_profession(npcs, id))
            .map(|(_, n)| n)
            .sum();
        Merchant(merchant_percent(skill, bonus))
    }
}
fn merchant_percent(skill: u8, bonus: i32) -> i32 {
    let rank = i32::from(skill & 0x3f) + bonus;
    let factor = if skill & 0x80 != 0 {
        5
    } else if skill & 0x40 != 0 {
        4
    } else {
        3
    };
    if rank == 0 { 0 } else { 7 + rank * factor }
}
/// MM6 0x49ea80 truncates the markup before applying Merchant and floors at item value.
pub fn purchase_price(value: i32, multiplier: f32, merchant: impl Into<Merchant>) -> i32 {
    let marked = (f64::from(value) * f64::from(multiplier)) as i32;
    (marked.saturating_mul(100 - merchant.into().0) / 100).max(value).max(1)
}

fn discount(price: i32, skill: impl Into<Merchant>) -> i32 {
    let percent = skill.into().0;
    (price.saturating_mul(100 - percent) / 100).max(price / 3)
}

impl HouseEntry {
    pub fn fare(&self, merchant: impl Into<Merchant>) -> i32 {
        if self.id == FREE_BOAT {
            return 0;
        }
        let base = if self.id < FIRST_BOAT { 25. } else { 50. };
        discount((f64::from(self.val) * base) as i32, merchant)
    }
    pub fn food_offer(&self, merchant: impl Into<Merchant>) -> (i32, i32) {
        (self.val as i32, discount((self.val.powi(3) * 0.01) as i32, merchant))
    }
    pub fn training_cost(&self, level: u8, tier: u8, merchant: impl Into<Merchant>) -> i32 {
        discount(
            (f64::from(self.val) * f64::from(level) * (1. + f64::from(tier))) as i32,
            merchant,
        )
    }
}

#[test]
fn temple_exceptions_and_reputation_caps() {
    assert!(!can_treat(69, 1 << 16));
    assert!(can_treat(70, 1 << 16));
    assert!(!can_treat(78, 1 << 14));
    assert_eq!(donation_reputation(69, 125), 200);
    assert_eq!(donation_reputation(69, 450), 450);
    assert_eq!(donation_reputation(78, 0), 0);
    assert_eq!(donation_reputation(78, -1200), -1000);
}

const BAA: u32 = 78;
const RESURRECTION_TEMPLE: u32 = 70;

/// MM6 0x49dad0 and 0x49dcc0.
pub fn can_treat(house: u32, conditions: u32) -> bool {
    const ERADICATED: u32 = 1 << 16;
    const SEVERE: u32 = (1 << 14) | (1 << 15) | ERADICATED;
    match house {
        BAA => conditions & SEVERE == 0,
        RESURRECTION_TEMPLE => true,
        _ => conditions & ERADICATED == 0,
    }
}
pub fn donation_standing(reputation: i32) -> i32 {
    if reputation < 200 {
        (reputation + 200).min(200)
    } else {
        reputation
    }
}
pub fn donation_reputation(house: u32, reputation: i32) -> i32 {
    let next = donation_standing(reputation);
    if house == BAA && next > -800 { next - 200 } else { next }
}

#[test]
fn shop_quotes_match_native_service_divisors() {
    use crate::save::inventory::ItemService::*;
    assert_eq!(service_price(Sell, 350, 1.5, 0), 100);
    assert_eq!(service_price(Repair, 450, 1.5, 0), 100);
    assert_eq!(service_price(Identify, 0, 1.5, 0), 75);
    assert_eq!(service_price(Sell, 350, 1.5, 1), 135);
    assert_eq!(service_price(Repair, 450, 1.5, 1), 90);
}

use crate::save::inventory::ItemService;
/// 0x49ea20, 0x49ead0, 0x49eb30. Merchant adds a share of the item's
/// value on sale, but discounts the shop fee on repairs and identification.
pub fn service_price(service: ItemService, value: i32, multiplier: f32, merchant: impl Into<Merchant>) -> i32 {
    match service {
        ItemService::Sell => {
            let base = (f64::from(value) / (f64::from(multiplier) + 2.)) as i32;
            let bonus = value.saturating_mul(merchant.into().0) / 100;
            base.saturating_add(bonus).min(value)
        }
        ItemService::Identify => discount((multiplier * 50.) as i32, merchant),
        ItemService::Repair => discount((f64::from(value) / (6. - f64::from(multiplier))) as i32, merchant),
    }
    .max(1)
}
impl HouseEntry {
    /// Native shop categories at 0x485120.
    pub fn accepts_item(&self, item: &super::items::ItemInfo) -> bool {
        if item.value == 0 || item.id >= 450 {
            return false;
        }
        let kind = item.equip_stat.to_ascii_lowercase();
        match self.id {
            1..=14 => kind.starts_with("weapon") || kind == "missile",
            15..=28 => matches!(
                kind.as_str(),
                "armor" | "shield" | "helm" | "belt" | "cloak" | "gauntlets" | "boots"
            ),
            29..=41 => (436..=445).contains(&item.id) || item.skill_group.eq_ignore_ascii_case("misc"),
            42..=47 => true,
            _ => false,
        }
    }
    pub fn room_price(&self, merchant: impl Into<Merchant>) -> i32 {
        discount((self.val * self.val * 0.1) as i32, merchant)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Membership {
    pub award: u8,
    pub fee: i32,
    pub introduction: u16,
    pub invitation: u16,
}
impl HouseServices {
    pub fn guild_award(&self, house: u32) -> Option<u8> {
        self.awards.get(&house).copied()
    }
    pub fn membership(&self, topic: u16) -> Option<Membership> {
        let index = topic.checked_sub(381)?;
        let fee = *self.fees.get(index as usize)?;
        Some(Membership {
            award: 64 + index as u8,
            fee,
            introduction: 138 + index,
            invitation: 155 + index,
        })
    }
    fn load_guilds(&mut self, data: &[u8]) {
        const FEES: usize = 0xc3e10;
        const AWARDS: usize = 0xc3e94;
        let word = |at: usize| Some(i32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
        let Some(fees) = (0..17)
            .map(|i| word(FEES + i * 4).filter(|n| (1..=10000).contains(n)))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        self.fees = fees;
        for i in 0..34 {
            if let Some(award) = word(AWARDS + i * 4).filter(|n| (64..=80).contains(n)) {
                self.awards.insert(119 + i as u32, award as u8);
            }
        }
    }
}

impl HouseEntry {
    /// 0x49c4cd handles mundane guilds. Magic guild study uses the integer
    /// part of Val before the multiplication in the shop command handler.
    pub fn study_price(&self, merchant: impl Into<Merchant>) -> i32 {
        match self.id {
            119..=140 => (self.val as i32) * 500,
            141..=146 => discount((100. * self.val) as i32, merchant),
            147..=152 => discount((250. * self.val) as i32, merchant),
            _ => 0,
        }
    }
    pub fn guild_skills(&self) -> Vec<usize> {
        match self.id {
            119..=136 => vec![12 + (self.id - 119) as usize / 2],
            137 | 138 => (12..16).collect(),
            139 | 140 => (16..19).collect(),
            141..=152 => self
                .shop_a
                .split_once('=')
                .into_iter()
                .flat_map(|(_, list)| list.split(','))
                .filter_map(|s| {
                    Some(match s.trim() {
                        "Staff" => 0,
                        "Sword" => 1,
                        "Dagger" => 2,
                        "Axe" => 3,
                        "Spear" => 4,
                        "Bow" => 5,
                        "Mace" => 6,
                        "Shield" => 8,
                        "Leather" => 9,
                        "Chain" => 10,
                        "Plate" => 11,
                        "Identify" => 21,
                        "Merchant" => 22,
                        "Repair Item" => 23,
                        "Body Building" => 24,
                        "Perception" => 26,
                        "Diplomacy" => 27,
                        "Disarm Trap" => 29,
                        _ => return None,
                    })
                })
                .collect(),
            _ => vec![],
        }
    }
}

/// Native topics are intercepted before GLOBAL.EVT by 0x496b4f.
#[derive(Clone, Copy, Debug)]
pub enum NativeOffer {
    Membership(Membership),
    Lesson(lesson::Lesson),
}

impl HouseServices {
    pub fn offer(&self, topic: u16) -> Option<NativeOffer> {
        self.membership(topic)
            .map(NativeOffer::Membership)
            .or_else(|| lesson::Lesson::for_topic(topic).map(NativeOffer::Lesson))
    }
}

pub const ALREADY_MEMBER: u16 = 137;
pub const NOT_ENOUGH_GOLD: u16 = 260;
pub const INCAPACITATED: u16 = 264;

#[test]
#[ignore = "installed MM6 house and destination tables"]
fn scheduled_routes_and_training_limits_match_executable() {
    let Some(a) = crate::test_lod() else { return };
    let db = a.data().houses.as_ref().unwrap();
    let services = &db.services;
    assert_eq!(
        TRAINERS
            .map(|id| services.training_limit(id).unwrap())
            .collect::<Vec<_>>(),
        [15, 60, 40, 65535, 20, 100, 200, 30, 80, 50]
    );
    assert_eq!((48..=67).map(|id| services.routes(id).len()).sum::<usize>(), 36);
    for house in 48..=67 {
        let routes = services.routes(house);
        assert!(!routes.is_empty());
        for route in routes {
            assert!(a.data().mapstats.get(&route.map).is_some());
            assert!((0..7).any(|day| route.offered(day, |_| true)));
            assert!(!route.offered(7, |_| true));
        }
    }
    let trainer = &db.houses[&79];
    assert_eq!(trainer.training_cost(4, 0, 0), 40);
    assert_eq!(trainer.training_cost(4, 1, 0x44), 61);
    assert_eq!(trainer.training_cost(4, 2, 0xbf), 40);
    let lake = services.routes(ENTERPRISE);
    assert_eq!(
        lake.iter().map(|r| r.map.as_str()).collect::<Vec<_>>(),
        ["oute3.odm", "outd3.odm", "oute3.odm"]
    );
    assert!(!lake[2].offered(6, |_| false));
    assert!(lake[2].offered(6, |bit| bit == 168));
    let mist = &services.routes(57)[0];
    assert_eq!(
        (&*mist.map, mist.days, mist.xyz, mist.heading),
        ("oute2.odm", 3, [-4225, -14604, 177], 0)
    );
    assert_eq!(
        (0..7).filter(|&day| mist.offered(day, |_| false)).collect::<Vec<_>>(),
        [1, 3, 5]
    );
    assert!(
        services
            .routes(59)
            .iter()
            .all(|route| !route.offered(6, |_| false) && route.offered(6, |id| id == 168))
    );
    assert_eq!(db.houses[&48].fare(0x44), 19);
    assert_eq!(db.houses[&57].fare(0x44), 77);
    assert_eq!(db.houses[&59].fare(0x44), 0);
}
