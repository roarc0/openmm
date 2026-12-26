//! Primary physical attacks and kill experience from MONSTERS.TXT.
use super::MonsterStats;

#[test]
#[ignore = "uses the installed monster, speech and armor tables"]
fn goblin_rolls_and_neutral_profiles() {
    let a = crate::assets::test_lod().unwrap();
    let db = &a.data().monsters;
    let goblin = db.get("Goblin", 1).unwrap().combat();
    assert_eq!(goblin.experience, 56);
    assert_eq!(goblin.damage(0, || 4), None);
    assert_eq!(goblin.damage(0, || 5), Some(6));
    assert_eq!(goblin.damage(6, || 5), None);
    assert_eq!(goblin.damage(0, || 17), Some(9));
    assert_eq!(goblin.damage(0, || 18), None);
    let chief = db.get("Goblin", 3).unwrap().combat();
    assert_eq!(chief.damage(0, || 17), Some(13));
    assert_eq!(db.get("Archer", 1).unwrap().combat().damage(0, || 17), None);
    assert!(!db.get("PeasantF1", 1).unwrap().combat().hostile);
    assert_eq!(a.data().interface.reaction(DAMAGED, 0), (Some(34), Some(34)));
    assert_eq!(a.data().interface.reaction(DAMAGED, 5), (Some(35), Some(36)));
}

#[test]
fn kill_experience_skips_unconscious_members_and_applies_learning_after_division() {
    let flags = [0, 1 << 2, 1 << 12, 1 << 13];
    assert_eq!(kill_shares(301, flags, [0, 1, 0x84, 0], 0), [100, 110, 121, 0]);
    assert_eq!(
        kill_shares(99, [1 << 14, 1 << 15, 1 << 16, 0], [0; 4], 0),
        [0, 0, 0, 99]
    );
    assert_eq!(kill_shares(99, [1 << 13; 4], [0; 4], 0), [0; 4]);
    assert_eq!(kill_shares(301, flags, [0, 1, 0x84, 0], 25), [125, 135, 146, 0]);
    assert_eq!(rewarded_experience(3_999_999_999, 10), 4_000_000_000);
}

/// 0x47fff3 sends character animation 24 to the wounded party member.
pub const DAMAGED: u8 = 24;

/// Resolved once per actor. No localized names or sprite roots are used as keys.
#[derive(Clone, Copy, Debug, Default)]
pub struct Combat {
    pub(super) armor: i16,
    pub(super) resistances: [u8; 6],
    pub experience: i32,
    pub hostile: bool,
    level: u8,
    melee: Option<Dice>,
    pub undead: bool,
    primary: Option<Missile>,
    secondary: Option<Missile>,
    chance: u8,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Dice {
    count: u8,
    sides: std::num::NonZeroU8,
    bonus: u8,
}
impl Dice {
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let (n, d) = text.trim().split_once(['d', 'D'])?;
        let (d, bonus) = d.split_once('+').unwrap_or((d, "0"));
        Some(Self {
            count: n.parse().ok()?,
            sides: d.parse().ok()?,
            bonus: bonus.parse().ok()?,
        })
    }
    pub(crate) fn roll(self, extra: bool, next: &mut impl FnMut() -> u64) -> i32 {
        let n = self.count.saturating_add(u8::from(extra));
        i32::from(self.bonus)
            + (0..n)
                .map(|_| 1 + (next() % u64::from(self.sides.get())) as i32)
                .sum::<i32>()
    }
}

impl MonsterStats {
    pub fn combat(&self) -> Combat {
        let hostile = self.hostile_type != 0;
        let melee = if hostile && self.atk1_missile == "0" && self.atk1_type.eq_ignore_ascii_case("phys") {
            Dice::parse(&self.atk1_damage)
        } else {
            None
        };
        Combat {
            armor: self.armor_class,
            resistances: self.resistances(),
            experience: self.experience.max(0),
            hostile,
            level: self.level,
            melee,
            // MM6.exe 0x45cf5c, monster families susceptible to Destroy Undead.
            undead: matches!(self.id.saturating_sub(1) / 3, 24 | 31 | 51),
            primary: Missile::new(self, &self.atk1_missile, &self.atk1_damage),
            secondary: Missile::new(self, &self.atk2_missile, &self.atk2_damage),
            chance: self.atk1_chance,
        }
    }
}

impl Combat {
    pub fn armor(self) -> u16 {
        self.armor.max(0) as u16
    }
    pub fn missile(self, roll: u64) -> Option<Missile> {
        if !self.hostile {
            return None;
        }
        if roll % 100 < u64::from(self.chance) {
            self.secondary.or(self.primary)
        } else {
            self.primary
        }
    }

    /// 0x421d50 compares a one-based roll to AC + 5. On hit 0x446c20
    /// rolls the primary attack dice and adds the flat modifier.
    pub fn damage(self, armor: u16, mut next: impl FnMut() -> u64) -> Option<i16> {
        let dice = self.melee?;
        let ac = u64::from(armor);
        let range = ac + 2 * u64::from(self.level) + 10;
        if next() % range < ac + 5 {
            return None;
        }
        let amount = dice.roll(false, &mut next).min(i32::from(i16::MAX)) as i16;
        (amount > 0).then_some(amount)
    }
}

/// 0x421520 only excludes conditions 13 through 16. Sleep and paralysis
/// prevent actions but do not prevent gaining experience.
pub fn kill_shares(total: i32, conditions: [u32; 4], learning: [u8; 4], hireling_bonus: u8) -> [i64; 4] {
    let eligible = conditions.map(|mask| mask & (0xf << 13) == 0);
    let count = eligible.iter().filter(|&&v| v).count() as i64;
    let share = i64::from(total.max(0)) / count.max(1);
    std::array::from_fn(|i| {
        if !eligible[i] {
            return 0;
        }
        let skill = learning[i];
        let bonus = if skill == 0 {
            0
        } else {
            9 + i64::from(skill & 63) * i64::from(1 + (skill >> 6))
        };
        share + share * (bonus + i64::from(hireling_bonus)) / 100
    })
}
pub fn rewarded_experience(current: i64, gain: i64) -> i64 {
    if gain > 0 {
        current.saturating_add(gain).min(4_000_000_000)
    } else {
        current
    }
}

#[test]
fn attack_cues_use_melee_hit_and_kill_thresholds() {
    assert_eq!(attack_cue(false, 0, false, 10, 0), Some(52));
    assert_eq!(attack_cue(false, 2, false, 10, 0), Some(51));
    assert_eq!(attack_cue(false, 2, true, 99, 19), Some(1));
    assert_eq!(attack_cue(false, 2, true, 100, 19), Some(2));
    assert_eq!(attack_cue(false, 2, true, 100, 20), Some(51));
    assert_eq!(attack_cue(true, 2, true, 100, 20), None);
    assert_eq!(attack_cue(true, 0, false, 100, 0), None);
}

/// MM6.exe 0x4312b8, 0x43131d, 0x431428 and 0x431a9c.
pub fn attack_cue(ranged: bool, damage: i16, killed: bool, max_hp: i16, roll: u64) -> Option<u8> {
    if killed && roll % 100 < 20 {
        Some(if max_hp >= 100 { 2 } else { 1 })
    } else if ranged {
        None
    } else if damage > 0 {
        Some(51)
    } else {
        Some(52)
    }
}

pub fn attack_range(ranged: bool, distance: u32) -> u8 {
    if !ranged {
        0
    } else if distance < 1024 {
        1
    } else if distance < 2560 {
        2
    } else {
        3
    }
}

#[test]
#[ignore = "uses the installed monster list"]
fn missiles_and_destroy_undead_families() {
    let a = crate::assets::test_lod().unwrap();
    let monsters = &a.data().monsters;
    let archer = monsters.get("Archer", 2).unwrap().combat();
    assert_eq!(archer.missile(20).unwrap().id, 500);
    assert_eq!(archer.missile(19).unwrap().id, 510);
    assert!(monsters.get("Goblin", 1).unwrap().combat().missile(0).is_none());
    assert!(!archer.undead);
    for family in ["Ghost", "Lich", "Skeleton"] {
        assert!(monsters.get(family, 3).unwrap().combat().undead);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Missile {
    pub id: i16,
    level: u8,
    dice: Dice,
}
impl Missile {
    /// 0x404f60 maps the missile category to an object, including Robot energy bolts.
    fn new(stats: &MonsterStats, name: &str, dice: &str) -> Option<Self> {
        let id = match name.to_ascii_lowercase().as_str() {
            "arrow" => 500,
            "firear" => 510,
            "fire" => 520,
            "elec" => 530,
            "cold" => 540,
            "pois" => 550,
            "ener" if (148..=150).contains(&stats.id) => 590,
            "ener" => 560,
            "magic" => 570,
            "rock" => 580,
            _ => return None,
        };
        Some(Self {
            id,
            level: stats.level,
            dice: Dice::parse(dice)?,
        })
    }

    pub fn damage(
        self,
        c: &crate::save::character::SaveCharacter,
        armor: u16,
        growth: &crate::assets::progression::Growth,
        now: u64,
        mut next: impl FnMut() -> u64,
    ) -> Option<i16> {
        let index = match self.id {
            500 | 580 => {
                let ac = u64::from(armor);
                if next() % (ac + 2 * u64::from(self.level) + 10) < ac + 5 {
                    return None;
                }
                None
            }
            510 | 520 => Some(0),
            530 => Some(1),
            540 => Some(2),
            550 => Some(3),
            570 => Some(4),
            _ => None,
        };
        let mut amount = self.dice.roll(false, &mut next);
        // 0x47f9ba: up to four successive halvings against elemental resistance.
        if let Some(i) = index {
            let resist = i32::from(c.resistances[i]) + i32::from(c.resistance_bonuses[i]) + growth.effect(c, 6);
            for _ in 0..4 {
                if next() % (30 + resist.max(0) as u64) < 30 {
                    break;
                }
                amount /= 2;
            }
        }
        if c.personal(crate::save::buffs::Personal::Shield, now).is_some() {
            amount /= 2;
        }
        (amount > 0).then_some(amount.min(i32::from(i16::MAX)) as i16)
    }
}

impl Combat {
    /// 421e90 status spells use one save including the monster's level.
    pub fn accepts_magic(self, roll: u64) -> bool {
        let defense = self.resistances[super::resist::Damage::Magic as usize];
        defense < 200 && roll % (30 + u64::from(self.level) + u64::from(defense)) < 30
    }
}
