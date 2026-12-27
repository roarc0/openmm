# Classic fidelity, input and performance investigations

[Queue](investigations.md) · [Frame evidence](checks.md#classic-frame-review) · [Capture prerequisites](validation.md)

## Match geometry before light

**P5, GPU-01 and GPU-02.** Capture the D01 entrance and vault, then D02. Record the executable digest, revision, effective camera position, feet, eye height, view pitch, post-load yaw, turn increment, clock, torch power and remaining duration. A matching save heading can load differently. [A prior D01 entry](checks.md#paired-route-comparison) rounded 1400 to 1280.

1. Match the 4:3 client crop and HUD border. Place two near and two far wall landmarks. If both pairs translate together check heading. If separation changes check projection. If near points drift more check position and eye height.
2. Lock pose and capture without Torch Light. Repeat with identical power. Compare the same unoccluded wall patch and torch centers. Keep animation, billboards and moving doors out of the wall patch.
3. Save matched PNG names under `original/` and `openmm/`. Run `just mm6-review ROOT --out NEW_DIRECTORY --tolerance 8`. Inspect region heatmaps, changed pixels and mean luma. Record the two crops and tolerance. Do not fit lighting to the historical brightness of a different view.

## Map discovery

**P6, UI-03 and UI-04.** At Castle Ironfist, compare the frame and player arrow first. Then hold heading, zoom and discovery constant. Compare two landmarks on opposite sides of the arrow. A common shift suggests centering. Increasing error with radius suggests scale. Missing patches call for a discovery check.

In D01 turn in place, open a door, wait, turn away, close it and reload. Compare a thin edge and a broad face side by side in both the HUD and book. [The current discovery method](checks.md#discovery-and-dropped-items) samples rays while the original records drawn geometry. Separate what was ever revealed from what is currently visible. Inspect native outline flags independently of the screenshot.

## Inputs and media

**O7 and O8.** Play from process startup to the first town at 4:3 and widescreen. Capture keyboard and pointer in Classic, then gamepad as an OpenMM input path. Compare the resulting game action when no original controller equivalent exists. Record any keyboard-only text entry.

| Sequence | Watch for |
| --- | --- |
| Hold attack, open a book, release while unfocused, return and dismiss | Attack through the modal, repeated action, stuck movement, wrong focus or unpaused time |
| Switch a recovering or incapacitated portrait in the world, a chest and a shop | Selected portrait, allowed action, transaction owner and selection after closing |
| Keep a cursor item while changing portrait, opening a container and cancelling | Lost item, duplicate placement or applying it to the wrong member |
| Open a house, start speech, skip video, switch focus and return | Double dismissal, looping speech, missing music, wrong spatial origin or delayed input reaching the world |
| Switch or disconnect a disposable audio output during travel | Hang, silent recovery, retained loop or gameplay state loss. Check the same action with audio available. |

Use [the keyboard record](checks.md#keyboard-shortcuts) and [house feedback](checks.md#building-audio). Log input down, repeat, release and first accepted command. A loaded sound or decoded movie alone does not establish audible playback. Record an unavailable device as untested.

## Frame time and reliability

For P7 startup measurements, time from `GameAssets::new` through the first game update after the loading cover is removed. Compare OUTE3, OUTC3 and D01 with the same profile and open-world setting. Record archive initialization, map preparation, animation wait, spawning and renderer readiness separately. Neighbor jobs overlap. Report their individual durations separately from wall time. The development profile optimizes `openmm-data` for palette conversion, sprite masks and opaque mip generation. Compare release builds separately.

For open-world starts, check that the loading animation advances during preparation. Workers report completion of the atlas, geometry, textures and sprites. Installation supplies the final unit per map. The home map still installs last. Startup uses up to half the available logical CPUs (at least one worker when needed, at most six and no more than the nearby map count). The pool is released before background streaming resumes on Bevy's async pool with one map decoding ahead of the current upload. Check the longest gap between loading updates as well as total elapsed time.

For outdoor streaming, measure the first 16 seconds after reveal separately from steady play. Include slow frames, process resident memory, CPU time, device-wide GPU utilization and VRAM. Check that the same set of maps finishes staging. Background uploads process up to 32 sprite materials and 16 native/filtered model texture pairs per update. Maps in one grid reuse uploaded character groups with matching root, palette variant, padded size and lighting. Cross a boundary and return to check animations, selection masks and scenery.

**P7 and P8.** Use the [frame time example](../../openmm/examples/frame_times.rs) with a fixed map and heading. Compare Classic and Modern one setting at a time. Record resolution, GPU, driver, frame cap, VSync, warmup, sample count, median, p95, p99 and distance travelled. Keep the first map load separate.

```bash
OPENMM_BENCH_WALK=1 OPENMM_BENCH_YAW=-172.3 cargo run --locked --release -p openmm --example frame_times -- \
  --map d01 --profile classic --fps-cap 0 --vsync off --ssao false --width 1920 --height 1080
```

Repeat a town → dungeon → town loop, dense combat and flight. Count live actors, audio loops, resident memory and persistent textures after returning to the same scene. Separate warm caches from growth on every cycle. Repeat at 30, 60 and uncapped FPS with the same input duration. Compare party ticks, movement, AI decisions, targets, collision and save state. If gameplay changes, isolate draw distance first using AI-02. The benchmark alone cannot prove state equivalence.
