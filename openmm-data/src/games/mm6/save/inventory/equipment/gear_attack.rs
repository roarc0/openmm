//! Inventory targets at MM6.exe 0x480B46–0x480E17 and 0x481822–0x4818E1.
use super::*;
use crate::assets::progression::Growth;

#[derive(Clone, Copy, Debug)]
enum Kind {
    Item,
    Armor,
    Weapon,
    Steal,
}
#[derive(Clone, Copy, Debug)]
pub struct GearAttack {
    kind: Kind,
    chance: u16,
}

pub enum GearResult {
    Broken,
    Stolen(u16),
}
impl GearResult {
    pub fn feedback(&self) -> (u8, u32) {
        (40, 47)
    }
}
impl GearAttack {
    pub(crate) fn parse(text: &str, level: u8) -> Option<Self> {
        let (kind, multiplier) = Self::decode(text)?;
        Some(Self {
            kind,
            chance: u16::from(multiplier) * u16::from(level),
        })
    }
    fn decode(text: &str) -> Option<(Kind, u8)> {
        let lower = text.trim().to_ascii_lowercase();
        let (kind, n) = lower.rsplit_once('x').unwrap_or((&lower, "1"));
        let kind = match kind.trim() {
            "brkitem" => Kind::Item,
            "brkweapon" => Kind::Weapon,
            "brkarmor" => Kind::Armor,
            "steal" => Kind::Steal,
            _ => return None,
        };
        Some((kind, n.parse().ok()?))
    }
    pub(crate) fn native(text: &str) -> Option<(u8, u8)> {
        use crate::assets::actor_enums::MonsterSpecialAttack as Code;
        let (kind, multiplier) = Self::decode(text)?;
        let code = match kind {
            Kind::Item => Code::BreakAny,
            Kind::Armor => Code::BreakArmor,
            Kind::Weapon => Code::BreakWeapon,
            Kind::Steal => Code::Steal,
        };
        Some((code as u8, multiplier))
    }

    pub fn apply(
        self,
        c: &mut SaveCharacter,
        effective: &SaveCharacter,
        db: &ItemsTable,
        growth: &Growth,
        mut next: impl FnMut() -> u64,
    ) -> Option<GearResult> {
        if next() % 100 >= self.chance.into() {
            return None;
        }
        let luck = growth.effect(effective, 6);
        if matches!(self.kind, Kind::Steal) {
            let candidates: Vec<_> = (0..SaveCharacter::PACK_CELLS)
                .filter_map(|cell| c.pack_item(cell))
                .filter(|item| item.id <= 134)
                .collect();
            let item = *candidates.get(next() as usize % candidates.len().max(1))?;
            if next() % (30 + luck + growth.effect(effective, 5)).max(1) as u64 >= 30 {
                return None;
            }
            c.consume(item);
            return Some(GearResult::Stolen(item.id));
        }
        let mut candidates = Vec::new();
        match self.kind {
            Kind::Item => {
                for i in 0..ITEM_COUNT {
                    let start = ITEMS + i * ITEM_SIZE;
                    if c.raw[start + FLAGS] & 2 == 0
                        && let Some(id @ 1..=134) = number(&c.raw[start..])
                    {
                        candidates.push((start, id));
                    }
                }
            }
            Kind::Armor | Kind::Weapon => {
                for slot in [Slot::OffHand, Slot::MainHand, Slot::Bow, Slot::Armor] {
                    let Some(info) = c.intact(slot, db) else {
                        continue;
                    };
                    let allowed = match self.kind {
                        Kind::Armor => matches!(info.gear_slot(), Some(Slot::Armor | Slot::OffHand)),
                        _ => {
                            matches!(info.gear_slot(), Some(Slot::Bow | Slot::MainHand))
                                && !info.equip_stat.eq_ignore_ascii_case("weaponw")
                        }
                    };
                    if allowed {
                        candidates.push((ITEMS + c.link(slot)? * ITEM_SIZE, info.id));
                    }
                }
            }
            Kind::Steal => unreachable!(),
        }
        let &(start, id) = candidates.get(next() as usize % candidates.len().max(1))?;
        let info = db.get(id)?;
        let defense = 3 * (i32::from(info.mod2 as u8) + i32::from(info.material));
        if next() % (30 + luck + defense).max(1) as u64 >= 30 {
            return None;
        }
        c.raw[start + FLAGS] |= 2;
        Some(GearResult::Broken)
    }
}

#[test]
#[ignore = "uses the installed MM6 items and growth tables"]
fn broken_and_stolen_items_preserve_other_links() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let data = assets.data();
    let db = data.items_table.as_ref().unwrap();
    let growth = data.growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.skills.fill(1);
    for id in [66u16, 543, 1] {
        let mut record = [0; ITEM_SIZE];
        record[..2].copy_from_slice(&id.to_le_bytes());
        c.insert_item(&record, (1, 1)).unwrap();
    }
    c.equip(c.pack_item(0).unwrap(), db, None).unwrap();
    let attack = |c: &mut SaveCharacter, text| {
        GearAttack::parse(text, 100)
            .unwrap()
            .apply(c, &c.clone(), db, growth, || 0)
    };
    assert!(matches!(attack(&mut c, "BrkArmor x2"), Some(GearResult::Broken)));
    assert!(c.intact(Slot::Armor, db).is_none());
    assert_eq!(c.equipped(Slot::Armor), Some(66));
    assert!(matches!(attack(&mut c, "Stealx2"), Some(GearResult::Stolen(1))));
    let copy = SaveCharacter::parse(&c.to_bytes());
    assert_eq!(copy.pack_item(1).unwrap().id, 543);
    assert!(copy.pack_item(2).is_none());
    assert!(copy.intact(Slot::Armor, db).is_none());
}
