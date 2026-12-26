# Engineering backlog

Start with [compatibility status](status.md) for priorities. This page holds implementation ideas and supporting work. Before taking a task, check the current branch for newer work. Close a task by linking the test, trace or decision that resolves it.

## Save safety and diagnostics

- [ ] **SAVE** — Diff a no-op restore and a one-field edit by archive entry. Preserve duplicate headers, unrecognized members and trailing bytes. Cover party, clock, NPC overrides, active overlays, beacon images and mutable map records. Use the [field map](mm6/persistence.md).
- [ ] **SAVE** — Test interrupted publication, existing destination, corrupt input and a full disk in a temporary directory. Verify the source digest and last usable slot in each case.
- [ ] **SAVE** — Check slot selection, map, date, name, viewport preview, native PCX versus local thumbnail, named saves and loading after process restart. Decide how quicksave, profiles and configurable autosave rotation interact before enabling writes on transitions.
- [ ] **AI / WORLD** — Check living, wounded and dead actors, moved objects, opened chests, partially moved doors and timer state on map exit, re-entry and refill.
- [ ] **EVT** — Report decoded, opaque, dispatched and observed effects separately. Include map, event ID, original step, byte offset and operands on failures.
- [ ] **TIME / AI** — Trace RNG state, actor identity and ticks at encounters, combat rolls and interrupted camping. Verify aggression type 4's proposed 6656 range, factions, crowd collision and generated street NPC identities.

## Engine structure

Use a regression or profile to choose the next refactor. Keep [simulation and presentation boundaries](decisions.md) intact.

- [ ] Extract large scripting handlers and variable access from dispatch. Preserve instruction order and immediate results where later branches depend on them.
- [ ] Separate same-map teleports from transitions. Share tested geometry between collision and picking where edge rules agree.
- [ ] Separate input mapping, action intent and player movement. Compare fixed-step player and actor motion at several frame rates before changing scheduling.
- [ ] Group player settings and bindings. Separate player creation from camera, fog and lighting. Split world resources by ownership without duplicating authoritative state.
- [ ] Separate sprite decoding, animation and facing. Share collision-radius calculations across spawn paths and expose actor death state consistently.
- [ ] Profile HUD recreation, repeated sprite dimension lookups, dialogue string copies, texture cache duplication and unchanged entity scans. Measure again after each change.

## Rendering and audio

- [ ] **GPU** — Check animated terrain tiles, sky transitions, shadow visibility, reflective water edges and terrain under each anti-aliasing mode. Record settings and frame timings using the [capture procedure](README.md#modern-presentation).
- [ ] **UI** — Check indoor minimap discovery, clock artwork, date labels, scaling, letterboxing and pointer mapping against the same saved pose.
- [ ] **MEDIA** — Trace positional sound, speech overlap, looping tracks, transition cleanup and movie input focus.

## Screen editor and runtime

- [ ] Add inline text editing and undo/redo. Share inspector and event editing logic.
- [ ] Detect duplicate element IDs, dangling ShowSprite/HideSprite references and missing LOD textures before saving.
- [ ] Exercise `ElementState.condition` with changing game state. Define missing-variable behavior and test `$variable` substitution before extending RON actions.
