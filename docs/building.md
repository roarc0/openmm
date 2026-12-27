# Building and profiling OpenMM

[Quick start](../README.md) · [Game selection](playing.md#select-a-game) · [Engine reference](engine.md) · [Development guide](README.md)

## Build from Source

### Prerequisites

Install Rust via [rustup](https://rustup.rs/). The repository pins Rust 1.101.0. Set the [game path](playing.md#use-an-existing-installation) in the repository root before running. For a checkout with the game in `data/mm6/`, use `path_mm6 = "./data/mm6"`.

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The toolchain file includes rustfmt and Clippy. Cargo uses resolver 3 and
shares common versions in the root `[workspace.dependencies]` table. Run
`cargo update` when refreshing dependencies and commit the reviewed lockfile.
The release recipes and CI builds use `--locked` to detect drift.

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

### Run a built executable

After building, run the executable:

```bash
# From workspace root
./target/release/openmm

# Start on a specific map
./target/release/openmm --map oute3
```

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

## Project Structure

- **`openmm-archive/`** - [Native archive readers and writers](openmm-data-crate.md) for tools and the game
- **`openmm-data/`** - Shared map geometry and sprites, with MM6 tables and saves under `src/games/mm6/`
- **`openmm/src/mm6/`** - VI gameplay, screens, loading and editor
- **`openmm/src/mm7/`** and **`openmm/src/mm8/`** - Separate launch paths for the VII and VIII outdoor previews
- **`openmm/src/shared/`** and **`openmm/src/system/`** - Bevy setup, world meshes, texture filtering, outdoor preview, configuration and logging
- **`docs/`** - Technical documentation
- **`openmm/assets/`** - Asset metadata and configuration files

## Contributing

Contributions are welcome! Please ensure:
- Code passes `just lint` (formatting and clippy checks)
- Tests pass with `just test`
- Follow the conventions documented in [AGENTS.md](../AGENTS.md)

See [COVERAGE.md](../COVERAGE.md) for information about code coverage setup.

### Creating Releases

See [RELEASING.md](../RELEASING.md) for instructions on creating new releases. The CI pipeline automatically builds binaries for Linux, Windows, and macOS when you push a version tag.
