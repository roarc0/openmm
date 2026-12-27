# OpenMM

OpenMM is an open-source Rust engine for **Might and Magic VI, VII and VIII** on Windows, Linux and macOS. Play with the original artwork in Classic mode or try Modern mode with dynamic lighting and optional reflective water.

[Download OpenMM](https://github.com/roarc0/openmm/releases) · [Watch the demo](https://www.youtube.com/watch?v=xBLvt3cBPcw) · [Build from source](#build-from-source) · [Project status](docs/status.md)

## What you can play

**Might and Magic VI** is the main focus. Create a party, take on quests in New Sorpigal, explore dungeons and save your progress. A full campaign and save compatibility with the original game are still being verified.

**VII and VIII** offer interactive outdoor previews. Walk or fly across Emerald Island in VII or Dagger Wound Island in VIII, inspect characters and try different equipment. These previews do not yet support combat, dialogue, indoor maps or persistent saves.

## Quick start

You need your own installed copy of the game you want to run. OpenMM reads the original files from that installation.

1. Download the [release archive](https://github.com/roarc0/openmm/releases) for your system and extract it. Keep `assets/` next to the executable.
2. Create `openmm.toml` in the extracted folder. Keep the line for your game and point it to the folder **containing** `data/`. Use forward slashes even on Windows.

   ```toml
   path_mm6 = "C:/Games/MM6"
   path_mm7 = "C:/Games/MM7"
   path_mm8 = "C:/Games/MM8"
   ```

3. Open a terminal in the extracted folder and run the command for your game.

   | Game | Windows (PowerShell) | Linux / macOS |
   | --- | --- | --- |
   | VI | `.\openmm.exe` | `./openmm` |
   | VII | `.\openmm.exe --game 7` | `./openmm --game 7` |
   | VIII | `.\openmm.exe --game 8` | `./openmm --game 8` |

On Windows, double-clicking `openmm.exe` starts VI. In the VII and VIII previews, choose **New** to explore the starting island or **Load** to pick a map.

## Build from source

Install [Git](https://git-scm.com/) and [Rust via rustup](https://rustup.rs/). On Linux, install the [system dependencies](docs/building.md#system-dependencies) first.

```bash
git clone https://github.com/roarc0/openmm.git
cd openmm
cargo build --release --locked -p openmm
```

Create `openmm.toml` in the repository root as shown in [Quick start](#quick-start). From that directory, run `cargo run --release --locked -p openmm` for VI. Append `-- --game 7` or `-- --game 8` for the previews.

## Guides

[Setup and controls](docs/playing.md) · [Build options and profiling](docs/building.md) · [Development guide](docs/README.md) · [Roadmap](docs/todo.md)

OpenMM is an independent fan project licensed under [Apache 2.0](LICENSE). Original game data is not included.
