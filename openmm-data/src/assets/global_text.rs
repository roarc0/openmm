//! Localized UI strings in GLOBAL.TXT, keyed by their numeric IDs.
use crate::Assets;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
#[repr(u16)]
pub enum Label {
    Balance = 25,
    Buy = 33,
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
    CreationError = 412,
    Route = 404,
    Fare = 405,
    Closed = 414,
    NoRoute = 561,
    TrainingLimit = 529,
    TrainingCost = 537,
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
    assert_eq!(assets.data().text.get(Label::Deposit), Some("Deposit"));
    assert_eq!(assets.data().text.get(Label::Withdraw), Some("Withdraw"));
}
