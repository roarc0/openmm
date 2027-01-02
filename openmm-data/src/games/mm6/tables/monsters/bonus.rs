//! Contact bonuses from MONSTERS.TXT column 16. The two tables at
//! 0x4819A4 and 0x481A00 select the defense and the resulting condition.
use crate::{assets::progression::Growth, save::character::SaveCharacter};

/// Discriminants 0–16 correspond to the character's condition timer slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Effect {
    Curse,
    Weak,
    Sleep,
    Fear,
    Drunk,
    Insane,
    Poison1,
    Disease1,
    Poison2,
    Disease2,
    Poison3,
    Disease3,
    Paralyze,
    Unconscious,
    Dead,
    Stone,
    Eradicated,
    Age,
    DrainSp,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Bonus {
    effect: Effect,
    chance: u16,
}

impl Bonus {
    pub(super) fn parse(text: &str, level: u8) -> Option<Self> {
        let (effect, multiplier) = Self::decode(text, false)?;
        Some(Self {
            effect,
            chance: u16::from(multiplier) * u16::from(level),
        })
    }

    pub(super) fn native(text: &str) -> Option<(u8, u8)> {
        use crate::assets::actor_enums::MonsterSpecialAttack as Code;
        let (effect, multiplier) = Self::decode(text, true)?;
        let code = match effect {
            Effect::Curse => Code::Curse,
            Effect::Weak => Code::Weak,
            Effect::Sleep => Code::Sleep,
            Effect::Fear => Code::Fear,
            Effect::Drunk => Code::Drunk,
            Effect::Insane => Code::Insane,
            Effect::Poison1 => Code::PoisonWeak,
            Effect::Poison2 => Code::PoisonMedium,
            Effect::Poison3 => Code::PoisonSevere,
            Effect::Disease1 => Code::DiseaseWeak,
            Effect::Disease2 => Code::DiseaseMedium,
            Effect::Disease3 => Code::DiseaseSevere,
            Effect::Paralyze => Code::Paralyzed,
            Effect::Unconscious => Code::Unconscious,
            Effect::Dead => Code::Dead,
            Effect::Stone => Code::Petrified,
            Effect::Eradicated => Code::Eradicated,
            Effect::Age => Code::Aging,
            Effect::DrainSp => Code::ManaDrain,
        };
        Some((code as u8, multiplier))
    }

    fn decode(text: &str, native: bool) -> Option<(Effect, u8)> {
        use Effect::*;
        let text = text.trim().to_ascii_lowercase();
        let (name, multiplier) = match text.rsplit_once('x') {
            Some((name, n)) => (name.trim(), n.parse::<u8>().ok()?),
            None => (text.as_str(), 1),
        };
        let effect = match name {
            "curse" => Curse,
            "weak" => Weak,
            "asleep" => Sleep,
            "drunk" => Drunk,
            "affraid" => Fear,
            "insane" => Insane,
            // Native saves only encode the long form of poison bonuses.
            "pois1" | "pois2" | "pois3" if native => return None,
            "pois1" | "poison1" => Poison1,
            "pois2" | "poison2" => Poison2,
            "pois3" | "poison3" => Poison3,
            "disease1" => Disease1,
            "disease2" => Disease2,
            "disease3" => Disease3,
            "paralyze" => Paralyze,
            "uncon" => Unconscious,
            "dead" => Dead,
            "stone" => Stone,
            "errad" => Eradicated,
            "age" => Age,
            "drainsp" => DrainSp,
            _ => return None,
        };
        Some((effect, multiplier))
    }

    pub(super) fn roll(
        self,
        c: &SaveCharacter,
        growth: &Growth,
        has_profession: impl Fn(i32) -> bool,
        mut next: impl FnMut() -> u64,
    ) -> Option<Effect> {
        // MM6.exe 0x431DC1: strict percentage check after the attack connects.
        if next() % 100 >= u64::from(self.chance) {
            return None;
        }
        use Effect::*;
        let resistance = |slot: usize| c.resistance_with_gear(slot);
        let defense = match self.effect {
            Curse => growth.effect(c, 2),
            Insane => growth.effect(c, 1),
            Poison1 | Poison2 | Poison3 => resistance(3) + 20 * i32::from(has_profession(37)),
            Paralyze | Dead | Stone | Eradicated | Age | DrainSp => resistance(4),
            _ => growth.effect(c, 3),
        };
        // 0x480E17..0x480F72: Luck adds a second attribute effect.
        let mut lucky = c.clone();
        for (id, bonus) in [(27, 5), (28, 20), (47, 10)] {
            if has_profession(id) {
                lucky.stat_bonuses[6] = lucky.stat_bonuses[6].saturating_add(bonus);
            }
        }
        let range = (30 + defense + growth.effect(&lucky, 6)).max(1) as u64;
        (next() % range < 30).then_some(self.effect)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BonusOutcome {
    Blocked,
    Repeat,
    Applied,
}

impl Effect {
    pub fn overlay(self) -> crate::assets::portraits::Sparkle {
        use crate::assets::portraits::Sparkle;
        use Effect::*;
        match self {
            Curse | Weak | Sleep | Drunk | Fear => Sparkle::Affliction,
            Poison1 | Poison2 | Poison3 | Disease1 | Disease2 | Disease3 => Sparkle::Illness,
            Insane | Paralyze | Unconscious => Sparkle::Incapacitation,
            Dead | Stone | Eradicated => Sparkle::Fatal,
            Age | DrainSp => Sparkle::Drain,
        }
    }

    /// CharacterAnimation and SFX operands at 0x480F94..0x48191F.
    pub fn feedback(self) -> (Option<u8>, u32) {
        use Effect::*;
        match self {
            Curse => (Some(30), 221),
            Weak => (Some(25), 221),
            Sleep => (None, 221),
            Fear => (Some(65), 221),
            Drunk => (Some(31), 221),
            Insane => (Some(29), 224),
            Poison1 | Poison2 | Poison3 => (Some(27), 222),
            Disease1 | Disease2 | Disease3 => (Some(28), 222),
            Paralyze => (None, 224),
            Unconscious => (Some(32), 224),
            Dead => (Some(33), 225),
            Stone => (Some(34), 225),
            Eradicated => (Some(35), 225),
            Age => (Some(42), 226),
            DrainSp => (Some(41), 226),
        }
    }
}

#[test]
#[ignore = "uses the installed monster list and attribute table"]
fn cobra_bonus_checks_level_multiplier_then_poison_resistance() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let data = assets.data();
    let cobra = data.monsters.get("Cobra", 1).unwrap().combat();
    let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
    c.base_stats.fill(13);
    c.resistances[3] = 30;
    for (chance, save, expected) in [(25, 0, None), (24, 30, None), (24, 29, Some(Effect::Poison1))] {
        let mut rolls = [chance, save].into_iter();
        assert_eq!(
            cobra
                .effects
                .roll_bonus(&c, data.growth.as_ref().unwrap(), |_| false, || rolls.next().unwrap()),
            expected
        );
    }
}
