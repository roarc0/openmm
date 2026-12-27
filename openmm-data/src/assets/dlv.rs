use byteorder::{LittleEndian, ReadBytesExt};
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::io::Cursor;

use crate::Assets;
use crate::LodSerialise;
use crate::assets::blv::{BlvDoor, DoorState};
use crate::assets::ddm::{Ddm, DdmActor};
use crate::assets::lod_data::LodData;

fn skip_slice(offset: &mut usize, count: usize) {
    *offset += count;
}

/// Parsed DLV (indoor) delta file. The indoor equivalent of DDM.
///
/// MM6 stores 8 bytes of map state and 875 bytes of explored outlines,
/// then a counted actor table. Door metadata comes from the matching BLV.
#[derive(Debug, Serialize, Deserialize)]
pub struct Dlv {
    pub actors: Vec<DdmActor>,
    pub doors: Vec<BlvDoor>,
}

/// Door header size: 80 bytes.
const DOOR_HEADER_SIZE: usize = 80;

impl Dlv {
    /// Parse a DLV file from a LOD archive.
    ///
    /// `door_count` and `doors_data_size` come from the BLV header, since
    /// the DLV door sections have NO count prefix — they are "presized"
    /// using metadata from the BLV file.
    pub fn new(assets: &Assets, map_name: &str, door_count: u32, doors_data_size: i32) -> Result<Self, Box<dyn Error>> {
        let dlv_name = map_name
            .rsplit_once('.')
            .map(|(base, _)| format!("{}.dlv", base))
            .unwrap_or_else(|| format!("{}.dlv", map_name));

        let raw = assets.get_bytes(format!("games/{}", dlv_name))?;
        let data = LodData::try_from(raw.as_slice())?;
        let actors = Self::parse_actors(&data.data)?;

        // Locate doors by scanning for valid door headers.
        // A valid door header has: door_id > 0, move_length > 0, speed > 0, num_vertices > 0.
        // Door headers are contiguous (door_count × 80 bytes), followed by doorsData.
        let dc = door_count as usize;
        let doors = if dc > 0 && doors_data_size > 0 {
            Self::scan_doors(&data.data, dc, doors_data_size)
        } else {
            Vec::new()
        };

        Ok(Dlv { actors, doors })
    }

    /// MM6.exe 0x44FA2E..0x44FA76 writes the count at 8 + 0x36B, then
    /// the same packed records as outdoors. The count is unaligned.
    pub(crate) const ACTOR_COUNT_OFFSET: usize = 8 + 0x36B;

    pub(crate) fn parse_actors(data: &[u8]) -> Result<Vec<DdmActor>, Box<dyn Error>> {
        let mut cursor = Cursor::new(data);
        cursor.set_position(Self::ACTOR_COUNT_OFFSET as u64);
        let count = cursor.read_u32::<LittleEndian>()? as usize;
        let actors = Ddm::parse_actors_at(data, cursor.position() as usize, count);
        if actors.len() != count {
            return Err("Invalid or truncated DLV actor table".into());
        }
        Ok(actors)
    }

    /// Scan the DLV data for door headers by finding a valid door and verifying
    /// it's part of a contiguous 80-byte-aligned array.
    fn scan_doors(data: &[u8], door_count: usize, doors_data_size: i32) -> Vec<BlvDoor> {
        let mut best_start: Option<usize> = None;

        // Scan for valid door headers and verify array alignment
        for offset in 0..data.len().saturating_sub(DOOR_HEADER_SIZE) {
            if !Self::is_valid_door_header(data, offset) {
                continue;
            }

            // Found a candidate. Compute potential array start by trying each slot index.
            for slot in 0..door_count {
                let array_start = offset.checked_sub(slot * DOOR_HEADER_SIZE);
                let Some(start) = array_start else { continue };

                // Verify: the array should fit door_count × 80 bytes + doorsData
                let array_end = start + door_count * DOOR_HEADER_SIZE;
                let total_end = array_end + doors_data_size as usize;
                if total_end > data.len() {
                    continue;
                }

                // Count how many slots in this array have valid door headers
                let valid_count = (0..door_count)
                    .filter(|&s| Self::is_valid_door_header(data, start + s * DOOR_HEADER_SIZE))
                    .count();

                // Also check that the doorsData blob has non-zero entries
                let data_nonzero = (0..((doors_data_size / 2) as usize).min(100)).any(|i| {
                    let off = array_end + i * 2;
                    off + 2 <= data.len() && read_u16(data, off) != 0
                });

                if valid_count >= 1 && data_nonzero {
                    best_start = Some(start);
                    break;
                }
            }

            if best_start.is_some() {
                break;
            }
        }

        let Some(array_start) = best_start else {
            // No valid doors found — return empty doors for all slots
            return (0..door_count)
                .map(|_| BlvDoor {
                    attributes: 0,
                    door_id: 0,
                    direction: [0.0; 3],
                    move_length: 0,
                    open_speed: 0,
                    close_speed: 0,
                    vertex_ids: Vec::new(),
                    face_ids: Vec::new(),
                    x_offsets: Vec::new(),
                    y_offsets: Vec::new(),
                    z_offsets: Vec::new(),
                    delta_us: Vec::new(),
                    delta_vs: Vec::new(),
                    state: DoorState::Open,
                })
                .collect();
        };

        // Parse door headers from the array start
        let mut door_headers = Vec::with_capacity(door_count);
        let mut offset = array_start;
        for _ in 0..door_count {
            if offset + DOOR_HEADER_SIZE > data.len() {
                break;
            }
            if let Ok(header) = parse_door_header(data, offset) {
                door_headers.push(header);
            }
            offset += DOOR_HEADER_SIZE;
        }

        // Parse doorsData blob right after the door headers
        let doors_data_i16_count = (doors_data_size / 2) as usize;
        if offset + doors_data_i16_count * 2 > data.len() {
            return partition_door_data(door_headers, &Vec::new());
        }
        let mut doors_data = Vec::with_capacity(doors_data_i16_count);
        let mut cursor = Cursor::new(&data[offset..offset + doors_data_i16_count * 2]);
        for _ in 0..doors_data_i16_count {
            if let Ok(v) = cursor.read_i16::<LittleEndian>() {
                doors_data.push(v);
            } else {
                break;
            }
        }

        partition_door_data(door_headers, &doors_data)
    }

    fn is_valid_door_header(data: &[u8], offset: usize) -> bool {
        if offset + DOOR_HEADER_SIZE > data.len() {
            return false;
        }
        let door_id = read_u32(data, offset + 4);
        if door_id == 0 || door_id > 200 {
            return false;
        }
        let move_length = read_i32(data, offset + 24);
        let open_speed = read_i32(data, offset + 28);
        let close_speed = read_i32(data, offset + 32);
        let num_vertices = read_u16(data, offset + 68);
        let num_faces = read_u16(data, offset + 70);
        move_length > 0
            && move_length < 10000
            && open_speed > 0
            && open_speed < 10000
            && close_speed > 0
            && close_speed < 10000
            && num_vertices > 0
            && num_vertices < 200
            && num_faces > 0
            && num_faces < 200
    }
}

/// Intermediate door header parsed from the 80-byte block.
struct DoorHeader {
    attributes: u32,
    door_id: u32,
    direction: [f32; 3],
    move_length: i32,
    open_speed: i32,
    close_speed: i32,
    num_vertices: u16,
    num_faces: u16,
    num_sectors: u16,
    num_offsets: u16,
    state: u16,
}

fn read_u32(data: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

fn read_i32(data: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
}

fn read_u16(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn parse_door_header(data: &[u8], base: usize) -> Result<DoorHeader, Box<dyn Error>> {
    let attributes = read_u32(data, base);
    let door_id = read_u32(data, base + 4);
    // base + 8: time_since_triggered (u32, runtime — skip)
    // base + 12: direction[3] as i32 fixed-point 16.16
    let dir_x = read_i32(data, base + 12) as f32 / 65536.0;
    let dir_y = read_i32(data, base + 16) as f32 / 65536.0;
    let dir_z = read_i32(data, base + 20) as f32 / 65536.0;
    let move_length = read_i32(data, base + 24);
    let open_speed = read_i32(data, base + 28);
    let close_speed = read_i32(data, base + 32);
    // base + 36: 8 runtime pointers (32 bytes) — skip
    // base + 68: num_vertices(u16), num_faces(u16), num_sectors(u16), num_offsets(u16)
    let num_vertices = read_u16(data, base + 68);
    let num_faces = read_u16(data, base + 70);
    let num_sectors = read_u16(data, base + 72);
    let num_offsets = read_u16(data, base + 74);
    // base + 76: state(u16), padding(i16)
    let state = read_u16(data, base + 76);

    Ok(DoorHeader {
        attributes,
        door_id,
        direction: [dir_x, dir_y, dir_z],
        move_length,
        open_speed,
        close_speed,
        num_vertices,
        num_faces,
        num_sectors,
        num_offsets,
        state,
    })
}

fn partition_door_data(headers: Vec<DoorHeader>, blob: &[i16]) -> Vec<BlvDoor> {
    let mut offset = 0;
    let mut doors = Vec::with_capacity(headers.len());

    for h in headers {
        let nv = h.num_vertices as usize;
        let nf = h.num_faces as usize;
        let ns = h.num_sectors as usize;
        let no = h.num_offsets as usize;

        // Per-door data layout in the flat blob:
        // vertex_ids: nv x i16
        // face_ids: nf x i16
        // sector_ids: ns x i16 (skip)
        // delta_us: nf x i16
        // delta_vs: nf x i16
        // x_offsets: no x i16
        // y_offsets: no x i16
        // z_offsets: no x i16
        let total = nv + nf + ns + nf + nf + no + no + no;

        // Skip empty/unused door slots — either all dimensions zero, or
        // unreasonable sizes that would exceed the blob (garbage/uninitialized data).
        if total == 0 || offset + total > blob.len() {
            doors.push(BlvDoor {
                attributes: h.attributes,
                door_id: h.door_id,
                direction: h.direction,
                move_length: h.move_length,
                open_speed: h.open_speed,
                close_speed: h.close_speed,
                vertex_ids: Vec::new(),
                face_ids: Vec::new(),
                x_offsets: Vec::new(),
                y_offsets: Vec::new(),
                z_offsets: Vec::new(),
                delta_us: Vec::new(),
                delta_vs: Vec::new(),
                state: DoorState::Open,
            });
            continue;
        }

        let end = offset + total;

        let vertex_ids = read_slice_u16(blob, &mut offset, nv, end);
        let face_ids = read_slice_u16(blob, &mut offset, nf, end);
        // sector_ids: skip
        skip_slice(&mut offset, ns);
        let delta_us = read_slice_i16(blob, &mut offset, nf, end);
        let delta_vs = read_slice_i16(blob, &mut offset, nf, end);
        let x_offsets = read_slice_i16(blob, &mut offset, no, end);
        let y_offsets = read_slice_i16(blob, &mut offset, no, end);
        let z_offsets = read_slice_i16(blob, &mut offset, no, end);

        let state = match h.state {
            0 => DoorState::Open,
            1 => DoorState::Closing,
            2 => DoorState::Closed,
            3 => DoorState::Opening,
            _ => DoorState::Closed,
        };

        doors.push(BlvDoor {
            attributes: h.attributes,
            door_id: h.door_id,
            direction: h.direction,
            move_length: h.move_length,
            open_speed: h.open_speed,
            close_speed: h.close_speed,
            vertex_ids,
            face_ids,
            x_offsets,
            y_offsets,
            z_offsets,
            delta_us,
            delta_vs,
            state,
        });
    }

    doors
}

fn read_slice_u16(blob: &[i16], offset: &mut usize, count: usize, end: usize) -> Vec<u16> {
    let start = *offset;
    let actual = count.min(end.saturating_sub(start));
    *offset += count;
    blob[start..start + actual].iter().map(|&v| v as u16).collect()
}

fn read_slice_i16(blob: &[i16], offset: &mut usize, count: usize, end: usize) -> Vec<i16> {
    let start = *offset;
    let actual = count.min(end.saturating_sub(start));
    *offset += count;
    blob[start..start + actual].to_vec()
}

impl TryFrom<&[u8]> for Dlv {
    type Error = Box<dyn Error>;

    /// Decode actors only. Use `Dlv::new` with BLV metadata for doors.
    fn try_from(data: &[u8]) -> Result<Self, Self::Error> {
        let data = LodData::try_from(data)?;
        let actors = Self::parse_actors(&data.data)?;
        // Doors cannot be reliably parsed without BLV metadata.
        Ok(Dlv {
            actors,
            doors: Vec::new(),
        })
    }
}

impl LodSerialise for Dlv {
    fn to_bytes(&self) -> Vec<u8> {
        // TODO: Implement full DLV serialization if needed.
        // For now, this is a placeholder to satisfy the trait.
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::blv::Blv;
    use crate::assets::test_lod;

    #[test]
    fn indoor_actor_count_distinguishes_empty_from_truncated() {
        let mut data = vec![0; 887];
        assert!(Dlv::parse_actors(&data).unwrap().is_empty());
        assert!(Dlv::parse_actors(&data[..886]).is_err());
        data[883] = 1;
        assert!(Dlv::parse_actors(&data).is_err());
    }

    #[test]
    #[ignore = "requires installed MM6 indoor maps and actor tables"]
    fn native_indoor_rosters_preserve_hive_boss_slots() {
        let Some(assets) = test_lod() else { return };
        let mut maps = 0;
        let mut total = 0;
        for file in assets.files_in("games").unwrap() {
            if !file.to_ascii_lowercase().ends_with(".dlv") {
                continue;
            }
            let raw = assets.get_bytes(format!("games/{file}")).unwrap();
            let dlv = Dlv::try_from(raw.as_slice()).unwrap();
            let resolved =
                crate::assets::Actors::from_raw_actors(&assets, &file, &dlv.actors, None, assets.data()).unwrap();
            assert_eq!(resolved.get_actors().len(), dlv.actors.len(), "{file}");
            maps += 1;
            total += dlv.actors.len();
        }
        assert_eq!((maps, total), (52, 76));
        let map = "hive.blv";
        let blv = Blv::load(&assets, map).unwrap();
        let dlv = Dlv::new(&assets, map, blv.door_count, blv.doors_data_size).unwrap();
        let roster = crate::assets::Actors::from_raw_actors(&assets, map, &dlv.actors, None, assets.data()).unwrap();
        let [reactor, queen] = roster.get_actors() else {
            panic!("expected reactor and queen")
        };
        assert_eq!(reactor.standing_sprite, "reasta00");
        assert_eq!(reactor.dying_sprite, "reade01");
        assert!(assets.lod().sprite(&reactor.standing_sprite).is_some());
        assert_eq!(queen.standing_sprite, "qfi");
        assert_eq!(
            (reactor.source_index, reactor.monlist_id, reactor.position),
            (0, 172, [4416, 22464, -2128])
        );
        assert_eq!(
            (queen.source_index, queen.monlist_id, queen.position),
            (1, 171, [3328, 26880, -2256])
        );
    }

    #[test]
    fn parse_d01_dlv_with_doors() {
        let Some(assets) = test_lod() else {
            return;
        };
        let blv = Blv::load(&assets, "d01.blv").unwrap();
        let dlv = Dlv::new(&assets, "d01.blv", blv.door_count, blv.doors_data_size).unwrap();

        println!(
            "d01.blv: door_count={}, doors_data_size={}, face_extras_count={}",
            blv.door_count,
            blv.doors_data_size,
            blv.face_extras.len()
        );
        println!("d01.dlv: {} actors, {} doors", dlv.actors.len(), dlv.doors.len());
        let nonempty: Vec<_> = dlv
            .doors
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.vertex_ids.is_empty())
            .collect();
        println!("  Non-empty doors: {}", nonempty.len());
        for (i, door) in &nonempty {
            println!(
                "  door[{}]: id={} dir={:?} move_len={} open_speed={} close_speed={} verts={} faces={} state={:?}",
                i,
                door.door_id,
                door.direction,
                door.move_length,
                door.open_speed,
                door.close_speed,
                door.vertex_ids.len(),
                door.face_ids.len(),
                door.state
            );
        }
        assert_eq!(dlv.doors.len(), blv.door_count as usize);
        // Pristine DLV files from the LOD have zeroed door data — the game engine
        // populates vertex/face mappings at runtime via InitializeDoors().
        // We verify the parser doesn't crash and produces the right door count.
    }
}
