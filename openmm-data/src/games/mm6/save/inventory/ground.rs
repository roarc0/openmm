//! MM6 map deltas store sprite objects between the actors and chests.
use crate::{Assets, save::SaveFile, utils::MapName};

pub(super) fn delta_name(map: &MapName) -> String {
    let file = map.filename();
    let stem = file.split('.').next().unwrap_or(&file);
    format!("{stem}.{}", if map.is_outdoor() { "ddm" } else { "dlv" })
}

pub(super) fn read(data: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(data.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
}

pub(super) fn objects(data: &[u8], outdoors: bool) -> Option<std::ops::Range<usize>> {
    let actors: usize = if outdoors { 1944 } else { 883 };
    let at = (actors + 4).checked_add(read(data, actors)?.checked_mul(548)?)?;
    let size = read(data, at)?.checked_mul(100)?;
    let range = at + 4..(at + 4).checked_add(size)?;
    data.get(range.clone())?;
    Some(range)
}

pub(super) fn delta(a: &Assets, save: Option<&SaveFile>, map: &MapName) -> Option<Vec<u8>> {
    let name = delta_name(map);
    save.and_then(|s| s.get_file_ci(&name))
        .or_else(|| a.get_decompressed(format!("games/{name}")).ok())
}

#[derive(Debug)]
pub struct Pickup {
    pub slot: usize,
    pub sprite: i16,
    pub item: u16,
    pub position: [i32; 3],
}

pub fn pickups(a: &Assets, save: Option<&SaveFile>, map: &MapName) -> Option<Vec<Pickup>> {
    let data = delta(a, save, map)?;
    Some(
        data[objects(&data, map.is_outdoor())?]
            .as_chunks::<100>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(slot, row)| {
                let sprite = i16::from_le_bytes(row[..2].try_into().ok()?);
                let item = u16::try_from(read(row, 36)?).ok()?;
                // A cleared descriptor marks a removed object. Keep original slot numbering.
                if sprite <= 0 || row[2..4] == [0, 0] || item == 0 {
                    return None;
                }
                Some(Pickup {
                    slot,
                    sprite,
                    item,
                    position: [read(row, 4)? as i32, read(row, 8)? as i32, read(row, 12)? as i32],
                })
            })
            .collect(),
    )
}

#[test]
fn stable_shoes_and_reagents() {
    let Some(a) = crate::test_lod() else { return };
    let rows = pickups(&a, None, &MapName::try_from("oute3.odm").unwrap()).unwrap();
    assert_eq!(rows.len(), 42);
    assert_eq!(rows.iter().filter(|r| matches!(r.item, 160..=162)).count(), 38);
    assert_eq!(rows[38].position, [-11272, -8968, 160]);
    assert_eq!(rows[39].position, [-10616, -8944, 160]);
    for r in rows {
        if r.slot >= 38 {
            assert_eq!(r.item, 463);
        }
        let obj = a.data().projectiles.get(r.sprite).unwrap();
        assert!(!obj.flags.contains(crate::assets::dobjlist::ObjectDescFlags::NO_PICKUP));
        let f = &obj.frames(&a.data().dsft)[0];
        let name = f.projectile_sprite(false).unwrap();
        assert!(
            a.lod().sprite_with_palette(&name, f.palette_id as u16).is_some(),
            "{name}"
        );
    }
}
