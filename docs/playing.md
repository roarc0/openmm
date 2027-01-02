# Playing OpenMM

[Quick start](../README.md) · [VII and VIII previews](#select-a-game) · [VI controls](#controls) · [Controller](#controller) · [Console](console.md)

## Start playing VI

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

New configurations start with **Modern** for both World and Input. In **Advanced**, click a section or use the controller bumpers to change sections. Each change applies at once and is saved to your configuration file shortly afterwards. **Reset** restores the defaults for every option on the sheet except the game folders.

- **World** offers Classic with balanced dynamic lighting, animated water and a free pointer. Modern enables mouse look, the crosshair and dynamic lighting. Both default to running and smooth turning. Custom restores your last saved combination or starts from the current settings on first use.
  **Open world** is optional in Modern and Custom. Reload the map to rebuild the connected terrain. Leave it off for the normal border prompt, travel time and food cost. Enable it for seamless outdoor crossings. You can also use `--profile modern --open-world`, YAML `open_world: true` or TOML `open_world = true`. [Loading and memory use](loading-pipeline.md#experimental-connected-outdoors)
- **Input** lets you pick a [keyboard and controller profile](#input-profiles) and adjust mouse look. Click **Movement speed** to type a multiplier from 0.1× to 8×, or drag to adjust travel on foot and in flight. Classic uses 1× and switches to Custom if you change it. Modern starts at 1.25×. Combat and the game clock keep their usual pace. Choose 16 or 32 steps in the in-game Controls panel for stepped turning. In Advanced, pick a world preset first, then adjust mouse look, sensitivity (50–200%), vertical inversion, crosshair, always run and arrow turning or strafing. With a free pointer the arrows always turn, and clicking in the world targets the object under the pointer.
- **Developer** controls the F1 console, debug HUD and outdoor map boundaries independently. Boundary lines default to off even when the HUD is enabled.

Click **Done** or press **Enter** or **Esc**. After the intro, choose **New** to create a party. Once you reach the main menu, setup stays out of the way.

To reopen it, choose **Advanced** below **Exit** on the main menu or press **A**. The previous **S** shortcut still works. On a controller, move with the D-pad, select with **A** and close with **B**. You can also launch with `--welcome true` to open setup before the intro or `--welcome false` to bypass it.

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

## Running the game

### Select a game

From a source checkout, use the commands below. With a release, replace
`just run` with `./openmm` or `.\openmm.exe`. Only the selected installation
is needed. The default folders are `mm6`, `data/mm7` and `data/mm8` respectively.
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

For the [original Windows games](building.md#launching-the-original-windows-games-on-linux),
use `just run-og`. For [archive extraction](openmm-data-crate.md#extract-and-inspect-an-installation),
use `just extract 7` or `just extract all`. Extraction is optional.

### World settings

Open **Options → Advanced** or select a category from the F1 panel. Type
`settings` in the console to switch to Input. These use the same searchable
Advanced panel as the title screen.
Edits apply as you make them and are written to the active configuration after
a short pause or when the panel closes. **Reset** restores defaults for the
options on the sheet but keeps the game folders. **Done** or Escape returns to
the previous screen.
Console commands still work for temporary adjustments.

Use **Advanced → Lighting → Tone mapping** or type `tonemap` in the console to list
the available modes. Try `tonemap tony_mc_mapface` for Modern’s default,
`tonemap agx` for deeper shadows, or `tonemap pbr_neutral` for stronger
contrast. The other choices are `reinhard`, `reinhard_luminance`, `aces`,
`blender_filmic`, `somewhat_boring`, `linear` and `none`. Linear keeps
exposure and color grading without a filmic curve. None bypasses the pass
unless bloom or auto exposure needs it.

Both presets follow the original day/night schedule. Dawn starts at 05:00,
daylight lasts from 06:00 to 20:00, and dusk ends at 21:00. **Fixed noon**
changes only the lighting. The game clock keeps its normal schedule.

- **Classic** uses the original animated water, balanced dynamic lighting and map-specific fog. It disables the sun disc, sun shadows, bloom and tone mapping. Select **Basic** under Lighting for flat outdoor lighting. **Modern** uses Tony McMapface tone mapping, which keeps hue and saturation in bright light.
- **Modern** uses dynamic lighting, a visible sun, shadows, stars, moon phases, flickering lights, filtered distant terrain and water, SMAA, and Enhanced weather. Classic uses 2× MSAA. Changing anti-aliasing switches to Custom.
- **Custom** remembers your saved settings across preset changes. Existing configs without a profile keep their settings.

Classic and Modern adjust movement and pointer defaults alongside visuals. The Developer category includes **Debug HUD** and **Map boundaries**. Press **[** to toggle boundaries during play. Use `debug_play_area = false` in your config or `--debug-play-area false` on launch to hide them.

The dropdown shows average frame time and FPS. **FPS cap** and **VSync**
stay independent when switching profiles. For an uncapped comparison, use
`fps uncapped` or start with `--fps-cap 0 --vsync off`. Keep the camera and
resolution fixed and let new shaders warm up. Use `fps 60` and `vsync auto`
to restore the defaults.

The default file remains `openmm.toml`. For YAML, run
`./target/release/openmm --config openmm.yaml`. For example, to start with
Classic weather with modern lighting and no bloom, use the following file.

```yaml
path_mm6: ./data/mm6
profile: custom
weather: classic
lighting: modern
shadows: true
bloom: false
flicker: true
ssao: false
ssao_radius: 32.0
```

In **Advanced**, change **Torch flicker** or **Ambient occlusion**. SSAO adds contact
shading and can cost substantial frame time. Classic disables it so 2× MSAA can run. Modern enables it with SMAA. Try `ssao 32` in the console and compare with `ssao off`.

A named preset supplies its managed settings, including weather. Use
`custom` to specify those fields yourself. Command-line overrides apply last.
Try `--profile modern --weather classic` for one run.

**Advanced → World → Weather style** offers **Classic** and **Enhanced**. Classic
uses the MM6 map’s fog chances. Enhanced rolls every six game hours with
50% clear skies, 25% overcast and 25% fog.
To check the current weather, use `weather` in the [in-game console](console.md).
Only the console can force conditions. Try `set_weather fog`, then
`set_weather auto` to resume the selected style. Overrides expire on restart.

### Optional effects

Find these under **Advanced → Effects**, in the [console](console.md) or as launch
options such as `--light-shafts false`. Changing one switches the profile to Custom.
Modern enables bloom, ambient occlusion, light shafts and scorch marks.
Classic disables all four. Modern also turns off depth of field and motion blur
to keep nearby textures and moving sprites clear.

- **Depth of field** keeps nearby objects sharp. Blur starts beyond the focus distance (800 map units by default). Smaller aperture numbers strengthen the background blur, up to 3 pixels.
- **Bloom** adds a glow around bright highlights in Modern lighting. Modern starts at 0.05. Adjust it in steps of 0.01 or compare `bloom off` with `bloom 0.05` in the console.
- **Ambient occlusion** adds shading where nearby surfaces meet. Disable it first if frame time rises.

- **Torch shadows** let the party torch and up to two nearby dungeon lights cast shadows. **Torch flicker** also moves the party light slightly.
- **Dungeon shafts (needs torch shadows)** scatters light from animated flames through openings and adds drifting dust. Rooms lit only by fixed lights skip the effect. Both dungeon options are in Advanced → Lighting. Modern enables them and Classic disables them. Turn off dungeon shafts first to reduce GPU cost.
- **Sun shafts** scatter sunlight through the air, mostly at sunrise and sunset. They need sun shadows.
- **Scorch marks** fade after 45 seconds. At most 24 stay visible. They do not appear on macOS, where Bevy cannot project them.
- **Contact shadows (experimental)** darken the ground where objects stand. They also turn off smooth sprite edges and can speckle walls.
- **Sharpening** suits TAA or a reduced render scale.
- **Vignette** darkens the corners and **Color fringes** split colors toward the edges.
- **Auto exposure** adapts to the brightness of the view. It uses HDR and disables MSAA.

**Advanced → Display → GPU occlusion culling** skips hidden geometry. It turns off
smooth sprite edges and helps only some scenes, so measure it. Profiles leave it alone.

**Advanced → Developer → Game clock speed** runs the clock from 1x to 48x, where a full
day passes in one real minute. It lasts until you quit and is never saved. `--time-scale`
sets it at launch.

### Experimental reflective water

Enable **Reflective water** on the welcome screen, set `reflective_water = true` in `openmm.toml`, or try it for one run with
`./target/release/openmm --map oute3 --reflective-water`.

In VII and VIII, try `just run --game 7 --profile modern --reflective-water`
or change the game number to 8. The title menu also exposes **Reflections**.

Modern and Custom can reflect the sky, sun and visible scenery in outdoor water, pools and fountains. Classic always uses the animated water tile and remembers the preference for switching back.
Reflections fade to sky near screen edges. This adds GPU work and is off by default.
Use `--reflective-water false` to override the config for one run.

## Controls

These bindings apply to VI. See [VII and VIII](#select-a-game) for preview controls.

### Input profiles

Choose **Advanced → Input → Input profile** at the title screen or **Options → Advanced → Input** during play. Choosing Classic or Modern at the top also selects the matching input profile. You can then change Input separately. OpenMM remembers that choice on restart.

| Action | Classic | Modern (default) |
|---|---|---|
| Forward / backward | ↑ / ↓ | W / S |
| Strafe left / right | Ctrl + ← / → | A / D |
| Attack / ready spell | A / S | Q / E |
| Quest log | Q | J |
| Interact | E | F |
| Search and interact | Space | Space |

Modern keeps the left and right arrows for turning. WASD works with mouse look on or off. Turn-based combat allows turning while movement stays disabled.

**Custom** starts from the active input preset on first edit. Select an action and press a key or controller button. This replaces that device’s binding and transfers the input from any previous action. **Clear both** removes both bindings. Esc cancels capture and always provides a way back to Options. F1, F4 and F11 remain system shortcuts. The four stick settings let you swap axes or disable a motion. Menu navigation and text entry keep their usual controls.

Edits save automatically. Switching back to Custom restores your bindings. To select Modern by hand in TOML, set `profile = "modern"` inside the `[input]` table.

When an NPC or hidden wall gives you an item, its picture follows the pointer.
Left-click a character portrait to put it in that backpack. If the pack is full,
try another portrait. Clicking the dialogue background keeps the item in hand.
Clicking empty space in the world throws the item onto the ground.

### Classic shortcuts

| Input | Action |
|-------|--------|
| **Up / Down Arrow** | Move forward / backward |
| **Left / Right Arrow** | Turn. Hold Ctrl to sidestep in real time. Mouse look can default to strafing |
| **A** | Attack or shoot. Hold to repeat at your keyboard’s repeat rate in real time |
| **S** | Cast the active member’s readied spell. Without a spell or enough SP, attack instead. Hold to repeat at your keyboard’s repeat rate in real time |
| **Enter** | Enter or leave turn-based combat |
| **B** | Pass in turn-based combat |
| **Mouse** | Look around (when mouse look is active) |
| **Space** | Search the center of the view for nearby loot, bodies and interactions. In turn-based combat, search for loot only |
| **E / Left Click** | E uses the crosshair. Click uses the pointer when free and the crosshair when locked |
| **Hold right mouse button** | Pause combat and inspect enemies, portraits, equipment, inventory, shop offers, spells, stats and skills. Also shows character creation help |
| **Left click, then right click** | Pick up an herb, potion or spell scroll. Right click a portrait to use it or another compatible ingredient to mix |
| **X** | Jump in real time |
| **Home** (macOS also **;**) | Land. Ctrl+Home toggles developer flight |
| **Page Up / Insert** (macOS also **' / /**) | Ascend / descend with Fly |
| **PageDown / Delete** (macOS also **. / ,**) | Look up / look down |
| **End** (macOS also **`**) | Reset pitch to level |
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

In turn-based combat, watch the hand and hourglass. The hand means the selected character can act. Press **A** or click a hostile to attack, cast a spell, or press **B** to pass. Enemies approach in short movement phases and attack in initiative order. While the hourglass is visible, wait for the current action and any missiles to finish. You can turn to aim, but walking resumes when you leave turn mode.

Shortcuts change with the active screen.

| Screen | Keys |
|--------|------|
| Character sheet | S stats, K skills, I inventory, A awards |
| Spellbook | Tab cycles studied schools, Space readies the selected spell |
| Rest | R rest and heal, D wait until dawn, H wait one hour, M wait five minutes, Esc exit |
| Options | R resume, N new game, L load, S save, C controls, Q quit |

See the [MM6 keyboard checks](mm6/checks.md#keyboard-shortcuts) for executable references and OpenMM extensions.

### Controller

| Xbox | PlayStation | Action |
|------|-------------|--------|
| Left / right stick | Left / right stick | Move / look |
| X | Square | Search ahead for nearby items, bodies and interactions like Space. In turn-based combat, search for loot only |
| B | Circle | Interact directly under the crosshair while exploring |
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
