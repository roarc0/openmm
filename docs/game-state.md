# Game State, Party, and Save System

## WorldState

`WorldState` resource is the single source of truth for all runtime player and map state.

F5 captures the live world into a new local `.mm6` archive. The save system keeps the source slot intact. See [save compatibility](mm6/persistence.md) for the native fields and the OpenMM extension.

### Time of Day

`GameTime::time_of_day()` drives lighting, sky color, and the HUD tap frame.

| Value | Meaning |
|-------|---------|
| 0.0 | Midnight |
| 0.25 | Sunrise |
| 0.375 | 9am (default) |
| 0.5 | Noon |
| 0.75 | Sunset |

The CPU clock advances one game minute per two real seconds in world mode. A full day takes 48 real minutes. Menus and `time stop` pause it. The HUD property registry updates once per game minute, including after clock jumps. Lighting uses fractional minutes.

## GameVariables

- `map_vars: [i32; 100]` — reset on every map change
- `quest_bits: HashSet<i32>` — permanent quest flags
- `autonotes: HashSet<i32>` — collected autonotes
- `gold: i32` — starts at 200
- `food: i32` — starts at 7
- `reputation: i32`

Use `set_qbit` / `clear_qbit` / `has_qbit` and `add_autonote` — these log every change at info level.

## Party

`Party` resource holds exactly 4 `PartyMember`s (indices 0–3 = Player1–4 in EVT).

Default party:
| Index | Name | Class |
|-------|------|-------|
| 0 | Zoltan | Knight |
| 1 | Roderick | Paladin |
| 2 | Alexei | Archer |
| 3 | Serena | Cleric |

All start at level 1.

- `Party::active_target` — set by the `ForPartyMember` EVT opcode, used by subsequent variable reads/writes
- `Party::max_skill(target, var)` — returns the highest skill level across all members matching `target`
- `PartyMember::skills` is `[u8; 31]` indexed by `EvtVariable::skill_index()` (covers skills 0x38–0x56)
- Use `set_skill` / `get_skill` with `EvtVariable`

## Map Events

`MapEvents` resource fields:
- `evt` — map-specific EVT script
- `houses: Option<TwoDEvents>` — building/house metadata from `2devents.txt` (None for indoor maps)
- `npc_table: StreetNpcs` — street NPC roster
- `name_pool: NpcNamePool` — name generation pool
- `generated_npcs: HashMap<u32, GeneratedNpc>` — lazily-populated for peasant actors with npc_id ≥ 5000

Event loading order (entries from later files extend, not override, per event_id):
1. Map-specific `.evt` file (e.g., `oute3.evt`, `d01.evt`)
2. `out.evt` (outdoor maps only; shared events for all outdoor maps)
3. `global.evt` (always loaded; shared events for all maps)

`TwoDEvents` (2devents.txt) is **NOT loaded for indoor maps** (`indoor=true` → `houses = None`). Building `SpeakInHouse` events still work but have no metadata.

`generated_npcs` is populated lazily at actor spawn time for generic peasant/actor entries.

### EventQueue Internals

`EventQueue` uses `VecDeque<EventSequence>` where each `EventSequence` is the full step list for one event_id.

- `push_all(event_id, evt)` — push a full EVT script sequence
- `push_single(GameEvent)` — push a synthesized single event
- `push_from(event_id, evt, start)` queues the steps after a lifecycle marker.
- `pop_feedback()` finds the next standalone hint, status text or sound while a non-world UI mode is active. It leaves entire map scripts queued, including conditional sounds.
- `clear()` — abort the entire queue

Opening a chest enters `UiMode::Chest`. Returning to the world through the normal close action resumes queued scripts. Map transitions still clear obsolete sequences. A screen-only modal that keeps `UiMode::World` blocks gameplay input but does not suspend event dispatch.

## Save System

- `ActiveSave` resource holds path to current .mm6 file + cached parsed data
- Save files are LOD archives containing: header.bin, party.bin, clock.bin, per-map DDM/DLV, image.pcx, npcdata.bin, overlay.bin
- State flow: .mm6 → SaveParty/SaveHeader → WorldState + Party + GameTime (via `populate_state_from_save()`)
- DDM/DLV loaded from save file first, falling back to games.lod for unvisited maps
- Old JSON GameSave has been removed
- Unchanged header names retain the original bytes following their null terminators. Renaming a save or changing maps clears the rest of the edited field.
- New Game reads the installed `new.lod`. F5 never writes to the template or a discovered slot.
- Press F5 in world mode outside modal screens and the console. Load Game shows local `data/Saves/quiksave-*.mm6` files newest first after autosaves. Each press creates another slot. There is no automatic deletion.
- The player transform is at eye height. Native position is at the feet. Save conversion subtracts eye height and rounds yaw and pitch to MM6 angle units. A saved outdoor name already has its extension.

## Map Names and Save

- `MapName` enum: `Outdoor(OdmName)` or `Indoor(String)`
- `TryFrom<&str>` parses `"oute3"` (5 chars, starts with `"out"`) as outdoor; anything else as indoor (with or without `.odm`/`.blv` extension)
- `OdmName` supports directional navigation: `go_north/go_south/go_east/go_west` return `Option<OdmName>` (None at boundary)
- Valid column range: `'a'–'e'`, row range: `'1'–'3'`
- Default spawn position: `[-10178, 340, 11206]` at yaw -38.7° (MM6 starting area of oute3)

## GameAssets

`GameAssets` resource (from `assets/mod.rs`) wraps `LodManager` + `GameData` + `BillboardManager`.

`game_lod()` returns a `GameLod<'_>` view for decoded sprites, bitmaps, icons, and fonts.
