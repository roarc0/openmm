# OpenMM

[![CI](https://github.com/roarc0/openmm/actions/workflows/ci.yml/badge.svg)](https://github.com/roarc0/openmm/actions/workflows/ci.yml)
[![Release](https://github.com/roarc0/openmm/actions/workflows/release.yml/badge.svg)](https://github.com/roarc0/openmm/actions/workflows/release.yml)
[![codecov](https://codecov.io/gh/roarc0/openmm/branch/main/graph/badge.svg)](https://codecov.io/gh/roarc0/openmm)

OpenMM is a Rust engine for playing Might and Magic with the original game data. **VI is in development. VII and VIII are planned.** The goal is to preserve the pace, controls, art, sound and gameplay of each game, with optional improvements for modern displays and GPUs such as reflective water, shadows and higher rendering resolutions.

Explore indoor and outdoor maps, start a party, talk to NPCs, fight, cast spells and save local checkpoints. These paths are under development. Full campaigns and save interchange with the original engine still need verification.

[Development guide](docs/README.md) · [What works and what needs work](docs/status.md) · [MM6 mechanics](docs/mm6/README.md) · [MM6.exe checks](docs/mm6/checks.md) · [Demo video](https://www.youtube.com/watch?v=xBLvt3cBPcw)

> OpenMM is an independent fan project unaffiliated with Ubisoft or New World Computing. You must own a copy of Might and Magic VI to use it.

## Requirements

- **Might and Magic VI game data files** (you must own a copy of the original game)
- Rust toolchain (see Build section)
- System dependencies:
  - **All platforms**: Rust 1.101.0 via [rustup](https://rustup.rs/)
  - **Linux**: libasound2-dev, libudev-dev, pkg-config, libwayland-dev, libxkbcommon-dev
  - **macOS / Windows**: No additional system dependencies

## Installation

### Download Pre-built Binaries (Recommended)

1. Download the latest release for your platform from the [Releases page](https://github.com/roarc0/openmm/releases)
2. Extract the archive
3. Place your Might and Magic VI game data files in the correct location (see Setup Game Data below)
4. Run the executable

## Game Data Setup

OpenMM requires the original Might and Magic VI data files (`games.lod`, `bitmaps.lod`, `icons.lod`, `sprites.lod`, etc.).

> MM6 is available on [GOG](https://www.gog.com). The GOG version installs directly to a folder you can point the engine at.

The engine searches for game data in this order:

**Option 0 - Config file (default):**
```toml
path_mm6 = "./mm6"
```

`path_mm6` points at the MM6 install root. OpenMM reads game data from `path_mm6/data/`.

**Option 1 — Environment variable (any build):**
```bash
export OPENMM_PATH_MM6=/path/to/your/mm6
./openmm
```

**Option 2 — `mm6/` folder next to the binary (recommended for releases):**

Place your MM6 installation folder (or a copy of it) as `mm6/` in the same directory as the executable. The engine expects original data files inside `mm6/data/`:

```
openmm          ← binary
mm6/
  data/
    games.lod
    bitmaps.lod
    ...
```

**Option 3 — `data/mm6/` folder (standard for local development):**

In the source repository, the engine defaults to looking for data in `data/mm6/data/`:

```
data/mm6/
  data/
    games.lod
    ...
```


## Build from Source

### Prerequisites

Install Rust via [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### System Dependencies

**Linux (Debian/Ubuntu):**
```bash
sudo apt-get install libasound2-dev libudev-dev pkg-config libwayland-dev libxkbcommon-dev
```

**Linux (Arch):**
```bash
sudo pacman -S alsa-lib systemd-libs pkg-config wayland libxkbcommon
```

**Optional: Install mold linker for faster builds (Linux only):**
```bash
# Arch
sudo pacman -S mold

# Ubuntu/Debian
sudo apt install mold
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
cargo build --release
cargo run --release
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

After building, run the executable:

```bash
# From workspace root
./target/release/openmm

# Start on a specific map
./target/release/openmm --map oute3
```

### World settings

Open **Options → World settings** or **F1 → Settings**. Select a profile, try
different skies, then use **Save settings** to write the active config.
Both presets follow the original day/night schedule. Dawn starts at 05:00,
daylight lasts from 06:00 to 20:00, and dusk ends at 21:00. **Fixed noon**
changes only the lighting. The game clock keeps its normal schedule.

- **Classic** uses the original animated water, flat outdoor lighting and clear skies. It disables the sun disc, sun shadows, bloom and cinematic tone mapping.
- **Modern** uses dynamic lighting, a visible sun, shadows, stars, moon phases, flickering lights, filtered distant terrain and water, smoother sprite edges with MSAA, and automatic weather.
- **Custom** keeps the current values for individual tuning. Existing configs without a profile keep their settings.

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

In **F1 → Settings**, toggle **Flicker** or **SSAO** live. SSAO adds contact
shading and can cost substantial frame time. It starts off and stays independent
of the profile. Try `ssao 32` in the console and compare with `ssao off`.

A named preset supplies its managed settings, including weather. Use
`custom` to specify those fields yourself. Command-line overrides apply last.
Try `--profile modern --weather overcast` for one run.

### Experimental reflective water

Set `reflective_water = true` in `openmm.toml`, or try it for one run with
`./target/release/openmm --map oute3 --reflective-water`.

Modern and Custom can reflect the sky, sun and visible scenery in outdoor water, pools and fountains. Classic always uses the animated water tile and remembers the preference for switching back.
Reflections fade to sky near screen edges. This adds GPU work and is off by default.
Use `--reflective-water false` to override the config for one run.

## Controls

| Input | Action |
|-------|--------|
| **W / Up Arrow** | Move forward |
| **S / Down Arrow** | Move backward |
| **Q / E** | Strafe left / right |
| **A / D** | Rotate left / right (or strafe with `always_strafe = true`) |
| **Left / Right Arrow** | Rotate left / right |
| **Mouse** | Look around (when mouse look is active) |
| **E / Enter / Left Click** | Interact (talk to NPC, open door, enter building) |
| **Hold right mouse button** | Pause combat and inspect enemies, portraits, equipment, inventory, shop offers, spells, stats and skills. Also shows character creation help |
| **Left click, then right click** | Pick up an herb, potion or spell scroll. Right click a portrait to use it or another compatible ingredient to mix |
| **Space** | Jump |
| **Home** | Toggle fly mode |
| **Insert / PageUp** | Fly up / fly down (in fly mode) |
| **PageDown / Delete** | Look up / look down |
| **End** | Reset pitch to level |
| **CapsLock** | Toggle run / walk (run is 25% faster) |
| **F3** | Toggle mouse look |
| **ESC** | Release / grab mouse cursor |
| **Tab** | Cycle through ready party members |
| **F1** | Toggle developer console |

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

Press **F1** to toggle the console (requires `console = true` in `openmm.toml`).

**World settings**

| Command | Description |
|---------|-------------|
| `settings` / `settings save` | Open the panel or save settings to the active file |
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
| `speed <value>` | Set movement speed (default 1024 walk / 1280 run) |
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

- **`openmm-data/`** - Library for reading MM6 data formats (LOD archives, maps, sprites, etc.)
- **`openmm/`** - Bevy game engine application
- **`docs/`** - Technical documentation
- **`assets/`** - Asset metadata and configuration files

## Development

See [CLAUDE.md](CLAUDE.md) for detailed development documentation, architecture, and conventions.

### Contributing

Contributions are welcome! Please ensure:
- Code passes `just lint` (formatting and clippy checks)
- Tests pass with `just test`
- Follow the conventions documented in CLAUDE.md

See [COVERAGE.md](COVERAGE.md) for information about code coverage setup.

### Creating Releases

See [RELEASING.md](RELEASING.md) for instructions on creating new releases. The CI pipeline automatically builds binaries for Linux, Windows, and macOS when you push a version tag.

## License

This is a fan project. You must own a copy of the original Might and Magic VI to use this software.
