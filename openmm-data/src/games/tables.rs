//! Map metadata common to the three games. Only the name and file columns
//! are shared here. Encounter and travel rules use each game's own schema.
use super::{Installation, decode_member};
use crate::dtile::Dtile;
use std::{collections::HashMap, error::Error};

pub(super) struct WorldTables {
    pub names: HashMap<String, String>,
    pub tiles: Dtile,
}

impl WorldTables {
    pub fn load(source: &Installation) -> Result<Self, Box<dyn Error>> {
        let archive = source.open(source.game.edition().tables)?;
        let stats = decode_member(archive.member("mapstats.txt").ok_or("missing mapstats.txt")?)?;
        let text = encoding_rs::WINDOWS_1252.decode(&stats).0;
        let mut names = HashMap::new();
        for line in text.lines() {
            let mut fields = line.split('\t').skip(1);
            if let (Some(name), Some(file)) = (fields.next(), fields.next()) {
                names
                    .entry(file.trim().to_ascii_lowercase())
                    .or_insert_with(|| name.trim().to_owned());
            }
        }
        let bytes = decode_member(archive.member("dtile.bin").ok_or("missing dtile.bin")?)?;
        Ok(Self {
            names,
            tiles: Dtile::parse(&bytes)?,
        })
    }
}
