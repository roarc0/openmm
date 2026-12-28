//! Native MM6 map deltas. Never infer a writable offset from a name scan.
use super::inventory::ground::export::GroundUpdate;
use super::{file::SaveFile, inventory::chest::Chest};
use crate::assets::monsters::combat::Choice;
use crate::assets::{
    actor_enums::{AIState, ActorAnimation},
    ddm::{ACTOR_SIZE_MM6, Ddm},
    dlv::Dlv,
    lod_data::{CompressionKind, LodData},
};
use std::{error::Error, path::Path};

#[derive(Default)]
pub struct ActionUpdate {
    pub recovery: u32,
    pub winding: Option<Choice>,
    pub remaining: u16,
    pub recoil: u16,
}

impl ActionUpdate {
    fn apply(&self, row: &mut [u8]) {
        let recovery = self.recovery.min(i32::MAX as u32);
        row[0x6c..0x70].copy_from_slice(&recovery.to_le_bytes());
        let old = AIState::from_u16(u16::from_le_bytes([row[0xa0], row[0xa1]]));
        let (state, animation, remaining) = match self.winding {
            Some(Choice::Spell) => (AIState::AttackingRanged3, ActorAnimation::AtkRanged, self.remaining),
            Some(Choice::Primary) if row[0x46] != 0 => {
                (AIState::AttackingRanged1, ActorAnimation::AtkRanged, self.remaining)
            }
            Some(Choice::Secondary) if row[0x4c] != 0 => {
                (AIState::AttackingRanged2, ActorAnimation::AtkRanged, self.remaining)
            }
            Some(_) => (AIState::AttackingMelee, ActorAnimation::AtkMelee, self.remaining),
            None if self.recoil > 0 => (AIState::Stunned, ActorAnimation::GotHit, self.recoil),
            // Do not replay an attack from the source archive after it landed.
            None if matches!(
                old,
                Some(
                    AIState::AttackingMelee
                        | AIState::AttackingRanged1
                        | AIState::AttackingRanged2
                        | AIState::AttackingRanged3
                        | AIState::Stunned
                )
            ) =>
            {
                (AIState::Standing, ActorAnimation::Standing, 0)
            }
            None => return,
        };
        let duration = if old == Some(state) {
            u16::from_le_bytes([row[0x90], row[0x91]]).max(remaining)
        } else {
            remaining
        };
        row[0x90..0x92].copy_from_slice(&duration.to_le_bytes());
        row[0xa8..0xac].copy_from_slice(&u32::from(duration - remaining).to_le_bytes());
        row[0xa0..0xa2].copy_from_slice(&(state as u16).to_le_bytes());
        row[0xa2..0xa4].copy_from_slice(&(animation as u16).to_le_bytes());
    }
}

pub struct ActorUpdate {
    pub slot: usize,
    pub hp: i16,
    /// Native X, Y, Z at the feet.
    pub position: [i16; 3],
    pub alerted: bool,
    pub removed: bool,
    pub reanimated: bool,
    pub action: ActionUpdate,
}

/// One decompression and one archive replacement per map, even if a fight
/// and a chest interaction both changed the same DDM or DLV.
#[derive(Default)]
pub struct MapUpdates<'a> {
    pub actors: Vec<ActorUpdate>,
    pub ground: Option<&'a GroundUpdate>,
    pub outlines: Option<&'a super::exploration::IndoorExploration>,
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
        let mut deltas = Vec::new();
        for (map, updates) in maps {
            let Some((stem, ext)) = map.rsplit_once('.') else {
                continue;
            };
            let name = match ext {
                "odm" => format!("{stem}.ddm"),
                "blv" => format!("{stem}.dlv"),
                _ => continue,
            };
            let bytes = self.lod.member(&name).and_then(|raw| {
                patch(
                    raw,
                    ext == "blv",
                    &updates.actors,
                    &updates.chests,
                    updates.outlines,
                    updates.ground,
                )
            });
            if let Some(bytes) = bytes {
                deltas.push((name, bytes));
            } else if updates.ground.is_some() {
                // A session that references an unpublished suffix could hide unrelated objects.
                return Err(format!("invalid ground object delta for {map}").into());
            }
        }
        let mut all = super::snapshot::borrowed(chunks);
        all.extend(deltas.iter().map(|(name, data)| (name.as_str(), data.as_slice())));
        self.publish_borrowed(dest, &all)
    }
}

fn patch(
    raw: &[u8],
    indoor: bool,
    updates: &[ActorUpdate],
    chests: &[(u8, &Chest)],
    outlines: Option<&super::exploration::IndoorExploration>,
    ground: Option<&GroundUpdate>,
) -> Option<Vec<u8>> {
    let LodData { kind, mut data } = LodData::try_from(raw).ok()?;
    let offset = if indoor {
        if let Some(mask) = outlines {
            mask.write_plane(&mut data)?;
        }
        Dlv::ACTOR_COUNT_OFFSET
    } else {
        Ddm::outdoor_actor_offset(&data)?
    };
    let count = u32::from_le_bytes(data.get(offset..offset + 4)?.try_into().ok()?) as usize;
    let records = data
        .get_mut(offset + 4..)?
        .get_mut(..count.checked_mul(ACTOR_SIZE_MM6)?)?;
    apply_updates(records, updates)?;
    for &(id, chest) in chests {
        // Older OpenMM saves may have only the anchor and no secondary
        // links. Keep their original native row and authoritative RON.
        chest.patch_native(&mut data, !indoor, id);
    }
    if let Some(ground) = ground {
        ground.apply(&mut data)?;
    }
    if matches!(kind, CompressionKind::None) {
        return Some(data);
    }
    LodData { kind, data }.pack_like(raw).ok()
}

fn apply_updates(records: &mut [u8], updates: &[ActorUpdate]) -> Option<()> {
    let count = records.len() / ACTOR_SIZE_MM6;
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
        if update.reanimated {
            // Spell 89 clears the five treasure fields, leaving level and flight alone.
            row[0x36..0x3b].fill(0);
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
        } else {
            update.action.apply(row);
        }
    }
    Some(())
}

mod population;
pub use population::Population;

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
        reanimated: false,
        action: ActionUpdate::default(),
        alerted: false,
    };
    let treasure = count + 4 + 0x35;
    bytes[treasure..treasure + 7].fill(1);
    let changes = std::slice::from_ref(&update);
    assert!(patch(&bytes[..bytes.len() - 1], true, changes, &[], None, None).is_none());
    bytes.extend([0xaa, 0xbb]);
    let mut mask = super::exploration::IndoorExploration::default();
    mask.reveal(13);
    let changed = patch(&bytes, true, changes, &[], Some(&mask), None).unwrap();
    assert_eq!(changed[9], 4);
    assert_eq!(&changed[treasure..treasure + 7], &[1; 7]);
    let raised = ActorUpdate {
        reanimated: true,
        hp: 10,
        removed: false,
        action: ActionUpdate::default(),
        ..update
    };
    let raised = patch(&bytes, true, &[raised], &[], None, None).unwrap();
    assert_eq!(&raised[treasure..treasure + 7], &[1, 0, 0, 0, 0, 0, 1]);
    assert!(changed.ends_with(&[0xaa, 0xbb]));
    assert_eq!(
        Dlv::parse_actors(&changed).unwrap()[0].ai_state,
        AIState::Removed as u16
    );
    assert!(patch(&bytes, true, &[ActorUpdate { slot: 1, ..update }], &[], None, None).is_none());
}

#[test]
fn native_cast_round_trip_counts_down_and_clears_after_release() {
    use crate::assets::provider::actors::SavedAction;
    let offset = Dlv::ACTOR_COUNT_OFFSET;
    let mut bytes = vec![0; offset + 4 + ACTOR_SIZE_MM6];
    bytes[offset] = 1;
    let row = &mut bytes[offset + 4..];
    row[0xa0] = 13;
    row[0x90] = 96;
    let action = ActionUpdate {
        winding: Some(Choice::Spell),
        remaining: 21,
        recovery: 234,
        recoil: 0,
    };
    action.apply(row);
    let read = |b: &[u8]| SavedAction::read(&Dlv::parse_actors(b).unwrap()[0]).unwrap();
    let saved = read(&bytes);
    assert_eq!(
        (saved.state, saved.remaining, saved.recovery),
        (AIState::AttackingRanged3, 21, 234)
    );
    assert_eq!(bytes[offset + 4 + 0xa8], 75);
    ActionUpdate {
        recovery: 213,
        ..Default::default()
    }
    .apply(&mut bytes[offset + 4..]);
    let saved = read(&bytes);
    assert_eq!(
        (saved.state, saved.remaining, saved.recovery),
        (AIState::Standing, 0, 213)
    );
}
