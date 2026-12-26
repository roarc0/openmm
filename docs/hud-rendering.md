# HUD, Rendering, and Shaders

## HUD Camera

- HUD uses a 2D camera (order=1, no clear color, `IsDefaultUiCamera`) that renders on top of the 3D camera (order=0)
- Reference dimensions: `REF_W=640`, `REF_H=480`
- All asset positions scale by `scale_x = window_w / 640` and `scale_y = window_h / 480` independently (non-uniform scaling for widescreen)
- Runtime screen images use `NodeImageMode::Stretch` so textures fill their scaled bounds. At 1920×1080, a 40×12 reference image or bitmap label occupies 120×27 pixels.

At reduced render scales, the camera reuses its GPU image across frames. A replacement camera binds the same image. Player motion and camera pitch updates avoid marking an unchanged pose dirty. Stationary billboards reuse their facing until the camera, sprite transform or visibility changes.

## HUD Elements

- Six border pieces (border1–6)
- Tap frames: tap1=morning, tap2=day, tap3=evening, tap4=night
- Compass strip
- 8 directional arrows: mapdir1=N … mapdir8=NW
- Footer strip

### Text Layout

- Screen text elements are positioned from their declared `(position, size)` bounds.
- Horizontal alignment follows `align` (`left`, `center`, `right`).
- Vertical placement is centered within the text box height in runtime layout.

## Debug Gizmos

- In debug mode, event gizmo rendering also draws collision overlays:
	- actor collision cylinders (current runtime radius + body height)
	- indoor door collision walls/panels from `DoorColliders`
- This helps diagnose pathing issues where monsters appear to have visual space but are blocked by collision.
- Gizmos render only in the player 3D camera (dedicated render layer), not in screen/UI cameras.

## FooterText

`FooterText` resource has two modes:
- `set(text)` — show a hover hint
- `set_status(text, duration, now)` — show a timed status message that **locks out hover hints** until the timer expires
- `tick(now)` must be called each frame to expire the lock

## Layered Screens

- Screen definitions can use `on_close` to tear down child overlays without runtime code changes.
- `chdetails` is a modal parent layer with tab child screens (`stats`, `skills`, `inventory`, `award`).
- **Opening with a specific tab**: include both `ShowScreen("chdetails")` and `ShowScreen("<tab>")` in the **same action batch**. Actions in one batch run in the same frame; the tab is shown right after the parent, before any `on_load` could fire.
- **Never use `on_load` to set a default tab**: `on_load` fires on the next frame as a new `ScreenActions` message. If a caller also specifies a tab, the `on_load` tab would appear one frame later on top, leaving two tabs open.
- Parent close behavior: `on_close` hides all tab screens so no child layer leaks.
- Tab buttons switch atomically: hide all tab layers first, then show the selected tab.
- Entry points: `playing.ron` binds `I/C/S/A` to open `chdetails` + `inventory/stats/skills/award` respectively. Portrait clicks open to `stats` by default.
- `CloseWindow()` is UiMode-aware: when game UI mode is not `World` (building, npc_speak, chest, turnbattle, etc.), close transitions `UiMode` back to `World` first, and cursor capture follows UiMode (world = grabbed, overlay = free).
- `ingame_menu_rest` date/time labels are live bindings from `GameTime`: `time.day`, `time.month`, `time.year`, and `time.hour_ampm`.

## StatsBar

- Displays gold and food from `WorldState.game_vars`
- Rendered as bitmapped text using `GameFonts`
- Bitmap font shadow pixels use a dark black alpha of `192` for closer MM6 contrast
- Updates only when values change (change detection)

## Minimap

- 512×512 LOD icon image (e.g. `"oute3"`) scrolled to keep the player dot at center
- Zoom = 3.0×
- Direction arrow selected from 8 frames based on player yaw

## Lighting and Day/Night Cycle

- `fixed_sun = true` in `openmm.toml` holds the outdoor sun, ambient light, fog, sky color and sprite tints at noon. The game clock, cloud scroll and waves keep running. Shadow maps still render when enabled. The default is false.
- Compare the same scene with `just run map=oute3 --fixed-sun true` and `just run map=oute3 --fixed-sun false`. Use `--shadows false` to test the cost of shadow rendering separately.
- `GameTime::lighting_time()` samples the clock ten times per game minute for outdoor light, sky and sprite tints. See [Game state](game-state.md).
- The CPU updates Bevy’s directional light roughly ten times per second while time advances. The sky and water shaders use the same light direction and sun visibility as the renderer. The shadow camera uses a fixed Z up vector so it stays stable through noon.
- The player camera owns the ambient light. In enhanced outdoor mode its brightness ranges from 56 at midnight to 140 at noon, keeping tinted noon light close to the original white ambient level. Indoors it follows the current sector.
- Classic mode and zero-illuminance nights skip directional shadow maps.

### Lighting modes

Controlled by `cfg.lighting`:
- `"enhanced"` — full PBR with directional light; model `base_color = srgb(1.4, 1.4, 1.4)`
- anything else — unlit mode; model `base_color = srgb(0.69, 0.69, 0.69)`

The mode toggle updates both `StandardMaterial` (models) and `TerrainMaterial` (terrain) in the same frame.

## Sky

- Large flat quad above the camera rendered with custom `SkyMaterial` (WESL shader `shaders/sky.wesl`) with time-scrolling UVs
- The vertex shader centers the quad on the camera. The CPU leaves the mesh transform unchanged.
- Indoor maps skip the sky dome and set `ClearColor = BLACK`
- Sky texture name from `Odm.sky_texture`; falls back to `"plansky1"` if empty or missing

## Terrain Material

`TerrainMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>` (defined in `game/map/outdoor/spawn_terrain.rs`).

`WaterExtension` adds two extra textures:
- `water_texture` — animated water
- `water_mask` — R8 image, white = water pixel

The WESL shader (`shaders/water.wesl`) replaces cyan marker pixels in the terrain atlas with animated water.

Water mask uses **nearest** filtering to keep cell boundaries sharp even when the terrain atlas uses linear filtering.

With `reflective_water = true` in `openmm.toml` or `--reflective-water` at startup,
`game/rendering/water.rs` adds a masked surface sharing the outdoor terrain mesh
and replaces the animated material on whole `WtrTyl` faces. The original terrain
stays in the opaque pass so its depth and color are available for reflections.
The opaque shader skips legacy waves and PBR lighting on covered water pixels.
The two passes share one single-channel R8 mask.
The outdoor camera enables a depth prepass and one scene color copy through
Bevy’s screen-space transmission pass.

`shaders/reflective_water.wesl` traces rippled reflection rays through the depth
buffer and blends hits with the moving sky plane and sun. Only visible opaque
geometry can appear in the scene reflection. Misses and screen edges fade to
the sky. Indoor maps, collision and water movement rules are unchanged.
