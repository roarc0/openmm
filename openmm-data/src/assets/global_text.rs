//! Localized UI strings in GLOBAL.TXT, keyed by their numeric IDs.
use crate::Assets;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum Label {
    Roderick = 506,
    Alexis = 507,
    Serena = 508,
    Zoltan = 509,
    CheatedDeath = 524,
    ConfirmNewGame = 201,
    ConfirmQuit = 82,
    Might = 144,
    Intellect = 116,
    Personality = 163,
    Endurance = 75,
    Speed = 211,
    Accuracy = 1,
    Luck = 136,
    HitPoints = 108,
    SpellPoints = 212,
    Level = 131,
    Experience = 83,
    SkillPoints = 207,
    SpendPoints = 468,
    MissingPoints = 469,
    SkillMaximum = 487,
    InsufficientPoints = 488,
    QuickSpell = 172,
    SelectTarget = 39,
    SpellFailed = 428,
    NoTarget = 496,
    SpellHit = 134,
    MeleeHit = 164,
    BowHit = 189,
    KillingBlow = 175,
    NotEnoughMana = 586,
    Fire = 87,
    Electricity = 71,
    Cold = 43,
    Poison = 166,
    Magic = 138,
    Expert = 433,
    Master = 432,
    AlreadyKnown = 380,
    NeedSchool = 381,
    NeedSkill = 67,
    Broken = 32,
    Balance = 25,
    Buy = 33,
    Sell = 540,
    Identify = 541,
    Repair = 542,
    SelectSell = 199,
    SelectIdentify = 197,
    SelectRepair = 198,
    Room = 178,
    Deposit = 60,
    Donate = 68,
    Heal = 104,
    Healed = 106,
    Thanks = 527,
    FillPacks = 86,
    Gold = 97,
    Amount = 112,
    Full = 140,
    Insufficient = 155,
    SelectItem = 195,
    SelectSpecial = 196,
    Special = 210,
    Train = 228,
    Withdraw = 244,
    BuySpells = 400,
    Study = 402,
    AlreadyKnows = 403,
    Ineligible = 544,
    CreationError = 412,
    Route = 404,
    Fare = 405,
    Closed = 414,
    RestBusy = 477,
    RestBattle = 478,
    RestHere = 479,
    RestEnemies = 480,
    RestFood = 482,
    RestExit = 81,
    RestHeal = 183,
    Wait = 236,
    WaitDawn = 237,
    WaitFive = 238,
    WaitHour = 239,
    Day = 56,
    Month = 146,
    Year = 245,
    NoRoute = 561,
    TrainingLimit = 529,
    TrainingCost = 537,
    Become = 534,
    NeedExperience = 538,
    Am = 472,
    Pm = 473,
}

#[derive(Default)]
pub struct GlobalText(HashMap<u16, String>);

impl GlobalText {
    pub fn load(assets: &Assets) -> Result<Self, Box<dyn std::error::Error>> {
        let raw = assets.get_decompressed("icons/global.txt")?;
        let text = encoding_rs::WINDOWS_1252.decode_without_bom_handling(&raw).0;
        Ok(Self(
            text.lines()
                .filter_map(|line| {
                    let (id, rest) = line.split_once('\t')?;
                    Some((
                        id.trim().parse().ok()?,
                        rest.split('\t').next()?.trim().trim_matches('"').replace("\"\"", "\""),
                    ))
                })
                .collect(),
        ))
    }
    pub fn get(&self, key: Label) -> Option<&str> {
        self.0.get(&(key as u16)).map(String::as_str)
    }
}

#[test]
fn bank_labels_match_global_table() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    assert_eq!(
        assets.data().text.get(Label::MeleeHit),
        Some("%s hits %s for %lu damage")
    );
    assert_eq!(
        assets.data().text.get(Label::BowHit),
        Some("%s shoots %s for %lu points")
    );
    assert_eq!(
        assets.data().text.get(Label::KillingBlow),
        Some("%s inflicts %lu points killing %s")
    );
    assert_eq!(assets.data().text.get(Label::Deposit), Some("Deposit"));
    assert_eq!(assets.data().text.get(Label::Withdraw), Some("Withdraw"));
}

impl GlobalText {
    /// Row order shared by the character sheet and its click handler.
    pub fn learned_skills<'a>(&'a self, skills: &'a [u8]) -> impl Iterator<Item = (usize, u8, &'a str)> + 'a {
        skills
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, rank)| *rank != 0)
            .filter_map(|(i, rank)| Some((i, rank, self.skill_name(i)?)))
    }

    pub fn skill_name(&self, index: usize) -> Option<&str> {
        let id = match index {
            0..=15 | 21..=30 => 271 + index,
            16..=18 => 273 + index,
            19..=20 => 268 + index,
            _ => return None,
        };
        self.0.get(&(id as u16)).map(String::as_str)
    }
}

impl GlobalText {
    pub fn skill_rank(&self, skill: u8) -> String {
        let mastery = if skill & 0x80 != 0 {
            Some(Label::Master)
        } else if skill & 0x40 != 0 {
            Some(Label::Expert)
        } else {
            None
        };
        let suffix = mastery.and_then(|m| self.get(m)).unwrap_or_default();
        format!("{} {}", suffix, skill & 0x3f).trim().to_owned()
    }
}
