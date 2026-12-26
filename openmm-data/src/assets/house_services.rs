//! MM6 executable data used by the native house menus.
//! Offsets are relative to the installed MM6 image, as in HouseMovies.
use super::twodevents::HouseEntry;
use crate::Assets;
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merchant_rank_and_service_floor() {
        assert_eq!(discount(100, 0), 100);
        assert_eq!(discount(100, 1), 90);
        assert_eq!(discount(100, 0x44), 77);
        assert_eq!(discount(100, 0x84), 73);
        assert_eq!(discount(100, 0xbf), 33);
    }
    #[test]
    #[ignore = "requires MM6 executable and Games.lod"]
    fn new_sorpigal_services() {
        let assets = crate::assets::test_lod().unwrap();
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
const FIRST_BOAT: u32 = 57;
const FREE_BOAT: u32 = 59;
const LAST_SCHEDULED_BOAT: u32 = 67; // The Enterprise has a separate destination selector.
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
        let mut table = Self::default();
        for id in TRAINERS {
            let at = TRAINING_BASE + id as usize * 2;
            if let Some(word) = data.get(at..at + 2) {
                table.limits.insert(id, u16::from_le_bytes([word[0], word[1]]));
            }
        }
        let Some(files) = assets.files_in("games") else {
            return table;
        };
        for id in FIRST_STABLE..=LAST_SCHEDULED_BOAT {
            let start = SLOT_BASE + (id - FIRST_STABLE) as usize * SLOTS;
            let Some(indices) = data.get(start..start + SLOTS) else {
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

// 0x485340, before follower bonuses. House services cap the reduction at two thirds.
fn discount(price: i32, skill: u8) -> i32 {
    let rank = i32::from(skill & 0x3f);
    let factor = if skill & 0x80 != 0 {
        5
    } else if skill & 0x40 != 0 {
        4
    } else {
        3
    };
    let percent = if rank == 0 { 0 } else { 7 + rank * factor };
    (price.saturating_mul(100 - percent) / 100).max(price / 3)
}

impl HouseEntry {
    pub fn fare(&self, merchant: u8) -> i32 {
        if self.id == FREE_BOAT {
            return 0;
        }
        let base = if self.id < FIRST_BOAT { 25. } else { 50. };
        discount((self.val * base) as i32, merchant)
    }
    pub fn food_offer(&self, merchant: u8) -> (i32, i32) {
        (self.val as i32, discount((self.val.powi(3) * 0.01) as i32, merchant))
    }
    pub fn training_cost(&self, level: u8, tier: u8, merchant: u8) -> i32 {
        discount((self.val * f32::from(level) * (1. + f32::from(tier))) as i32, merchant)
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
pub const HEAL_SOUND: u32 = 202;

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
pub fn donation_reputation(house: u32, reputation: i32) -> i32 {
    let next = if reputation < 200 {
        (reputation + 200).min(200)
    } else {
        reputation
    };
    if house == BAA && next > -800 { next - 200 } else { next }
}
