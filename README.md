# OpenMM

OpenMM is an open-source engine for **Might and Magic VI**, with outdoor previews for **VII and VIII**. You need an installed copy of the game you want to run.

## Quick start

1. [Download OpenMM](https://github.com/roarc0/openmm/releases) for your system and extract the entire archive. Keep `assets/` next to the executable.
2. In the extracted folder, create `openmm.toml`. Use the line for your game and replace the example path with the folder **containing** `data/`. Use forward slashes even on Windows.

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

For VI on Windows, you can also double-click `openmm.exe`.

[Setup and controls](docs/playing.md) · [Build from source](docs/building.md)
