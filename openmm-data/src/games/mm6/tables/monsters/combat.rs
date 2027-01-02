//! Monster attacks and kill experience from MONSTERS.TXT.
use super::MonsterStats;
mod native;

#[test]
#[ignore = "uses the installed monster, speech and armor tables"]
fn goblin_rolls_and_neutral_profiles() {
    let Some(a) = crate::assets::test_lod() else { return };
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
    pub effects: HitEffects,
    pub spell: Option<super::casting::MonsterSpell>,
    pub treasure: super::loot::Treasure,
    pub(super) armor: i32,
    pub(super) resistances: [u8; 6],
    pub experience: i32,
    pub hostile: bool,
    pub faction: Option<super::behavior::Faction>,
    level: u8,
    pub undead: bool,
    pub(super) primary: Option<Attack>,
    pub recovery: u16,
    pub monster_id: u16,
    /// Primary, secondary, dying and hit reaction durations at 128 Hz.
    pub animation_ticks: [u16; 4],
    pub patrol: f32,
    pub preference: super::behavior::Preference,
    pub(super) secondary: Option<Attack>,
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
    pub(crate) fn bounds(self, extra: bool) -> (i32, i32) {
        let n = i32::from(self.count.saturating_add(u8::from(extra)));
        let bonus = i32::from(self.bonus);
        (n + bonus, n * i32::from(self.sides.get()) + bonus)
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
        let primary = Dice::parse(&self.atk1_damage);
        let secondary = Dice::parse(&self.atk2_damage).map(|mut dice| {
            // 0x446C6B selects the second count and sides. The common
            // return at 0x446CA5 always adds the first attack's bonus.
            dice.bonus = primary.map_or(0, |first| first.bonus);
            dice
        });
        Combat {
            treasure: super::loot::Treasure::parse(self),
            effects: HitEffects {
                bonus: super::bonus::Bonus::parse(&self.bonus_type, self.level),
                gear_attack: crate::save::inventory::equipment::gear_attack::GearAttack::parse(
                    &self.bonus_type,
                    self.level,
                ),
            },
            spell: super::casting::MonsterSpell::parse(&self.spell, self.atk2_chance),
            recovery: self.recovery,
            monster_id: self.id,
            animation_ticks: self.animation_ticks,
            patrol: super::behavior::patrol(&self.move_type),
            preference: super::behavior::Preference::parse(&self.preferred_target),
            armor: i32::from(self.armor_class),
            resistances: self.resistances(),
            experience: self.experience.max(0),
            hostile,
            faction: super::behavior::Faction::from_id(self.id),
            level: self.level,
            // MM6.exe 0x45cf5c, monster families susceptible to Destroy Undead.
            undead: matches!(self.id.saturating_sub(1) / 3, 24 | 31 | 51),
            primary: Attack::new(self, &self.atk1_type, &self.atk1_missile, primary),
            secondary: Attack::new(self, &self.atk2_type, &self.atk2_missile, secondary),
            chance: self.atk1_chance,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HitEffects {
    pub gear_attack: Option<crate::save::inventory::equipment::gear_attack::GearAttack>,
    bonus: Option<super::bonus::Bonus>,
}

impl HitEffects {
    pub fn roll_bonus(
        self,
        c: &crate::save::character::SaveCharacter,
        growth: &crate::progression::Growth,
        has_profession: impl Fn(i32) -> bool,
        next: impl FnMut() -> u64,
    ) -> Option<super::bonus::Effect> {
        self.bonus?.roll(c, growth, has_profession, next)
    }
}

impl Combat {
    pub fn armor(self) -> u16 {
        self.armor.clamp(0, i32::from(u16::MAX)) as u16
    }
    pub fn attack(self, roll: u64) -> Option<Attack> {
        if !self.hostile {
            return None;
        }
        if roll % 100 < u64::from(self.chance) {
            self.secondary.or_else(|| self.weapon(Choice::Primary))
        } else {
            self.weapon(Choice::Primary)
        }
    }

    pub fn missile(self, roll: u64) -> Option<Missile> {
        match self.attack(roll)? {
            Attack::Projectile(m) => Some(m),
            Attack::Melee(_) => None,
        }
    }

    /// Raw primary melee hit before the target's resistance and Shrinking Ray.
    pub fn damage(self, armor: u16, mut next: impl FnMut() -> u64) -> Option<i16> {
        if !self.hostile {
            return None;
        }
        let Attack::Melee(hit) = self.primary? else { return None };
        Attack::Melee(hit).roll(armor, &mut next)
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
    assert_eq!(attack_cue(true, 2, true, 99, 19), Some(1));
    assert_eq!(attack_cue(true, 2, true, 100, 19), Some(2));
    assert_eq!(attack_cue(true, 2, true, 100, 20), None);
    assert_eq!(attack_cue(true, 0, false, 100, 0), None);
}

/// MM6.exe 0x4312B8 and 0x431A9C choose the same kill reaction.
pub fn kill_cue(max_hp: i16, roll: u64) -> Option<u8> {
    (roll % 100 < 20).then_some(if max_hp >= 100 { 2 } else { 1 })
}

/// MM6.exe 0x43131D and 0x431428 give melee attacks a fallback reaction.
pub fn attack_cue(ranged: bool, damage: i16, killed: bool, max_hp: i16, roll: u64) -> Option<u8> {
    if killed && let Some(id) = kill_cue(max_hp, roll) {
        return Some(id);
    }
    if ranged {
        None
    } else if damage > 0 {
        Some(51)
    } else {
        Some(52)
    }
}

/// MM6.exe 0x445310 rounds up when the remainder reaches root − 1.
/// The attack paths at 0x402170 and 0x42A048 subtract the monster radius
/// after rounding. Keep the wide sum for opposite corners of outdoor maps.
pub fn combat_distance(delta: [u32; 3], radius: u16) -> u64 {
    let squared = delta.into_iter().map(|n| u64::from(n).pow(2)).sum::<u64>();
    let root = squared.isqrt();
    let up = squared > 1 && squared - root * root >= root - 1;
    (root + u64::from(up)).saturating_sub(u64::from(radius))
}

/// MM6.exe 0x42a048–0x42a1d1 switches to a bow beyond 407.2 units
/// from the monster's edge. The HUD threat colours use a different metric.
pub fn party_melee_reaches(delta: [u32; 3], radius: u16) -> bool {
    combat_distance(delta, radius) <= 407
}

#[test]
fn attack_distance_rounds_at_the_executable_remainder() {
    assert_eq!(combat_distance([0, 0, 0], 0), 0);
    assert_eq!(combat_distance([1, 0, 0], 0), 1);
    assert_eq!(combat_distance([1, 1, 0], 0), 2);
    assert_eq!(combat_distance([339, 18, 0], 32), 307);
    assert_eq!(combat_distance([339, 19, 0], 32), 308);
    // 13² + 13² is exactly one less than the integer root.
    assert_eq!(combat_distance([339, 13, 13], 32), 308);
    assert_eq!(combat_distance([12, 0, 0], 32), 0);
}

#[test]
fn party_melee_includes_radius_and_rounds_distance() {
    assert!(party_melee_reaches([407, 0, 0], 0));
    assert!(!party_melee_reaches([408, 0, 0], 0));
    assert!(party_melee_reaches([310, 310, 0], 32));
    assert!(party_melee_reaches([439, 0, 20], 32));
    assert!(!party_melee_reaches([439, 0, 21], 32));
    assert!(!party_melee_reaches([440, 0, 0], 32));
}

/// 0x422D92 and 0x422F59 copy only the low byte of the direction
/// record's launch distance. 0x404B36 substitutes one for zero length.
pub fn attack_range(ranged: bool, distance: u32) -> u8 {
    if ranged { distance.max(1) as u8 } else { 0 }
}

#[test]
#[ignore = "uses the installed monster list"]
fn missiles_and_destroy_undead_families() {
    let Some(a) = crate::assets::test_lod() else { return };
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
pub struct Hit {
    level: u8,
    dice: Dice,
    resistance: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct Missile {
    pub effects: HitEffects,
    pub id: i16,
    hit: Hit,
    pub preference: super::behavior::Preference,
}

#[derive(Clone, Copy, Debug)]
pub enum Attack {
    Melee(Hit),
    Projectile(Missile),
}

impl Attack {
    /// 0x431D8F and 0x43201F select the primary or secondary damage kind
    /// independently of the object used for delivery (0x404F60).
    fn new(stats: &MonsterStats, kind: &str, name: &str, dice: Option<Dice>) -> Option<Self> {
        let (kind, missile) = Self::codes(kind, name)?;
        Self::from_codes(
            stats.level,
            stats.id,
            super::behavior::Preference::parse(&stats.preferred_target),
            kind,
            missile,
            dice?,
        )
    }

    fn codes(kind: &str, name: &str) -> Option<(u8, u8)> {
        let kind = match kind.to_ascii_lowercase().as_str() {
            "phys" => 0,
            "magic" => 1,
            "fire" => 2,
            "elec" => 3,
            "cold" => 4,
            "pois" => 5,
            "ener" => 6,
            _ => return None,
        };
        // 0x447f6b–0x447f89 maps unknown secondary missile tokens (Dagger) to zero.
        let missile = match name.to_ascii_lowercase().as_str() {
            "0" | "dagger" => 0,
            "arrow" => 1,
            "firear" => 2,
            "fire" => 3,
            "elec" => 4,
            "cold" => 5,
            "pois" => 6,
            "ener" => 7,
            "magic" => 8,
            "rock" => 9,
            _ => return None,
        };
        Some((kind, missile))
    }

    /// Melee and the two physical-check projectile objects pass through
    /// the curse miss gate at 0x431C48 and 0x431F14.
    pub fn checks_armor(self) -> bool {
        matches!(self, Self::Melee(_) | Self::Projectile(Missile { id: 500 | 590, .. }))
    }

    pub fn damage(
        self,
        c: &crate::save::character::SaveCharacter,
        armor: u16,
        growth: &crate::assets::progression::Growth,
        now: u64,
        shrink: i16,
        next: impl FnMut() -> u64,
    ) -> Option<i16> {
        self.impact(c, armor, growth, now, shrink, next)
            .map(|impact| impact.loss)
    }

    pub fn impact(
        self,
        c: &crate::save::character::SaveCharacter,
        armor: u16,
        growth: &crate::assets::progression::Growth,
        now: u64,
        shrink: i16,
        mut next: impl FnMut() -> u64,
    ) -> Option<Impact> {
        let mut amount = self.roll(armor, &mut next)?;
        // 0x431eee only checks missile protections for arrows and robot bolts.
        if matches!(self, Self::Projectile(_)) && self.checks_armor() {
            amount = c.reduce_missile_damage(amount, now);
        }
        // Shrinking Ray divides the attack before resistance (0x431D81).
        amount /= shrink.max(1);
        let before_resistance = amount;
        // 0x47f9ba: up to four successive halvings against elemental resistance.
        if let Some(i) = self.hit().resistance {
            let resist = c.resistance_with_gear(i) + growth.effect(c, 6);
            for _ in 0..4 {
                if next() % (30 + resist.max(0) as u64) < 30 {
                    break;
                }
                amount /= 2;
            }
        }
        // A landed hit still wakes its target and rolls melee specials at zero HP loss.
        Some(Impact {
            before_resistance,
            loss: amount,
        })
    }
}

/// A landed monster attack. VI checks different amounts for hurt and low HP.
pub struct Impact {
    pub before_resistance: i16,
    pub loss: i16,
}

impl Attack {
    fn hit(self) -> Hit {
        match self {
            Self::Melee(hit) => hit,
            Self::Projectile(m) => m.hit,
        }
    }

    fn roll(self, armor: u16, next: &mut impl FnMut() -> u64) -> Option<i16> {
        let hit = self.hit();
        let ac = u64::from(armor);
        let misses = |roll: u64| roll % (ac + 2 * u64::from(hit.level) + 10) < ac + 5;
        // 0x431C65 checks melee accuracy before rolling damage. Projectiles
        // roll at 0x431EE3 before the optional hit check at 0x431F31.
        if matches!(self, Self::Melee(_)) && misses(next()) {
            return None;
        }
        let amount = hit.dice.roll(false, next).min(i32::from(i16::MAX)) as i16;
        if matches!(self, Self::Projectile(_)) && self.checks_armor() && misses(next()) {
            return None;
        }
        (amount > 0).then_some(amount)
    }
}

#[test]
#[ignore = "uses installed monster variants and attribute effects"]
fn melee_damage_uses_selected_dice_and_target_resistance() {
    use crate::save::{
        buffs::Personal,
        character::{CHARACTER_SIZE, SaveCharacter},
    };
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let data = assets.data();
    let growth = data.growth.as_ref().unwrap();
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.grant_personal(Personal::Shield, 1, 1, 100);
    let attack = |name: &str, roll| data.monsters.get(name, 1).unwrap().combat().attack(roll).unwrap();
    for (name, slot, base) in [("Ghost", 4, 12), ("Ooze", 3, 6), ("Medusa", 4, 16), ("Cobra", 3, 18)] {
        let strike = attack(name, 0);
        assert!(matches!(strike, Attack::Melee(_)));
        assert_eq!(strike.damage(&c, 0, growth, 1, 1, || 0), None);
        c.resistances.fill(0);
        assert_eq!(strike.damage(&c, 0, growth, 1, 100, || 5), Some(0));
        assert_eq!(strike.damage(&c, 0, growth, 1, 1, || 5), Some(base));
        c.resistances[slot] = 100;
        let mut rolls = [5]
            .into_iter()
            .chain(std::iter::repeat_n(5, usize::from(strike.hit().dice.count)))
            .chain([30, 0]);
        assert_eq!(
            strike.damage(&c, 0, growth, 1, 1, || rolls.next().unwrap()),
            Some(base / 2)
        );
    }
    assert_eq!(attack("Cobra", 20).damage(&c, 0, growth, 1, 1, || 5), Some(9));
    assert_eq!(attack("Dwarf", 19).damage(&c, 0, growth, 1, 1, || 5), Some(20));
    assert_eq!(attack("Dwarf", 20).damage(&c, 0, growth, 1, 1, || 5), Some(12));
    let fire = attack("ElemFire", 99);
    assert!(!fire.checks_armor());
    let fire_damage = fire.damage(&c, u16::MAX, growth, 1, 1, || 5).unwrap();
    assert_eq!(fire.damage(&c, 0, growth, 101, 1, || 5), Some(fire_damage));
}

impl Combat {
    /// 421e90 status spells use one save including the monster's level.
    pub fn accepts_magic(self, roll: u64) -> bool {
        let defense = self.resistances[super::resist::Damage::Magic as usize];
        defense < 200 && roll % (30 + u64::from(self.level) + u64::from(defense)) < 30
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Choice {
    Primary,
    Secondary,
    Spell,
}
impl Combat {
    pub fn choose(self, can_cast: bool, mut next: impl FnMut() -> u64) -> Choice {
        if can_cast && self.spell.is_some_and(|s| s.selected(next())) {
            Choice::Spell
        } else if self.chance > 0 && next() % 100 < self.chance.into() && self.secondary.is_some() {
            Choice::Secondary
        } else {
            Choice::Primary
        }
    }
    pub fn weapon(self, choice: Choice) -> Option<Attack> {
        match choice {
            // 0x432041 only applies the source monster's special attack
            // to primary missiles. Keep the effects through flight.
            Choice::Primary => self.primary.map(|mut attack| {
                if let Attack::Projectile(m) = &mut attack {
                    m.effects = self.effects;
                }
                attack
            }),
            Choice::Secondary => self.secondary,
            Choice::Spell => None,
        }
    }
    /// The decision to swing and the damage roll are separate. At release
    /// 0x401F93 (real time) and 0x406CBF (turns) call 0x421C50 again.
    /// The queued hit stays melee even if it draws the other weapon's dice.
    pub fn melee_impact(self, can_cast: bool, next: impl FnMut() -> u64) -> Option<Attack> {
        let choice = self.choose(can_cast, next);
        if choice != Choice::Spell {
            return Some(Attack::Melee(self.weapon(choice)?.hit()));
        }
        let spell = self.spell?;
        // 0x446C3D–0x446C87 dispatches on spell ID. The default die
        // size is the queued attack index (2). No spell object is fired.
        let count = match spell.id {
            2 | 4 | 6 | 9 | 11 | 18 | 26 | 28 | 37 | 65 | 70 | 76 | 90 => 1,
            _ => (spell.level as u8) & 63,
        };
        let mut hit = self.primary?.hit();
        hit.dice.count = count;
        hit.dice.sides = std::num::NonZeroU8::new(2).unwrap();
        // 0x431D9B passes damage kind 2 for a spell drawn on impact.
        hit.resistance = Some(0);
        Some(Attack::Melee(hit))
    }

    pub fn windup(self, choice: Choice) -> f32 {
        let missile = !matches!(self.weapon(choice), Some(Attack::Melee(_)));
        let ticks = match self.animation_ticks[usize::from(missile)] {
            0 => self.animation_ticks[0],
            n => n,
        };
        f32::from(ticks) / crate::save::character::RECOVERY_PER_SECOND
    }
}

#[test]
#[ignore = "uses the installed MM6 monster records"]
fn installed_enemy_choices_cover_all_profiles() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let data = assets.data();
    let mut totals = [0; 4];
    for stats in data.monsters.entries.values() {
        let combat = stats.combat();
        if combat.hostile {
            assert!(combat.primary.is_some(), "{}", stats.display_name);
            totals[0] += 1;
        }
        if stats.atk2_damage != "0" {
            assert!(
                combat.secondary.is_some(),
                "{} {}",
                stats.display_name,
                stats.atk2_damage
            );
            totals[1] += 1;
        }
        if stats.bonus_type != "0" {
            assert!(
                combat.effects.bonus.is_some() ^ combat.effects.gear_attack.is_some(),
                "{}",
                stats.bonus_type
            );
            totals[2] += 1;
        }
        if combat.spell.is_some() {
            totals[3] += 1;
        }
    }
    assert_eq!(totals, [164, 39, 93, 55]);
    let archer = data.monsters.get("Archer", 3).unwrap().combat();
    assert_eq!(archer.choose(true, || 39), Choice::Spell);
    let mut rolls = [40, 29].into_iter();
    assert_eq!(archer.choose(true, || rolls.next().unwrap()), Choice::Secondary);
    assert_eq!(archer.choose(false, || 30), Choice::Primary);
}

#[test]
#[ignore = "uses the installed MM6 monster table"]
fn secondary_missile_uses_primary_flat_bonus() {
    let assets = crate::assets::test_lod().expect("installed MM6 monster table");
    let archer = assets.data().monsters.get("Archer", 2).unwrap().combat();
    let Attack::Projectile(shot) = archer.weapon(Choice::Secondary).unwrap() else {
        panic!("expected fire arrow")
    };
    assert_eq!(shot.hit.dice.bounds(false), (5, 20)); // 3d6 + primary 2
}

#[test]
#[ignore = "uses the installed MM6 monster table"]
fn queued_melee_draws_again_without_launching_a_projectile() {
    let assets = crate::assets::test_lod().expect("installed MM6 monster table");
    let db = &assets.data().monsters;
    let cobra = db.get("Cobra", 1).unwrap().combat();
    assert_eq!(cobra.choose(true, || 99), Choice::Primary);
    let Some(Attack::Melee(hit)) = cobra.melee_impact(true, || 0) else {
        panic!("secondary melee")
    };
    assert_eq!(hit.dice.bounds(false), (8, 18));
    assert_eq!(hit.resistance, Some(3));
    let medusa = db.get("Medusa", 1).unwrap().combat();
    let Some(Attack::Melee(hit)) = medusa.melee_impact(true, || 0) else {
        panic!("spell on impact")
    };
    assert_eq!(hit.dice.bounds(false), (9, 10));
    assert_eq!(hit.resistance, Some(0));
    let Some(Attack::Melee(hit)) = medusa.melee_impact(false, || 0) else {
        panic!("primary melee")
    };
    assert_eq!(hit.dice.bounds(false), (12, 24));
}

#[test]
fn physical_hit_rolls_cover_every_remainder_in_both_directions() {
    let guard = Combat {
        armor: 10,
        ..Default::default()
    };
    for (range, wins) in [(0, 35), (1, 35), (2, 23), (3, 10)] {
        assert_eq!((0..60).filter(|&r| guard.hit(10, range, 0, r)).count(), wins);
    }
    let dice = Dice::parse("1d1").unwrap();
    for missile in [0, 1] {
        let attack = Attack::from_codes(5, 1, Default::default(), 0, missile, dice).unwrap();
        for r in 0..30 {
            let mut draws = if missile == 0 { [r, 0] } else { [0, r] }.into_iter();
            assert_eq!(attack.roll(10, &mut || draws.next().unwrap()), (r >= 15).then_some(1));
        }
    }
}

#[test]
fn weapon_range_keeps_the_launch_distance_byte() {
    assert_eq!(attack_range(false, 303), 0);
    assert_eq!(attack_range(true, 0), 1);
    for code in 0..=255 {
        assert_eq!(attack_range(true, 1024 + code), code as u8);
    }
}
