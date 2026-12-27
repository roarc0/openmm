//! MM6 executable stock generators, indexed by house. Only retain decoded rows.
use std::collections::HashMap;

#[derive(Default)]
pub(crate) struct StockTables(HashMap<u32, Vec<Generator>>);

pub(crate) enum Generator {
    Equipment { level: u8, kinds: [u8; 4] },
    Magic(u8),
    General { level: u8, items: [u16; 6] },
    Books { first: usize, schools: usize, count: usize },
}

impl StockTables {
    pub fn read(data: &[u8]) -> Self {
        let mut table = Self::default();
        for house in (1..=47).chain(119..=140) {
            let rows = match house {
                1..=14 | 29..=41 => 2,
                15..=28 => 4,
                _ => 1,
            };
            if let Some(generators) = (0..rows)
                .map(|i| Generator::read(data, house, i))
                .collect::<Option<Vec<_>>>()
            {
                table.0.insert(house, generators);
            }
        }
        table
    }

    pub fn get(&self, house: u32, special: bool, slot: usize) -> Option<&Generator> {
        let rows = self.0.get(&house)?;
        let index = if rows.len() == 4 {
            2 * usize::from(special) + usize::from(slot >= 4)
        } else {
            usize::from(special)
        };
        rows.get(index)
    }
}

impl Generator {
    fn read(data: &[u8], house: u32, row: usize) -> Option<Self> {
        let word = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?));
        let level = |at| u8::try_from(word(at)?).ok().filter(|n| (1..=6).contains(n));
        let h = house as usize;
        match house {
            1..=28 => {
                let at = if house < 15 {
                    0xc43dc + (h - 1) * 10 + row * 0x21c
                } else {
                    0xc4468 + ((h - 15) * 2 + row % 2) * 10 + row / 2 * 0x21c
                };
                let mut kinds = [0; 4];
                for (i, k) in kinds.iter_mut().enumerate() {
                    *k = u8::try_from(word(at + 2 + i * 2)?).ok()?;
                }
                Some(Self::Equipment {
                    level: level(at)?,
                    kinds,
                })
            }
            29..=41 => Some(Self::Magic(level(0xc4580 + 2 * (h - 29) + row * 0x21c)?)),
            42..=47 => {
                let at = 0xc459c + (h - 42) * 14;
                let mut items = [0; 6];
                for (i, id) in items.iter_mut().enumerate() {
                    *id = word(at + 2 + i * 2)?;
                }
                Some(Self::General {
                    level: level(at)?,
                    items,
                })
            }
            119..=140 => {
                let count = usize::from(word(0xc48b0 + (h - 119) * 2)?);
                if !(1..=11).contains(&count) {
                    return None;
                }
                let (first, schools) = match house {
                    137 | 138 => (0, 4),
                    139 | 140 => (4, 3),
                    _ => ((h - 119) / 2, 1),
                };
                Some(Self::Books { first, schools, count })
            }
            _ => None,
        }
    }
}
