# Player and Physics

## Player Settings

Default values from `PlayerSettings`:

| Field | Default | Notes |
|-------|---------|-------|
| `speed` | 640 | Outdoor walk speed |
| `run_speed` | 960 | Outdoor run speed |
| `fly_speed` | 1920 | Used in fly mode |
| `eye_height` | 140 | Camera height above ground |
| `gravity` | 9800 | Units/s² |
| `jump_velocity` | 1300 | Initial upward velocity on jump |
| `collision_radius` | 24 | Player capsule radius |
| `max_slope_height` | 200 | Step-up height for terrain |

## Camera

- FOV: 75° outdoors, 60° indoors (aligned with OpenEnroth values)
- Camera spawns with -8° pitch tilt
- `SpatialListener` (ear gap=4.0) is on the `PlayerCamera` child entity, **not** the `Player` root
- Camera component: `PlayerCamera` marker on the child entity

## Input

- `PlayerInputSet` system set label — all systems that read player position or react to player input must run `.after(PlayerInputSet)`
- `always_run` sets the starting pace. Caps Lock toggles it during play. Indoors, movement speeds use a 0.6 multiplier.
- Jump key default is `X` (not Space)
- Fly mode: toggle with Home or gamepad Select, climb with Insert and descend with Page Up; stored in `WorldState.player.fly_mode`
- `MouseLookEnabled` starts from `mouse_look` when entering the game. F3 toggles it when `capslock_toggle_mouse_look` is enabled. Both run and look toggles persist through map transitions.
- With mouse look off, the pointer stays visible after closing overlays. Left and right turn even if `always_strafe` is set. Hover, click and inspection use the camera ray at the pointer. Keyboard and controller interactions aim forward.
- `mouse_sensitivity_x` and `mouse_sensitivity_y` scale camera motion. Negative Y inverts the vertical axis. Advanced keeps custom axis values until you cycle sensitivity.
- Gamepad: left stick moves, right stick looks. See [controller bindings](../README.md#controller) for combat and flight controls. Unmapped controllers (e.g. GameSir) expose right stick as LeftZ/RightZ axes — the code has a fallback
- In-game HUD hotkeys: `Q` opens `quests`, `R` opens `ingame_menu_rest`, `C` opens `spellbook`, `I` opens character inventory (`chdetails` + `chdetails_inventory`)
- In-game HUD hotkeys: `A`/`S` = attack placeholder (`PlaySoundNamed("Pending")`), `Space` = loot placeholder (`PlaySoundNamed("Pending")`)
- In-game HUD hotkeys: `T` opens `ingame_menu_calendar`, `Z` opens `reputation`, `M` opens `ingame_menu_map`

## Gravity and Vertical Movement

- `gravity_system` applies gravity, vertical velocity, and ceiling/floor clamping each frame
- Does **not** run when `HudView != World`
- Effective ground Y = `max(terrain_height, bsp_floor_height)`
- Ceiling Y from `BuildingColliders::ceiling_height_at`

## Slope Sliding

- Triggered on outdoor terrain when slope angle > `MAX_SLOPE_ANGLE = 0.6` rad (~35°)
- Slide speed: `SLOPE_SLIDE_SPEED = 4000` units/s
- Not applied indoors

## Building Collision

- `BuildingColliders::resolve_movement` iterates 3× to handle corners
- `MAX_STEP_UP = 50` — walls shorter than this are stepped over
- `CollisionWall`: plane (normal + dist) + XZ polygon for containment (ray-cast + edge distance)
- `CollisionTriangle`: 3 vertices + precomputed AABB + normal for barycentric floor height sampling

## Water

- `WaterMap` resource (outdoor, `cells: Vec<bool>`) + `WaterWalking` resource (toggled by EVT)
- Both are per-map resources inserted by `setup_collision_data`

## Door Collision

- `DoorColliders` resource (indoor): rebuilt each frame from `DoorCollisionFace` data + live door positions
- Used to push the player out of moving doors
