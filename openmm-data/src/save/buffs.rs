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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum PartyBuff {
    WaterWalk = 6,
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
        let row = &mut self.raw[kind.offset()..][..16];
        let ticks = expires.saturating_mul(TICKS_PER_MINUTE).min(i64::MAX as u64);
        if ticks < i64::from_le_bytes(row[..8].try_into().unwrap()).max(0) as u64 {
            return;
        }
        row.fill(0);
        row[..8].copy_from_slice(&ticks.to_le_bytes());
        row[10..12].copy_from_slice(&mastery.to_le_bytes());
        match kind {
            // 0x423021 sets power 2,3,4. 0x433083 multiplies it by the normal light radius.
            PartyBuff::Torch => row[8..10].copy_from_slice(&(mastery.saturating_add(1)).to_le_bytes()),
            PartyBuff::Eye => {}
            PartyBuff::WaterWalk => row[14] = if caster < 4 { caster as u8 + 1 } else { 0 },
        }
    }
}
