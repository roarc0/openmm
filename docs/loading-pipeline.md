# Loading Pipeline

## Startup and travel

Starting or restoring a session uses the full `loading` screen. When play
ends with a pending `LoadRequest`, the screen system keeps a still copy of
visible HUD and passage image nodes. The `map_loading` screen puts the
compact `bardata` frame and a 113-pixel progress strip over those images.
The strip follows the pipeline step. The previous world, input targets and
movie decoder can be released before the destination is ready. Both loading
screens share the renderer readiness check.

## Triggering a Load

On startup, a map override such as `--map d01` keeps the saved position and
yaw only when the requested map matches the save. For a different map the
player ignores those values and uses the destination’s
start point. The source save file stays unchanged.

Set `LoadRequest` resource fields before transitioning to `GameState::Loading`:
- `map_name: MapName` — the map to load
- `spawn_position: Option<[i32; 3]>` — override spawn position (used by `MoveToMap` events)
- `spawn_yaw: Option<i32>` — override spawn yaw angle

## Pipeline Steps

`ParseMap → BuildTerrain → BuildAtlas → BuildModels → BuildBillboards → PreloadSprites → Done`

Each step runs in a single frame. `LoadingProgress` is a private resource that carries intermediate data between steps; it is discarded once the final prepared world resource is produced.

## Experimental outdoor preloading

Run `just run map=oute3 --profile modern --preload-outdoors` or set
`preload_outdoors = true` in the Modern configuration. The default is off.
Classic and Custom ignore the option and release the cache on update.

After gameplay starts, a worker parses the 15 outdoor maps and tile tables.
Past halfway from the map center to a border, another task builds terrain for
the nearest edge. Only one prediction is kept. Each expanded terrain mesh
has 1,666,374 vertices, about 76 MiB for positions, normals, UVs and tangents.
The loader takes a completed mesh only for the matching destination. Late
or missing data follows the regular loading path. At info level look for
`Outdoor preload outd3.odm: map=true, terrain=true` when traveling west
from New Sorpigal.

The travel bar remains while the atlas, buildings, sprites and renderer
finish. Adjacent maps are not drawn together. Preloading never runs EVT,
rolls encounters or spawns actors. The normal transition snapshots the
source actors, switches map locals and checks refill dates on entry.

## First visible frame

The loading animation advances at 30 ticks per second, follows completed
work and shows every frame even on fast loads. Its 22 frames take about
0.73 seconds when the map is ready immediately.

Entering gameplay creates the scene and HUD behind the final loading artwork.
Virtual time pauses while Bevy prepares the renderer. Outdoors, the terrain
mesh, atlas, water texture, mask and spawn queue must be ready. The cover
comes down after three consecutive render checks with no pending pipelines.
A ten-second timeout logs a warning if assets or pipelines never become ready.
Leaving early restores the previous pause state.

## Cleanup on Load

`loading_setup` explicitly removes all per-map resources before loading starts:
`PreparedWorld`, `PreparedIndoorWorld`, `BlvDoors`, `DoorColliders`, `ClickableFaces`, `TouchTriggerFaces`

**If you add a new per-map resource, add it to this cleanup list** or it will persist across map changes.

## Prepared World Resources

**`PreparedWorld`** (outdoor maps): contains `Odm`, terrain/water meshes and textures, models, decorations, actors, resolved monsters, start_points, sprite_cache, billboard_cache, water_cells, terrain_lookup, music_track.

**`PreparedIndoorWorld`** (indoor maps): contains models, start_points, collision geometry (walls/floors/ceilings), door definitions, door face meshes, clickable_faces, touch_trigger_faces, map_base string for EVT loading, actors from DLV.

## Touch Trigger Faces

`TouchTriggerFaces` resource holds faces flagged `EVENT_BY_TOUCH` — these fire EVT events when the player walks within proximity. Each entry has: face_index, event_id, center, radius (half the bounding box diagonal for floor faces).

## Sprite Preloading

`PreloadQueue` batches sprite preloading across frames to avoid hitching:
- Queues `(root, variant, palette_id)` triples
- Also resolves billboard textures and map music track

## Spawn Position Priority

**Indoor maps:** `start_points[0]` — set from `LoadRequest.spawn_position` for `MoveToMap` events, or sector center as fallback.

**Outdoor maps:** non-zero save position → decoration named `"party start"` / `"party_start"` → world origin.
