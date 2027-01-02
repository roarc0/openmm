//! Localized UI strings in GLOBAL.TXT, keyed by their numeric IDs.
use crate::Assets;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum Label {
    JourneyTime = 128,
    Food = 88,
    LeaveMapQuestion = 409,
    EnterMap = 411,
    Congratulations = 9,
    TimeSavingEnroth = 37,
    Days = 57,
    Score = 94,
    EndingMember = 129,
    Years = 132,
    Months = 148,
    AutoNotes = 154,
    CurrentQuests = 174,
    FoundGoldShared = 466,
    FoundGold = 467,
    FoundItem = 471,
    PackFull = 563,
    Beg = 27,
    Bribe = 31,
    Threat = 226,
    ConverseWith = 435,
    Join = 122,
    Hire = 406,
    MoreInformation = 407,
    Dismiss = 408,
    PartyFull = 533,
    PortalTo = 35,
    EmptyBeacon = 72,
    SetBeacon = 375,
    Lloyd = 376,
    RecallBeacon = 377,
    RecallTo = 474,
    Roderick = 506,
    Alexis = 507,
    Serena = 508,
    Zoltan = 509,
    CheatedDeath = 524,
    ConfirmNewGame = 201,
    ConfirmQuit = 82,
    Age = 5,
    Armor = 11,
    ArmorClass = 12,
    Attack = 18,
    AwardsFor = 23,
    Condition = 47,
    Damage = 53,
    Misc = 143,
    NoneKnown = 153,
    Shoot = 203,
    SkillsFor = 206,
    Weapons = 242,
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
    FlyIndoors = 494,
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
    SellShort = 200,
    Identify = 541,
    Repair = 542,
    SelectSell = 199,
    SelectIdentify = 197,
    SelectRepair = 198,
    Room = 178,
    Drink = 398,
    Tip = 399,
    IdentifyFailed = 446,
    RepairFailed = 448,
    Identified = 569,
    Repaired = 570,
    Hiccup = 564,
    DrinkFirst = 565,
    Deposit = 60,
    Donate = 68,
    Heal = 104,
    Healed = 106,
    Thanks = 527,
    NothingFurther = 528,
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
    CreationOverspent = 413,
    Route = 404,
    Fare = 405,
    Closed = 414,
    RestBusy = 477,
    RestBattle = 478,
    RestHere = 479,
    RestEnemies = 480,
    RestAmbush = 481,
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
    NoCondition = 427,
    NameAndProfession = 429,
    LevelGained = 430,
    TrainingLimit = 529,
    TrainingTeacher = 536,
    DoAnything = 562,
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
    /// MM6 0x497414 reads the localized name and profession pattern.
    pub fn npc_title(&self, name: &str, profession: &str) -> String {
        self.get(Label::NameAndProfession)
            .unwrap_or("%s %s")
            .replacen("%s", name, 1)
            .replacen("%s", profession, 1)
    }

    pub fn street_word(&self, row: u16) -> &str {
        self.0.get(&row).map_or("", String::as_str)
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
    assert_eq!(assets.data().text.npc_title("A", "B"), "A the B");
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
            .filter(|(_, rank)| *rank & 0x3f != 0)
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
    pub fn skill_mastery(&self, skill: u8) -> &str {
        let mastery = if skill & 0x80 != 0 {
            Some(Label::Master)
        } else if skill & 0x40 != 0 {
            Some(Label::Expert)
        } else {
            None
        };
        mastery.and_then(|m| self.get(m)).unwrap_or_default()
    }

    pub fn skill_rank(&self, skill: u8) -> String {
        let suffix = self.skill_mastery(skill);
        format!("{} {}", suffix, skill & 0x3f).trim().to_owned()
    }
}

#[test]
fn native_reputation_tiers_and_primary_condition() {
    let text = GlobalText(
        [
            (510, "Saintly"),
            (515, "Average"),
            (516, "Bad"),
            (520, "Notorious"),
            (14, "Asleep"),
            (76, "Eradicated"),
        ]
        .into_iter()
        .map(|(i, name)| (i, name.to_owned()))
        .collect(),
    );
    assert_eq!(text.reputation(1000), "Saintly");
    assert_eq!(text.reputation(199), "Average");
    assert_eq!(text.reputation(-1), "Bad");
    assert_eq!(text.reputation(-1000), "Notorious");
    assert_eq!(text.condition((1 << 2) | (1 << 12)), "Asleep");
    assert_eq!(text.condition((1 << 2) | (1 << 16)), "Eradicated");
}

impl GlobalText {
    /// MM6 0x489c60, with an asymmetric threshold between Vile and Bad.
    pub fn reputation(&self, value: i32) -> &str {
        let index = [-999, -799, -599, -299, 0, 200, 400, 600, 800, 1000].partition_point(|&n| n <= value);
        self.0.get(&(520 - index as u16)).map_or("", String::as_str)
    }
    /// 482d30 reads priority from 4c276c. 47d370 fills the translation IDs.
    pub fn condition(&self, mask: u32) -> &str {
        let idx = crate::save::character::primary_condition(mask);
        let id = [
            52, 241, 14, 4, 69, 117, 166, 65, 166, 65, 166, 65, 162, 231, 58, 220, 76, 98,
        ][idx];
        self.0.get(&id).map_or("", String::as_str)
    }
    pub fn reference_label(&self, row: usize) -> &str {
        // Quick reference drawing routine at 41692e..417347.
        [
            149, 131, 41, 107, 209, 0, 18, 66, 203, 66, 205, 168, 45, 170, 180, 84, 153,
        ]
        .get(row)
        .and_then(|id| self.0.get(id))
        .map_or("", String::as_str)
    }
}

#[test]
#[ignore = "requires installed MM6 data"]
fn last_skill_rows() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let text = &assets.data().text;
    assert_eq!(
        [
            crate::skills::Skill::Thievery,
            crate::skills::Skill::DisarmTrap,
            crate::skills::Skill::Learning
        ]
        .map(|i| text.skill_name(i as usize)),
        [Some("Thievery"), Some("Disarm Trap"), Some("Learning")]
    );
}

pub struct CalendarPage {
    pub title: String,
    pub time_label: String,
    pub day_label: String,
    pub month_label: String,
    pub year_label: String,
    pub moon_label: String,
    pub location_label: String,
    pub time: String,
    pub day: String,
    pub month: String,
    pub year: String,
    pub moon: String,
    pub icon: &'static str,
}

impl GlobalText {
    /// Calendar labels and descriptions used by the book at MM6 0x40ee27.
    pub fn calendar(&self, minutes: u64) -> CalendarPage {
        use crate::utils::time::*;
        let get = |id| self.0.get(&id).map_or("", String::as_str);
        let (year, month, day) = date(minutes);
        let hour = hour(minutes);
        let period = get(match hour {
            5 => 55,
            6..=19 => 56,
            20 => 566,
            _ => 567,
        });
        let (h, suffix) = to_12_hour(hour);
        let weekday = get([145, 230, 243, 227, 91, 188, 222][day_of_week(minutes) as usize]);
        let month_name = get(414 + month as u16);
        // MM6 loads moon_2 for both the half and three-quarter images.
        let (phase, icon) = [
            (150, "moon_new"),
            (171, "moon_4"),
            (102, "moon_2"),
            (169, "moon_2"),
            (92, "moon_ful"),
        ][moon_phase(minutes)];
        CalendarPage {
            title: get(525).into(),
            time_label: get(526).into(),
            day_label: get(56).into(),
            month_label: get(146).into(),
            year_label: get(245).into(),
            moon_label: get(530).into(),
            location_label: get(531).into(),
            time: format!("{h}:{:02} {suffix} - {period}", minute(minutes)),
            day: format!("{day} - {weekday}"),
            month: format!("{month} - {month_name}"),
            year: year.to_string(),
            moon: get(phase).into(),
            icon,
        }
    }
}
