//! Map metadata common to the three games. VII/VIII also expose the three
//! picture names used for outdoor encounter previews.
use super::{Installation, decode_member};
use crate::dtile::Dtile;
use std::{collections::HashMap, error::Error};

pub(super) struct WorldTables {
    pub names: HashMap<String, String>,
    pub tiles: Dtile,
    pub encounters: HashMap<String, [String; 3]>,
}

impl WorldTables {
    pub fn load(source: &Installation) -> Result<Self, Box<dyn Error>> {
        let archive = source.open(source.game.edition().tables)?;
        let stats = decode_member(archive.member("mapstats.txt").ok_or("missing mapstats.txt")?)?;
        let text = encoding_rs::WINDOWS_1252.decode(&stats).0;
        let mut encounters = HashMap::new();
        let mut names = HashMap::new();
        for line in text.lines() {
            let mut fields = line.split('\t').skip(1);
            if let (Some(name), Some(file)) = (fields.next(), fields.next()) {
                if source.game != super::Game::Mm6 && file.to_ascii_lowercase().ends_with(".odm") {
                    let columns: Vec<_> = line.split('\t').collect();
                    encounters.insert(
                        file.to_ascii_lowercase(),
                        [17, 21, 25].map(|i| columns.get(i).unwrap_or(&"").trim().to_ascii_lowercase()),
                    );
                }
                names
                    .entry(file.trim().to_ascii_lowercase())
                    .or_insert_with(|| name.trim().to_owned());
            }
        }
        let bytes = decode_member(archive.member("dtile.bin").ok_or("missing dtile.bin")?)?;
        Ok(Self {
            names,
            encounters,
            tiles: Dtile::parse(&bytes)?,
        })
    }
}
