# Game State, Party, and Save System

## WorldState

`WorldState` resource is the single source of truth for all runtime player and map state.

OpenMM loads the native archive into `ActiveSave`, then populates the live world, party and clock. F3 and the Save Game button write independent local checkpoints.

### Time of Day

`GameTime::time_of_day()` drives lighting, sky color, and the HUD tap frame.

| Value | Meaning |
|-------|---------|
| 0.0 | Midnight |
| 0.25 | Full daylight |
| 0.375 | 9am (default) |
| 0.5 | Noon |
| 0.75 | Evening, still daylight |

In ordinary real-time play the [shared clock](mm6/checks.md#real-time-clock) advances one game minute every two real seconds. A full day takes 48 real minutes. Menus and `time stop` pause it. The HUD property registry updates once per game minute, including after clock jumps. Classic samples whole minutes. Modern uses fractional minutes.

MM6 outdoor routines 0x47b910 and 0x47bfe0 read hour and minute at
0x908d20 and 0x908d24. Dawn blends from 05:00 until 06:00. Dusk blends
from 20:00 until 21:00. Both presets use the same daylight fraction for
the sky, horizon and sprites. Classic updates terrain, buildings, pools, sprites and sky together at
minute boundaries. The [software sky colors](mm6/checks.md#classic-outdoor-lighting)
supply the horizon and night gradient. The original LOD cloud texture
fades in at dawn and out at dusk. Modern uses a continuous sun path with
the zenith at noon. Surface tints, gradient projection and lux remain approximations.
The HUD tap frame keeps its independent six-hour schedule.

### Weather and graphics profiles

The weather preference selects a style. Classic uses the installed MM6 fog
probabilities for each outdoor map, with a new period at 03:00. Light, medium
and thick fog replace the camera's normal distance range. Clear conditions
keep the configured range. The game clock and campaign seed make a map's
roll repeatable. A native save's recorded fog takes priority for that map
and period. See [Classic weather evidence](mm6/checks.md#classic-weather).

Enhanced selects a forecast every six game hours with a 50% chance of clear
skies, 25% overcast and 25% fog. Transitions take 30 game minutes.
Neither style changes encounter or travel rules. Scripted snow
remains independent. The [console](console.md) can temporarily override
the outdoor condition without modifying the style or graphics profile.
Old files map `clear` to Classic and `auto`, `fog` and `overcast` to Enhanced.
Launch arguments accept only `classic` and `enhanced` for `--weather`.

Cloud cover desaturates the sky texture, dims directional light and hides
the sun disc in heavy cloud. Haze compresses the configured outdoor fog
range. The sky and water reflections read the same range and raise the haze
above distant buildings, so thick fog covers the whole sky. The height is an
approximation that has not been compared with MM6.exe. The indoor camera keeps its own black fog. The fixed-sun setting
holds lighting at noon while weather follows the actual clock.

Classic and Modern reset lighting, visible sun, fixed sun, shadows, bloom,
flame flicker and weather. Both release fixed noon. Custom keeps the current values.
Both presets leave bloom off. Enabling it in Custom turns on HDR and disables
MSAA. Disabling it restores the camera format and configured antialiasing.
At native scale the HUD camera must match the world camera's HDR and MSAA
settings so Bevy composites them into the same texture. With scaled rendering
the world already has its own texture, so the HUD can skip multisampling.

Modern varies the existing flame lights at 16 Hz on the game clock. Each
decoration has its own phase. The party torch varies more subtly and keeps
a steady fill light. Classic disables this intensity animation.

SSAO uses Bevy's Low preset. Its default radius is 32 MM6 world units.
Object thickness scales with the radius. Enabling SSAO suspends MSAA until
both SSAO and bloom are off.

Enhanced lighting draws a moon and stars in the existing sky pass. The moon
cycles over 28 game days, starting full at the calendar epoch. Stars stay fixed as
clouds pass and fade in heavy weather and daylight. The animated water tile
uses a mip chain for distant ripples. Classic always samples level zero.

Enhanced lighting blends from the native atlas to filtered land when one
screen pixel spans one to two terrain texels. Each 128×128 tile has its
own 64×64 through 1×1 mip chain, averaged in linear light without the
atlas border. Fourfold anisotropic filtering preserves detail on slopes.
The native atlas and the nearest-sampled shoreline mask stay unchanged.
Both profiles load the array so changing lighting works without reloading
the map. The loading screen waits for its upload.

Enhanced lighting uses mipmaps on buildings, dungeon surfaces, animated
doors and scripted replacement textures. The game averages opaque colors
in linear light down to 1×1. Nearby surfaces keep their magnification
filter. Classic uses the original image with no mipmaps. Repeated faces
share both versions per map, so switching lighting only swaps handles.
Animated water retains its own shader and sampler.

With MSAA, enhanced lighting uses alpha-to-coverage on ordinary billboard
sprites. Trees and characters can cover part of a pixel along their edges
without an extra render pass. As a pixel spans one to two sprite texels,
the shader blends in four samples to reduce shimmer inside the silhouette.
Classic keeps the original cutout, as do views with a depth prepass or
without MSAA. Flames and additive effects keep their existing materials.
Changing lighting updates the shared sprite uniform without rebuilding
the materials.

Enhanced lighting gives visible NPCs and monsters a warm tint from the
party torch, animated flames and active indoor lights. Each actor considers
the two strongest nearby sources within 1,500 units. Walls and moving door
panels block their contributions. The game samples light intensity at the
same 16 Hz cadence as flames and sends a single value through Bevy's
mesh tag, so actors can share animation materials. Classic clears the tint.

Sun shadows use two cascades with a split at 1,600 world units and the
existing 10,000-unit maximum distance.
Actor and billboard shadows are off by default, and neither preset turns
them on. Copies of neighbouring maps' decorations follow `billboard_shadows`.
Projectiles and trails never cast or receive shadows. See
`scenery_copies_keep_the_billboard_shadow_choice`.
The console `profile` command leaves controls unchanged. Selecting a preset
in Advanced also sets mouse look, always run, strafe and crosshair defaults.
Both keep reflective water and SSAO independent. See the [world settings guide](playing.md#world-settings).

The console accepts `time pause` and `time resume` alongside `stop` and
`start`. The developer command `time set HH:MM` moves the gameplay clock
within its current day, preserving pause state. This can affect timed events.
`settings save` is also available as `save_cfg`.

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
- `CheckSkill` reads the selected member through `Party::get_member_var` and tests rank and mastery separately with `openmm_data::evt::check_skill`.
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

### Hiring and dismissing followers

A joinable NPC with a profession offers **Join**. The conversation shows the profession's offer from NPCPROF.TXT. Choose **More Information** for the benefit or **Hire** to confirm. The active speaker must be able to act. The two slots, fee and free Burglar exception follow MM6.exe 0x4967e3–0x496834. The HUD uses the two portrait offsets read at 0x48679a, (491, 149) and (561, 149). Select a portrait to see the benefit or dismiss the follower. Dismissal does not refund the fee.

Party.bin stores the two 60-byte records at 0x5b34 and two Windows-1252 names at 0xfbfe. OpenMM preserves the source identity separately because generated NPC numbers repeat across maps. Fixed NPCs retain their original location in npcdata.bin while hired. Dismissal or party defeat restores that location. The EVT IsNPCInParty check reads the roster and fixed NPC flags.

EVT gold pickups apply Factor, Banker and Pirate bonuses and subtract the follower share (0x41ef11–0x41efd6). Porter, Quarter Master and Gypsy reduce camping costs to a minimum of one ration (0x41d611). Not every profession benefit or daily ability is implemented. A hired street actor may remain visible in town, but hiring that same source slot twice is blocked.

### EVT rewards and quest turn-ins

The dispatcher checks the selected characters’ real backpack, worn items, award bits, class and experience. Item grants and deliveries update the character record and the aggregate inventory counter together. Random awards use RNDITEMS category weights (MM6 0x44882b). Quest and award feedback uses the original face cues 96 and 93 (0x4416c0 and 0x4417d6) and sound 20001. The installed GLOBAL.EVT event 6 fixture checks Chime of Harmony delivery from the third backpack, QBit 84 removal, 5,000 gold, reputation 50, award 54 and 10,000 XP per character. This fixture exercises the reward instructions separately from dialogue and the renderer.

An Exit ends the current script. It leaves independent pending map triggers and feedback in the queue. Changing maps has separate cleanup.

### Chest contents

OpenChest and ToggleChestFlag use the map filename and the explicit zero-based EVT slot. The native actor count is at byte 1944 in a DDM or 883 in a DLV. After those 548-byte actors and the counted 100-byte objects come twenty 4204-byte MapChest records. Each holds a picture, flags, 140 item records and a signed grid. The executable displays nine columns and nine rows (0x4bd18c and 0x4bd1ac). The loader preserves already placed anchors and complete 28-byte item records, including charges and modifiers.

Fresh campaigns read Games.lod. Other slots prefer their own map delta. Negative placeholders use the installed MAPSTATS and RNDITEMS data and the tier ranges, branch thresholds and gold amounts from 0x456353–0x45668f. OpenMM rolls these on first access using its own random sequence. Generated equipment currently uses the base item without rolling additional magical properties. A full pack leaves the chest intact. Items that do not fit the board wait for space. The session saves the resulting board, overflow, and trap flags in openmm.ron, leaving the original deltas unchanged.
