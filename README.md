# OpenMM

OpenMM is an open-source Rust engine for **Might and Magic VI, VII and VIII**. It uses your original game files and offers Classic and Modern graphics.

[Download](https://github.com/roarc0/openmm/releases) · [Watch the demo](https://www.youtube.com/watch?v=xBLvt3cBPcw) · [Player guide](docs/playing.md) · [Build from source](docs/building.md)

## What works today

| Game | What you can try |
| --- | --- |
| **VI** · Playable, in development | Create a party, explore towns and dungeons, fight, talk to NPCs and save your progress. A full campaign and save interchange with the original game still need verification. |
| **VII** · Outdoor preview | Explore Emerald Island or Harmondale, switch between four characters, equip gear and learn a starter spell. |
| **VIII** · Outdoor preview | Explore Dagger Wound Island or Ravenshore, inspect companions and transfer items between inventories. |

Both [outdoor previews](docs/playing.md#select-a-game) support walking, flight and a live minimap. Inventory changes reset when you leave the map. Combat, dialogue, indoor maps and saves are still pending for VII and VIII.

## Quick start

1. Download the archive for Windows, Linux or macOS and extract it into a writable folder. Keep `assets/` beside the executable.
2. Point OpenMM at the game you own. Create `openmm.toml` in the launch folder and set the matching path to the installation **containing** `data/`. Only the selected game is required.

   ```toml
   path_mm6 = "C:/Games/MM6"
   path_mm7 = "C:/Games/MM7"
   path_mm8 = "C:/Games/MM8"
   ```

3. Launch `openmm.exe` on Windows or `./openmm` on Linux and macOS. VI is the default. For VII or VIII, add `--game 7` or `--game 8` in a terminal.

For VI, you can also place a copy of the installation in `mm6/` beside the executable and skip the config file. See [setup and troubleshooting](docs/playing.md#use-an-existing-installation) for other options.

## Development

[Build and run](docs/building.md) · [Development guide](docs/README.md) · [Agent rules](AGENTS.md) · [TODOs](docs/todo.md)

[Current status](docs/status.md) · [VI playability gaps](docs/mm6/playability.md) · [Investigation cases](docs/mm6/investigations.md) · [MM6.exe comparisons](docs/mm6/validation.md)

OpenMM is an independent fan project unaffiliated with Ubisoft or New World Computing. The engine is licensed under [Apache 2.0](LICENSE). Original game data is required and distributed separately.
