//! Patch existing native slots only. Never infer a writable offset from a name scan.
use super::{file::SaveFile, inventory::chest::Chest};
use crate::assets::{
    actor_enums::{AIState, ActorAnimation},
    ddm::{ACTOR_SIZE_MM6, Ddm},
    dlv::Dlv,
    lod_data::{CompressionKind, LodData},
    zlib,
};
use std::{error::Error, path::Path};

pub struct ActorUpdate {
    pub slot: usize,
    pub hp: i16,
    /// Native X, Y, Z at the feet.
    pub position: [i16; 3],
    pub alerted: bool,
    pub removed: bool,
}

/// One decompression and one archive replacement per map, even if a fight
/// and a chest interaction both changed the same DDM or DLV.
#[derive(Default)]
pub struct MapUpdates<'a> {
    pub actors: Vec<ActorUpdate>,
    pub chests: Vec<(u8, &'a Chest)>,
}

impl SaveFile {
    /// Preserve the source delta header convention and publish all chunks atomically.
    pub fn publish_checkpoint(
        self,
        dest: &Path,
        chunks: &[(&str, Vec<u8>)],
        maps: std::collections::BTreeMap<&str, MapUpdates<'_>>,
    ) -> Result<(), Box<dyn Error>> {
        let deltas: Vec<_> = maps
            .into_iter()
            .filter_map(|(map, updates)| {
                let (stem, ext) = map.rsplit_once('.')?;
                let name = match ext {
                    "odm" => format!("{stem}.ddm"),
                    "blv" => format!("{stem}.dlv"),
                    _ => return None,
                };
                let raw = self.lod.get_file_case_insensitive(&name)?;
                let bytes = patch(&raw, ext == "blv", &updates.actors, &updates.chests)?;
                Some((name, bytes))
            })
            .collect();
        if deltas.is_empty() {
            return self.publish(dest, chunks);
        }
        let mut all = chunks.to_vec();
        all.extend(deltas.iter().map(|(name, data)| (name.as_str(), data.clone())));
        self.publish(dest, &all)
    }
}

fn patch(raw: &[u8], indoor: bool, updates: &[ActorUpdate], chests: &[(u8, &Chest)]) -> Option<Vec<u8>> {
    let LodData { kind, mut data } = LodData::try_from(raw).ok()?;
    let offset = if indoor {
        Dlv::ACTOR_COUNT_OFFSET
    } else {
        Ddm::outdoor_actor_offset(&data)?
    };
    let count = u32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as usize;
    let records = data
        .get_mut(offset + 4..)?
        .get_mut(..count.checked_mul(ACTOR_SIZE_MM6)?)?;
    for update in updates {
        if update.slot >= count {
            return None;
        }
        let start = update.slot * ACTOR_SIZE_MM6;
        let row = &mut records[start..start + ACTOR_SIZE_MM6];
        row[0x28..0x2a].copy_from_slice(&update.hp.to_le_bytes());
        for (field, coord) in row[0x7e..0x84].as_chunks_mut::<2>().0.iter_mut().zip(update.position) {
            field.copy_from_slice(&coord.to_le_bytes());
        }
        if update.alerted {
            row[0x3e] = 4;
        }
        if update.removed || update.hp == 0 {
            let state = if update.removed {
                AIState::Removed
            } else {
                AIState::Dead
            };
            row[0xa0..0xa2].copy_from_slice(&(state as u16).to_le_bytes());
            row[0xa2..0xa4].copy_from_slice(&(ActorAnimation::Dead as u16).to_le_bytes());
        }
    }
    for &(id, chest) in chests {
        // Older OpenMM saves may have only the anchor and no secondary
        // links. Keep their original native row and authoritative RON.
        chest.patch_native(&mut data, !indoor, id);
    }
    match kind {
        CompressionKind::None => Some(data),
        CompressionKind::Zlib48 => None,
        CompressionKind::Zlib8 => {
            let total = u32::from_le_bytes(raw[..4].try_into().ok()?) as usize == raw.len();
            let payload = zlib::compress(&data);
            let len = payload.len() + if total { 8 } else { 0 };
            let mut out = raw[..8].to_vec();
            out[..4].copy_from_slice(&u32::try_from(len).ok()?.to_le_bytes());
            out.extend(payload);
            Some(out)
        }
    }
}

#[test]
fn indoor_slot_update_rejects_truncation_and_preserves_tail() {
    let count = Dlv::ACTOR_COUNT_OFFSET;
    let mut bytes = vec![0; count + 4 + ACTOR_SIZE_MM6];
    bytes[count] = 1;
    let update = ActorUpdate {
        slot: 0,
        hp: 0,
        position: [1, -2, 3],
        removed: true,
        alerted: false,
    };
    let changes = std::slice::from_ref(&update);
    assert!(patch(&bytes[..bytes.len() - 1], true, changes, &[]).is_none());
    bytes.extend([0xaa, 0xbb]);
    let changed = patch(&bytes, true, changes, &[]).unwrap();
    assert!(changed.ends_with(&[0xaa, 0xbb]));
    assert_eq!(
        Dlv::parse_actors(&changed).unwrap()[0].ai_state,
        AIState::Removed as u16
    );
    assert!(patch(&bytes, true, &[ActorUpdate { slot: 1, ..update }], &[]).is_none());
}
