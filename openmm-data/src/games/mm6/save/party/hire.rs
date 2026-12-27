//! Native MM6 Party.HiredNPC and HiredNPCName arrays.
use super::SaveParty;
use crate::assets::{global_text::Label, npcprof::NpcProfession};

const RECORDS: usize = 0x5b34;
const SIZE: usize = 0x3c;
const NAMES: usize = 0xfbfe;
const NAME_SIZE: usize = 100;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hireling {
    pub name: String,
    pub portrait: u32,
    pub profession: u16,
}

#[test]
fn fees_and_two_slots_roundtrip_independently() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    let mut gold = 199;
    let mut npc = Hireling {
        name: "René".into(),
        portrait: 130,
        profession: 1,
    };
    assert!(matches!(party.recruit(&npc, 200, &mut gold), Err(Label::Insufficient)));
    assert_eq!(gold, 199);
    gold = 200;
    assert_eq!(party.recruit(&npc, 200, &mut gold).ok(), Some(0));
    assert_eq!(gold, 0);
    npc.profession = 51;
    assert_eq!(party.recruit(&npc, 2000, &mut gold).ok(), Some(1));
    assert!(matches!(party.recruit(&npc, 0, &mut gold), Err(Label::PartyFull)));
    let mut loaded = SaveParty::parse(&party.to_bytes());
    assert_eq!(loaded.hireling(1), Some(npc));
    assert_eq!(loaded.hireling(0).unwrap().name, "René");
    loaded.dismiss(0);
    assert!(loaded.hireling(0).is_none());
    assert!(loaded.hireling(1).is_some());
}

impl SaveParty {
    pub fn hireling(&self, slot: usize) -> Option<Hireling> {
        if slot >= 2 {
            return None;
        }
        let offset = RECORDS + slot * SIZE;
        let row = self.raw.get(offset..offset + SIZE)?;
        let field = |i: usize| u32::from_le_bytes(row[i..i + 4].try_into().unwrap());
        if field(0) == 0 {
            return None;
        }
        let at = NAMES + slot * NAME_SIZE;
        let bytes = self.raw.get(at..at + NAME_SIZE)?;
        let end = bytes.iter().position(|&b| b == 0).unwrap_or(NAME_SIZE);
        Some(Hireling {
            name: encoding_rs::WINDOWS_1252
                .decode_without_bom_handling(&bytes[..end])
                .0
                .into_owned(),
            portrait: field(4),
            profession: field(0x18).try_into().ok()?,
        })
    }

    /// MM6 0x4967e3 checks both slots, then 0x496814 exempts Burglar.
    pub fn hire(&mut self, npc: &Hireling, profession: &NpcProfession, gold: &mut i32) -> Result<usize, Label> {
        if profession.id != npc.profession {
            return Err(Label::Insufficient);
        }
        self.recruit(npc, profession.cost_per_week, gold)
    }

    fn recruit(&mut self, npc: &Hireling, cost: u32, gold: &mut i32) -> Result<usize, Label> {
        let slot = (0..2).find(|&i| self.hireling(i).is_none()).ok_or(Label::PartyFull)?;
        let price = if npc.profession == 51 {
            0
        } else {
            i32::try_from(cost).map_err(|_| Label::Insufficient)?
        };
        if *gold < price {
            return Err(Label::Insufficient);
        }
        self.dismiss(slot);
        let at = NAMES + slot * NAME_SIZE;
        let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(&npc.name);
        let n = bytes.len().min(NAME_SIZE - 1);
        self.raw[at..at + n].copy_from_slice(&bytes[..n]);
        // Original load rebinds the name pointer to this in-party buffer.
        let offset = RECORDS + slot * SIZE;
        let row = &mut self.raw[offset..offset + SIZE];
        row[..4].copy_from_slice(&(0x91886e + slot as u32 * 100).to_le_bytes());
        row[4..8].copy_from_slice(&npc.portrait.to_le_bytes());
        row[8] = 0x80;
        row[0x18..0x1c].copy_from_slice(&u32::from(npc.profession).to_le_bytes());
        row[0x1c] = 1;
        *gold -= price;
        Ok(slot)
    }

    pub fn dismiss(&mut self, slot: usize) {
        if slot >= 2 {
            return;
        }
        let offset = RECORDS + slot * SIZE;
        self.raw[offset..offset + SIZE].fill(0);
        let at = NAMES + slot * NAME_SIZE;
        self.raw[at..at + NAME_SIZE].fill(0);
    }
}

#[test]
fn profession_effects_round_per_bonus_and_never_waive_the_last_ration() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    let mut gold = 10000;
    let mut npc = Hireling {
        name: "Ella".into(),
        portrait: 130,
        profession: 29,
    };
    party.recruit(&npc, 100, &mut gold).unwrap();
    npc.profession = 30;
    party.recruit(&npc, 200, &mut gold).unwrap();
    assert_eq!(party.camp_cost(&[], 5), 2);
    assert_eq!(party.camp_cost(&[], 3), 1);
    assert_eq!(divide_gold(100, [31, 32], 1500), (132, 19));
    assert_eq!(divide_gold(1, [29, 30], 300), (1, 1));
    assert_eq!(divide_gold(100, [0, 0], 0), (100, 0));
}

impl SaveParty {
    /// 0x41d611 applies Porter, Quarter Master and Gypsy separately.
    pub fn camp_cost(&self, npcs: &[crate::save::npc::SavedNpc], base: i32) -> i32 {
        let discount = |id| i32::from(self.has_profession(npcs, id));
        (base - discount(29) - 2 * discount(30) - discount(48)).max(1)
    }

    /// MM6 0x41ef11 first sums the two slots' costs, then applies
    /// Factor, Banker and Pirate bonuses before dividing the party share.
    pub fn found_gold(&self, amount: i32, table: &crate::assets::NpcProfTable) -> (i32, i32) {
        let professions = [0, 1].map(|i| self.hireling(i).map_or(0, |npc| npc.profession));
        let costs = professions
            .iter()
            .filter_map(|&id| table.get(id))
            .map(|job| i64::from(job.cost_per_week))
            .sum();
        divide_gold(amount, professions, costs)
    }
}

fn divide_gold(amount: i32, professions: [u16; 2], costs: i64) -> (i32, i32) {
    let mut total = i64::from(amount);
    for (id, rate) in [(31, 10), (32, 20), (45, 10)] {
        if professions.contains(&id) {
            total += total * rate / 100;
        }
    }
    let total = total.clamp(0, i64::from(i32::MAX));
    let fee = if costs > 0 && total > 0 {
        ((costs / 100) * total / 100).clamp(1, total)
    } else {
        0
    };
    (total as i32, fee as i32)
}

/// MM6.exe 0x4A2AB0 dispatches profession actions using the table at 0x4A2EFC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireAction {
    Heal { keep_conditions: u32 },
    PrepareFood(i32),
    Cast(HireSpell),
}

const USED: usize = 0x34;

impl SaveParty {
    /// 0x4A4021 marks the action as used in the native 0x3c-byte NPC record.
    pub fn hire_action(&self, slot: usize) -> Option<HireAction> {
        let npc = self.hireling(slot)?;
        let offset = RECORDS + slot * SIZE + USED;
        if self.raw[offset..offset + 4] != [0; 4] {
            return None;
        }
        // Expert healers preserve death, stone and eradication (0x4A2B00).
        Some(match npc.profession {
            10 => HireAction::Heal {
                keep_conditions: u32::MAX,
            },
            11 => HireAction::Heal {
                keep_conditions: 0b111 << 14,
            },
            12 => HireAction::Heal { keep_conditions: 0 },
            33 => HireAction::PrepareFood(1),
            34 => HireAction::PrepareFood(2),
            39 => HireAction::Cast(HireSpell::Fly),
            40 => HireAction::Cast(HireSpell::WaterWalk),
            42 => HireAction::Cast(HireSpell::Bless),
            43 => HireAction::Cast(HireSpell::Heroism),
            _ => return None,
        })
    }

    /// Check the live slot again at click time. A full pack leaves the action available.
    pub fn use_hire_action(&mut self, slot: usize, food: i32) -> Result<Option<HireAction>, Label> {
        let Some(action) = self.hire_action(slot) else {
            return Ok(None);
        };
        if let HireAction::PrepareFood(amount) = action {
            // 0x4A2BA4 and 0x4A2BC5 share a cap of fourteen days.
            if !(0..14).contains(&food) {
                return Err(Label::Full);
            }
            self.food = (food + amount).min(14);
        }
        let offset = RECORDS + slot * SIZE + USED;
        self.raw[offset..offset + 4].copy_from_slice(&1u32.to_le_bytes());
        Ok(Some(action))
    }

    pub fn reset_hire_actions(&mut self) {
        for slot in 0..2 {
            let at = RECORDS + slot * SIZE + USED;
            self.raw[at..at + 4].fill(0);
        }
    }
}

#[test]
fn hire_actions_survive_saves_and_reset_per_slot() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    let mut gold = 10000;
    let mut npc = Hireling {
        name: "Ada".into(),
        portrait: 81,
        profession: 34,
    };
    party.recruit(&npc, 400, &mut gold).unwrap();
    npc.profession = 11;
    party.recruit(&npc, 2000, &mut gold).unwrap();
    assert!(matches!(party.use_hire_action(0, 14), Err(Label::Full)));
    assert_eq!(party.use_hire_action(0, 13).unwrap(), Some(HireAction::PrepareFood(2)));
    let mut loaded = SaveParty::parse(&party.to_bytes());
    assert_eq!(loaded.food, 14);
    assert_eq!(loaded.use_hire_action(0, 1).unwrap(), None);
    assert_eq!(
        loaded.hire_action(1),
        Some(HireAction::Heal {
            keep_conditions: 0b111 << 14
        })
    );
    loaded.reset_hire_actions();
    assert_eq!(loaded.use_hire_action(0, 1).unwrap(), Some(HireAction::PrepareFood(2)));
    assert_eq!(loaded.food, 3);
    loaded.dismiss(0);
    assert_eq!(loaded.hire_action(0), None);
    assert_eq!(loaded.hire_action(2), None);
}

impl SaveParty {
    /// MM6.exe 0x49D920–0x49D99F. Stable and dock discounts stack by profession.
    pub fn transport_days(&self, npcs: &[crate::save::npc::SavedNpc], house: u32, base: u8) -> u8 {
        let has = |id| u8::from(self.has_profession(npcs, id));
        let discount = if house < 57 {
            2 * has(35)
        } else {
            2 * has(8) + 3 * has(9) + 2 * has(45)
        };
        base.saturating_sub(discount + has(44)).max(1)
    }

    /// MM6 0x43a5d0, on foot. Each profession contributes only once.
    pub fn walking_days(&self, npcs: &[crate::save::npc::SavedNpc]) -> u8 {
        let has = |id| u8::from(self.has_profession(npcs, id));
        5u8.saturating_sub(has(5) + 2 * has(6) + 3 * has(7) + has(44)).max(1)
    }
}

#[test]
fn transport_uses_matching_jobs_and_takes_at_least_one_day() {
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    let mut gold = 10000;
    let mut npc = Hireling {
        name: "Ada".into(),
        portrait: 81,
        profession: 35,
    };
    party.recruit(&npc, 200, &mut gold).unwrap();
    npc.profession = 44;
    party.recruit(&npc, 100, &mut gold).unwrap();
    assert_eq!(party.walking_days(&[]), 4);
    assert_eq!(party.transport_days(&[], 56, 5), 2);
    assert_eq!(party.transport_days(&[], 57, 5), 4);
    party.dismiss(0);
    npc.profession = 9;
    party.recruit(&npc, 200, &mut gold).unwrap();
    assert_eq!(party.transport_days(&[], 57, 6), 2);
    assert_eq!(party.transport_days(&[], 57, 3), 1);
    party.dismiss(0);
    party.dismiss(1);
    assert_eq!(party.walking_days(&[]), 5);
    for job in [6, 7] {
        npc.profession = job;
        party.recruit(&npc, 200, &mut gold).unwrap();
    }
    assert_eq!(party.walking_days(&[]), 1);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HireSpell {
    Fly,
    WaterWalk,
    Bless,
    Heroism,
}

impl HireSpell {
    /// 0x4A2C04–0x4A2ECB. These buffs have no player caster and no mana upkeep.
    /// The indoor Fly branch still consumes the daily action at 0x4A4021.
    pub fn apply(self, party: &mut SaveParty, now: u64, indoor: bool) -> u32 {
        use crate::save::buffs::{PartyBuff, Personal};
        match self {
            Self::Fly if indoor => 203,
            Self::Fly => {
                party.grant_hire_movement(PartyBuff::Fly, 1, now + 120);
                0x2b52
            }
            Self::WaterWalk => {
                party.grant_hire_movement(PartyBuff::WaterWalk, 0, now + 180);
                0x2f08
            }
            Self::Bless | Self::Heroism => {
                let (kind, sound) = if self == Self::Bless {
                    (Personal::Bless, 0x36ba)
                } else {
                    (Personal::Heroism, 0x36ec)
                };
                for member in &mut party.characters {
                    member.grant_personal(kind, 5, 3, now + 120);
                }
                sound
            }
        }
    }
}

#[test]
fn hire_spells_preserve_cost_free_flight_and_party_blessings() {
    use crate::save::buffs::{PartyBuff, Personal};
    let mut party = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    assert_eq!(HireSpell::Fly.apply(&mut party, 20, true), 203);
    assert!(party.buff(PartyBuff::Fly, 20).is_none());
    for spell in [
        HireSpell::Fly,
        HireSpell::WaterWalk,
        HireSpell::Bless,
        HireSpell::Heroism,
    ] {
        spell.apply(&mut party, 20, false);
    }
    let bytes = party.to_bytes();
    assert_eq!(bytes[0x234 + 15] & 1, 1);
    assert_eq!(bytes[0x224 + 15] & 1, 1);
    let loaded = SaveParty::parse(&bytes);
    let flight = loaded.buff(PartyBuff::Fly, 139).unwrap();
    assert_eq!((flight.power, flight.mastery, flight.caster), (1, 3, None));
    assert!(loaded.buff(PartyBuff::Fly, 140).is_none());
    assert!(loaded.buff(PartyBuff::WaterWalk, 199).is_some());
    assert!(loaded.buff(PartyBuff::WaterWalk, 200).is_none());
    for c in &loaded.characters {
        assert_eq!(c.personal(Personal::Heroism, 139), Some(5));
        assert_eq!(c.personal(Personal::Bless, 139), Some(5));
        assert_eq!(c.personal(Personal::Bless, 140), None);
    }
}
