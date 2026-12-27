//! party.bin stores sixteen 16-byte SpellBuff records immediately before players.
use super::SaveParty;

#[test]
fn buffs_roundtrip_and_expire_on_game_clock() {
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    party.grant_buff(PartyBuff::Torch, 2, 42, 1);
    party.grant_buff(PartyBuff::Eye, 1, 44, 2);
    party.grant_buff(PartyBuff::WaterWalk, 3, 41, 3);
    let bytes = party.to_bytes();
    assert_eq!(&bytes[0x274 + 8..0x274 + 12], &[3, 0, 2, 0]);
    assert_eq!(bytes[0x264 + 10], 1);
    assert_eq!(bytes[0x224 + 14], 4);
    let loaded = SaveParty::parse(&bytes);
    assert_eq!(loaded.buff(PartyBuff::WaterWalk, 40).unwrap().caster, Some(3));
    assert_eq!(loaded.buff(PartyBuff::Torch, 41).unwrap().power, 3);
    assert!(loaded.buff(PartyBuff::Torch, 42).is_none());
    assert_eq!(loaded.buff(PartyBuff::Eye, 42).unwrap().mastery, 1);
}

#[test]
fn flight_flag_is_distinct_from_the_fly_spell() {
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    party.grant_buff(PartyBuff::Fly, 1, 100, 0);
    assert!(!party.airborne(99));
    party.set_airborne(true);
    let bytes = party.to_bytes();
    assert_eq!(&bytes[0x78..0x7c], &[1, 0, 0, 0]);
    let mut restored = SaveParty::parse(&bytes);
    assert!(restored.airborne(99));
    assert!(!restored.airborne(100));
    restored.set_airborne(false);
    assert!(!restored.airborne(99));
    assert!(restored.buff(PartyBuff::Fly, 99).is_some());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum PartyBuff {
    Fire = 0,
    Cold = 1,
    Electricity = 2,
    Magic = 3,
    Poison = 4,
    FeatherFall = 5,
    WaterWalk = 6,
    Fly = 7,
    GuardianAngel = 8,
    Eye = 10,
    Torch = 11,
}
impl PartyBuff {
    fn offset(self) -> usize {
        0x1c4 + self as usize * 16
    }
}
pub struct Buff {
    pub power: u16,
    pub mastery: u16,
    pub caster: Option<usize>,
}
use crate::utils::time::TICKS_PER_MINUTE;

impl SaveParty {
    // At 0x43FFDA MM6 checks both the in-flight flag (0x908CE8) and
    // Fly's expiry (0x908EA4). A Fly buff alone can also mean walking.
    pub fn airborne(&self, minutes: u64) -> bool {
        self.raw[0x78..0x7c] != [0; 4] && self.buff(PartyBuff::Fly, minutes).is_some()
    }

    pub fn set_airborne(&mut self, airborne: bool) {
        self.raw[0x78..0x7c].copy_from_slice(&u32::from(airborne).to_le_bytes());
    }

    pub fn buff(&self, kind: PartyBuff, minutes: u64) -> Option<Buff> {
        let row = &self.raw[kind.offset()..][..16];
        let expires = i64::from_le_bytes(row[..8].try_into().ok()?);
        if u64::try_from(expires).ok()? <= minutes.saturating_mul(TICKS_PER_MINUTE) {
            return None;
        }
        let caster = if row[15] & 1 == 0 {
            (1..=4).contains(&row[14]).then(|| usize::from(row[14] - 1))
        } else {
            None
        };
        Some(Buff {
            power: u16::from_le_bytes([row[8], row[9]]),
            mastery: u16::from_le_bytes([row[10], row[11]]),
            caster,
        })
    }
    pub fn grant_buff(&mut self, kind: PartyBuff, mastery: u16, expires: u64, caster: usize) {
        let power = if kind == PartyBuff::Torch {
            mastery.saturating_add(1)
        } else {
            0
        };
        let source = matches!(kind, PartyBuff::WaterWalk | PartyBuff::Fly).then_some(caster);
        grant(&mut self.raw[kind.offset()..][..16], power, mastery, expires, source);
    }
    pub(super) fn grant_hire_movement(&mut self, kind: PartyBuff, power: u16, expires: u64) {
        let row = &mut self.raw[kind.offset()..][..16];
        grant(row, power, 3, expires, None);
        // MM6 explicitly sets the no-upkeep bit after applying the buff.
        row[15] |= 1;
    }
    pub fn grant_protection(&mut self, kind: PartyBuff, power: u16, mastery: u16, expires: u64) {
        grant(&mut self.raw[kind.offset()..][..16], power, mastery, expires, None);
    }
}
impl PartyBuff {
    pub const PROTECTIONS: [Self; 5] = [Self::Fire, Self::Electricity, Self::Cold, Self::Poison, Self::Magic];
}

#[test]
fn personal_powers_are_temporary_and_haste_exhausts_once() {
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let c = &mut party.characters[2];
    c.grant_personal(Personal::Might, 18, 1, 100);
    c.grant_personal(Personal::Might, 1, 1, 90);
    c.grant_personal(Personal::Haste, 0, 2, 70);
    let mut loaded = SaveParty::parse(&party.to_bytes());
    let c = &mut loaded.characters[2];
    assert_eq!(c.empowered(99).stat_bonuses[0], 18);
    assert_eq!(c.empowered(100).stat_bonuses[0], 0);
    assert_eq!(c.stat_bonuses[0], 0);
    assert!(!c.expire_haste(69));
    assert!(c.expire_haste(70));
    assert!(!c.expire_haste(71));
}

use super::character::SaveCharacter;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Personal {
    Bless,
    Heroism,
    Haste,
    Shield,
    StoneSkin,
    Luck,
    Intellect,
    Personality,
    Accuracy,
    Speed,
    Might,
    Endurance,
}
impl Personal {
    fn offset(self) -> usize {
        0x1268 + self as usize * 16
    }
    pub const STATS: [Self; 7] = [
        Self::Might,
        Self::Intellect,
        Self::Personality,
        Self::Endurance,
        Self::Speed,
        Self::Accuracy,
        Self::Luck,
    ];
}

fn expiry(row: &[u8]) -> u64 {
    i64::from_le_bytes(row[..8].try_into().unwrap()).max(0) as u64
}
fn grant(row: &mut [u8], power: u16, mastery: u16, expires: u64, caster: Option<usize>) {
    let ticks = expires.saturating_mul(TICKS_PER_MINUTE).min(i64::MAX as u64);
    if ticks < expiry(row) {
        return;
    }
    row.fill(0);
    row[..8].copy_from_slice(&ticks.to_le_bytes());
    row[8..10].copy_from_slice(&power.to_le_bytes());
    row[10..12].copy_from_slice(&mastery.to_le_bytes());
    if let Some(i @ 0..4) = caster {
        row[14] = i as u8 + 1;
    }
}

impl SaveCharacter {
    pub fn grant_personal(&mut self, kind: Personal, power: u16, mastery: u16, expires: u64) {
        grant(&mut self.raw[kind.offset()..][..16], power, mastery, expires, None);
    }
    pub fn personal(&self, kind: Personal, now: u64) -> Option<u16> {
        let row = &self.raw[kind.offset()..][..16];
        (expiry(row) > now.saturating_mul(TICKS_PER_MINUTE)).then(|| u16::from_le_bytes([row[8], row[9]]))
    }
    pub fn expire_haste(&mut self, now: u64) -> bool {
        let row = &mut self.raw[Personal::Haste.offset()..][..16];
        if expiry(row) == 0 || expiry(row) > now.saturating_mul(TICKS_PER_MINUTE) {
            return false;
        }
        row.fill(0);
        true
    }
    /// Disposable stat view for combat calculations. Never persist these transient bonuses.
    pub fn empowered(&self, now: u64) -> Self {
        let mut c = self.clone();
        let bonus = |kind| self.personal(kind, now).unwrap_or_default().min(i16::MAX as u16) as i16;
        for (attr, kind) in c.stat_bonuses.iter_mut().zip(Personal::STATS) {
            *attr = attr.saturating_add(bonus(kind));
        }
        let armor = i16::from_le_bytes([c.raw[0x30], c.raw[0x31]]).saturating_add(bonus(Personal::StoneSkin));
        c.raw[0x30..0x32].copy_from_slice(&armor.to_le_bytes());
        for (at, kind) in [
            (0x1570, Personal::Bless),
            (0x1574, Personal::Bless),
            (0x1572, Personal::Heroism),
        ] {
            c.raw[at] = i16::from(c.raw[at] as i8).saturating_add(bonus(kind)).min(127) as u8;
        }
        c
    }
}

#[test]
fn intervention_limits_are_per_member_and_survive_reload() {
    let mut c = SaveCharacter::parse(&[0; super::character::CHARACTER_SIZE]);
    assert!(c.use_intervention(1));
    let mut c = SaveCharacter::parse(&c.to_bytes());
    assert!(!c.use_intervention(1));
    assert_eq!(c.raw[0x36], 10);
    c.reset_daily_spells();
    assert!(c.use_intervention(1));
    assert_eq!(c.raw[0x36], 20);
}
impl SaveCharacter {
    pub fn use_armageddon(&mut self, limit: u8) -> bool {
        if self.raw[0x1619] >= limit {
            return false;
        }
        self.raw[0x1619] += 1;
        true
    }
    pub fn reset_daily_spells(&mut self) {
        self.raw[0x1618..0x161a].fill(0);
    }
    /// MM6 0x42900b tests the per-caster counter before restoring the party.
    pub fn can_intervene(&self, limit: u8) -> bool {
        self.raw[0x1618] < limit
    }
    /// After restoration, 0x4290ae caps unnatural age at 120.
    pub fn use_intervention(&mut self, limit: u8) -> bool {
        if !self.can_intervene(limit) {
            return false;
        }
        self.raw[0x1618] += 1;
        let age = i16::from_le_bytes([self.raw[0x36], self.raw[0x37]])
            .saturating_add(10)
            .min(120);
        self.raw[0x36..0x38].copy_from_slice(&age.to_le_bytes());
        true
    }
}

#[test]
fn elemental_hireling_leaves_magic_alone() {
    let p = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    let mut npc = super::npc::SavedNpc {
        id: 1,
        profession: 37,
        hired: true,
        location: 0,
        topics: [0; 3],
        news_slot: 0,
    };
    let damage =
        |npc: &super::npc::SavedNpc, kind| p.resist_spell(std::slice::from_ref(npc), 0, 0, None, kind, 32, || 32);
    assert_eq!(damage(&npc, "Fire"), 2);
    assert_eq!(damage(&npc, "Magic"), 32);
    npc.hired = false;
    assert_eq!(damage(&npc, "Fire"), 32);
}
#[test]
fn protections_affect_only_matching_damage_and_expire() {
    let mut party = SaveParty::parse(&[0; super::party::PARTY_BIN_SIZE]);
    party.grant_protection(PartyBuff::Fire, 15, 3, 200);
    assert_eq!(party.resist_spell(&[], 1, 199, None, "Fire", 32, || 32), 2);
    assert_eq!(party.resist_spell(&[], 1, 199, None, "Cold", 32, || 32), 32);
    assert_eq!(party.resist_spell(&[], 1, 200, None, "Fire", 32, || 32), 32);
}

impl SaveParty {
    pub fn protected(&self, i: usize, now: u64) -> SaveCharacter {
        let mut c = self.characters[i].empowered(now);
        for (resistance, kind) in c.resistance_bonuses.iter_mut().zip(PartyBuff::PROTECTIONS) {
            if let Some(buff) = self.buff(kind, now) {
                *resistance = resistance.saturating_add_unsigned(buff.power);
            }
        }
        c
    }
    /// Party splash and Armageddon follow the same four resistance rolls as missiles.
    pub fn resist_spell(
        &self,
        npcs: &[super::npc::SavedNpc],
        i: usize,
        now: u64,
        growth: Option<&crate::assets::progression::Growth>,
        kind: &str,
        mut amount: i16,
        mut next: impl FnMut() -> u64,
    ) -> i16 {
        let slot = match kind.to_ascii_lowercase().as_str() {
            "fire" => 0,
            "elec" => 1,
            "cold" => 2,
            "pois" => 3,
            "magic" => 4,
            _ => return amount,
        };
        let mut c = self.protected(i, now);
        c.stat_bonuses[6] = c.stat_bonuses[6].saturating_add(self.hireling_luck(npcs) as i16);
        let protection = if slot < 4 && self.has_profession(npcs, 37) {
            20
        } else {
            0
        };
        let resist = protection + c.resistance_with_gear(slot) + growth.map_or(0, |g| g.effect(&c, 6));
        for _ in 0..4 {
            if next() % (30 + resist.max(0) as u64) < 30 {
                break;
            }
            amount /= 2;
        }
        amount
    }
}

impl SaveParty {
    /// 0x40536F clears 13 party buffs. Personal buffs have a separate
    /// resistance check per character and a 12-record span at +0x1268.
    pub fn monster_dispel(
        &mut self,
        now: u64,
        growth: Option<&crate::assets::progression::Growth>,
        mut next: impl FnMut() -> u64,
    ) {
        let start = PartyBuff::Fire.offset();
        self.raw[start..start + 13 * 16].fill(0);
        for c in &mut self.characters {
            let effective = c.empowered(now);
            if effective.fails_magic_save(growth, next()) {
                let start = Personal::Bless.offset();
                c.raw[start..start + 12 * 16].fill(0);
            }
        }
    }
}

impl super::character::SaveCharacter {
    pub fn fails_magic_save(&self, growth: Option<&crate::assets::progression::Growth>, roll: u64) -> bool {
        let resist = i32::from(self.resistances[4])
            + i32::from(self.resistance_bonuses[4])
            + growth.map_or(0, |g| g.effect(self, 6));
        roll % (30 + resist.max(0) as u64) < 30
    }
}

fn remaining(row: &[u8], now: u64) -> Option<u64> {
    let minutes = expiry(row).div_ceil(TICKS_PER_MINUTE);
    minutes.checked_sub(now).filter(|&v| v > 0)
}
impl SaveParty {
    pub fn buff_minutes(&self, kind: PartyBuff, now: u64) -> Option<u64> {
        remaining(&self.raw[kind.offset()..], now)
    }
}
impl SaveCharacter {
    pub fn personal_minutes(&self, kind: Personal, now: u64) -> Option<u64> {
        remaining(&self.raw[kind.offset()..], now)
    }
}
