# Loading Pipeline

## Startup and travel

Starting or restoring a session uses the full `loading` screen. After the
defeat movie, a return from another map uses the same artwork. A party
already in New Sorpigal moves directly to the recovery point.
For ordinary travel with a pending `LoadRequest`, the screen system keeps a still copy of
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

## Experimental connected outdoors

In Advanced choose Modern or Custom, enable Open world under World
and save. Or run `just run map=oute3 --profile modern --open-world`.
The setting is `open_world: true` in YAML and `open_world = true` in TOML.
The default is off. The older `--preload-outdoors` and `preload_outdoors`
names remain readable. Open world skips border prompts, food and travel time.
Classic uses normal travel and retains the saved choice. Reload the map after
changing Open world to rebuild the scene.

Startup reads the outdoor sources together to stitch their borders, then
builds only the starting map and its visible neighbors, including diagonals.
For oute3 that means four maps. After entering gameplay, one worker prepares the next map
while the previous one uploads. Jobs prioritize proximity to the current map.
Workers check a snapshot of resident actor groups before decoding. The main
thread checks again when a job finishes because a concurrent upload can
publish another group in the meantime. Only new handles need translation
from the worker's private asset stores.

Each background frame uploads up to 32 sprite materials and 16 pairs of
model textures. Buildings are installed in whole models targeting 96
submeshes per frame. An oversized model gets its own batch. The original
ODM indices still identify faces for scripted texture changes. The normal
sprite spawn queue runs after the buildings are installed.

Partial scenes stay hidden. Each spawn batch parks only its own entities
and restores the active map resources and their change ticks before
gameplay resumes. Leaving gameplay discards the queue. Completed maps
remain resident, so memory use still grows to the full grid. Returning
from a dungeon starts a fresh neighborhood load.

Each outdoor mesh ends at the playable edge facing another map. The two
heightmaps share averaged border samples, including corners. The outer
coast retains the horizon extension. MM6 places scenery beyond its
playable borders to dress the horizon. At shared edges, spawn only
decorations on the owning side. Keep the original billboard indices
for EVT. Grounded props follow the change in height at a stitched edge,
while elevated objects and markers retain their authored positions.

Adjacent terrain, buildings and scenery are visible. Dormant gameplay
entities and their lights have Bevy’s `Disabled` component. Scenery previews share the original meshes and
materials and have no interaction or collision components.

At a border, the game keeps the player, camera and HUD. It translates
map roots and player coordinates by one playable width, preserving the
distance traveled beyond the edge. The outgoing map stores actor slots,
local variables and timer history. The destination supplies its own
collision, picking, NPC, EVT and actor data. Map reload scripts, summons
and calendar refills use the normal entry rules. The player cannot fight
monsters across an inactive border. Indoor transitions, scripted travel
and destinations that have not finished staging use the loading screen.

For installed-data regressions, run
`cargo test -p openmm --lib crossing_tests -- --ignored`.
The tests cross oute3 ↔ oute2 and outc3 ↔ outc2, finish a deferred
third map during play, then cross into it and return. They check the seam,
scenery positions relative to the player, actor identities and HP,
map variables, event tables and absence of a loading request. In a live run the info log reports `Outdoor handoff`
with the map names and CPU switch time. This excludes rendering time.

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

Indoor and outdoor surfaces that use the same bitmap share a decoded image
during map preparation. Rendering still selects the native or filtered version
and uses the door sampler where required.

`PreparedIndoorWorld` holds spawn points, collision geometry, door definitions,
clickable faces, touch triggers, the EVT map name and actors from the DLV.
On entering the map, the spawner moves static and animated meshes into Bevy
and gives each door entity its base vertices, UVs and movement flags. The
prepared map keeps the separate collision and interaction data for later use.

## Touch Trigger Faces

`TouchTriggerFaces` resource holds faces flagged `EVENT_BY_TOUCH` — these fire EVT events when the player walks within proximity. Each entry has: face_index, event_id, center, radius (half the bounding box diagonal for floor faces).

## Sprite Preloading

`PreloadQueue` batches sprite preloading across frames to avoid hitching:
- Queues `(root, variant, palette_id)` triples
- Also resolves billboard textures and map music track

## Spawn Position Priority

**Indoor maps:** `start_points[0]` — set from `LoadRequest.spawn_position` for `MoveToMap` events, or sector center as fallback.

**Outdoor maps:** non-zero save position → decoration named `"party start"` / `"party_start"` → world origin.
