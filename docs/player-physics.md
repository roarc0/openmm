# Player and Physics

## VII and VIII outdoor previews

The viewer reads the Party Start marker, converts its heading and seats the
camera 160 units above the supporting surface. F toggles free flight and
landing. If a map has no usable marker, the first landing sets the walking
start. Home restores the start on foot or the overview in flight.

`shared/walking.rs` samples the preview mesh's fixed diagonal. It divides
boosted movement into steps of at most half the collision radius, then uses
the same wall, stair, floor and ceiling queries as VI. A bridge can support
the camera over deep water. Open water and the outer grid edge stop walking.
These are camera controls for inspection. They do not simulate swimming,
damage, travel, party skills or the original games' movement speeds.

## VI Player Settings

Default values from `PlayerSettings`:

| Field | Default | Notes |
|-------|---------|-------|
| `speed` | 384 | Walk forward or backward, indoors and outdoors |
| `run_speed` | 768 | Forward run |
| `fly_speed` | 1536 | Forward and backward flight while running |
| `eye_height` | 160 | Camera height above ground |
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
- Classic and Modern start with `always_run` enabled. Disable it in Advanced to start walking. Caps Lock toggles it during play. Holding Shift temporarily reverses it.
- MM6.exe initializes the walking speed at `0x457FEE`. Both movement paths read it at `0x463D4E` and `0x465147`. Forward running doubles the pace. Strafing adds 192 units/s independently, including while moving forward. Backpedaling stays at walking speed.
- **Movement speed** scales walking, running and flight. Classic uses 1×. Modern starts at 1.25× and accepts values from 0.1× to 8×. Turning, jumps, the clock and combat recovery are independent. Vertical flight remains time-based in OpenMM. The original applies vertical steps per frame.
- [Input profiles](playing.md#input-profiles) choose bindings independently of movement speed. Modern gives A and D dedicated strafe actions, leaving the arrows available to turn.
- Jump key default is `X` (not Space)
- With Fly active, climb with Page Up, descend with Insert and land with Home. Ctrl+Home or gamepad Select toggles developer flight, stored in `WorldState.player.fly_mode`
- `MouseLookEnabled` starts from `mouse_look` when entering the game. F3 toggles it when `capslock_toggle_mouse_look` is enabled. Both run and look toggles persist through map transitions.
- With mouse look off, the pointer stays visible after closing overlays. Left and right turn unless Ctrl is held to sidestep. Turn-based combat allows turning only. Hover, click and inspection use the camera ray at the pointer. Keyboard and controller interactions aim forward.
- `mouse_sensitivity_x` and `mouse_sensitivity_y` scale camera motion. Negative Y inverts the vertical axis. Advanced keeps custom axis values until you cycle sensitivity.
- Gamepad: left stick moves, right stick looks. See [controller bindings](playing.md#controller) for combat and flight controls. Unmapped controllers (e.g. GameSir) expose right stick as LeftZ/RightZ axes — the code has a fallback
- Page Down and Delete change pitch by 25/2048 of a turn per keydown, including keyboard repeats. End levels the view.
- macOS builds add alternates for keys that compact Mac keyboards lack or hide behind Fn: `'` climbs, `/` descends, `;` lands, `.` and `,` pitch up and down and `` ` `` levels the view. The original keys still work. See `InputConfig::keys`.
- See [controls](playing.md#controls) for combat, search, portraits and screen shortcuts.

## Gravity and Vertical Movement

- `gravity_system` applies gravity, vertical velocity, and ceiling/floor clamping each frame
- Does **not** run when `HudView != World`
- Effective ground Y = `max(terrain_height, bsp_floor_height)`
- Ceiling Y from `BuildingColliders::ceiling_height_at`

## Slope Sliding

- Triggered on outdoor terrain when slope angle > `MAX_SLOPE_ANGLE = 0.6` rad (~35°)
- Slide speed: `SLOPE_SLIDE_SPEED = 4000` units/s
- Not applied indoors

## Decoration collision

VI movement ignores decorations hidden by an event or a restored map change. Showing a blocking prop restores its original collision radius. A replacement that allows movement has no obstacle. The [movement regression](../openmm/src/mm6/game/player/input.rs) checks the same step before hiding, while hidden and after showing the prop.

## Building Collision

- `BuildingColliders::resolve_movement` iterates 3× to handle corners
- `MAX_STEP_UP = 50` — walls shorter than this are stepped over
- `CollisionWall`: plane (normal + dist) + XZ polygon for containment (ray-cast + edge distance)
- `CollisionTriangle`: 3 vertices + precomputed AABB + normal for barycentric floor height sampling

## Water

Outdoor loading supplies the terrain cells in `WaterMap`. After movement, `update_water_walking` checks the active buff, caster spell points, ground contact and bridge collision. Movement and the HUD share the resulting `WaterWalking` state.

| State | Can step onto water | Boots animation |
| --- | --- | --- |
| Inactive | No | Held while the buff remains, hidden after expiry |
| Ready | Yes | Held |
| Walking | Yes | Advances |

While the party stands on open water, each five-minute boundary costs the caster one SP unless the effect is free. At zero SP or after expiry, each member takes [drowning damage](mm6/checks.md#water-walk-and-drowning). A jump can carry the party over the shoreline. They can still walk back to land. The [HUD](mm6/checks.md#hud-animations) owns the single boots indicator.

## Door Collision

- `DoorColliders` resource (indoor): rebuilt each frame from `DoorCollisionFace` data + live door positions
- Used to push the player out of moving doors
