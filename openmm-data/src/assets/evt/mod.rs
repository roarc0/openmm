//! Parser for MM6 .evt (event script) files.
//!
//! EVT files contain binary-encoded event scripts that are triggered by
//! BSP face interactions (click, step, etc.). Each BSP face's `cog_trigger_id`
//! maps to an event_id in the corresponding map's .evt file.
//!
//! Binary format (per instruction):
//!   byte 0: size_byte — bytes after this byte (total record = size_byte + 1)
//!   bytes 1-2: event_id (u16 LE)
//!   byte 3: step (u8)
//!   byte 4: opcode (u8)
//!   bytes 5+: params (opcode-dependent)

use std::collections::HashMap;
use std::error::Error;

use crate::Assets;
use crate::assets::enums::{DoorAction, EvtOpcode, EvtVariable};

mod evt_types;
#[cfg(test)]
mod tests;
pub use evt_types::{EvtStep, EvtTimer, GameEvent, damage_school};

/// MM6 CheckSkill stores the rank in the low six bits. A zero mastery
/// operand accepts any mastery. MM6.exe at 0x43CA65 tests each bit independently.
pub fn check_skill(value: u8, mastery: u8, minimum: i32) -> bool {
    let allowed = match mastery {
        0 => true,
        1 => value & 0x40 != 0,
        2 => value & 0x80 != 0,
        _ => false,
    };
    allowed && i32::from(value & 63) >= minimum
}

/// Apply the native EVT operand to one packed skill byte. MM6.exe dispatches
/// Set to 0x440FA1, Add to 0x441D89 and Subtract to 0x44291F. The two
/// OR paths intentionally retain different bits depending on the operand.
pub fn skill_change(event: &GameEvent, current: u8) -> Option<u8> {
    match *event {
        GameEvent::Set { value, .. } if value > 63 => Some((current & 0xc0) | value as u8),
        GameEvent::Add { value, .. } if value > 63 => {
            Some((current & 0xc0) | (current & 63).saturating_add(value as u8).min(60))
        }
        GameEvent::Set { value, .. } | GameEvent::Add { value, .. } => Some((current & 63) | value as u8),
        GameEvent::Subtract { value, .. } => Some(current.wrapping_sub(value as u8)),
        _ => None,
    }
}

#[test]
fn packed_skill_writes_preserve_native_masks_and_byte_arithmetic() {
    let var = EvtVariable::SKILL_LEARNING;
    assert_eq!(skill_change(&GameEvent::Set { var, value: 3 }, 0x45), Some(7));
    assert_eq!(skill_change(&GameEvent::Set { var, value: 0x82 }, 0x45), Some(0xc2));
    assert_eq!(skill_change(&GameEvent::Add { var, value: 3 }, 0x45), Some(7));
    assert_eq!(skill_change(&GameEvent::Add { var, value: 0x40 }, 0x85), Some(0xbc));
    assert_eq!(skill_change(&GameEvent::Subtract { var, value: 2 }, 1), Some(255));
}

/// Parsed events from a .evt file, keyed by event_id.
pub struct EvtFile {
    /// For each event_id, the list of steps (step number + action).
    pub events: HashMap<u16, Vec<EvtStep>>,
}

/// Parse a .str string table: null-separated strings indexed from 0.
pub fn parse_str_table(assets: &Assets, map_base: &str) -> Vec<String> {
    let data = assets
        .get_decompressed(format!("icons/{}.str", map_base))
        .or_else(|_| assets.get_decompressed(format!("games/{}.str", map_base)))
        .or_else(|_| assets.get_decompressed(format!("new/{}.str", map_base)));
    let Ok(data) = data else { return Vec::new() };

    decode_strings(&data)
}

#[test]
fn empty_and_accented_hints_do_not_shift_later_slots() {
    assert_eq!(decode_strings(b"Door\0\0Caf\xe9\0Exit\0"), ["Door", "", "Café", "Exit"]);
}

fn decode_strings(data: &[u8]) -> Vec<String> {
    // Indexes are offsets in a table of null-terminated strings. Even an
    // empty slot has an index and may be followed by a referenced hint.
    data.split_inclusive(|&b| b == 0)
        .map(|s| {
            let text = s.strip_suffix(&[0]).unwrap_or(s);
            encoding_rs::WINDOWS_1252
                .decode_without_bom_handling(text)
                .0
                .into_owned()
        })
        .collect()
}

// ── Binary helpers ──────────────────────────────────────────────────────

#[test]
fn random_branches_keep_duplicate_weights_and_skip_zero_labels() {
    assert_eq!(random_labels(&[15, 20, 15, 0, 7, 0]), [15, 20, 15, 7]);
    assert!(random_labels(&[0; 6]).is_empty());
}

fn random_labels(params: &[u8]) -> Vec<u8> {
    params.iter().copied().take(6).filter(|&label| label != 0).collect()
}

/// Read i32 LE from params at offset.
fn i32_at(params: &[u8], off: usize) -> i32 {
    i32::from_le_bytes([params[off], params[off + 1], params[off + 2], params[off + 3]])
}

/// Read u32 LE from params at offset.
fn u32_at(params: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([params[off], params[off + 1], params[off + 2], params[off + 3]])
}

/// Read first i32 from params, or None if too short.
fn read_i32(params: &[u8]) -> Option<i32> {
    if params.len() >= 4 {
        Some(i32_at(params, 0))
    } else {
        None
    }
}

/// Read a null-terminated string from params.
fn read_string(params: &[u8]) -> String {
    let end = params.iter().position(|&b| b == 0).unwrap_or(params.len());
    encoding_rs::WINDOWS_1252
        .decode_without_bom_handling(&params[..end])
        .0
        .into_owned()
}

impl EvtFile {
    /// Parse an .evt file from raw (possibly compressed) LOD data.
    /// Also loads the corresponding .str file for hint text resolution.
    pub fn parse(assets: &Assets, map_base: &str) -> Result<Self, Box<dyn Error>> {
        let str_table = parse_str_table(assets, map_base);

        // Try multiple archive locations
        let path = format!("icons/{}.evt", map_base);
        let data = assets
            .get_decompressed(&path)
            .or_else(|_| assets.get_decompressed(format!("games/{}.evt", map_base)))
            .or_else(|_| assets.get_decompressed(format!("new/{}.evt", map_base)))?;

        Self::decode(assets, map_base, &str_table, &data)
    }

    fn decode(assets: &Assets, map_base: &str, str_table: &[String], data: &[u8]) -> Result<Self, Box<dyn Error>> {
        let mut events: HashMap<u16, Vec<EvtStep>> = HashMap::new();
        let mut pos = 0;

        while pos < data.len() {
            let size_byte = data[pos] as usize;
            let total = size_byte + 1;
            if total < 5 || pos + total > data.len() {
                return Err(format!("{map_base}.evt at {pos}: invalid record size {total}").into());
            }

            let event_id = u16::from_le_bytes([data[pos + 1], data[pos + 2]]);
            let step = data[pos + 3];
            let opcode = data[pos + 4];
            let params = &data[pos + 5..pos + total];

            let evt_opcode = EvtOpcode::from_u8(opcode);

            let action = match evt_opcode {
                Some(EvtOpcode::Exit) => Some(GameEvent::Exit),
                Some(EvtOpcode::SpeakInHouse) => {
                    read_i32(params).map(|v| GameEvent::SpeakInHouse { house_id: v as u32 })
                }
                Some(EvtOpcode::PlaySound) => (params.len() >= 12).then(|| GameEvent::PlaySoundAt {
                    sound_id: u32_at(params, 0),
                    x: i32_at(params, 4),
                    y: i32_at(params, 8),
                }),
                Some(EvtOpcode::MouseOver) => {
                    let str_id = *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?;
                    let text = str_table.get(str_id as usize).cloned().unwrap_or_default();
                    Some(GameEvent::Hint { str_id, text })
                }
                Some(EvtOpcode::LocationName) => {
                    let str_id = *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?;
                    let text = str_table.get(str_id as usize).cloned().unwrap_or_default();
                    Some(GameEvent::LocationName { str_id, text })
                }
                Some(EvtOpcode::MoveToMap) => (params.len() >= 27).then(|| GameEvent::MoveToMap {
                    x: i32_at(params, 0),
                    y: i32_at(params, 4),
                    z: i32_at(params, 8),
                    direction: i32_at(params, 12),
                    pitch: i32_at(params, 16),
                    vertical_speed: i32_at(params, 20),
                    house_id: params[24],
                    icon: params[25],
                    map_name: read_string(&params[26..]),
                }),
                Some(EvtOpcode::OpenChest) => Some(GameEvent::OpenChest {
                    id: *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?,
                }),
                Some(EvtOpcode::ShowMessage | EvtOpcode::StatusText) => {
                    let str_id =
                        read_i32(params).ok_or_else(|| format!("{map_base}.evt at {pos}: missing text ID"))? as u32;
                    let text = if map_base.eq_ignore_ascii_case("global") {
                        u16::try_from(str_id)
                            .ok()
                            .and_then(|id| assets.data().npctext_table.as_ref()?.get(id))
                            .map(|row| row.text.clone())
                    } else {
                        str_table.get(str_id as usize).cloned()
                    }
                    .unwrap_or_default();
                    if matches!(evt_opcode, Some(EvtOpcode::ShowMessage)) {
                        Some(GameEvent::ShowMessage { str_id, text })
                    } else {
                        Some(GameEvent::StatusText { str_id, text })
                    }
                }
                Some(EvtOpcode::ChangeDoorState) => {
                    if params.len() >= 2 {
                        Some(GameEvent::ChangeDoorState {
                            door_id: params[0],
                            action: DoorAction::from_u8(params[1])
                                .ok_or_else(|| format!("{map_base}.evt at {pos}: invalid door action"))?,
                        })
                    } else {
                        None
                    }
                }
                // ── Control flow ────────────────────────────────────────
                // MM6: Compare = var_id(u8) + value(i32 LE) + jump_step(u8) = 6 bytes
                Some(EvtOpcode::Compare) => {
                    if params.len() >= 6 {
                        Some(GameEvent::Compare {
                            var: EvtVariable(params[0]),
                            value: i32_at(params, 1),
                            jump_step: params[5],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::Jmp) => Some(GameEvent::Jmp {
                    target_step: *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?,
                }),
                Some(EvtOpcode::ForPartyMember) => Some(GameEvent::ForPartyMember {
                    player: *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?,
                }),
                // ── Variable operations ─────────────────────────────────
                // MM6: Add/Subtract/Set = var_id(u8) + value(i32 LE) = 5 bytes
                Some(EvtOpcode::Add) => {
                    if params.len() >= 5 {
                        Some(GameEvent::Add {
                            var: EvtVariable(params[0]),
                            value: i32_at(params, 1),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::Subtract) => {
                    if params.len() >= 5 {
                        Some(GameEvent::Subtract {
                            var: EvtVariable(params[0]),
                            value: i32_at(params, 1),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::Set) => {
                    if params.len() >= 5 {
                        Some(GameEvent::Set {
                            var: EvtVariable(params[0]),
                            value: i32_at(params, 1),
                        })
                    } else {
                        None
                    }
                }
                // ── NPC / item operations ───────────────────────────────
                // MM6: GiveItem = strength(u8) + type(u8) + id(u32 LE) = 6 bytes
                Some(EvtOpcode::GiveItem) => {
                    if params.len() >= 6 {
                        Some(GameEvent::GiveItem {
                            strength: params[0],
                            item_type: params[1],
                            item_id: u32_at(params, 2),
                        })
                    } else {
                        None
                    }
                }
                // MM6: SetNPCTopic = npc_id(i32) + index(u8) + event_id(i32) = 9 bytes
                Some(EvtOpcode::SetNPCTopic) => {
                    if params.len() >= 9 {
                        Some(GameEvent::SetNPCTopic {
                            npc_id: i32_at(params, 0),
                            topic_index: params[4],
                            event_id: i32_at(params, 5),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::MoveNPC) => {
                    if params.len() >= 8 {
                        Some(GameEvent::MoveNPC {
                            npc_id: i32_at(params, 0),
                            map_id: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SpeakNPC) => read_i32(params).map(|v| GameEvent::SpeakNPC { npc_id: v }),
                Some(EvtOpcode::ChangeEvent) => {
                    read_i32(params).map(|new_event_id| GameEvent::ChangeEvent { new_event_id })
                }
                Some(EvtOpcode::SetNPCGreeting) => {
                    if params.len() >= 8 {
                        Some(GameEvent::SetNPCGreeting {
                            npc_id: i32_at(params, 0),
                            greeting_id: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                // ── World operations ────────────────────────────────────
                // SetFacesBit = face_id(i32) + bit(i32) + on(u8) = 9 bytes
                Some(EvtOpcode::SetFacesBit) => {
                    if params.len() >= 9 {
                        Some(GameEvent::SetFacesBit {
                            face_id: i32_at(params, 0),
                            bit: i32_at(params, 4),
                            on: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SetFacetBitOutdoors) => (params.len() >= 13).then(|| GameEvent::SetFacetBitOutdoors {
                    model: i32_at(params, 0),
                    facet: i32_at(params, 4),
                    mask: u32_at(params, 8),
                    on: params[12],
                }),
                Some(EvtOpcode::SetTexture) => {
                    if params.len() >= 5 {
                        let face_id = i32_at(params, 0);
                        let name = read_string(&params[4..]);
                        Some(GameEvent::SetTexture {
                            face_id,
                            texture_name: name,
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SetSprite) => {
                    // Format: cog(u32) + visibility(u8) + name(null-terminated string)
                    if params.len() >= 6 {
                        let decoration_id = i32_at(params, 0);
                        let name = read_string(&params[5..]);
                        Some(GameEvent::SetSprite {
                            decoration_id,
                            visibility: params[4],
                            sprite_name: name,
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ToggleIndoorLight) => {
                    if params.len() >= 5 {
                        Some(GameEvent::ToggleIndoorLight {
                            light_id: i32_at(params, 0),
                            on: params[4],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SetSnow) => (params.len() >= 2).then(|| GameEvent::SetSnow {
                    effect: params[0],
                    on: params[1],
                }),
                Some(EvtOpcode::SummonMonsters) => (params.len() >= 15).then(|| GameEvent::SummonMonsters {
                    pool: params[0],
                    tier: params[1],
                    count: params[2],
                    x: i32_at(params, 3),
                    y: i32_at(params, 7),
                    z: i32_at(params, 11),
                }),
                Some(EvtOpcode::CastSpell) => (params.len() >= 27).then(|| GameEvent::CastSpell {
                    spell_id: params[0].into(),
                    skill_mastery: params[1].into(),
                    skill_level: params[2].into(),
                    from_x: i32_at(params, 3),
                    from_y: i32_at(params, 7),
                    from_z: i32_at(params, 11),
                    to_x: i32_at(params, 15),
                    to_y: i32_at(params, 19),
                    to_z: i32_at(params, 23),
                }),
                Some(EvtOpcode::ReceiveDamage) => {
                    if params.len() >= 6 {
                        Some(GameEvent::ReceiveDamage {
                            player: params[0],
                            damage_type: params[1],
                            amount: i32_at(params, 2),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ShowFace) => face_expression(params),
                // ── Timer / conditional ─────────────────────────────────
                Some(EvtOpcode::OnTimer) => EvtTimer::parse(params).map(GameEvent::OnTimer),
                Some(EvtOpcode::OnLongTimer) => EvtTimer::parse(params).map(GameEvent::OnLongTimer),
                Some(EvtOpcode::OnMapReload) => Some(GameEvent::OnMapReload),
                Some(EvtOpcode::OnMapLeave) => Some(GameEvent::OnMapLeave),
                Some(EvtOpcode::OnCanShowDialogItemCmp) => {
                    if params.len() >= 5 {
                        Some(GameEvent::OnCanShowDialogItemCmp {
                            var: EvtVariable(params[0]),
                            value: i32_at(params, 1),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::EndCanShowDialogItem) => Some(GameEvent::EndCanShowDialogItem),
                Some(EvtOpcode::SetCanShowDialogItem) => Some(GameEvent::SetCanShowDialogItem {
                    on: *params
                        .first()
                        .ok_or_else(|| format!("{map_base}.evt at {pos}: missing operand"))?,
                }),
                // ── Misc ────────────────────────────────────────────────
                Some(EvtOpcode::IsActorKilled) => {
                    if params.len() >= 9 {
                        Some(GameEvent::IsActorKilled {
                            actor_group: i32_at(params, 0),
                            count: i32_at(params, 4),
                            jump_step: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::CheckSkill) => (params.len() >= 7).then(|| GameEvent::CheckSkill {
                    skill_id: params[0],
                    mastery: params[1],
                    skill_level: i32_at(params, 2),
                    jump_step: params[6],
                }),
                Some(EvtOpcode::RandomGoTo) => (params.len() == 6).then(|| GameEvent::RandomGoTo {
                    steps: random_labels(params),
                }),
                Some(EvtOpcode::SummonObject) => (params.len() >= 22).then(|| GameEvent::SummonObject {
                    object_type: i32_at(params, 0),
                    x: i32_at(params, 4),
                    y: i32_at(params, 8),
                    z: i32_at(params, 12),
                    speed: i32_at(params, 16),
                    count: params[20],
                    random_angle: params[21],
                }),
                Some(EvtOpcode::CharacterAnimation) => {
                    if params.len() >= 2 {
                        Some(GameEvent::CharacterAnimation {
                            player: params[0],
                            anim_id: params[1],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::PressAnyKey) => Some(GameEvent::PressAnyKey),
                Some(EvtOpcode::SetTextureOutdoors) => {
                    // MM6 opcode 0x0C: SetTextureOutdoors
                    // Params: model(u32) + facet(u32) + texture_name(null-terminated)
                    if params.len() >= 9 {
                        let model = u32_at(params, 0);
                        let facet = u32_at(params, 4);
                        let texture_name = read_string(&params[8..]);
                        Some(GameEvent::SetTextureOutdoors {
                            model,
                            facet,
                            texture_name,
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::CheckItemsCount) => {
                    if params.len() >= 9 {
                        Some(GameEvent::CheckItemsCount {
                            item_id: i32_at(params, 0),
                            count: i32_at(params, 4),
                            jump_step: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::RemoveItems) => {
                    if params.len() >= 8 {
                        Some(GameEvent::RemoveItems {
                            item_id: i32_at(params, 0),
                            count: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                // ── Remaining opcodes with param parsing ─────────
                Some(EvtOpcode::InputString) => (params.len() >= 13).then(|| GameEvent::InputString {
                    strings: Box::new(
                        [0, 4, 8].map(|off| str_table.get(u32_at(params, off) as usize).cloned().unwrap_or_default()),
                    ),
                    question: u32_at(params, 0),
                    answers: [u32_at(params, 4), u32_at(params, 8)],
                    jump_step: params[12],
                }),
                Some(EvtOpcode::SetNPCGroupNews) => {
                    if params.len() >= 8 {
                        Some(GameEvent::SetNPCGroupNews {
                            npc_group: i32_at(params, 0),
                            news_id: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SetActorGroup) => {
                    if params.len() >= 8 {
                        Some(GameEvent::SetActorGroup {
                            actor_id: i32_at(params, 0),
                            group_id: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::NPCSetItem) => {
                    if params.len() >= 9 {
                        Some(GameEvent::NPCSetItem {
                            npc_id: i32_at(params, 0),
                            item_id: i32_at(params, 4),
                            on: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::CanShowTopicIsActorKilled) => {
                    if params.len() >= 8 {
                        Some(GameEvent::CanShowTopicIsActorKilled {
                            actor_group: i32_at(params, 0),
                            count: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ChangeGroup) => {
                    if params.len() >= 8 {
                        Some(GameEvent::ChangeGroup {
                            old_group: i32_at(params, 0),
                            new_group: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ChangeGroupAlly) => {
                    if params.len() >= 8 {
                        Some(GameEvent::ChangeGroupAlly {
                            group_id: i32_at(params, 0),
                            ally_group: i32_at(params, 4),
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::CheckSeason) => {
                    if params.len() >= 5 {
                        Some(GameEvent::CheckSeason {
                            season: i32_at(params, 0),
                            jump_step: params[4],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ToggleActorGroupFlag) => {
                    if params.len() >= 9 {
                        Some(GameEvent::ToggleActorGroupFlag {
                            group_id: i32_at(params, 0),
                            flag: i32_at(params, 4),
                            on: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::ToggleChestFlag) => {
                    if params.len() >= 9 {
                        Some(GameEvent::ToggleChestFlag {
                            chest_id: i32_at(params, 0),
                            flag: i32_at(params, 4),
                            on: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::SetActorItem) => {
                    if params.len() >= 9 {
                        Some(GameEvent::SetActorItem {
                            actor_id: i32_at(params, 0),
                            item_id: i32_at(params, 4),
                            on: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::OnDateTimer) => Some(GameEvent::OnDateTimer {
                    timer_data: params.to_vec(),
                }),
                Some(EvtOpcode::EnableDateTimer) => {
                    if params.len() >= 5 {
                        Some(GameEvent::EnableDateTimer {
                            timer_id: i32_at(params, 0),
                            on: params[4],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::StopAnimation) => {
                    read_i32(params).map(|v| GameEvent::StopAnimation { decoration_id: v })
                }
                Some(EvtOpcode::SpecialJump) => read_i32(params).map(|v| GameEvent::SpecialJump { jump_value: v }),
                Some(EvtOpcode::IsTotalBountyHuntingAwardInRange) => {
                    if params.len() >= 9 {
                        Some(GameEvent::IsTotalBountyHuntingAwardInRange {
                            min: i32_at(params, 0),
                            max: i32_at(params, 4),
                            jump_step: params[8],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::IsNPCInParty) => {
                    if params.len() >= 5 {
                        Some(GameEvent::IsNPCInParty {
                            npc_id: i32_at(params, 0),
                            jump_step: params[4],
                        })
                    } else {
                        None
                    }
                }
                Some(EvtOpcode::Unknown20) => (params.len() == 5).then(|| GameEvent::Cmd14 {
                    value: i32_at(params, 0),
                    flag: params[4],
                }),
                Some(EvtOpcode::Unknown27) => (params.len() == 2).then(|| GameEvent::Cmd1B {
                    first: params[0],
                    second: params[1],
                }),
                Some(EvtOpcode::Unknown28) => (params.len() == 1).then(|| GameEvent::Cmd1C { value: params[0] }),
                _ => Some(GameEvent::Unhandled {
                    opcode,
                    opcode_name: evt_opcode.map_or("Unknown", |o| o.name()),
                    params: params.to_vec(),
                }),
            };

            let event = action.ok_or_else(|| {
                format!(
                    "{map_base}.evt at {pos}: event {event_id} step {step}, invalid operands for opcode {opcode:#x}"
                )
            })?;
            events.entry(event_id).or_default().push(EvtStep { step, event });

            pos += total;
        }

        Ok(EvtFile { events })
    }

    /// Get the primary action for an event (first SpeakInHouse or MoveToMap).
    pub fn primary_action(&self, event_id: u16) -> Option<&GameEvent> {
        self.events.get(&event_id)?.iter().find_map(|s| match &s.event {
            GameEvent::SpeakInHouse { .. } | GameEvent::MoveToMap { .. } => Some(&s.event),
            _ => None,
        })
    }
}

#[test]

fn npc_topics_use_full_width_text_indices() {
    let Some(assets) = crate::test_lod() else { return };
    let global = EvtFile::parse(&assets, "global").unwrap();
    assert!(
        global.events[&46]
            .iter()
            .any(|s| matches!(&s.event,GameEvent::ShowMessage{str_id:435,text} if text.contains("Andover Potbello")))
    );
    assert!(global.events[&1].iter().any(|s| matches!(
        s.event,
        GameEvent::SetNPCTopic {
            npc_id: 1,
            topic_index: 0,
            event_id: 2
        }
    )));
}

#[test]
fn face_expression_has_two_byte_parameters() {
    assert!(matches!(
        face_expression(&[2, 25]),
        Some(GameEvent::ShowFace {
            player: 2,
            expression: 25
        })
    ));
    assert!(face_expression(&[2]).is_none());
}
fn face_expression(params: &[u8]) -> Option<GameEvent> {
    Some(GameEvent::ShowFace {
        player: *params.first()?,
        expression: i32::from(*params.get(1)?),
    })
}

#[test]
#[ignore = "uses the installed dungeon event files"]
fn dungeon_traps_read_packed_bytes_before_signed_coordinates() {
    let Some(a) = crate::test_lod() else { return };
    let cd1 = EvtFile::parse(&a, "cd1").unwrap();
    assert!(cd1.events[&70].iter().any(|e| matches!(
        e.event,
        GameEvent::CastSpell {
            spell_id: 6,
            skill_mastery: 0,
            skill_level: 10,
            from_x: 2995,
            from_y: 9373,
            from_z: -840,
            to_x: 2000,
            to_y: 9373,
            to_z: -840
        }
    )));
    let d04 = EvtFile::parse(&a, "d04").unwrap();
    let targets: Vec<_> = d04.events[&27]
        .iter()
        .filter_map(|s| match s.event {
            GameEvent::ReceiveDamage {
                player,
                damage_type: 0,
                amount: 50,
            } => Some(player),
            _ => None,
        })
        .collect();
    assert_eq!(targets, [0, 1, 2, 3]);
}

impl GameEvent {
    /// Direct resource operands, shared by the inventory and runtime dispatch trace.
    pub fn resource_key(&self) -> Option<String> {
        use GameEvent::*;
        let (kind, name) = match self {
            PlaySound { sound_id } | PlaySoundAt { sound_id, .. } => return Some(format!("sound/{sound_id}")),
            SetSprite { sprite_name, .. } if sprite_name != "0" => ("sprite", sprite_name),
            SetTexture { texture_name, .. } | SetTextureOutdoors { texture_name, .. } => ("texture", texture_name),
            PlayVideo { name, .. } => ("video", name),
            _ => return None,
        };
        Some(format!("{kind}/{}", name.to_lowercase().escape_default()))
    }
}
