//! Runtime locations and quest choices from npcdata.bin. The name field is
//! a pointer in the old process. Display names still come from NPCdata.txt.
use super::file::SaveFile;

const RECORD_SIZE: usize = 0x3c;
const COUNT: usize = 400;
const PICTURE: usize = 0x04;
const FLAGS: usize = 0x08;
const HIRED: i32 = 0x80;
const PROFESSION: usize = 0x18;
const HOUSE: usize = 0x14;
const NEWS: usize = 0x38;
const EVENTS: usize = 0x24;

#[derive(Debug, Clone)]
pub struct SavedNpc {
    pub id: i32,
    pub location: i32,
    pub profession: i32,
    pub topics: [i32; 3],
    pub hired: bool,
    pub news_slot: u32,
}

#[test]
fn saved_topics_include_cleared_slots() {
    let Some(save) = crate::save::test_save() else { return };
    let rows = save.npcs().unwrap();
    let npc = rows.iter().find(|npc| npc.id == 1).unwrap();
    assert_eq!(npc.location, 92);
    if crate::save::is_newsorpi(&save) {
        assert_eq!(npc.topics, [2, 0, 0]);
    }
    assert!(parse(&[0; RECORD_SIZE]).is_none());
}

impl SaveFile {
    pub fn npcs(&self) -> Option<Vec<SavedNpc>> {
        parse(&self.get_file_ci("npcdata.bin")?)
    }
}

fn parse(data: &[u8]) -> Option<Vec<SavedNpc>> {
    if data.len() != RECORD_SIZE * COUNT {
        return None;
    }
    Some(
        data.as_chunks::<RECORD_SIZE>()
            .0
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(id, row)| {
                let field = |at: usize| i32::from_le_bytes(row[at..at + 4].try_into().unwrap());
                if field(PICTURE) == 0 && field(0) == 0 {
                    return None;
                }
                Some(SavedNpc {
                    id: id as i32,
                    location: field(HOUSE),
                    profession: field(PROFESSION),
                    topics: std::array::from_fn(|i| field(EVENTS + 4 * i)),
                    news_slot: field(NEWS) as u32,
                    hired: field(FLAGS) & HIRED != 0,
                })
            })
            .collect(),
    )
}

impl SaveFile {
    /// Preserve names, flags and unknown fields. Hired NPCs have a temporarily
    /// hidden location in the world, so keep their original return address.
    pub fn updated_npcs(&self, npcs: &[SavedNpc]) -> Option<Vec<u8>> {
        let mut bytes = self.get_file_ci("npcdata.bin")?;
        if bytes.len() != COUNT * RECORD_SIZE {
            return None;
        }
        for npc in npcs {
            if !(1..COUNT as i32).contains(&npc.id) {
                return None;
            }
            let start = npc.id as usize * RECORD_SIZE;
            let row = &mut bytes[start..start + RECORD_SIZE];
            if npc.hired {
                row[FLAGS] |= HIRED as u8;
            } else {
                row[FLAGS] &= !(HIRED as u8);
            }
            row[NEWS..NEWS + 4].copy_from_slice(&npc.news_slot.to_le_bytes());
            row[HOUSE..HOUSE + 4].copy_from_slice(&npc.location.to_le_bytes());
            for (slot, value) in npc.topics.iter().enumerate() {
                let at = EVENTS + 4 * slot;
                row[at..at + 4].copy_from_slice(&value.to_le_bytes());
            }
        }
        Some(bytes)
    }
}

impl super::party::SaveParty {
    /// 0x467f30 checks hired story NPCs and two 0x3c-byte party records.
    pub fn has_profession(&self, npcs: &[SavedNpc], profession: i32) -> bool {
        profession > 0
            && (npcs.iter().any(|npc| npc.hired && npc.profession == profession)
                || self.raw[0x5b34..0x5bac]
                    .as_chunks::<RECORD_SIZE>()
                    .0
                    .iter()
                    .any(|row| row[PROFESSION..PROFESSION + 4] == profession.to_le_bytes()))
    }

    /// MM6.exe 0x4215b9. Teacher and Instructor stack once per profession.
    pub fn experience_bonus(&self, npcs: &[SavedNpc]) -> u8 {
        10 * u8::from(self.has_profession(npcs, 13)) + 15 * u8::from(self.has_profession(npcs, 14))
    }
}
#[test]
fn experience_hirelings_stack_by_profession_and_leave_on_defeat() {
    let mut party = super::party::SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let mut bytes = vec![0; COUNT * RECORD_SIZE];
    let row = &mut bytes[RECORD_SIZE..];
    row[PICTURE] = 1;
    row[FLAGS] = HIRED as u8;
    row[PROFESSION] = 13;
    let mut npcs = parse(&bytes).unwrap();
    assert_eq!(party.experience_bonus(&npcs), 10);
    party.raw[0x5b34 + PROFESSION] = 13;
    party.raw[0x5b34 + RECORD_SIZE + PROFESSION] = 14;
    assert_eq!(party.experience_bonus(&npcs), 25);
    npcs[0].hired = false;
    assert_eq!(party.experience_bonus(&npcs), 25);
    party.recover_defeat([100; 4]);
    assert_eq!(party.experience_bonus(&npcs), 0);
}

impl super::party::SaveParty {
    /// 47d600 adds profession effects once per job.
    pub fn effective_reputation(&self, npcs: &[SavedNpc], base: i32) -> i32 {
        let effect = |id| if self.has_profession(npcs, id) { 200 } else { 0 };
        base.saturating_add(effect(36))
            .saturating_sub(effect(45) + effect(48) + effect(50) + effect(51))
    }
}

#[test]
fn merchant_jobs_stack_before_mastery_once_per_profession() {
    use crate::assets::house_services::purchase_price;
    let mut party = super::party::SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    party.raw[0x5b34 + PROFESSION] = 20;
    party.raw[0x5b34 + RECORD_SIZE + PROFESSION] = 21;
    assert_eq!(purchase_price(100, 4., party.merchant(&[], 0x44)), 148);
    assert_eq!(purchase_price(100, 4., party.merchant(&[], 0)), 252);
    party.raw[0x5b34 + RECORD_SIZE + PROFESSION] = 20;
    assert_eq!(purchase_price(100, 4., party.merchant(&[], 0x44)), 244);
}

#[test]
fn npc_news_roundtrips_full_slot_without_touching_topics() {
    let Some(save) = crate::save::test_save() else { return };
    let mut rows = save.npcs().unwrap();
    let topics = rows[0].topics;
    rows[0].news_slot = 275;
    let restored = parse(&save.updated_npcs(&rows).unwrap()).unwrap();
    assert_eq!(restored[0].news_slot, 275);
    assert_eq!(restored[0].topics, topics);
}

#[test]
fn professions_add_combat_and_diplomacy_ranks_once() {
    use crate::save::party::{PARTY_BIN_SIZE, SaveParty};
    let mut party = SaveParty::parse(&[0; PARTY_BIN_SIZE]);
    for (a, b, weapon, armor, diplomacy) in [
        (15, 16, 5, 0, 12),
        (46, 46, 2, 2, 12),
        (23, 24, 0, 0, 48),
        (49, 49, 0, 0, 24),
    ] {
        party.raw[0x5b34 + PROFESSION] = a;
        party.raw[0x5b34 + RECORD_SIZE + PROFESSION] = b;
        let skills = party.combat_skills(&[]);
        assert_eq!((skills.weapon, skills.armor), (weapon, armor));
        assert_eq!(party.diplomacy(0x44, &[]), diplomacy);
    }
}
