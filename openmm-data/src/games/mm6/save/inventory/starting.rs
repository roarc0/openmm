//! MM6 quick party (485540) and character creation (4528D3).
use super::*;
use crate::{Assets, assets::global_text::Label};

#[cfg(test)]
mod tests {
    use super::equipment::Slot;
    use super::*;

    #[test]
    #[ignore = "requires installed MM6"]
    fn native_starters() {
        let Some(assets) = crate::assets::test_lod() else {
            return;
        };
        for quick in [true, false] {
            let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
            party.characters[0].skills[12] = 1;
            party.give_starting_equipment(&assets, quick, |_| 0).unwrap();
            let party = SaveParty::parse(&party.to_bytes());
            let first = &party.characters[0];
            assert_eq!(first.equipped(Slot::MainHand), Some(if quick { 1 } else { 58 }));
            assert_eq!(first.pack_item(0).unwrap().id, 120);
            assert!(first.pack_item(0).unwrap().identified());
            assert!(first.item_ids().any(|id| id == 505));
            assert!(!party.characters[1].item_ids().any(|id| id == 505));
            assert_eq!(first.birth_year, 1144);
            assert_ne!(first.raw[ITEMS + 4], 0, "lowest bonus roll enchants the ring");
            if quick {
                assert_eq!(first.pack_item(1).unwrap().id, 345);
                assert_eq!(first.pack_item_at(16).unwrap().cell, 1);
                assert_eq!(first.pack_item(3).unwrap().id, 505);
                assert!(first.pack_item_at(5).is_none());
                assert_eq!(first.equipped(Slot::Armor), Some(71));
                assert_eq!(party.characters[1].equipped(Slot::Bow), Some(47));
                assert!(party.characters[3].knows_spell(1));
                assert!(party.characters[3].sp > 0);
            } else {
                assert_eq!(first.resistances[4], 10);
                assert!(first.item_ids().any(|id| id == 301));
                assert!(first.knows_spell(1));
            }
        }
    }
}

// Class, face, native stat order, four trained skills.
type Starter = (Label, u8, u8, [i16; 7], [usize; 4]);
const QUICK: [Starter; 4] = [
    (Label::Roderick, 9, 0, [17, 5, 15, 15, 13, 15, 6], [1, 8, 10, 16]),
    (Label::Alexis, 12, 11, [14, 15, 5, 15, 13, 17, 6], [3, 5, 13, 26]),
    (Label::Serena, 3, 9, [11, 7, 17, 15, 11, 13, 12], [6, 17, 18, 25]),
    (Label::Zoltan, 6, 7, [11, 17, 7, 15, 13, 13, 9], [2, 12, 14, 25]),
];
/// 485FD7–4861A6 sets the same names, classes and faces as Quick Start.
/// The editable party has separate attributes and only two fixed skills.
pub fn creation_roster() -> [(Label, u8, u8); 4] {
    QUICK.map(|(name, class, face, _, _)| (name, class, face))
}

/// MM6.exe 4848D8 starts with 50 and sums each base minus current stat.
pub const CREATION_POINTS: u8 = 50;

/// 4C2668 stores Accuracy then Speed in display order. 483DE6–483DFA
/// writes those bytes to +28 and +24 respectively in the character record.
pub fn creation_attributes(class: u8) -> Option<[i16; 7]> {
    let mut stats = [
        [14, 7, 7, 14, 11, 11, 9],
        [7, 9, 14, 11, 11, 7, 14],
        [7, 14, 9, 11, 7, 14, 11],
        [14, 7, 14, 11, 11, 9, 7],
        [9, 14, 7, 11, 14, 11, 7],
        [7, 14, 14, 11, 7, 11, 9],
    ]
    .get(usize::from(class / 3))
    .copied()?;
    stats.swap(4, 5);
    Some(stats)
}

// 452B4C: skill-indexed jump table. Utility skills handled separately below.
const TRAINING: [u16; 19] = [
    61, 1, 15, 23, 31, 47, 50, 0, 84, 66, 71, 76, 301, 312, 323, 334, 345, 356, 367,
];

impl SaveParty {
    /// Populate four fresh characters, preserving custom choices. Roll returns a
    /// value in 0..bound. Missing assets must never leave a partial party.
    pub fn give_starting_equipment(
        &mut self,
        assets: &Assets,
        quick: bool,
        mut roll: impl FnMut(usize) -> usize,
    ) -> Result<(), String> {
        let data = assets.data();
        let lod = assets.lod();
        let db = data.items_table.as_ref().ok_or("Missing ITEMS.TXT")?;
        let mut characters = self.characters.clone();
        for (index, c) in characters.iter_mut().enumerate() {
            if quick {
                let (name, class, face, stats, skills) = QUICK[index];
                c.name = data
                    .text
                    .get(name)
                    .ok_or("Missing default name in GLOBAL.TXT")?
                    .to_owned();
                c.face = face;
                c.sex = u8::from(face > 7);
                c.class = class;
                c.base_stats = stats;
                c.skills.fill(0);
                for skill in skills {
                    c.skills[skill] = 1;
                }
            }
            c.level = 1;
            c.experience = 251 + roll(100) as i64;
            c.birth_year = 1144 - roll(6) as i32;
            if c.class == 0 {
                c.resistances[4] = 10;
            }
            c.initialize_spells();
            // Quick Start 0x4857D3 and custom creation 0x4528C2 both call
            // 0x448790 with level 2, category 40, then link the first grid cell.
            let ring = super::rewards::treasure(assets, 2, 40, &mut roll).ok_or("Missing level 2 ring")?;
            let mut record = [0; ITEM_SIZE];
            record[..2].copy_from_slice(&ring.to_le_bytes());
            record[FLAGS] = 1;
            super::magic::roll_treasure_bonus(
                &mut record,
                assets,
                db.get(ring).ok_or("Missing ring data")?,
                2,
                &mut roll,
            )
            .ok_or("Missing starter ring bonus data")?;
            c.insert_item(&record, (1, 1)).ok_or("No room for starter ring")?;
            let skills = c.skills;
            let mut give = |id: u16, wear: bool| -> Result<(), String> {
                let info = db.get(id).ok_or_else(|| format!("Missing starter item {id}"))?;
                let icon = lod
                    .item_icon(&info.pic_file)
                    .ok_or_else(|| format!("Missing icon {}", info.pic_file))?;
                let mut record = [0; ITEM_SIZE];
                record[..2].copy_from_slice(&id.to_le_bytes());
                record[20] = 1;
                c.insert_item(&record, Stock::footprint(icon.width(), icon.height()))
                    .ok_or("No room for starter item")?;
                if wear {
                    let item = (0..COLS * ROWS)
                        .filter_map(|cell| c.pack_item(cell))
                        .find(|x| x.id == id)
                        .ok_or("Missing inserted gear")?;
                    c.equip(item, db, None)
                        .map_err(|why| format!("Cannot equip starter {id}: {why:?}"))?;
                }
                Ok(())
            };
            if !quick {
                give(58, true)?;
            }
            for (skill, rank) in skills.into_iter().enumerate() {
                if rank == 0 {
                    continue;
                }
                match skill {
                    21 | 23 | 25..=27 | 29 | 30 => {
                        give(163, false)?;
                        give(160 + roll(3) as u16, false)?;
                    }
                    _ => {
                        if let Some(&id) = TRAINING.get(skill).filter(|&&id| id != 0) {
                            give(id, quick && skill < 12)?;
                        }
                    }
                }
            }
            if index == 0 {
                give(505, false)?;
            }
            if let Some((hp, sp)) = data.growth.as_ref().and_then(|g| g.maxima(c)) {
                c.hp = i32::from(hp);
                c.sp = i32::from(sp);
            }
        }
        self.characters = characters;
        Ok(())
    }
}
