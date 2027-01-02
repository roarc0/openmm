//! Actions that spend or mix the held item. Validate everything before changing a record.
use super::{
    equipment::{InspectedItem, Location},
    *,
};
use crate::{
    Assets,
    save::{buffs::Personal, npc::SavedNpc},
    skills::Skill,
};

#[cfg(test)]
mod tests {
    use super::*;
    fn pair(a: u16, b: u16) -> SaveCharacter {
        let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
        for id in [a, b] {
            let mut r = [0; ITEM_SIZE];
            r[..2].copy_from_slice(&id.to_le_bytes());
            c.insert_item(&r, (1, 1)).unwrap();
        }
        c
    }
    #[test]
    fn potion_delay_only_follows_success() {
        let mut c = pair(164, 163);
        c.recovery_delay = 0;
        assert!(!c.drink_at_tick(163, &mut 0, 10, 10, 1));
        assert_eq!(c.recovery_delay, 0);
        assert!(c.drink_at_tick(164, &mut 0, 10, 10, 1));
        assert_eq!(c.recovery_delay, 213);
        c.recovery_delay = 0;
        assert!(c.drink(164, &mut 0, 10, 10, 1, true));
        assert_eq!(c.recovery_delay, 100);
    }
    #[test]
    fn deck_is_single_use_and_hazards_follow_the_gift() {
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        p.characters[0] = pair(447, 447);
        let mut mask = 0;
        p.pick_up(0, Location::Pack(0)).unwrap();
        assert!(p.draw_fate(1, 0, 1, &mut mask));
        assert_eq!((p.characters[1].base_stats[0], mask), (1, 0));
        assert!(!p.draw_fate(1, 0, 1, &mut mask));
        p.pick_up(0, Location::Pack(1)).unwrap();
        assert!(p.draw_fate(1, (8 * 28 + 12) * 1440, 2, &mut mask));
        assert_eq!((p.characters[1].resistances[2], mask), (2, 1 << 14));
        assert_eq!(p.characters[1].condition_mask(), mask);
        assert_eq!(instrument_sound(447), None);
        assert_eq!(instrument_sound(461), Some(218));
    }
    #[test]
    fn inspect_repairs_even_when_identification_fails() {
        let db = crate::assets::items::ItemsTable::parse("\n\n2\ticon\tTest\t1\tWeapon\tSword\t0\t0\t0\t6").unwrap();
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        p.characters[0] = pair(2, 2);
        p.characters[0].raw[ITEMS + FLAGS] = 0x82;
        let inspect = |p: &mut SaveParty| p.examine(0, Location::Pack(0), &db, &[]).unwrap();
        p.characters[0].skills[Skill::RepairItem as usize] = 5;
        assert_eq!(inspect(&mut p).bytes[FLAGS], 0x82);
        p.characters[0].skills[Skill::RepairItem as usize] = 64 + 3;
        assert_eq!(inspect(&mut p).bytes[FLAGS], 0x81);
        assert!(!p.examine(0, Location::Pack(1), &db, &[]).unwrap().identified());
        p.characters[0].skills[Skill::IdentifyItem as usize] = 128 + 2;
        assert!(p.examine(0, Location::Pack(1), &db, &[]).unwrap().identified());
    }

    #[test]
    fn inspect_skill_thresholds() {
        for (rank, score) in [(0, 0), (3, 3), (67, 6), (131, 9)] {
            assert_eq!(strength(rank), score);
        }
    }
    #[test]
    #[ignore = "installed MM6 useitems and item tables"]
    fn inspect_identifies_then_repairs_the_same_record() {
        let Some(a) = crate::test_lod() else { return };
        let db = crate::assets::items::ItemsTable::load(&a).unwrap();
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        p.characters[0] = pair(2, 2);
        p.characters[0].raw[ITEMS + FLAGS] = 2;
        let loc = Location::Pack(0);
        let inspect = |p: &mut SaveParty| p.examine(0, loc, &db, &[]).unwrap();
        assert!(!inspect(&mut p).identified());
        p.characters[0].skills[Skill::IdentifyItem as usize] = 3;
        let item = inspect(&mut p);
        assert!(item.identified() && item.broken());
        p.characters[0].skills[Skill::RepairItem as usize] = 129;
        assert!(!inspect(&mut p).broken());
        let c = SaveCharacter::parse(&p.characters[0].to_bytes());
        assert_eq!(c.inspect_item(loc).unwrap().bytes[FLAGS], 1);
        assert!(!c.pack_item(1).unwrap().identified());
    }
    #[test]
    #[ignore = "installed MM6 useitems and item tables"]
    fn inspect_original_recipes_and_bottles() {
        let Some(a) = crate::test_lod() else { return };
        let holding = |held, target| {
            let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            p.characters[0] = pair(held, target);
            p.pick_up(0, Location::Pack(0)).unwrap();
            let target = p.characters[0].pack_item(1).unwrap();
            (p, target)
        };
        for (held, target, id) in [(162, 163, 164), (164, 165, 169), (164, 166, 167)] {
            let (mut p, target) = holding(held, target);
            let bottle = held > BOTTLE;
            assert_eq!(p.mix(0, target, &a), Some(Mix::Made { id, bottle }));
            assert_eq!(p.cursor_item(), None);
            assert_eq!(p.characters[0].pack_item(1).unwrap().id, id);
            assert_eq!(p.characters[0].pack_item(0).map(|p| p.id), bottle.then_some(BOTTLE));
            assert_eq!(p.mix(0, target, &a), None);
        }
        for (held, target, tier) in [(164, 168, 1), (164, 170, 2), (164, 178, 3), (170, 178, 4)] {
            let (mut p, target) = holding(held, target);
            assert_eq!(p.mix(0, target, &a), Some(Mix::Explosion(tier)));
            assert_eq!(p.item_ids().count(), 0);
        }
        let (mut p, target) = holding(2, 164);
        assert_eq!(p.mix(0, target, &a), None);
        assert_eq!(p.cursor_item(), Some(2));
    }
    #[test]
    fn inspect_explosion_respects_fire_resistance_and_breaks_gear() {
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        p.characters[0] = pair(2, 3);
        p.characters[0].hp = 100;
        p.characters[0].resistances[0] = 50;
        let mut mask = 0;
        p.blast(&[], 0, 2, &mut mask, 10, None, || 30);
        let c = &p.characters[0];
        assert_eq!(c.hp, 97);
        assert!(c.pack_item(0).unwrap().broken());
        assert!(!c.pack_item(1).unwrap().broken());
        p.characters[0].sp = 40;
        p.blast(&[], 0, 4, &mut mask, 10, None, || panic!("eradication needs no rolls"));
        assert_eq!((p.characters[0].hp, p.characters[0].sp), (0, 0));
        assert_ne!(mask & (1 << 16), 0);
        assert!(p.characters[0].pack_item(1).unwrap().broken());
    }
    #[test]
    fn potion_blast_checks_party_fire_protection_at_mix_time() {
        use crate::save::buffs::PartyBuff;
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        p.characters[0].hp = 30;
        p.grant_protection(PartyBuff::Fire, 76, 3, 10);
        // 10 + 30 % 11 = 18. Four successful resistance rolls leave one point.
        assert_eq!(p.blast(&[], 0, 1, &mut 0, 9, None, || 30), BlastOutcome::Fire(1));
        assert_eq!(p.blast(&[], 0, 1, &mut 0, 10, None, || 30), BlastOutcome::Fire(18));
        assert_eq!(p.characters[0].hp, 11);
    }

    #[test]
    fn potion_blast_rolls_with_replacement_and_only_hurts_the_mixer() {
        for (tier, roll, damage) in [
            (1, 0, 10),
            (1, 10, 20),
            (2, 0, 30),
            (2, 70, 100),
            (3, 0, 50),
            (3, 200, 250),
        ] {
            let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            p.characters[0].hp = 25;
            p.characters[1] = pair(1, 134);
            p.characters[1].hp = 300;
            p.blast(&[], 1, tier, &mut 0, 10, None, || roll);
            assert_eq!(p.characters[0].hp, 25);
            let c = &p.characters[1];
            assert_eq!(c.hp, 300 - damage);
            assert_eq!(c.pack_item(0).unwrap().broken(), tier > 1);
            assert!(!c.pack_item(1).unwrap().broken());
        }
    }

    #[test]
    fn inspect_rest_removes_temporary_bonuses_only() {
        let mut p = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
        let c = &mut p.characters[0];
        c.base_stats = [10; 7];
        for id in [166, 167, 168, 178, 181] {
            assert!(c.drink_at_tick(id, &mut 0, 10, 10, 0));
        }
        assert_eq!(c.level_bonus(), 20);
        p.end_rest_buffs();
        let c = &p.characters[0];
        assert_eq!(
            (c.stat_bonuses, c.resistance_bonuses, c.level_bonus()),
            ([0; 7], [0; 5], 0)
        );
        assert_eq!(c.base_stats[0], 25);
        assert_eq!(c.raw[0x36], 1);
    }
    #[test]
    fn illness_from_a_bottle_keeps_the_first_tick_until_cured() {
        let mut c = pair(160, 169);
        let mut mask = 0;
        let start = 12345;
        assert!(c.drink_at_tick(160, &mut mask, 20, 10, start));
        assert!(c.drink_at_tick(160, &mut mask, 20, 10, start + 80));
        c.cure_at_tick(&mut mask, 1 << 6, start + 3 * 256, 3);
        assert_eq!(mask, 1 << 6);
        c.cure_at_tick(&mut mask, 1 << 6, start + 3 * 256 - 1, 3);
        assert_eq!(mask, 0);
    }

    #[test]
    fn inspect_black_potion_persists_and_cannot_stack() {
        let mut c = pair(181, 181);
        c.base_stats = [12; 7];
        let mut mask = 0;
        assert!(c.drink_at_tick(181, &mut mask, 100, 100, 10));
        let mut c = SaveCharacter::parse(&c.to_bytes());
        assert!(!c.drink_at_tick(181, &mut mask, 100, 100, 10));
        assert_eq!(c.base_stats, [27, 7, 12, 12, 12, 12, 12]);
        assert!(c.drink_at_tick(175, &mut mask, 100, 100, 10 * 256));
        assert_eq!(c.personal_minutes(Personal::Haste, 20), Some(350));
        assert_eq!(c.personal_minutes(Personal::Haste, 370), None);
    }
}

fn strength(skill: u8) -> u16 {
    u16::from(skill & 63) * u16::from(1 + (skill >> 6).min(2))
}

impl SaveParty {
    pub fn inspect_stock(&self, house: u32, stock: Stock, slot: usize) -> Option<InspectedItem> {
        let at = stock.offset(house, slot)?;
        let bytes = self.raw.get(at..at + ITEM_SIZE)?;
        Some(InspectedItem {
            id: number(bytes)?,
            bytes: bytes.try_into().ok()?,
        })
    }

    /// MM6 0x41c556 checks identification before repair. The NPC professions
    /// override the skill threshold for their respective equipment groups.
    pub fn examine(
        &mut self,
        member: usize,
        loc: Location,
        items: &crate::assets::items::ItemsTable,
        npcs: &[SavedNpc],
    ) -> Option<InspectedItem> {
        let c = self.characters.get(member)?;
        let item = c.inspect_item(loc)?;
        let after = self.appraise(member, item, items, npcs)?;
        let flags = after.bytes[FLAGS];
        if flags != item.bytes[FLAGS] {
            let record = match loc {
                Location::Pack(i) => c.pack_item(i)?.record,
                Location::Worn(slot) => c.link(slot)?,
            };
            self.characters[member].raw[ITEMS + record * ITEM_SIZE + FLAGS] = flags;
        }
        Some(after)
    }

    pub(super) fn appraise(
        &self,
        member: usize,
        mut item: InspectedItem,
        items: &crate::assets::items::ItemsTable,
        npcs: &[SavedNpc],
    ) -> Option<InspectedItem> {
        let c = self.characters.get(member)?;
        let info = items.get(item.id)?;
        let threshold = u16::from(info.id_rep_st);
        let can_id = || strength(c.skills[Skill::IdentifyItem as usize]) >= threshold || self.has_profession(npcs, 4);
        let can_repair = || {
            let kind = info.equip_stat.to_ascii_lowercase();
            let weapon = matches!(kind.as_str(), "weapon" | "weapon2" | "weapon1or2" | "missile");
            let armor = matches!(
                kind.as_str(),
                "armor" | "shield" | "helm" | "belt" | "cloak" | "gauntlets" | "boots"
            );
            strength(c.skills[Skill::RepairItem as usize]) >= threshold
                || self.has_profession(
                    npcs,
                    if weapon {
                        1
                    } else if armor {
                        2
                    } else {
                        3
                    },
                )
                || (kind == "boots" && self.has_profession(npcs, 3))
        };
        let mut flags = item.bytes[FLAGS];
        if !item.identified() && can_id() {
            flags |= 1;
        }
        // 0x41c664 checks damage independently. 0x41c71c makes repaired
        // gear known. Preserve unrelated flags instead of replacing the word.
        if item.broken() && can_repair() {
            flags = (flags | 1) & !2;
        }
        item.bytes[FLAGS] = flags;
        Some(item)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    Made { id: u16, bottle: bool },
    Explosion(u8),
}

pub const MAGIC_HORSESHOE: u16 = 463;

impl SaveParty {
    /// 459B58 adds two unspent points to the recipient and clears the held item.
    pub fn use_horseshoe(&mut self, recipient: usize, points: i32) -> Option<i32> {
        let held = self.inspect_cursor()?;
        if held.id != MAGIC_HORSESHOE || held.broken() || recipient >= self.characters.len() {
            return None;
        }
        let next = points.checked_add(2)?;
        self.consume_held(held);
        self.characters[recipient].skill_points = next;
        Some(next)
    }

    /// Pour the held item into one in the member's pack (0x410A40). Two
    /// potions leave a bottle in the pack if there is room.
    /// USEITEMS.TXT stores the held item in rows and the destination in columns.
    pub fn mix(&mut self, member: usize, target: PackItem, assets: &Assets) -> Option<Mix> {
        let held = self.inspect_cursor()?;
        let c = self.characters.get_mut(member)?;
        if c.pack_item(target.cell)? != target || !mixable(held.id, target.id) {
            return None;
        }
        let raw = assets.get_decompressed("icons/useitems.txt").ok()?;
        let mut rows = raw.split(|&b| b == b'\n').map(|r| r.split(|&b| b == b'\t'));
        let number = |b: &[u8]| std::str::from_utf8(b).ok()?.trim().parse::<u16>().ok();
        let mut row = rows.find(|row| row.clone().next().and_then(number) == Some(held.id))?;
        let value = row.nth(6 + usize::from(target.id - 160))?.trim_ascii();
        let outcome = if let [b'E', tier @ b'1'..=b'4'] = value {
            c.consume(target);
            Mix::Explosion(tier - b'0')
        } else {
            let id = number(value).filter(|n| (164..=188).contains(n))?;
            let bottle = held.id > BOTTLE && target.id > BOTTLE && c.receive_item(assets, BOTTLE);
            c.replace(target, id);
            Mix::Made { id, bottle }
        };
        self.consume_held(held);
        Some(outcome)
    }
}

pub const BOTTLE: u16 = 163;
pub fn mixable(held: u16, target: u16) -> bool {
    (160..=188).contains(&held) && held != BOTTLE && (160..=188).contains(&target)
}

impl SaveCharacter {
    fn replace(&mut self, item: PackItem, id: u16) {
        let start = ITEMS + item.record * ITEM_SIZE;
        let record = &mut self.raw[start..start + ITEM_SIZE];
        record.fill(0);
        record[..2].copy_from_slice(&id.to_le_bytes());
        record[FLAGS] = 1;
    }
}

// MM6 0x410C9D, 0x410F57 and 0x410F6E. The impact is cosmetic.
pub const BLAST_DISTANCE: f32 = 64.;
pub const BLAST_OBJECT: i16 = 1051;
pub const BLAST_REACTION: u8 = 17;
pub const MIX_REACTION: u8 = 16;

#[derive(Debug, PartialEq, Eq)]
pub enum BlastOutcome {
    Fire(i16),
    Eradicated,
}

impl SaveParty {
    pub fn blast(
        &mut self,
        npcs: &[SavedNpc],
        member: usize,
        tier: u8,
        mask: &mut u32,
        now: u64,
        growth: Option<&crate::assets::progression::Growth>,
        mut next: impl FnMut() -> u64,
    ) -> BlastOutcome {
        let (damage, count) = match tier {
            1 => (10 + (next() % 11) as i16, 0),
            2 => (30 + (next() % 71) as i16, 1),
            3 => (50 + (next() % 201) as i16, 5),
            4 => (0, ITEM_COUNT),
            _ => return BlastOutcome::Fire(0),
        };
        let damage = if damage > 0 {
            self.resist_spell(npcs, member, now, growth, "Fire", damage, &mut next)
        } else {
            0
        };
        let c = &mut self.characters[member];
        if tier == 4 {
            c.hp = 0;
            c.sp = 0;
            *mask |= 1 << 16;
            c.sync_conditions(*mask, now);
        } else {
            c.wound(damage, mask, now);
        }
        if count == 0 {
            return BlastOutcome::Fire(damage);
        }
        // 0x410970 samples the same list on every roll, including broken gear.
        let records: Vec<_> = (0..ITEM_COUNT)
            .map(|i| ITEMS + i * ITEM_SIZE)
            .filter(|&at| matches!(number(&c.raw[at..]), Some(1..=134)))
            .collect();
        if tier == 4 {
            for at in records {
                c.raw[at + FLAGS] |= 2;
            }
            return BlastOutcome::Eradicated;
        }
        if !records.is_empty() {
            for _ in 0..count {
                let at = records[(next() % records.len() as u64) as usize];
                c.raw[at + FLAGS] |= 2;
            }
        }
        BlastOutcome::Fire(damage)
    }
}

impl SaveCharacter {
    /// MM6 0x459040. The caller owns the source record, which may be on another member.
    pub fn drink_at_tick(&mut self, id: u16, mask: &mut u32, max_hp: i16, max_sp: i16, ticks: u64) -> bool {
        self.drink(id, mask, max_hp, max_sp, ticks, false)
    }

    pub fn drink(&mut self, id: u16, mask: &mut u32, max_hp: i16, max_sp: i16, ticks: u64, turn_based: bool) -> bool {
        if !Self::can_receive_healing(*mask) {
            return false;
        }
        let restore = |v: &mut i32, max: i16| {
            if *v < i32::from(max) {
                *v = v.saturating_add(if id < 164 { 2 } else { 10 }).min(max.into());
            }
        };
        match id {
            160 => *mask |= 1 << 6,
            161 | 165 => restore(&mut self.sp, max_sp),
            162 | 164 => restore(&mut self.hp, max_hp),
            166 | 172 => self.stat_bonuses.fill(if id == 166 { 10 } else { 20 }),
            167 | 170 => self.raw[0x30..0x32].copy_from_slice(&(if id == 167 { 10i16 } else { 20 }).to_le_bytes()),
            168 | 173 => self.resistance_bonuses.fill(if id == 168 { 10 } else { 20 }),
            169 => *mask &= !((1 << 6) | (1 << 8) | (1 << 10)),
            171 => *mask &= !0x3fff,
            174..=177 => {
                let kind =
                    [Personal::Heroism, Personal::Haste, Personal::StoneSkin, Personal::Bless][usize::from(id - 174)];
                self.grant_personal(kind, 5, 3, ticks / crate::utils::time::TICKS_PER_MINUTE + 360);
            }
            178..=180 => {
                match id {
                    178 => self.raw[0x34..0x36].copy_from_slice(&20i16.to_le_bytes()),
                    179 if self.hp <= i32::from(max_hp) => self.hp += 100,
                    180 if self.sp <= i32::from(max_sp) => self.sp += 100,
                    _ => return false,
                }
                let age = i16::from_le_bytes([self.raw[0x36], self.raw[0x37]]).saturating_add(1);
                self.raw[0x36..0x38].copy_from_slice(&age.to_le_bytes());
            }
            181..=187 => {
                let i = usize::from(id - 181);
                let at = 0x128 + i * 4;
                if self.raw[at..at + 4] != [0; 4] {
                    return false;
                }
                self.raw[at] = 1;
                let stat = [0, 1, 2, 3, 5, 4, 6][i];
                let penalty = [1, 0, 4, 7, 6, 2, 5][i];
                for (j, v) in self.base_stats.iter_mut().enumerate() {
                    if j == stat {
                        *v = v.saturating_add(15);
                    } else if penalty == 7 || j == penalty {
                        *v = v.saturating_sub(if penalty == 7 { 1 } else { 5 }).max(1);
                    }
                }
            }
            188 => {
                self.raw[0x36..0x38].fill(0);
                for v in &mut self.base_stats {
                    *v = v.saturating_sub(1).max(1);
                }
            }
            _ => return false,
        }
        if self.hp > 0 {
            self.wake_from_unconsciousness(mask);
        }
        // MM6.exe 0x459a40 charges the recipient even when somebody else holds the bottle.
        self.recovery_delay = self.recovery_delay.max(if turn_based { 100 } else { 213 });
        self.sync_conditions_at_tick(*mask, ticks);
        true
    }
}

// MM6.exe 0x459b3a. These portrait actions leave the instrument in the hand.
pub fn instrument_sound(id: u16) -> Option<u32> {
    Some(match id {
        461 => 218,
        479 => 217,
        462 => 215,
        475 => 219,
        478 => 216,
        _ => return None,
    })
}

impl SaveParty {
    pub fn draw_fate(&mut self, to: usize, minutes: u64, ticks: u64, conditions: &mut u32) -> bool {
        let Some(held) = self.inspect_cursor() else {
            return false;
        };
        if held.id != 447 || held.broken() || to >= self.characters.len() {
            return false;
        }
        self.consume_held(held);
        let (_, month, day) = crate::utils::time::date(minutes);
        let c = &mut self.characters[to];
        // Calendar order differs from both native stat arrays.
        let stat = match month {
            5 => &mut c.base_stats[5],
            6 => &mut c.base_stats[4],
            1..=7 => &mut c.base_stats[month as usize - 1],
            9 => &mut c.resistances[2],
            10 => &mut c.resistances[1],
            _ => &mut c.resistances[month as usize - 8],
        };
        *stat = stat.saturating_add(((day - 1) / 7 + 1) as i16);
        *conditions |= match day {
            5 | 26 => 1 << 15,
            7 | 21 => 1 << 16,
            13 | 27 => 1 << 14,
            _ => 0,
        };
        c.sync_conditions_at_tick(*conditions, ticks);
        true
    }
}
