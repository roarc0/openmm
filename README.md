# OpenMM

[![CI](https://github.com/roarc0/openmm/actions/workflows/ci.yml/badge.svg)](https://github.com/roarc0/openmm/actions/workflows/ci.yml)
[![Release](https://github.com/roarc0/openmm/actions/workflows/release.yml/badge.svg)](https://github.com/roarc0/openmm/actions/workflows/release.yml)
[![codecov](https://codecov.io/gh/roarc0/openmm/branch/main/graph/badge.svg)](https://codecov.io/gh/roarc0/openmm)

Play **Might and Magic VI** with your original game data. OpenMM is an independent, open-source engine in Rust. You can keep the classic look or try dynamic lighting, smoother terrain and reflective water.

VI is playable and in development. You can create a party, explore, fight, talk to NPCs and save local checkpoints. Full campaigns and save interchange with the original game still need verification. VII and VIII have [read-only outdoor previews](#select-a-game).

[Download OpenMM](https://github.com/roarc0/openmm/releases) · [Watch the demo](https://www.youtube.com/watch?v=xBLvt3cBPcw) · [Check what works](docs/status.md) · [Build from source](#build-from-source)

[VI investigations](docs/mm6/investigations.md) · [Playability gaps](docs/mm6/playability.md) · [TODOs](docs/todo.md) · [Agent workflow](AGENTS.md)

## Start playing

You need your own installed copy of **Might and Magic VI**. The download includes the engine and its interface assets. You only need Rust if you build from source.

1. Download the [release archive](https://github.com/roarc0/openmm/releases) for Windows, Linux or macOS. On Mac, choose `aarch64` for Apple silicon or `x86_64` for Intel.
2. Extract the whole archive into a writable folder. Keep `assets/` beside the executable.
3. Copy your original MM6 installation into that folder and name the copy `mm6`. To use your existing installation without copying it, [set the game path](#use-an-existing-installation) instead.
4. Open `openmm.exe` on Windows. On Linux or macOS, open a terminal in the extracted folder and run `./openmm`.

```text
OpenMM/
  openmm.exe       (openmm on Linux and macOS)
  assets/
  mm6/
    data/
      games.lod
      bitmaps.lod
      icons.lod
      sprites.lod
      new.lod
    Anims/
    Sounds/
```

### First launch

**Advanced** has three tabs. Click a tab, press Tab, or use left and right on the D-pad. Save applies all three tabs together.

- **World** offers Classic with original lighting, animated water, a free pointer and walking. Modern enables mouse look, the crosshair, running and dynamic lighting. Custom restores your starting controls and water preference for individual tuning.
  **Open world** (O) is an optional Modern setting. Leave it off for the normal border prompt, travel time and food cost. Enable it for seamless outdoor crossings. You can also use `--profile modern --open-world`, YAML `open_world: true` or TOML `open_world = true`. [Loading and memory use](docs/loading-pipeline.md#experimental-connected-outdoors)
- **Controls** lets you mix those choices. Pick a world preset first, then adjust mouse look, sensitivity (50–200%), vertical inversion, crosshair, always run and arrow turning or strafing. With a free pointer the arrows always turn, and clicking in the world targets the object under the pointer.
- **Developer** controls the F1 console, debug HUD and outdoor map boundaries independently. Boundary lines default to off even when the HUD is enabled.

Click **Save** or press **Enter**. After the intro, choose **New** to create a party. **Esc** skips setup without saving changes. Once you reach the main menu, setup stays out of the way.

To reopen it, choose **Advanced** below **Exit** on the main menu or press **A**. The previous **S** shortcut still works. On a controller, move with the D-pad, select with **A** and cancel with **B**. You can also launch with `--welcome true` to open setup before the intro or `--welcome false` to bypass it.

During play, **F1** opens the Console tab in Advanced. **Options → Advanced** also works with the console disabled. [See all world settings](#world-settings) · [Controls](#controls)

### Use an existing installation

Create or edit `openmm.toml` in the folder you launch from. Set `path_mm6` to the folder **containing** `data/`. For example, on Windows use forward slashes so TOML reads the path literally.

```toml
path_mm6 = "C:/GOG Games/Might and Magic 6"
```

On Linux or macOS, you can also set the path for one launch. `OPENMM_PATH_MM6` takes precedence over the config file.

```bash
OPENMM_PATH_MM6="/path/to/Might and Magic 6" ./openmm
```

**Game data not found?** Check that `games.lod` and `new.lod` are directly inside the installation’s `data/` folder. If you see `mm6/mm6/data/`, move the inner installation up one level. Keep the original video and sound folders with the installation.

OpenMM is an independent fan project unaffiliated with Ubisoft or New World Computing.

[Development guide](docs/README.md) · [MM6 mechanics](docs/mm6/README.md) · [MM6.exe checks](docs/mm6/checks.md)

## Build from Source

### Prerequisites

Install Rust via [rustup](https://rustup.rs/). The repository pins Rust 1.101.0. Set the [game path](#use-an-existing-installation) in the repository root before running. For a checkout with the game in `data/mm6/`, use `path_mm6 = "./data/mm6"`.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### System Dependencies

**Linux (Debian/Ubuntu):**
```bash
sudo apt-get install clang mold libasound2-dev libudev-dev pkg-config libwayland-dev libxkbcommon-dev
```

**Linux (Arch):**
```bash
sudo pacman -S clang mold alsa-lib systemd-libs pkg-config wayland libxkbcommon
```

### Build Commands

Install `just` with `cargo install just --locked` and use `just help` to list recipes.

```bash
just build               # Debug build
just release             # Optimized release build (portable)
just release-native      # Optimized release build (native CPU, faster)
just run                 # Run debug build
just run map=oute3       # Run with specific map
just run save=autosave   # Load a save
just editor              # Run with internal map editor
just test                # Run tests
just lint                # Check formatting and linting
just fmt                 # Auto-format code
just clippy              # Run clippy linter

# Profiling and Tools
just profile             # Run with per-system performance logging
just profile-chrome      # Generate Chrome tracing profile (ui.perfetto.dev)
just dump_assets         # Extract Bitmaps and Icons from LODs to disk
just dump_vid            # Extract SMK videos from VID archives
```

Or use cargo directly:

```bash
cargo run --release -p openmm --bin openmm
```

For a repeatable comparison, keep the same save, map, resolution and heading.
The following example warms up for 150 frames after loading, measures 750
frames, prints median and 95th percentile frame times, then exits. Change
`modern` to `classic` for the other preset. Omit `OPENMM_BENCH_YAW` to
keep the spawn heading.

```bash
OPENMM_BENCH_YAW=-172.3 cargo run --release -p openmm --example frame_times -- \
  --map d01 --profile modern --fps-cap 0 --vsync off --ssao false --width 1920 --height 1080
```

Set `OPENMM_BENCH_WALK=1` for six seconds of walking and turning after
warmup. The benchmark uses the default arrow bindings and reports distance
travelled, median, p95 and p99 frame times. It ignores manual keyboard
and mouse motion during the run. Keep the window focused, use the same
controls and compare distances to check that both runs followed the same
route. Set `OPENMM_BENCH_SHOT=/tmp/view.png` to capture a warmup frame
before movement starts.

A compositor can still limit presentation to the monitor refresh rate. Check
for a flat frame time before attributing a performance limit to the renderer.

## Running the Game

### Select a game

Run these commands from the workspace with the original installations in
`data/mm6`, `data/mm7` and `data/mm8`. Only the selected installation is needed.
Set `path_mm6`, `path_mm7` or `path_mm8` in the config file to use another
location. The matching `OPENMM_PATH_MM6`, `OPENMM_PATH_MM7` or `OPENMM_PATH_MM8`
environment variable takes precedence.

```bash
just run --game 6               # VI, the default game
just run --game 7               # VII title screen
just run --game 8               # VIII title screen
just run --game 7 --map out02   # Harmondale
just run --game 8 --map out02   # Ravenshore
```

**VII and VIII are outdoor previews.** On the title screen, choose **New**
to explore Emerald Island or Dagger Wound Island. **Load** opens a map picker.
**Credits** displays the game's credits. Esc returns from a map to the title.
Use `--map` to skip the title and exit directly with Esc.

Choose **Classic** or **Modern** in the lower left for this session, or
launch with `--profile modern`. Modern adds filtered textures, directional
lighting, configurable shadows, flickering lights and weather haze. Both
profiles show animated scenery, water and a day/night cycle. Open **Settings**
on the title screen to adjust the preview. Check **Reflections** for ripples,
reflections and a visible bed in shallow water.

Press T to switch between noon and midnight unless the sun is fixed. B flies
to a nearby shoreline on maps with open water. Press **H** for an unobstructed
view and **F1** for controls while the HUD is visible.

**Map and compass** follow your position and heading. Click the minimap or
press **Tab** to see the whole region. Esc closes the map first. Use the
**+** and **−** buttons or keys to zoom the minimap. The HUD uses the
installed artwork.

**Party** — Press **C** or click the selected portrait for **Stats** and
**Skills**. In VII, select a character with **1–4** or click a portrait.
VIII starts with Marinie. Click an empty shield or press **R** to inspect
the 35 named companions. Use Left and Right to browse and Esc to close.

**Inventory** — Open a starting character's sheet and click **Inven** or
press **I**. Drag items to free cells or onto the character. Right-click
to equip or remove gear. Use the magnifier to see all six ring slots. Check **Stats**
for changes to armor and weapon damage. Each character has a separate pack.
The preview resets these sample inventories when you leave the map.

- **Give** an item by clicking it and then another portrait. In VIII,
  browse with **R** and the arrow keys, then click Marinie's portrait.
  Give an item to an empty shield to open the last viewed companion's pack.
  Click the item and Marinie's portrait to return it. This previews transfers
  without recruiting anyone.
- **Brew** by picking up the root in VII or berries in VIII and right-clicking
  the empty bottle. Pick up the potion and right-click a portrait to drink.
  A full character still uses the potion.
- **Learn** a starter spell in VII by placing the book on a character who
  knows that school. The spell appears under **Skills**. Casting, recruitment,
  awards and saving a party are still pending.

Press P to cycle through fixed actors, I for ground items or M for encounter
markers. Each jump enters flight. The viewer shows one representative monster
per encounter marker. It does not roll a full pack or random treasure.
On VIII’s Plane Between Planes (`--game 8 --map pbp`), press L to inspect lava.

Start on foot at Party Start or in the air if no safe start is available.
Walk with WASD, hold Shift to run, and right-drag or use the arrow keys to
look around. Press F to fly, Q/E to descend or climb, and F again to land
over solid ground. Home resets the view. Buildings and terrain support
collision on foot. Party simulation, actor AI, dialogue, item pickup, events,
indoor maps and saves are pending.

For the [original Windows games](#launching-the-original-windows-games-on-linux),
use `just run-og`. For [archive extraction](docs/openmm-data-crate.md#extract-and-inspect-an-installation),
use `just extract 7` or `just extract all`. Extraction is optional.

### Run a built executable

After building, run the executable:

```bash
# From workspace root
./target/release/openmm

# Start on a specific map
./target/release/openmm --map oute3
```

### World settings

Open **Options → Advanced** or select a category from the F1 panel. Type
`settings` in the console to switch to Controls. These use the same searchable
Advanced panel as the title screen.
**Save** applies the draft and writes your edits to the active configuration.
**Cancel** or Escape discards the draft. Either returns to the previous screen.
Console commands still work for temporary adjustments.
Both presets follow the original day/night schedule. Dawn starts at 05:00,
daylight lasts from 06:00 to 20:00, and dusk ends at 21:00. **Fixed noon**
changes only the lighting. The game clock keeps its normal schedule.

- **Classic** uses the original animated water, flat outdoor lighting and clear skies. It disables the sun disc, sun shadows, bloom and cinematic tone mapping.
- **Modern** uses dynamic lighting, a visible sun, shadows, stars, moon phases, flickering lights, filtered distant terrain and water, smoother sprite edges with MSAA, and automatic weather.
- **Custom** keeps the current values for individual tuning. Existing configs without a profile keep their settings.

Classic and Modern adjust movement and pointer defaults alongside visuals. The Developer category includes **Debug HUD** and **Map boundaries**. Press **[** to toggle boundaries during play. Use `debug_play_area = false` in your config or `--debug-play-area false` on launch to hide them.

The dropdown shows average frame time and FPS. **FPS cap** and **VSync**
stay independent when switching profiles. For an uncapped comparison, use
`fps uncapped` or start with `--fps-cap 0 --vsync off`. Keep the camera and
resolution fixed and let new shaders warm up. Use `fps 60` and `vsync auto`
to restore the defaults.

The default file remains `openmm.toml`. For YAML, run
`./target/release/openmm --config openmm.yaml`. For example, to start with a
foggy landscape and no bloom, use the following file.

```yaml
path_mm6: ./data/mm6
profile: custom
weather: fog
lighting: enhanced
shadows: true
bloom: false
flicker: true
ssao: false
ssao_radius: 32.0
```

In **Advanced**, change **Torch flicker** or **Ambient occlusion** and save. SSAO adds contact
shading and can cost substantial frame time. It starts off and stays independent
of the profile. Try `ssao 32` in the console and compare with `ssao off`.

A named preset supplies its managed settings, including weather. Use
`custom` to specify those fields yourself. Command-line overrides apply last.
Try `--profile modern --weather overcast` for one run.

### Experimental reflective water

Enable **Reflective water** on the welcome screen, set `reflective_water = true` in `openmm.toml`, or try it for one run with
`./target/release/openmm --map oute3 --reflective-water`.

In VII and VIII, try `just run --game 7 --profile modern --reflective-water`
or change the game number to 8. The title menu also exposes **Reflections**.

Modern and Custom can reflect the sky, sun and visible scenery in outdoor water, pools and fountains. Classic always uses the animated water tile and remembers the preference for switching back.
Reflections fade to sky near screen edges. This adds GPU work and is off by default.
Use `--reflective-water false` to override the config for one run.

### Launching the original Windows games on Linux

With Wine or Proton installed, put the original game folders in `data/mm6`,
`data/mm7` and `data/mm8`. Each folder should contain its `MM6.exe`, `MM7.exe`
or `MM8.exe`. To use a different installation, set `OPENMM_PATH_MM6`,
`OPENMM_PATH_MM7` or `OPENMM_PATH_MM8` to that folder.

```bash
just run-og                 # VI
just run-og --game 7        # VII
just run-og --game 8        # VIII
```

These commands run the original games. OpenMM gameplay currently supports VI.
The launcher defaults to Proton 11.0 with a separate prefix for each game.
Pass `--isolated` to play a disposable copy or `--choose` to select another Proton build.

## Controls

| Input | Action |
|-------|--------|
| **Up / Down Arrow** | Move forward / backward |
| **Left / Right Arrow** | Turn. Hold Ctrl to sidestep in real time. Mouse look can default to strafing |
| **A** | Attack or shoot. Hold to repeat in real time |
| **S** | Cast the active member’s readied spell. Without a spell or enough SP, attack instead. Hold to repeat in real time |
| **Enter** | Enter or leave turn-based combat |
| **B** | Pass in turn-based combat |
| **Mouse** | Look around (when mouse look is active) |
| **Space** | Search the center of the view for nearby loot, bodies and interactions. In turn-based combat, search for loot only |
| **E / Left Click** | E uses the crosshair. Click uses the pointer when free and the crosshair when locked |
| **Hold right mouse button** | Pause combat and inspect enemies, portraits, equipment, inventory, shop offers, spells, stats and skills. Also shows character creation help |
| **Left click, then right click** | Pick up an herb, potion or spell scroll. Right click a portrait to use it or another compatible ingredient to mix |
| **X** | Jump in real time |
| **Home** | Land. Ctrl+Home toggles developer flight |
| **Page Up / Insert** | Ascend / descend with Fly |
| **PageDown / Delete** | Look up / look down |
| **End** | Reset pitch to level |
| **Shift / Caps Lock** | Hold Shift to reverse the current walk/run setting. Caps Lock toggles it |
| **F3** | Toggle mouse look |
| **ESC** | Release mouse look capture, or open Options when the cursor is free |
| **Tab** | Cycle through ready party members |
| **1–4** | Select a member. Press again to open their sheet. Ctrl+number swaps with the active member in real time |
| **5 / 6** | Talk to a hired follower |
| **Y** | Yell to scatter nearby bystanders in real time |
| **Q / N / M / T / Z** | Quests / autonotes / map / calendar / quick reference |
| **+ or = / −** | Zoom the minimap in / out, including numpad plus and minus |
| **C / R / I** | Spellbook / rest / inventory |
| **F4** | Toggle fullscreen |
| **F1** | Toggle developer console |

Shortcuts change with the active screen.

| Screen | Keys |
|--------|------|
| Character sheet | S stats, K skills, I inventory, A awards |
| Spellbook | Tab cycles studied schools, Space readies the selected spell |
| Rest | R rest and heal, D wait until dawn, H wait one hour, M wait five minutes, Esc exit |
| Options | R resume, N new game, L load, S save, C controls, Q quit |

See the [MM6 keyboard checks](docs/mm6/checks.md#keyboard-shortcuts) for executable references and OpenMM extensions.

### Controller

| Xbox | PlayStation | Action |
|------|-------------|--------|
| Left / right stick | Left / right stick | Move / look |
| X or B | Square or Circle | Interact with the target at the center of the screen |
| Hold right stick click | Hold R3 | Inspect the enemy under the crosshair or a focused help entry |
| RB or RT | R1 or R2 | Attack |
| LB or LT | L1 or L2 | Cast the ready spell |
| Y | Triangle | Cycle through ready party members |
| D-pad ← ↑ ↓ → | D-pad ← ↑ ↓ → | Select party member 1, 2, 3 or 4 respectively |
| A | Cross | Jump in real time or pass in turn-based combat |
| Start | Options | Enter or leave turn-based combat |
| Select / View | Select / Share | Toggle flight |
| Left stick click | L3 | Open Options while exploring |
| D-pad | D-pad | Move the gold highlight between menu buttons or dialogue choices |
| A | Cross | Select the highlighted choice or advance a prompt |
| B | Circle | Go back, cancel a prompt or skip a skippable video |

Move the mouse to switch back to pointer control. Typing names and answers still requires a keyboard.
Use the mouse for item grids and drag-and-drop.

In flight, RT/R2 climbs and LT/L2 descends. Use RB/R1 to attack and LB/L1 to cast.
Press once per action. Combat follows the same recovery rules as keyboard input.

## Developer Console

Press **F1** during play to focus the Console tab (requires `console = true`).
Press Enter or click Run to submit. Up and Down recall commands and restore
unfinished input. Scroll the log to see earlier output. Commands take effect
immediately. Switch tabs to edit settings without losing your command line.
F1 on the Console tab or Escape closes Advanced and discards unsaved settings.

**World settings**

| Command | Description |
|---------|-------------|
| `settings` / `settings save` | Switch to Controls or save live settings to the active file |
| `profile` / `profile modern` | Inspect or select classic, modern or custom |
| `cycle` / `cycle on` / `cycle off` | Inspect lighting, follow the clock or hold noon |
| `sun` / `sun on` / `sun off` | Inspect or change sun disc visibility |
| `weather` / `weather fog` | Inspect or select auto, clear, overcast or fog |
| `time` / `time set 18:30` | Inspect the clock or set local time on the same date |
| `time pause` / `time resume` | Freeze or resume the game clock |
| `time add -2` | Shift the clock by signed hours across dates |

**Navigation**

| Command | Description |
|---------|-------------|
| `load <map>` | Load an outdoor map (`oute3`, `outb2`, …) or indoor dungeon (`d01`–`d20`, and more) |
| `reload` | Reload the current map |
| `go <north\|south\|east\|west>` | Move to the adjacent outdoor zone |
| `pos` | Print current position and yaw |

**Player**

| Command | Description |
|---------|-------------|
| `fly` | Toggle fly mode (no gravity, free vertical movement) |
| `speed <value>` | Set movement speed (default 640 walk / 960 run) |
| `sensitivity <value>` | Set mouse sensitivity |

**Rendering**

| Command | Description |
|---------|-------------|
| `lighting <enhanced\|classic>` | Toggle PBR / unlit rendering |
| `fog <start> <end>` | Set fog distances |
| `draw_distance <value>` | Set entity draw distance |
| `msaa <off\|2\|4\|8>` | Set MSAA sample count |
| `wireframe` | Toggle wireframe mode |
| `shadows` | Toggle shadows |
| `bloom on` / `bloom off` | Toggle optional HDR glow. Both presets start with it off. |
| `flicker on` / `flicker off` | Animate flame light intensity or hold it steady. |
| `ssao on` / `ssao off` / `ssao 32` | Toggle ambient occlusion or enable it with a radius in world units. |
| `filtering <nearest\|linear>` | Set global texture filtering |
| `tonemapping <none\|aces\|agx\|…>` | Set tonemapping operator |
| `exposure <value>` | Set camera exposure |

**Audio**

| Command | Description |
|---------|-------------|
| `music <vol>` | Set music volume (0.0–1.0) |
| `sfx <vol>` | Set sound effects volume (0.0–1.0) |
| `mute` | Mute all audio |
| `unmute` | Unmute all audio |

**Window**

| Command | Description |
|---------|-------------|
| `fullscreen` | Switch to fullscreen |
| `borderless` | Switch to borderless fullscreen |
| `windowed` | Switch to windowed mode |
| `fps` / `fps 120` / `fps uncapped` | Inspect pacing, set the frame cap or disable both the cap and VSync. The `fps_cap` alias still works. |
| `vsync <on\|off\|fast>` | Set vsync mode |

**Debug / Misc**

| Command | Description |
|---------|-------------|
| `debug` | Toggle the debug HUD. Hiding it stops CPU polling and chart updates while frame timing stays available. |
| `clear` | Clear console output |
| `help` | List all available commands |
| `exit` | Quit the game |

Type `help` in-game for the current full list.

## Project Structure

- **`openmm-archive/`** - [Native archive readers and writers](docs/openmm-data-crate.md) for tools and the game
- **`openmm-data/`** - Shared map geometry and sprites, with MM6 tables and saves under `src/games/mm6/`
- **`openmm/src/mm6/`** - VI gameplay, screens, loading and editor
- **`openmm/src/mm7/`** and **`openmm/src/mm8/`** - Separate launch paths for the VII and VIII outdoor previews
- **`openmm/src/shared/`** and **`openmm/src/system/`** - Bevy setup, world meshes, texture filtering, outdoor preview, configuration and logging
- **`docs/`** - Technical documentation
- **`assets/`** - Asset metadata and configuration files

## Development

Start with the [development guide](docs/README.md), [engine reference](docs/engine.md) or [MM6.exe comparison procedure](docs/mm6/validation.md).

### Contributing

Contributions are welcome! Please ensure:
- Code passes `just lint` (formatting and clippy checks)
- Tests pass with `just test`
- Follow the conventions documented in AGENTS.md

See [COVERAGE.md](COVERAGE.md) for information about code coverage setup.

### Creating Releases

See [RELEASING.md](RELEASING.md) for instructions on creating new releases. The CI pipeline automatically builds binaries for Linux, Windows, and macOS when you push a version tag.

## License

This is a fan project. You must own a copy of the original Might and Magic VI to use this software.
