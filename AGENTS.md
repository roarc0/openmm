# OpenMM

One Rust engine for Might and Magic VI, VII and VIII. VI is active. Preserve original gameplay and feel, with optional presentation improvements for modern screens and GPUs. See the [development guide](docs/README.md) for priorities and evidence standards.

Edit `AGENTS.md` directly. `CLAUDE.md` is a relative symlink to this file. See [implementation rules](#rules), [architecture](#architecture) and the [documentation index](#documentation-index).

## Choose work

Start with [the VI task guide](docs/mm6/README.md#pick-the-next-task) for a player-facing issue or [engineering tasks](docs/todo.md#engine-structure) for maintenance. Prefer the smallest change that removes a reproduced failure or demonstrated duplication. Keep broader refactors separate.

Commit coherent, tested milestones periodically during long tasks. Prefer concise, evidence-based guidance and keep game-specific findings in the feature docs.

When changing a compatibility claim, update [status](docs/status.md) and its [verification record](docs/mm6/checks.md) together. Record durable design choices in [decisions](docs/decisions.md).

## Investigate safely

Keep installation files read-only. Use `scripts/run_og.sh --isolated` for live comparisons. MM6 Quick Start can overwrite `data/new.lod`. Never link the installation into a writable comparison copy.

Keep edition rules, layouts and original constants in their game modules. Share mechanics and infrastructure when callers have the same behavior. Test affected editions when moving shared code.

Classic targets original visuals, timing, input and gameplay. Modern may enhance immersion while preserving gameplay outcomes. Keep their evidence separate. For VI, use [the compatibility map](docs/mm6/coverage.md) and `just mm6-review ROOT --out NEW_DIRECTORY`. Record code tests, executable findings and paired captures separately. Mark scripted steps, save readbacks and unverified cases explicitly.

Before suggesting VI work, run `just mm6-progress` and check the [delivery ledger](docs/mm6/progress.md). Track concrete gaps under stable case IDs, link a regression or original observation and distinguish missing behavior from missing evidence. Close the specific case when proven. Never infer game completion from a test count. Keep the [VI scorecard](docs/mm6/acceptance.md) scope fixed per version and validate new evidence with `just mm6-progress --log PATH`.

Choose one [investigation](docs/mm6/investigations.md) and state the player action, expected change and negative control. Check the current revision and open edits. Start with the first divergent input, tick or saved field. Preserve a minimal failing regression before changing a rule.

For installed runs, set `OPENMM_PATH_MM6` to the absolute installation root. Run `just mm6-preflight` (add `--campaign` for movies) and verify test-specific fixtures. Early returns provide no evidence. Follow the [comparison procedure](docs/mm6/validation.md). Use `just mm6-save-diff ORIGINAL OPENMM` for selected party fields.

## Verify and hand off

Run `just dev-check` after changing investigation tools or ledgers. Report the case ID, revision, commands run, staged steps, first mismatch and remaining uncertainty. Keep private captures and saves outside Git. Recheck overlapping edits before committing.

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

For installed VI runs set `OPENMM_PATH_MM6` to the absolute installation root containing `MM6.exe` and `data/`. Run `just mm6-preflight` before using the installation. `just dev-check` exercises the Python tools and documentation without game data.

Uses mold linker for fast linking (`.cargo/config.toml`). Install: `pacman -S mold` or `apt install mold`.

## Architecture

The Cargo workspace contains three crates.

- **`openmm-archive`** — Native LOD, SND and VID archive access and shared compression
- **`openmm-data`** — Game-specific maps, models, tables, palettes, images and saves, independent of the engine
- **`openmm`** — Bevy 0.20 game engine application
  - `lib.rs` selects one runtime. Keep gameplay in `mm6/`, `mm7/` or `mm8/`. VII and VIII install the title menu and outdoor preview.
  - Keep edition assets under `openmm/assets/mm6/`, `mm7/` and `mm8/`. Each has its own `screens/menu.ron`. Shared shader programs live under `openmm/assets/shared/shaders/`.
  - `shared/` holds engine setup, image sampling, sky geometry and the outdoor preview. Keep it independent of game modules.
  - `shared/world.rs` prepares terrain and textured meshes. Keep actor spawning, event bindings and collision rules in the game runtime.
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

## Rules

### Before editing

- Plan the change, module boundaries, affected callers, risk and checks before implementation. Check the current diff for overlapping work. Prefer a small refactor with a measurable benefit.
- For bugs, write a failing regression first. Turn verified values from original data into assertions immediately. Never commit print-only tests. Use [the VI evidence guide](docs/mm6/evidence.md) to separate installed data, executable observations and hypotheses. Verify edition-specific offsets and enum values independently.
- For format work, follow [Debugging Game Data](#debugging-game-data). Document layouts, fields and findings alongside their tests.

### Implementation

- Keep archive layouts in `openmm-archive`, edition-specific parsing and pure rules in `openmm-data`, gameplay and presentation in `openmm`. Keep constants, mappings and data tables at their source. Never duplicate format ranges inline in gameplay.
- Give each module one responsibility and a small API. Split distinct responsibilities, reused logic or separate data boundaries. A long file warrants inspection, especially when navigation is difficult. Keep tightly coupled, single-use helpers together.
- Use idiomatic Rust, explicit ownership and `Result` or `Option` for recoverable failures. Document the invariant for any unsafe code. Plugins own a coherent concern. Use Bevy commands, messages and resources for communication across systems. Log failures with enough context to reproduce them.
- Use the existing coordinate, texture and scheduling helpers below. Keep gameplay outcomes independent of optional presentation settings.

### Before committing

- Update feature docs with behavior changes in the same commit or PR. Add, rename or remove entries in the [index](#documentation-index) alongside the corresponding Markdown files.
- For Rust changes run focused regressions, `just test` and `just lint`. Run the relevant installed-data tests explicitly. Use `just fix` only when its workspace-wide edits cannot modify unrelated work. For tooling and ledger changes run `just dev-check` and exercise the changed commands directly.
- Review the diff for unused code, stale links, accidental changes and placeholders. Explain non-obvious invariants. Commit tested milestones separately using `git commit --no-gpg-sign`.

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

- [game_input_active](openmm/src/mm6/game/ui/mod.rs) gates ordinary world input on the UI, modal stack, console and inspection state.
- `is_world_mode` requires the world view with no modal. Use `battle_view` for input tied to the active battle overlay.
- [turns::simulation](openmm/src/mm6/game/player/party/turns.rs) also allows active battle steps while the turn panel is on top. Waiting for input suspends those steps. Test a nested modal, dismissal and return to the correct phase.
- For HUD geometry see [HUD rendering](docs/hud-rendering.md). Check the viewport and pointer transformation together.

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
- `ClickableFaces` resource holds clickable face geometry for ray-plane intersection
- `indoor_interact_system` casts ray from camera, tests against clickable faces, dispatches EVT events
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

### Render scale

- `render_scale` config (0.1–1.0, default 1.0): renders 3D at a fraction of the window resolution. HUD stays at native res.
- Console: `render_scale 0.5` or `rs 0.5`. Essential on 4K displays — borderless mode ignores `width`/`height` and renders at native monitor resolution.
- At scale < 1.0, the 3D camera renders to a low-res off-screen image (`RenderScaleState` resource). A UI `ImageNode` stretches the result to fill the viewport area.
- At scale 1.0 (default), renders directly to the window viewport with no overhead.
- `viewport.rs` manages the render target lifecycle: creates the image + display node when scaling down, tears it down when returning to 1.0.

### Player details

- Use [PlayerSettings defaults](openmm/src/mm6/game/player/mod.rs) for movement constants and camera dimensions.
- FOV 75° outdoor / 60° indoor. `SpatialListener` on `PlayerCamera` child entity, not `Player` root.
- `PlayerInputSet` system set label — dependent systems must run `.after(PlayerInputSet)`.

> Full player settings and physics/collision: see `docs/player-physics.md`.

### In-game clock (GameTime)

- `GameTime` resource in `mm6/game/state/time.rs` — authoritative in-game clock, 2 real seconds = 1 game minute.
- Epoch: midnight, January 1, Year 1165 (Monday). Default start: 9:00am.
- `time_of_day() -> f32`: 0.0 = midnight, 0.5 = noon, 0.75 = 6pm — consumed by lighting and sky.
- `format_datetime() -> String`: e.g. `"Monday Jan 1 1165 9:00am"`.
- `calendar_date() -> (year, month, day)`, `hour()`, `minute()`, `day_of_week()`.
- [Clock advancement](openmm/src/mm6/game/state/time.rs) uses `turns::simulation`. Test calendar jumps from rest, training and travel separately.
- `GameTimePlugin` registered in `InGamePlugin`. Do NOT put time-related state in `WorldState`.

### WorldState and game variables

- `WorldState` = runtime source of truth; `ActiveSave` = current .mm6 LOD archive (replaces old JSON GameSave).
- Inspect [campaign reset checks](docs/mm6/checks.md#c01) for starting values. Compare local map variables with the saved map state on return.
- `Party`: 4 fixed members; `active_target` set by `ForPartyMember` EVT opcode.

> Full details (party skills, map events, NPC tables, save format): see `docs/game-state.md`.

> HUD internals, lighting, sky, and terrain shaders: see `docs/hud-rendering.md`.

### Map names and save system

- `MapName` enum: `Outdoor(OdmName)` or `Indoor(String)`. `TryFrom<&str>` parses `"oute3"` (5 chars, starts with `"out"`) as outdoor; anything else as indoor.
- `OdmName` supports directional navigation: `go_north/go_south/go_east/go_west` return `Option<OdmName>` (None at boundary). Valid columns `'a'–'e'`, rows `'1'–'3'`.
- `ActiveSave` holds the active archive. New campaigns reset template state. See `docs/mm6/checks.md` for starting values and checkpoint coverage.
- `GameAssets` resource: wraps `Assets` + quest bit names. `lod()` for decoded sprites, bitmaps, icons, fonts.

### Developer console

- With the console enabled, F1 selects the Console tab in Advanced. See the [toggle handler](openmm/src/mm6/screens/debug/console/mod.rs) for cursor restoration.
- Screen editor is a separate startup mode. Launch with `--editor` (or `just run-editor`) in builds that include the `openmm/editor` feature.
- Editor sound preview uses the sound effects handler path (`PlayUiSoundEvent`) even in dedicated editor mode.
- Editor key binding UI accepts canonical keys up to `F11` (not `F12`).
- Command history: up/down arrow keys navigate; `saved_input` preserves the draft while browsing.
- Max output lines: `MAX_OUTPUT_LINES = 50`. Beyond this, oldest lines are removed.
- Available commands include: `load <map>`, `msaa <0/1/2/4>`, `fullscreen`, `borderless`, `windowed`, `exit`, `lighting <enhanced|flat>`, `fog <start> <end>`, `music <vol>`, `sfx <vol>`, `render_scale <0.25–1.0>` (alias `rs`), and others. Type `help` in-game for the current list.

### openmm-data crate structure

See `docs/openmm-data-crate.md` for full module listing.

## Documentation Index

Run `just dev-check` after adding, removing or renaming a page. Each Markdown file under `docs/` belongs here once.

### Development and delivery

- `docs/README.md` — goals for VI–VIII, presentation standards and development process
- `docs/status.md` — current scope, verification levels and next comparisons
- `docs/todo.md` — engineering backlog
- `docs/production.md` — Release workflow audit, candidate checks and archive trials
- `docs/decisions.md` — design choices, rationale and conditions for revisiting them

### VI workflow and evidence

- `docs/mm6/README.md` — Implementing Might and Magic VI in OpenMM
- `docs/mm6/playability.md` — Strengths, gaps and route priorities
- `docs/mm6/investigations.md` — Playability case index and controls
- `docs/mm6/progress.md` — Stable delivery case IDs
- `docs/mm6/acceptance.md` — Versioned playability scorecard
- `docs/mm6/coverage.md` — Classic comparison priorities
- `docs/mm6/evidence.md` — Evidence, edition and repeatable checks
- `docs/mm6/validation.md` — Fixture checks, independent play and save readback
- `docs/mm6/checks.md` — executable observations, data comparisons and regression results
- `docs/mm6/release.md` — Player-facing features and release verification

### VI investigation procedures

- `docs/mm6/campaign-runs.md` — Custom party through Hive, alternate quests and promotion evidence
- `docs/mm6/combat-runs.md` — Fight timelines and spell validation
- `docs/mm6/presentation-runs.md` — Classic frames, controls, audio and performance
- `docs/mm6/save-runs.md` — Interrupted writes, native transfers and probe limits
- `docs/mm6/world-runs.md` — Services, travel, timers and optional content

### VI content inventories

- `docs/mm6/map-coverage.md` — Map exercises and staged visits
- `docs/mm6/quest-coverage.md` — Journal objective regressions
- `docs/mm6/spell-coverage.md` — Spell effect assertions
- `docs/mm6/maps.md` — All 67 maps and their script workloads
- `docs/mm6/quest-index.md` — Quest log and bit cross-reference
- `docs/mm6/progression-tables.md` — Creation, class growth and training data
- `docs/mm6/bestiary.md` — Monster behavior test matrix
- `docs/mm6/opcodes.md` — MM6 event instruction inventory
- `docs/mm6/dungeon-events.md` — Dungeons and temples
- `docs/mm6/outdoor-events.md` — Outdoor events
- `docs/mm6/special-events.md` — Castles, endgame and special maps
- `docs/mm6/global-events.md` — Global dialogue and event index

### VI mechanics

- `docs/mm6/campaign.md` — Quest state, campaign and endings
- `docs/mm6/combat.md` — Combat, monster AI and spellcasting
- `docs/mm6/economy.md` — Items, containers, towns and NPCs
- `docs/mm6/events.md` — Event execution and compatibility defects
- `docs/mm6/party.md` — Party, character development and training
- `docs/mm6/persistence.md` — LODs, new game and save compatibility
- `docs/mm6/services.md` — House and profession coverage
- `docs/mm6/spells.md` — All 99 spell implementation targets
- `docs/mm6/travel.md` — Scheduled transport and portals
- `docs/mm6/world.md` — World simulation, travel and map lifecycle

### Engine reference

- `docs/actors-and-sprites.md` — actor/NPC/monster sprite system, DSFT resolution, variants, caching, wander AI, interaction
- `docs/game-state.md` — WorldState, GameVariables, Party, MapEvents, save system
- `docs/hud-rendering.md` — HUD camera, elements, UiState/FooterText, minimap, lighting, sky, terrain shaders
- `docs/loading-pipeline.md` — LoadRequest, pipeline steps, PreparedWorld, spawn priorities
- `docs/openmm-data-crate.md` — full openmm-data crate module listing
- `docs/player-physics.md` — PlayerSettings, camera, input, gravity, collision, slopes, doors
- `docs/quirks.md` — Engine quirks and workarounds
- `docs/sound-system.md` — SoundManager, events, music, footsteps, spatial audio
- `docs/terrain-tileset.md` — tile table format, tileset enums, atlas generation

## Debugging Game Data

**Always redump and inspect the output before digging into code. Raw decompressed data is fine to read; never try to parse compressed LOD data by hand.**

**Never dig through LOD binary data by hand when investigating a bug or format.** The `data/dump/` directory is a pre-dumped, human-readable cache of game data — always start there.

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

- **Release linking** — The `openmm/dev` feature enables Bevy dynamic linking. Use `just release` without dev features for a portable candidate. Test the extracted archive outside the checkout. See [production checks](docs/production.md).
- **Stale map resources on reload**: `loading_setup` explicitly removes `PreparedWorld`, `PreparedIndoorWorld`, `BlvDoors`, `DoorColliders`, `ClickableFaces`, `TouchTriggerFaces`. If you add a new per-map resource, add it to that cleanup list or it will persist across map changes.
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
- Keep AGENTS.md up to date when dependency versions, architecture, or conventions change
- Document notable engine findings in `docs/` — see `docs/actors-and-sprites.md` for the actor/sprite system, but create more sections based on the topic.

## Upcoming Work / TODOs

See `docs/todo.md`.
