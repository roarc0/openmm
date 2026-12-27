//! Read-only VII/VIII outdoor placements. Fixed actors and objects live in
//! the DDM. ODM points describe encounter groups, not individual actors.
use super::{Game, mm7, mm8};
use byteorder::{ByteOrder, LittleEndian as Le};
use std::error::Error;

pub(super) struct Layout {
    pub actor_size: usize,
    pub monster_id: usize,
    pub position: usize,
    pub monster_size: usize,
}

pub(super) fn layout(game: Game) -> Option<&'static Layout> {
    match game {
        Game::Mm6 => None,
        Game::Mm7 => Some(&mm7::POPULATION),
        Game::Mm8 => Some(&mm8::POPULATION),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Visual {
    Decoration(u16),
    Actor(u16),
    Object(u16),
}

#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub visual: Visual,
    pub position: [i32; 3],
    pub heading: u16,
    pub encounter: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Spawn {
    pub position: [i32; 3],
    pub kind: u16,
    pub slot: u16,
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], Box<dyn Error>> {
    Ok(input.split_off(..len).ok_or("truncated outdoor population")?)
}
fn records<'a>(input: &mut &'a [u8], stride: usize) -> Result<&'a [u8], Box<dyn Error>> {
    let count = Le::read_u32(take(input, 4)?) as usize;
    take(input, count.checked_mul(stride).ok_or("outdoor count overflow")?)
}
fn position(r: &[u8]) -> [i32; 3] {
    [0, 4, 8].map(|i| Le::read_i32(&r[i..]))
}

pub(super) fn spawns(mut tail: &[u8]) -> Result<Vec<Spawn>, Box<dyn Error>> {
    records(&mut tail, 2)?; // variable object ID list
    take(&mut tail, crate::odm::ODM_AREA * 4)?; // per-cell offsets
    Ok(records(&mut tail, 24)?
        .as_chunks::<24>()
        .0
        .iter()
        .map(|r| Spawn {
            position: position(r),
            kind: Le::read_u16(&r[14..]),
            slot: Le::read_u16(&r[16..]),
        })
        .collect())
}

pub(super) fn fixed(
    layout: &Layout,
    mut data: &[u8],
    faces: usize,
    decorations: usize,
) -> Result<Vec<Placement>, Box<dyn Error>> {
    take(&mut data, 40 + 2 * 968)?; // header and exploration grids
    take(&mut data, faces.checked_mul(4).ok_or("face count overflow")?)?;
    take(
        &mut data,
        decorations.checked_mul(2).ok_or("decoration count overflow")?,
    )?;
    let mut result = Vec::new();
    for row in records(&mut data, layout.actor_size)?.chunks_exact(layout.actor_size) {
        let id = Le::read_u16(&row[layout.monster_id..]);
        if id == 0 {
            continue;
        }
        let pos = &row[layout.position..];
        result.push(Placement {
            visual: Visual::Actor(id),
            position: [0, 2, 4].map(|i| Le::read_i16(&pos[i..]) as i32),
            heading: Le::read_u16(&pos[12..]),
            encounter: false,
        });
    }
    for row in records(&mut data, 112)?.as_chunks::<112>().0 {
        let id = Le::read_u16(&row[2..]);
        if id == 0 {
            continue;
        }
        result.push(Placement {
            visual: Visual::Object(id),
            position: position(&row[4..]),
            heading: 0,
            encounter: false,
        });
    }
    Ok(result)
}

/// The viewer displays one representative per encounter marker. Slots 1–3
/// use the first tier. Higher slots select a tier and one of the same pools.
/// No random roll or party state is involved.
pub(super) fn preview_encounters(
    map: &super::outdoor::Outdoor,
    monsters: &[&[u8]],
    layout: &Layout,
    placements: &mut Vec<Placement>,
    missing: &mut Vec<String>,
) {
    let Some(groups) = &map.encounters else {
        return;
    };
    let ids: std::collections::HashMap<_, _> = monsters
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let text = &row[20..layout.monster_size - 100];
            let key = String::from_utf8_lossy(text.split(|b| *b == 0).next().unwrap_or_default())
                .trim()
                .to_ascii_lowercase();
            (key, i + 1)
        })
        .collect();
    for point in map.spawns.iter().filter(|s| s.kind == 3 && (1..=12).contains(&s.slot)) {
        let slot = usize::from(point.slot - 1);
        let tier = ['a', 'a', 'b', 'c'][slot / 3];
        let key = format!("{} {tier}", groups[slot % 3]);
        if let Some(&id) = ids.get(&key)
            && let Ok(id) = u16::try_from(id)
        {
            placements.push(Placement {
                visual: Visual::Actor(id),
                position: point.position,
                heading: 0,
                encounter: true,
            });
        } else {
            missing.push(key);
        }
    }
}

#[test]
fn truncated_tables_do_not_read_through_to_the_next_section() {
    assert!(spawns(&u32::MAX.to_le_bytes()).is_err());
    let mut data = vec![0; 1976 + 4];
    data[1976] = 1;
    assert!(fixed(&mm7::POPULATION, &data, 0, 0).is_err());
    assert!(fixed(&mm8::POPULATION, &data, 0, 0).is_err());
}
