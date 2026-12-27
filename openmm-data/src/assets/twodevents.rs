//! Parser for 2devents.txt — the master building/house database.
//!
//! Each row defines a "house" (building interior): its type, name, proprietor,
//! background picture ID, opening hours, etc. House IDs are referenced by
//! EVT SpeakInHouse instructions.

use std::collections::HashMap;
use std::error::Error;
use std::io::{Cursor, Read};

use csv::ReaderBuilder;

use crate::Assets;

/// A building/house entry from 2devents.txt.
///
/// Column layout (0-indexed):
///   0: #, 1: #, 2: Type, 3: Map, 4: Picture, 5: Name, 6: Proprietor, 7: Title,
///   8: OwnerPicture, 9: State, 10: Rep, 11: Per, 12: Val, 13: A, 14: B, 15: C,
///   16: Notes, 17: (blank), 18: Open, 19: Closed, 20: ExitPic, 21: ExitMap,
///   22: Restrictions, 23: Text
///
/// Maps to MMExtension `Events2DItem` (MM6: 0x30 bytes).
#[derive(Debug, Clone)]
pub struct HouseEntry {
    /// Global house ID (1-indexed, row number in 2devents.txt). Col 0.
    pub id: u32,
    /// Building type string (e.g. "Weapon Shop", "Tavern", "Temple"). Col 2.
    pub building_type: String,
    /// Map location code (e.g. "E3", "D2"). Col 3.
    pub map: String,
    /// Background picture ID (MMExtension `Picture`). Col 4.
    pub picture_id: u16,
    /// Building name (e.g. "The Knife Shoppe"). Col 5.
    pub name: String,
    /// Proprietor/owner name (MMExtension `OwnerName`). Col 6.
    pub proprietor: String,
    /// Proprietor title (e.g. "Blacksmith"; MMExtension `OwnerTitle`). Col 7.
    pub title: String,
    /// NPC portrait index for the proprietor (MMExtension `OwnerPicture`). Col 8.
    pub owner_picture: i16,
    /// Building state (MMExtension `State`). Col 9.
    pub state: i16,
    /// Reputation effect when buying/interacting (MMExtension `Rep`). Col 10.
    pub rep: i16,
    /// Personality modifier (MMExtension `Per`). Col 11.
    pub per: i16,
    /// Price multiplier or bonus value (MMExtension `Val`, r4). Col 12.
    pub val: f32,
    /// Shop stock category string A (e.g. "L1 Weap"). Col 13.
    pub shop_a: String,
    /// Shop stock category string B (e.g. "L2 Dagger"). Col 14.
    pub shop_b: String,
    /// Integer field C (MMExtension `C`, i2). Col 15.
    pub c: i16,
    /// Designer/level-editor notes (not used by engine at runtime). Col 16.
    pub notes: String,
    /// Opening hour (0-23; MMExtension `OpenHour`). Col 18.
    pub open_hour: i16,
    /// Closing hour (0-23; MMExtension `CloseHour`). Col 19.
    pub close_hour: i16,
    /// Exit-screen picture index (MMExtension `ExitPic`). Col 20.
    pub exit_pic: i16,
    /// Exit map reference (MMExtension `ExitMap`). Col 21.
    pub exit_map: i16,
    /// Quest-bit restriction — building only accessible if this quest bit is set (MMExtension `QuestBitRestriction`). Col 22.
    pub quest_restriction: i16,
    /// Dialogue/enter text shown on arrival (MMExtension `EnterText`). Col 23.
    pub enter_text: String,
}

/// All house entries from 2devents.txt.
pub struct TwoDEvents {
    pub services: super::house_services::HouseServices,
    pub houses: HashMap<u32, HouseEntry>,
    pub movies: HashMap<u16, HouseMovie>,
}

impl TwoDEvents {
    /// Parse 2devents.txt from the LOD archive.
    pub fn parse(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let raw = assets
            .get_bytes("icons/2devents.txt")
            .or_else(|_| assets.get_bytes("new/2devents.txt"))?;

        // Decompress if zlib-compressed (LOD entries may have a header before zlib data)
        let data = if let Some(zlib_pos) = raw.windows(2).position(|w| w[0] == 0x78 && w[1] == 0x9c) {
            let mut decoder = flate2::read::ZlibDecoder::new(&raw[zlib_pos..]);
            let mut decompressed = Vec::new();
            decoder.read_to_end(&mut decompressed)?;
            decompressed
        } else {
            raw.to_vec()
        };

        let text = String::from_utf8_lossy(&data);
        // Skip 2 header lines; non-numeric rows (category headers) are filtered below.
        let body: String = text.lines().skip(2).collect::<Vec<_>>().join("\n");
        let mut rdr = ReaderBuilder::new()
            .delimiter(b'\t')
            .has_headers(false)
            .flexible(true)
            .from_reader(Cursor::new(body.as_bytes()));

        let mut houses = HashMap::new();
        for result in rdr.records() {
            let rec = result?;

            let id: u32 = match rec.get(0).unwrap_or("").trim().parse() {
                Ok(v) => v,
                Err(_) => continue, // skip category header rows (#, "2D Events", etc.)
            };
            if id == 0 {
                continue;
            }

            houses.insert(
                id,
                HouseEntry {
                    id,
                    building_type: rec.get(2).unwrap_or("").trim().to_string(),
                    map: rec.get(3).unwrap_or("").trim().to_string(),
                    picture_id: rec.get(4).unwrap_or("0").trim().parse().unwrap_or(0),
                    name: rec.get(5).unwrap_or("").trim().to_string(),
                    proprietor: rec.get(6).unwrap_or("").trim().to_string(),
                    title: rec.get(7).unwrap_or("").trim().to_string(),
                    owner_picture: rec.get(8).unwrap_or("0").trim().parse().unwrap_or(0),
                    state: rec.get(9).unwrap_or("0").trim().parse().unwrap_or(0),
                    rep: rec.get(10).unwrap_or("0").trim().parse().unwrap_or(0),
                    per: rec.get(11).unwrap_or("0").trim().parse().unwrap_or(0),
                    val: rec.get(12).unwrap_or("0").trim().parse().unwrap_or(0.0),
                    shop_a: rec.get(13).unwrap_or("").trim().to_string(),
                    shop_b: rec.get(14).unwrap_or("").trim().to_string(),
                    c: rec.get(15).unwrap_or("0").trim().parse().unwrap_or(0),
                    notes: rec.get(16).unwrap_or("").trim().to_string(),
                    open_hour: rec.get(18).unwrap_or("0").trim().parse().unwrap_or(0),
                    close_hour: rec.get(19).unwrap_or("0").trim().parse().unwrap_or(0),
                    exit_pic: rec.get(20).unwrap_or("0").trim().parse().unwrap_or(0),
                    exit_map: rec.get(21).unwrap_or("0").trim().parse().unwrap_or(0),
                    quest_restriction: rec.get(22).unwrap_or("0").trim().parse().unwrap_or(0),
                    enter_text: rec.get(23).unwrap_or("").trim().to_string(),
                },
            );
        }

        let (movies, services) = HouseMovie::load(assets).unwrap_or_default();
        Ok(TwoDEvents {
            services,
            houses,
            movies,
        })
    }
}

// MM6 HouseMovies at VA 0x4BE888 in the original flat image. Entry zero
// is a sentinel. Only read data, and reject incompatible executable layouts.
const IMAGE_BASE: u32 = 0x400000;
const MOVIE_TABLE: usize = 0xbe888;
const MOVIE_COUNT: usize = 119;
const RECORD_SIZE: usize = 16;

#[derive(Debug)]
pub struct HouseMovie {
    pub name: String,
    pub panel: u8,
    pub portrait: u32,
    house_type: u8,
    sound_group: u8,
}

#[derive(Clone, Copy)]
pub enum HouseCue {
    Enter,
    Room,
    Food,
    TavernRefusal,
    Training,
    NeedsExperience,
    TrainingRefusal,
    TempleRefusal,
    BankLimit,
    Departure,
    TravelRefusal,
}

impl HouseMovie {
    /// MM6 0x496520 receives cue one when the house opens.
    pub fn enter_sound(&self) -> Option<u32> {
        self.cue(HouseCue::Enter)
    }
    pub fn cue(&self, which: HouseCue) -> Option<u32> {
        use HouseCue::*;
        // Slots are local to the movie. See 0x499fb9, 0x49a197, 0x49d7df,
        // 0x49d909, 0x49dfb7, 0x49e148, 0x49e601 and 0x49f365.
        self.line(match which {
            Enter => 1,
            Room | Training | TempleRefusal | BankLimit | Departure => 2,
            Food | NeedsExperience | TravelRefusal => 3,
            TavernRefusal | TrainingRefusal => 4,
        })
    }

    fn line(&self, slot: u32) -> Option<u32> {
        (self.sound_group != 0).then_some(30000 + 100 * u32::from(self.sound_group) + slot)
    }

    /// The same numbered line has different meanings in different buildings.
    /// 0x496310 dispatches on the movie's type byte, not the house ID.
    pub fn farewell(&self, traded: bool, gold: i32) -> (Option<u32>, bool) {
        match self.house_type {
            1 | 2 | 4 if traded => (self.line(4), false),
            1 | 2 | 4 if gold > 10_000 => (self.line(3), true),
            3 | 22 if traded => (self.line(3), false),
            23 => (self.line(3), false),
            _ => (None, false),
        }
    }

    /// 0x4a5053, 0x4a520c, 0x4a5338 and 0x4a5665.
    pub fn shop_refusal(&self) -> Option<u32> {
        self.line(2)
    }

    pub fn guild_refusal(&self) -> Option<u32> {
        self.line(3)
    }
    fn load(assets: &Assets) -> Option<(HashMap<u16, Self>, super::house_services::HouseServices)> {
        let path = crate::utils::find_path_case_insensitive(assets.game_dir().parent()?, "MM6.exe")?;
        let data = std::fs::read(path).ok()?;
        if !data.starts_with(b"MZ") {
            return None;
        }
        let movies = (1..MOVIE_COUNT)
            .map(|id| Some((id as u16, Self::read(&data, id)?)))
            .collect::<Option<HashMap<_, _>>>()?;
        Some((movies, super::house_services::HouseServices::load(&data, assets)))
    }

    fn read(data: &[u8], id: usize) -> Option<Self> {
        let start = MOVIE_TABLE + id * RECORD_SIZE;
        let row = data.get(start..start + RECORD_SIZE)?;
        let offset = u32::from_le_bytes(row[..4].try_into().ok()?).checked_sub(IMAGE_BASE)? as usize;
        let name = std::ffi::CStr::from_bytes_until_nul(data.get(offset..offset + 16)?)
            .ok()?
            .to_str()
            .ok()?;
        let portrait = u32::from_le_bytes(row[8..12].try_into().ok()?);
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) || portrait > 999 {
            return None;
        }
        Some(Self {
            name: name.to_owned(),
            panel: row[4],
            portrait,
            house_type: row[12],
            sound_group: row[13],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::test_lod;

    #[test]
    fn parse_loads_houses() {
        let Some(lod) = test_lod() else {
            return;
        };
        let events = TwoDEvents::parse(&lod).unwrap();
        assert!(!events.houses.is_empty(), "2devents.txt should have house entries");
    }

    #[test]
    fn house_id_1_has_valid_fields() {
        let Some(lod) = test_lod() else {
            return;
        };
        let events = TwoDEvents::parse(&lod).unwrap();
        let house = events.houses.get(&1).expect("house id 1 should exist in MM6");
        assert!(!house.building_type.is_empty(), "building_type should not be empty");
        assert!(!house.name.is_empty(), "house name should not be empty");
        assert_eq!(house.id, 1);
    }

    #[test]
    fn house_ids_match_keys() {
        let Some(lod) = test_lod() else {
            return;
        };
        let events = TwoDEvents::parse(&lod).unwrap();
        // Every entry's id field should match its map key
        for (&key, entry) in &events.houses {
            assert_eq!(key, entry.id, "house map key and id field should match");
        }
    }
}

#[cfg(test)]
mod movie_tests {
    use super::*;
    #[test]
    fn house_audio_exit_depends_on_shop_type_trade_and_gold() {
        let mut movie = HouseMovie {
            name: "test".into(),
            panel: 0,
            portrait: 0,
            house_type: 1,
            sound_group: 33,
        };
        for kind in [1, 2, 4] {
            movie.house_type = kind;
            assert_eq!(movie.farewell(false, 10_000), (None, false));
            assert_eq!(movie.farewell(false, 10_001), (Some(33303), true));
            assert_eq!(movie.farewell(true, 1), (Some(33304), false));
        }
        for kind in [3, 22] {
            movie.house_type = kind;
            assert_eq!(movie.farewell(false, 10_001), (None, false));
            assert_eq!(movie.farewell(true, 1), (Some(33303), false));
        }
        movie.house_type = 23;
        assert_eq!(movie.farewell(false, 0), (Some(33303), false));
        movie.sound_group = 0;
        assert_eq!(movie.farewell(false, 0), (None, false));
    }

    #[test]
    fn rejects_incompatible_movie_records() {
        assert!(HouseMovie::read(b"MZ", 25).is_none());
        assert!(HouseMovie::read(&vec![0; MOVIE_TABLE + MOVIE_COUNT * RECORD_SIZE], 25).is_none());
    }

    #[test]
    #[ignore = "requires installed MM6.exe and Anims archives"]
    fn original_buildings_use_their_own_movies() {
        let Some(assets) = crate::assets::test_lod() else {
            return;
        };
        let db = TwoDEvents::parse(&assets).unwrap();
        let tavern = &db.movies[&db.houses[&92].picture_id];
        assert_eq!((&*tavern.name, tavern.panel, tavern.portrait), ("tavrich", 15, 530));
        assert_eq!(tavern.enter_sound(), Some(32001));
        let bank = &db.movies[&db.houses[&113].picture_id];
        assert_eq!((&*bank.name, bank.panel, bank.portrait), ("Bank", 6, 504));
        assert_eq!(db.movies.len(), 118);
        for id in db
            .houses
            .values()
            .map(|h| h.picture_id)
            .filter(|id| *id != 0)
            .collect::<std::collections::BTreeSet<_>>()
        {
            let movie = &db.movies[&id];
            let bytes = assets
                .get_smk(&movie.name)
                .unwrap_or_else(|_| panic!("missing movie {id} {}", movie.name));
            let mut decoder = crate::assets::SmkDecoder::new(bytes).unwrap();
            assert_eq!((decoder.width, decoder.height), (460, 344), "{}", movie.name);
            assert!(decoder.next_frame().is_some());
        }
    }
}

#[test]
fn doors_respect_midnight_and_exclusive_closing_time() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let db = assets.data().houses.as_ref().unwrap();
    let inn = &db.houses[&92];
    assert!(inn.open_at(5) && inn.open_at(23) && inn.open_at(1));
    assert!(!inn.open_at(2) && !inn.open_at(4));
    let bank = &db.houses[&113];
    assert!(!bank.open_at(8) && bank.open_at(9) && bank.open_at(16) && !bank.open_at(17));
    assert_eq!(
        bank.closed_message(&assets.data().text),
        "This place is open from 9am to 5pm"
    );
    assert!((0..24).all(|hour| db.houses[&204].open_at(hour)));
}

impl HouseEntry {
    pub fn open_at(&self, hour: u32) -> bool {
        let (open, close) = (self.open_hour, self.close_hour);
        let hour = hour as i16;
        if open < close {
            (open..close).contains(&hour)
        } else {
            hour >= open || hour < close
        }
    }

    pub fn closed_message(&self, strings: &super::global_text::GlobalText) -> String {
        use super::global_text::Label;
        let mut message = strings.get(Label::Closed).unwrap_or_default().to_owned();
        for hour in [self.open_hour, self.close_hour] {
            let suffix = if hour > 12 { Label::Pm } else { Label::Am };
            let display = if hour > 12 { hour - 12 } else { hour };
            message = message.replacen("%d", &display.to_string(), 1).replacen(
                "%s",
                strings.get(suffix).unwrap_or_default(),
                1,
            );
        }
        message
    }
}
