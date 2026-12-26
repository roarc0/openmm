# Game State, Party, and Save System

## WorldState

`WorldState` resource is the single source of truth for all runtime player and map state.

OpenMM loads the native archive into `ActiveSave`, then populates the live world, party and clock. F3 and the Save Game button write independent local checkpoints.

### Time of Day

`GameTime::time_of_day()` drives lighting, sky color, and the HUD tap frame.

| Value | Meaning |
|-------|---------|
| 0.0 | Midnight |
| 0.25 | Sunrise |
| 0.375 | 9am (default) |
| 0.5 | Noon |
| 0.75 | Sunset |

The CPU clock advances one game minute per real second in world mode. A full day takes 24 real minutes. Menus and `time stop` pause it. The HUD property registry updates once per game minute, including after clock jumps. Lighting uses fractional minutes.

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

MM6 loads a map-specific EVT and STR pair (0x439ea0). NPC topic codes use the separate global script (0x4397ba). Both indoor and outdoor maps can resolve buildings through 2DEvents. The older OUT.EVT lacks the step byte and would produce spurious triggers if merged.

Random branches sample the nonzero labels, including repeated entries. Each sequence starts with the active member. A random ForPartyMember target is chosen once for subsequent operations in the same sequence.

Map reload handlers retain the entire script and start just after the marker. In New Sorpigal, event 226 tests quest bit 302 at step 10 and jumps back to step 7 to change the sword sprite before exiting.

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
- New Game reads the installed `new.lod` in memory. It resets the party and NPC topics, uses fresh map actors, and keeps the shop inventory rows until a stock generator is available. The engine initializes the campaign from MM6 routines 0x485f40 and 0x4588b8, then equips the default party (0x485540) or custom characters (0x4528d3).
- MM6 tests bits from the high bit down (0x43fdf0). Quest IDs directly index the field at 0xfd. Autonote IDs start at one and use the field at 0x13d (0x40d7ad).

### Checkpoints

F3 and Save Game use the same RON action. Each save patches a temporary copy of the active archive, reads back every changed entry, verifies the destination map, then publishes a new timestamped file in `data/Saves`. A separate PNG holds a 150 × 112 capture of the world for the Load panel. The GOG save directory remains a read source.

The native party record holds the current position at foot level, heading, clock, resources, quest bits, notes, character records, inventory, skills, spells and shop stock. NPC moves and topics update `npcdata.bin`. Existing DDM and DLV chunks are retained. The extra `openmm.ron` entry stores the active member, EVT variables and per-map actors. These checkpoints target OpenMM. Compatibility with the original executable is unverified.

MM6 stores 256 ticks per game minute at offset 0x98 of `party.bin`. The preview uses that clock because installed saves have zero in the header time field. The native calendar starts at midnight on 1 January 1165 and uses twelve 28-day months (0x450305 through 0x450320). Time advances at the engine's configured simulation rate.

## Map Names and Save

- `MapName` enum: `Outdoor(OdmName)` or `Indoor(String)`
- `TryFrom<&str>` parses `"oute3"` (5 chars, starts with `"out"`) as outdoor; anything else as indoor (with or without `.odm`/`.blv` extension)
- `OdmName` supports directional navigation: `go_north/go_south/go_east/go_west` return `Option<OdmName>` (None at boundary)
- Valid column range: `'a'–'e'`, row range: `'1'–'3'`
- Default spawn position: `[-10178, 340, 11206]` at yaw -38.7° (MM6 starting area of oute3)

## GameAssets

`GameAssets` resource (from `assets/mod.rs`) wraps `LodManager` + `GameData` + `BillboardManager`.

`game_lod()` returns a `GameLod<'_>` view for decoded sprites, bitmaps, icons, and fonts.

### Actor state across map changes

Checkpoints and map exits capture each loaded actor under the outgoing `CurrentMap`. The travel request can already name the next map. Entering a new campaign or a different save cancels any pending travel request and replaces the session. The source slot identifies an actor before filtering or distance sorting. Outdoor spawn groups use separate keys from placed DDM actors. Capturing a partially loaded map updates only its loaded slots.

The loader rebuilds sprites, collision and combat profiles from the original assets. It restores position, patrol and guard points, facing, pursuit mode, attack recovery, HP, group, hostility and timed effects from the session. Native actor records provide the full HP separately from current HP. The fourteen MM6 spell slots retain occupied records, including unrecognized effects. The party clock controls expiration. Corpses remain available for Reanimate. Older checkpoints with only defeated IDs continue to suppress those slots. Projectiles in flight, sprite frames and transient visual effects are omitted.

Paid followers use the two native hireling records. The HUD portraits link to the follower dialog. Hiring checks the profession fee and available slots. Dismissal frees the slot. The original DDM actor remains distinct from the follower record.
