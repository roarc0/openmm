# Engine reference

[Development guide](README.md) · [Agent rules](../AGENTS.md)

## Build

```
just build        # debug build
just run          # run (or: just run map=oute3)
just release      # optimized build
just lint         # fmt check + clippy
just clippy       # clippy warnings
just fmt          # auto-format
just test         # run tests
```

`OPENMM_LIGHTING_SWEEP=<dir>` captures the start view at nine clock times, from 05:30 to midnight, then exits. `OPENMM_LIGHTING_SWEEP_TIMES=07:00,12:00` overrides the list. `OPENMM_LIGHTING_SWEEP_WEATHER=fog` forces a condition and `OPENMM_LIGHTING_SWEEP_POSE=x,y,z,yaw` moves the party to the map coordinates printed by `pos`, facing `yaw` degrees. Use a windowed launch on macOS, because a borderless window without a monitor renders black:

```
OPENMM_LIGHTING_SWEEP=/tmp/sweep just run save=autosave --window-mode windowed --width 1280 --height 960
```

`--time-scale <FACTOR>` speeds up the game clock for one launch and is never saved. **Advanced → Developer** changes it during play.
`24` runs a full day in 2 real minutes, `48` in 1 minute:

```
just run save=autosave --time-scale 48
```

`just test-shuffled 7` runs the installed combat tests with their systems shuffled by seed 7. `OPENMM_SHUFFLE_SEED=7 cargo run -p openmm --features openmm/dev,openmm/shuffle` plays with systems in a random but repeatable order. A bug that appears only with some seeds points to a missing ordering constraint. Hidden sync points limit how far systems move, so a clean run proves nothing.

For installed VI runs set `OPENMM_PATH_MM6` to the absolute installation root containing `MM6.exe` and `data/`. Run `just mm6-preflight` before using the installation. `just dev-check` exercises the Python tools and documentation without game data.

Uses mold linker for fast linking (`.cargo/config.toml`). Install: `pacman -S mold` or `apt install mold`.

## Architecture

The Cargo workspace contains three crates.

- **`openmm-archive`** — Native LOD, SND and VID archive access and shared compression. SND readers share the same bytes. VID readers keep the directory and an open file handle. Opening a video reads one clip and looping rewinds its decoder without another disk read.
- **`openmm-data`** — Game-specific maps, models, tables, palettes, images and saves, independent of the engine
- **`openmm`** — Bevy 0.20 game engine application
  - `lib.rs` selects one runtime. Keep gameplay in `mm6/`, `mm7/` or `mm8/`. VII and VIII install the title menu and outdoor preview.
  - Keep edition assets under `openmm/assets/mm6/`, `mm7/` and `mm8/`. Each has its own `screens/menu.ron`. Shared shader programs live under `openmm/assets/shared/shaders/`.
  - `shared/` holds engine setup, image sampling, sky geometry and the outdoor preview. Keep it independent of game modules.
  - `shared/world.rs` prepares terrain and textured meshes. Both outdoor modes compute smooth normals from the height grid before splitting vertices at tile boundaries. Each tile has four atlas corners and six indices. Lighting and shadow bias use vertex normals. Terrain, indoor and BSP materials have no tangent-space maps. Reflective water computes wave normals in its shader. Keep actor spawning, event bindings and collision rules in the game runtime.
  - `openmm-data/src/games/mm6/tables/` owns VI startup tables. The shared map catalog reads only common fields from each edition's table archive.
  - `mm6/screens/`, `mm6/prepare/` and `mm6/editor/` own VI UI, loading and editing. VI save payloads live in `openmm-data/src/games/mm6/save/`.
  - `shared/collision.rs` contains geometry queries. `shared/walking.rs` handles preview movement. VI keeps its party physics in `mm6/game/player/`.
  - `mm6/game/map/` — indoor (BLV), outdoor (ODM), coordinates and spatial index
  - `mm6/game/state/` — WorldState, GameVariables, GameTime
  - `mm6/game/events/` — EVT scripting, event dispatch, event handlers
  - `mm6/game/actors/` — AI, combat, physics, NPC dialogue
  - `mm6/game/ui/` — UiState, UiMode, FooterText, OverlayImage
  - `mm6/game/sprites/` — sprite loading, material, animation
  - `mm6/game/sound/` — audio effects, music, spatial
  - `mm6/game/rendering/` — lighting, sky, viewport
  - `mm6/game/player/` — input, physics, party
  - `mm6/game/spawn/` — shared actor/decoration spawning
  - `mm6/game/interaction/` — click/hover detection, raycasting
  - `mm6/game/save/` — save/load system, ActiveSave resource, .mm6 file bridge

### Implementation conventions

- Plan the boundary, affected callers, risk and checks before editing. Share mechanisms only where editions agree. Keep constants, mappings and ranges in the owning format module and verify edition-specific offsets and enum values independently.
- Give modules a small API and one responsibility. Split reusable logic or distinct data boundaries. Keep tightly coupled, single-use helpers together. Justify refactors with a regression, profile or concrete duplication.
- Prefer explicit ownership and `Result` or `Option` for recoverable errors. Include enough context to reproduce failures. Document the invariant behind every unsafe operation.
- Keep Bevy plugins cohesive. Use commands, messages and resources across systems. Reuse the coordinate, sampling and scheduling helpers below. Keep outcomes independent of presentation settings.
- Use `just fix` only when its workspace-wide edits cannot disturb unrelated changes. Update this reference when dependencies, module boundaries or conventions change.

## Runtime reference

### Coordinate conversion

MM6 coordinate system: X right, Y forward, Z up. Bevy: X right, Y up, Z = -Y_mm6.

- `shared::coords::map_position(x, y, z)` — converts i32 MM6 coords to `[f32; 3]` Bevy coords (no height scaling)
- Height values from the heightmap are scaled by `ODM_HEIGHT_SCALE` (32.0) separately

### Shared image/sampler helpers (shared/textures.rs)

- `dynamic_to_bevy_image(img)` — converts `image::DynamicImage` to Bevy `Image`
- `repeat_linear_sampler()` — repeating UV with linear filtering (sky, water in spawn_world)
- `repeat_sampler()` — repeating UV with default filtering (BSP model textures, water during loading)
- `nearest_sampler()` — nearest-neighbor filtering (terrain atlas)

### Game states

- `Menu` -> `Loading` -> `Game`
- Videos play inline via `InlineVideo` components in screen .ron files (no separate Video state). SMK audio for non-looping clips uses `PlaybackMode::Once` (not `Despawn`) so Bevy’s end-of-playback despawn never races with `LoadScreen` / layer teardown on the same entity.
- `GameEvent::PlayVideo` from EVT is not yet wired to the screen system (logs a warning).
- Loading state runs a step-based pipeline: ParseMap -> BuildTerrain -> BuildAtlas -> BuildModels -> BuildBillboards -> PreloadSprites -> Done
- Map switching (console `load` command or boundary crossing) transitions Game -> Loading -> Game

### Input and simulation

Choose the existing condition for the system. Checking `UiMode::World` alone misses overlays and can prevent turn combat from advancing.

- [game_input_active](../openmm/src/mm6/game/ui/mod.rs) gates ordinary world input on the UI, modal stack, console and inspection state.
- `is_world_mode` requires the world view with no modal. Use `battle_view` for input tied to the active battle overlay.
- [turns::simulation](../openmm/src/mm6/game/player/party/turns.rs) also allows active battle steps while the turn panel is on top. Waiting for input suspends those steps. Test a nested modal, dismissal and return to the correct phase.
- For HUD geometry see [HUD rendering](hud-rendering.md). Check the viewport and pointer transformation together.

### Event dispatch

- `GameEvent` enum in `openmm_data::evt`: SpeakInHouse, MoveToMap, OpenChest, Hint, ChangeDoorState, PlaySound, StatusText, LocationName
- `EventQueue` resource — any system can push events, processed one per frame by `process_events`
- Sub-events use `push_front()` for depth-first processing
- UI-opening events (SpeakInHouse, OpenChest) block the queue until UiMode returns to World
- MoveToMap uses `LoadRequest` + `GameState::Loading` pipeline (same as boundary crossing and debug map switch)
- `mm6/game/interaction/` is trigger-only — detects player interaction, pushes events to queue
- `mm6/game/events/` handles all event logic (scripting, event handlers, map transitions)
- `ChangeDoorState` triggers door open/close/toggle via `BlvDoors` resource

### Screen scripting

- `mm6/screens/scripting.rs` — flat action executor for screen RON files
- Action strings in `on_click`, `on_hover`, `on_end`, `keys` are one of:
  - Screen action (bare): `LoadScreen("menu")`, `ShowSprite("icon")`, `Hint("text")`, `Quit()`, `NewGame()`
  - EVT proxy (`evt:` prefix): `evt:PlaySound(75)`, `evt:Hint("text")`, `evt:StatusText("text")`
  - Control flow: `Compare("condition")`, `Else()`, `End()`
- Compare/Else/End: flat, single-level. Compare sets a flag; actions skip if flag is false; Else flips; End resets.
- Condition expressions: `quest_bit(N)`, `not quest_bit(N)`, `map_var(N) == X`, `gold > X`, `food < X`
- EVT proxy pushes `GameEvent` to `EventQueue` — same sink as the original EVT system, no interference
- `execute_actions()` returns dispatchable actions after control flow evaluation; `runtime.rs` handles the actual side effects

### Indoor maps (BLV) and doors

- Door faces are spawned as individual entities (not batched with static geometry) for animation
- `DoorFace` component tracks door_index and per-vertex door offset indices
- `BlvDoors` resource holds runtime state for all doors (direction, speed, offsets, state)
- `interaction::clickable::Faces` resource holds clickable face geometry for ray-plane intersection
- `world_interact_system` casts ray from camera, tests against clickable faces, dispatches EVT events
- `door_animation_system` advances door timers and updates mesh vertex positions
- Door states: Open/Closed (terminal), Opening/Closing (animating with proportional time reversal)
- Door vertex animation: base offset + direction * distance, converted via `mm6_to_bevy()`
- Pristine DLV files have empty door vertex data — doors spawn as entities but won't animate

### Sound system

Bind fixed gameplay feedback sounds by DSounds name in screen RON. Rust validates the action and reports the outcome. Keep variable sounds driven by the original game tables.

- `SoundManager` resource: DSounds + SndArchive + audio handle cache
- `PlaySoundEvent` = looping spatial audio; `PlayUiSoundEvent` = once-and-despawn non-positional; `PlayMusicEvent` = map music
- Music from filesystem `Music/{track}.mp3`, NOT from LOD. Spatial scale `1.0/1000.0`.

> See `docs/sound-system.md` for full details.

### Sprites and actors

- NPC sprites resolved from DSFT at runtime; preloaded via `build_npc_sprite_table()`. Cache key: `"root@v2p223@64x128"`.
- `SpriteSheet`: `states[state][frame] = [Handle<StandardMaterial>; 5]` (5 directions). Lazy-spawned in distance-sorted, time-budgeted batches.
- `distance_culling` hides entities beyond draw distance; `billboard_face_camera` skips `SpriteSheet` entities.

> Sprite loading details, wander AI, and interaction system: see `docs/actors-and-sprites.md`.

### Loading pipeline details

- `LoadRequest`: set `map_name` + optional `spawn_position`/`spawn_yaw` before entering `GameState::Loading`.
- `loading_setup` removes all per-map resources — if you add a new one, register it there or it persists across map changes.
- Spawn priorities: indoor → `start_points[0]`; outdoor → save pos → "party start" decoration → origin.

> Full pipeline details: see `docs/loading-pipeline.md`.

### VI sprite shadows

Run `just run map=oute3 --profile modern --billboard-shadows true --actor-shadows true` in daylight. Turn beside a tree and a stationary NPC. Their shadows should stay fixed as the camera turns, including when a directional sprite flips. Moving actors should carry their shadows with them. Repeat with both switches off to check that buildings still cast shadows.

The sun sees layers 0 and 1. Layer 1 contains only shadow cutouts, hidden from the player camera. Each cutout shares its parent's mesh and uses the current animation frame viewed from the sun. Its local transform cancels the visible sprite's yaw and horizontal mirroring. The cutout stays vertical, so shadows shorten to a thin line when the sun is directly overhead.

### Render scale

- `render_scale` config (0.1–1.0, default 1.0): renders 3D at a fraction of the window resolution. HUD stays at native res.
- Console: `render_scale 0.5` or `rs 0.5`. Essential on 4K displays — borderless mode ignores `width`/`height` and renders at native monitor resolution.
- The 3D camera renders directly to the window at scale 1.0 unless an effect needs a separate texture. Auto exposure, contact shadows, GPU occlusion culling, vignette and color fringes use that texture even at full resolution.
- At reduced scale or with one of those effects enabled, an `ImageNode` displays the camera texture behind the HUD. Its `RenderScaleState` component caches the size. Map cleanup removes both together so the next camera gets a visible target.
- For a regression check, enter the Abandoned Temple from New Sorpigal with auto exposure on. The corridor should replace the progress bar as the indoor minimap appears. Repeat at half scale with effects off.

### Player details

- Use [PlayerSettings defaults](../openmm/src/mm6/game/player/mod.rs) for movement constants and camera dimensions.
- FOV 75° outdoor / 60° indoor. `SpatialListener` on `PlayerCamera` child entity, not `Player` root.
- `PlayerInputSet` system set label — dependent systems must run `.after(PlayerInputSet)`.

> Full player settings and physics/collision: see `docs/player-physics.md`.

### In-game clock (GameTime)

- `GameTime` resource in `mm6/game/state/time.rs` — authoritative in-game clock, 2 real seconds = 1 game minute.
- Epoch: midnight, January 1, Year 1165 (Monday). Default start: 9:00am.
- `time_of_day() -> f32`: 0.0 = midnight, 0.5 = noon, 0.75 = 6pm — consumed by lighting and sky.
- `format_datetime() -> String`: e.g. `"Monday Jan 1 1165 9:00am"`.
- `calendar_date() -> (year, month, day)`, `hour()`, `minute()`, `day_of_week()`.
- [Clock advancement](../openmm/src/mm6/game/state/time.rs) uses `turns::simulation`. Test calendar jumps from rest, training and travel separately.
- `GameTimePlugin` registered in `InGamePlugin`. Do NOT put time-related state in `WorldState`.

### WorldState and game variables

- `WorldState` = runtime source of truth; `ActiveSave` = current .mm6 LOD archive (replaces old JSON GameSave).
- Inspect [campaign reset checks](mm6/checks.md#c01) for starting values. Compare local map variables with the saved map state on return.
- `Party`: 4 fixed members; `active_target` set by `ForPartyMember` EVT opcode.

> Full details (party skills, map events, NPC tables, save format): see `docs/game-state.md`.

> HUD internals, lighting, sky, and terrain shaders: see `docs/hud-rendering.md`.

### Map names and save system

- `MapName` enum: `Outdoor(OdmName)` or `Indoor(String)`. `TryFrom<&str>` parses `"oute3"` (5 chars, starts with `"out"`) as outdoor; anything else as indoor.
- `OdmName` supports directional navigation: `go_north/go_south/go_east/go_west` return `Option<OdmName>` (None at boundary). Valid columns `'a'–'e'`, rows `'1'–'3'`.
- `ActiveSave` holds the active archive. New campaigns reset template state. See `docs/mm6/checks.md` for starting values and checkpoint coverage.
- `GameAssets` resource: wraps `Assets` + quest bit names. `lod()` for decoded sprites, bitmaps, icons, fonts.

### Developer console

- With the console enabled, F1 selects the Console tab in Advanced. See the [toggle handler](../openmm/src/mm6/screens/debug/console/mod.rs) for cursor restoration.
- Screen editor is a separate startup mode. Launch with `--editor` (or `just run-editor`) in builds that include the `openmm/editor` feature.
- Editor sound preview uses the sound effects handler path (`PlayUiSoundEvent`) even in dedicated editor mode.
- Editor key binding UI accepts canonical keys up to `F11` (not `F12`).
- Command history: up/down arrow keys navigate; `saved_input` preserves the draft while browsing.
- Max output lines: `MAX_OUTPUT_LINES = 50`. Beyond this, oldest lines are removed.
- Available commands include: `load <map>`, `msaa <0/1/2/4>`, `fullscreen`, `borderless`, `windowed`, `exit`, `lighting <basic|classic|modern>`, `fog <start> <end>`, `music <vol>`, `sfx <vol>`, `render_scale <0.25–1.0>` (alias `rs`), and others. Type `help` in-game for the current list.

### openmm-data crate structure

See the [data crate module listing](openmm-data-crate.md).

## Debugging Game Data

Regenerate the relevant output under ignored `data/dump/` from the intended installation. Inspect decoded records first. Use the archive reader for compressed members. A dump produced by the parser under test cannot independently verify that parser.

Dump commands:
```
just dump_assets   # runs openmm_data::bin::dump_assets — writes maps, actors, decorations, etc. to data/dump/
just dump_sounds   # extracts audio to data/dump/sounds/; logs RIFF size/form, warns if form is not WAVE, scans for MIDI signatures only past the 12-byte RIFF header when present
cargo run --example dump_events -- oute3   # EVT / billboard events for a specific map
cargo run --example dump_npc_json          # NPC table → data/dump/npc.json, data/dump/npc2.json
```

File naming convention in `data/dump/`:
- `<map>.odm.json` — outdoor map: header, tile data, spawn points, billboard list, BSP models (height/tile/attr maps skipped — raw bytes)
- `<map>.blv.json` — indoor map: vertices, faces, sector info, light positions, door list
- `<map>.ddm.json` — actor/NPC roster for a map (parsed from DDM)
- `*.json` — structured tables (NPCs, etc.) — useful for small-to-medium datasets
- Prefer `.txt` over `.json` for large geometry data (mesh faces, vertex lists) — JSON is too verbose there

**Workflow:** if you're unsure what a field contains or suspect a parsing bug, re-run the relevant dump, diff the output against expectations in `data/dump/`, then write the test. Do not add `println!` to the parser and re-run the game. Dumps are faster, repeatable, and leave no debug noise in production code.

When adding a new parser or extending an existing one, add a corresponding dump path so future investigators can inspect the data without reading binary.

If a field is missing from the dump output, or the output is confusing or wrong, **fix the dump first** — do not work around it. A better dump is a permanent improvement that helps every future investigation. Treat bad dump output the same way you treat a failing test: the dump is broken, fix it before moving on.

## Common Mistakes

Known pitfalls that have caused bugs or wasted time — read before starting any task:

- **Release linking** — The `openmm/dev` feature enables Bevy dynamic linking. Use `just release` without dev features for a portable candidate. Test the extracted archive outside the checkout. See [production checks](production.md).
- **Stale map resources on reload**: `loading_setup` explicitly removes `PreparedWorld`, `PreparedIndoorWorld`, `BlvDoors`, `DoorColliders`, `interaction::clickable::Faces`, `TouchTriggerFaces`. If you add a new per-map resource, add it to that cleanup list or it will persist across map changes.
- **`PlayerInputSet` ordering**: systems that read player position or react to player input must run `.after(PlayerInputSet)`. Incorrect ordering causes one-frame lag or missed input.
- **Coordinate conversion direction**: MM6 Y is forward (into screen), Bevy Z is backward. The conversion is `bevy_z = -mm6_y`. Getting this sign wrong causes mirrored maps.
- **Camera child vs Player root**: `SpatialListener` is on `PlayerCamera`, not `Player`. Spatial audio attached to the wrong entity will compute wrong distances.
- **`push_front` vs `push_back` in EventQueue**: sub-events from within a running event must use `push_front()` (depth-first). Using `push_back()` delays them until all pending events finish, causing wrong ordering.

## Conventions

- Rust 2024 edition
- Bevy 0.20 ECS patterns: plugins, systems, components, resources
- MM6 coordinate system: X right, Y forward, Z up -> Bevy: X right, Z = -Y, Y = Z. Use `shared::coords::map_position()` for conversions.
- Terrain is a 128x128 heightmap grid with 512-unit tile scale (u8 height values, multiplied by ODM_HEIGHT_SCALE=32)
- Per-state entity markers (InGame, InLoading, etc.) for automatic cleanup on state exit
- Use `OdmName::to_string()` for map filenames instead of inline `format!("out{}{}.odm", ...)`
- Use `assets::dynamic_to_bevy_image()` and sampler helpers instead of inline `Image::from_dynamic()` / `ImageSamplerDescriptor` blocks
- Document notable engine findings in `docs/` — see `docs/actors-and-sprites.md` for the actor/sprite system, but create more sections based on the topic.

## VI resource coverage

Set `OPENMM_PATH_MM6` to one installation and run `just mm6-preflight`. Use a fresh trace per installation or revision. The trace appends unique reads per process. Keep traces and reports local under the ignored build directory.

```sh
OPENMM_RESOURCE_TRACE="$PWD/target/routes.trace" just gameplay
OPENMM_RESOURCE_TRACE="$PWD/target/play.trace" just run
just mm6-resources target/routes.trace target/play.trace
```

Pass just the traces you collected. The report in `target/mm6-resources/` includes the full `inventory.tsv` and sorted `all.tsv`, `used.tsv`, `unseen.tsv` and `resources.diff`. Keys include archive, zero-based directory position, stored size and name. The comparison excludes the new-save template and exact debug names. Keep the error cue separate from Pending. Never trace an extraction or a bulk decoder test alongside gameplay.

Start with `event-gaps.tsv`. The audit follows direct sound, sprite replacement, texture and video operands in global and installed map scripts. Sources show script, event ID and step. `dispatches.txt` records operands reached by the dispatcher. Several sites can share one operand. A read may be a preload, a dispatch may be muted or culled, and a headless scenario may omit the renderer or mixer. Confirm the visible or audible result at the trigger before closing a gap.

Table hints cover item pictures, sound IDs, monster and decoration sounds and sprite frame names. Direction suffix matches are candidates. A sprite event points to its initial image. Scripts marked `no-map` lack a matching ODM or BLV and are outside the map scan. Investigate these and unseen resources before inferring dead content. Reads count successful individual archive fetches, excluding directory iteration, in-memory archives and loose files.

### Loot sources and item persistence

`just mm6-resources` also writes `loot.tsv` and `unseen-loot.tsv`. Follow an EVT source through the chest key to its fixed items, possible gold piles and treasure pools. The source key records map, event ID and step. Chest keys use the map and native chest index. A repeated marker or reward appears once. The result is a set of possible item IDs. It does not predict quantities or pack space.

The scan includes global and map scripts, placed pickups, resolved actors, scripted summons and candidate MapStats monster families. The last group includes variants which might never spawn. Branch conditions, encounter eligibility and artifact history may rule out individual outcomes. Item icons can be shared. Only actual ground objects and pickup-producing summons contribute object sprite hints. Static candidates never increase the read count.

For each pool the audit compares every ordinary weighted draw with the VI cumulative selection rule using OpenMM's category filters. It also checks the no-draw fallback separately through the two set-difference columns. Tier-six unrestricted candidates include artifacts for a fresh party. The comparison excludes artifact odds, the random stream, affixes and placement. See the [loot checks](mm6/checks.md#vi-loot-generation-and-persistence).
