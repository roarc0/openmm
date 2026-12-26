//! Party defeat and Guardian Angel recovery (MM6.exe 0x453d47–0x4540f3).
use super::SaveParty;
use crate::evt::GameEvent;

#[test]
fn defeat_keeps_bank_sp_and_inventory_and_sets_award() {
    let mut p = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    p.gold = 123;
    p.bank_gold = 99;
    p.food = 4;
    p.characters[0].sp = 17;
    p.characters[0].sync_conditions(1 << 14, 10);
    p.set_ticks(100);
    p.recover_defeat([60; 4]);
    let restored = SaveParty::parse(&p.to_bytes());
    assert_eq!(restored.ticks(), 0x276000 + 100);
    assert_eq!(
        (restored.gold, restored.bank_gold, restored.food, restored.deaths),
        (0, 99, 4, 1)
    );
    assert_eq!(restored.characters[0].sp, 17);
    assert!(
        restored
            .characters
            .iter()
            .all(|c| c.hp == 1 && c.has_award(82) && c.condition_mask() == 0)
    );
    assert_eq!(restored.position, [-9728, -11319, 160]);
    assert_eq!(restored.direction, 512);
}

#[test]
fn expired_guardian_cannot_protect_party() {
    let mut p = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
    p.grant_buff(crate::save::buffs::PartyBuff::GuardianAngel, 3, 10, 0);
    p.set_ticks(10 * crate::utils::time::TICKS_PER_MINUTE);
    p.gold = 123;
    p.recover_defeat([60; 4]);
    assert_eq!((p.gold, p.characters[0].hp), (0, 1));
}

#[test]
fn guardian_keeps_half_gold_and_uses_mastery_once() {
    for (rank, hp) in [(1, 1), (2, 30), (3, 61)] {
        let mut p = SaveParty::parse(&[0; super::PARTY_BIN_SIZE]);
        p.set_ticks(100);
        p.gold = 123;
        p.raw[GUARDIAN..GUARDIAN + 8].copy_from_slice(&101i64.to_le_bytes());
        p.raw[GUARDIAN + 10] = rank;
        p.recover_defeat([61; 4]);
        assert_eq!((p.gold, p.characters[0].hp), (61, hp));
        p.recover_defeat([61; 4]);
        assert_eq!((p.gold, p.characters[0].hp), (0, 1));
    }
}

#[test]
#[ignore = "uses the installed LOSEGAME movie and reaction tables"]
fn movie_and_return_reaction() {
    let a = crate::assets::test_lod().unwrap();
    let mut movie = crate::assets::SmkDecoder::new(a.get_smk("losegame").unwrap()).unwrap();
    assert!(movie.next_frame().is_some());
    assert_eq!(a.data().interface.reaction(CHEATED_DEATH, 0), (Some(18), Some(37)));
    assert!(
        a.data()
            .text
            .get(crate::assets::global_text::Label::CheatedDeath)
            .unwrap()
            .contains("cheated death")
    );
}

pub const CHEATED_DEATH: u8 = 99;
pub const ASLEEP: u32 = 1 << 2;
const PARTY_BUFFS: usize = 0x1c4;
const GUARDIAN: usize = PARTY_BUFFS + 8 * 16;
const WEEK: u64 = 0x276000;
const RETURN: [i32; 3] = [-9728, -11319, 160];
const HEADING: i32 = 512;

impl SaveParty {
    /// Return the ordinary EVT map transition. The caller owns live state
    /// synchronization and never needs to know party.bin field offsets.
    pub fn recover_defeat(&mut self, max_hp: [i16; 4]) -> GameEvent {
        let expires = i64::from_le_bytes(self.raw[GUARDIAN..GUARDIAN + 8].try_into().unwrap());
        let guardian = expires > 0 && (expires as u64) > self.ticks();
        let mastery = self.raw[GUARDIAN + 10];
        self.deaths = self.deaths.saturating_add(1);
        self.gold = if guardian { self.gold.max(0) / 2 } else { 0 };
        self.set_ticks(self.ticks().saturating_add(WEEK));
        self.raw[0xfc] = 0; // days without rest
        self.raw[0x1c0..super::PLAYERS_OFFSET].fill(0); // turn mode and party buffs
        self.raw[0x5b34..0x5bac].fill(0); // two hired NPC records
        for (c, max) in self.characters.iter_mut().zip(max_hp) {
            c.raw[0x1268..0x1368].fill(0);
            c.clear_conditions();
            c.recovery_delay = 0;
            c.grant_death_award();
            c.hp = match (guardian, mastery) {
                (true, 2) => i32::from(max / 2).max(1),
                (true, 3) => i32::from(max).max(1),
                _ => 1,
            };
        }
        self.position = RETURN;
        self.direction = HEADING;
        self.look_angle = 0;
        let [x, y, z] = RETURN;
        GameEvent::MoveToMap {
            map_name: "oute3.odm".into(),
            x,
            y,
            z,
            direction: HEADING,
            pitch: 0,
            vertical_speed: 0,
            house_id: 0,
            icon: 0,
        }
    }
}
