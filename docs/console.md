# VI developer console

[Player guide](playing.md) · [World settings](playing.md#world-settings) · [VI controls](playing.md#controls)

Press **F1** during play to focus the Console tab (requires `console = true`).
Press Enter or click Run to submit. Up and Down recall commands and restore
unfinished input. Scroll the log to see earlier output. Commands take effect
immediately. Switch tabs to edit settings without losing your command line.
F1 on the Console tab or Escape closes Advanced. Settings edits are already applied and are written before it closes.

**World settings**

| Command | Description |
|---------|-------------|
| `settings` / `settings save` | Switch to Controls or save live settings to the active file |
| `profile` / `profile modern` | Inspect or select classic, modern or custom |
| `cycle` / `cycle on` / `cycle off` | Inspect lighting, follow the clock or hold noon |
| `sun` / `sun on` / `sun off` | Inspect or change sun disc visibility |
| `weather` | Show weather style, forecast or active override |
| `set_weather fog` / `set_weather clear` / `set_weather overcast` | Temporarily force an outdoor condition for this session |
| `set_weather auto` | Remove the override and resume the selected style |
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
| `torch_shadows on` / `torch_shadows off` | Toggle party and local dungeon shadows. |
| `dungeon_shafts on` / `dungeon_shafts off` | Toggle flame scattering and dust. Requires `torch_shadows on`. |
| `light_shafts on` / `light_shafts off` | Scatter sunlight through the air. Needs `shadows on`. |
| `scorch_marks on` / `scorch_marks off` | Leave fading burns where fire hits walls and ground. |
| `contact_shadows on` / `contact_shadows off` | Trace short sun shadows at the base of objects. |
| `sharpening <0-1>` | Sharpen the 3D view. 0 turns it off. |
| `vignette <0-1>` | Darken the corners. 0 turns it off. |
| `chromatic_aberration <0-1>` | Color fringes toward the edges. 0 turns them off. |
| `auto_exposure on` / `auto_exposure off` | Adapt exposure to the view. Uses HDR and disables MSAA. |
| `occlusion_culling on` / `occlusion_culling off` | Skip hidden geometry on the GPU. |
| `filtering <nearest\|linear>` | Set global texture filtering |
| `tonemapping <none\|reinhard\|aces\|agx\|blender_filmic\|tony_mc_mapface>` | Set tonemapping operator |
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
