# Project decisions

[Development guide](README.md) · [Status](status.md) · [Verification records](mm6/checks.md)

These are project policies and design targets. Implementation progress belongs in the tracker. Use a new numbered entry when changing course and link it from the old one.

## D01 · One engine, separate evidence for each game

**Adopted.** Share archive infrastructure, typed assets, simulation services and rendering where semantics match. Keep game identity and edition explicit at the data boundary. Dispatch different record layouts, ID spaces, rules and content by game. Keep version checks out of widgets and shaders wherever possible.

**Reason.** A familiar opcode can have a different meaning. MM6 outdoor facet operations illustrate the risk of copying later-game assumptions. See [EVT](mm6/events.md). A second game should add fixtures for both a shared case and a disagreement before replacing a VI-specific implementation.

**Revisit** when a second edition exposes a real difference. Prefer a small typed adapter to a general framework designed from guesses.

## D02 · Original feel is the baseline

**Adopted.** Use original art and timing as the visual and behavioral reference. Keep enhancements such as reflective water and dynamic shadows selectable. An enhancement may change pixels. It must leave the underlying action and world state intact.

**Reason.** Lighting can change visibility for the player, and widescreen can change what a player can target. Compare paired captures, aim at the edges and replay a timed interaction. Record the reason and fallback for intentional changes. See the [presentation checks](README.md#modern-presentation).

## D03 · Simulation owns time and consequences

**Adopted.** One gameplay clock drives calendar, timers, buffs, movement and recovery according to their respective pause rules. Rendering may interpolate between updates. A fixed sun controls lighting only. Frame count must never determine a combat result.

**Reason.** Different GPUs, time skips and paused turns otherwise produce different campaigns. Compare a timed event across low and high frame rates, a rest and a reload. See [world](mm6/world.md).

## D04 · Keep original saves recoverable

**Adopted.** Import without modifying the source. Store new checkpoints separately, validate before publication and retain unknown bytes. Distinguish an OpenMM restart from original-engine interchange. Use a backup, verify its digest and test writes in a separate directory.

**Reason.** A template can contain advanced progress and a save can contain duplicate headers. Resetting a new campaign and restoring a saved campaign are different operations. Preserve a documented migration path before changing the local format. See [persistence](mm6/persistence.md).

## D05 · Require evidence proportional to the claim

**Adopted.** A static executable check can close an exact constant or deterministic transformation. Gameplay, timing and player experience need matched observations in both games. A file inventory, another engine, a decompiler or a passing Rust test alone cannot establish gameplay parity. The [tracker](status.md) defines the labels.

## D06 · Isolate the last general store from guild stock

**Adopted for MM6.** House 47 uses its standard row and a separate deadline in openmm.ron. Its calculated native deadline and special stock would overlap guild 119. Reserve the native fields for the guild. Older checkpoints default to a first-visit refill for this store. Revisit this choice if an original save demonstrates a distinct native field. See [the refill check](mm6/checks.md#c20).

## D07 · Bind transaction sounds to outcomes in screen RON

**Adopted for MM6.** A shop click can fail or arrive twice. Rust checks the balance change per action and resolves the outcome through the mounted screens. The HUD supplies a DSounds name that individual screens can override or mute. This keeps mouse and controller feedback consistent. Use original tables when the sound varies by merchant or character. Revisit the screen lookup if feedback must play without a mounted HUD. See [building audio checks](mm6/checks.md#building-audio).

## D08 · Separate LOD structure from game-specific payloads

**Adopted.** Select the directory layout from the archive header. Keep compression conventions and typed save fields in the appropriate codec. Preserve unknown bytes when editing existing files and publish verified saves to new slots. Track each game's [evidence](status.md) independently.

## D09 · Keep gameplay in each game's module

**Adopted.** `openmm/src/lib.rs` installs exactly one of `mm6/`, `mm7/` and `mm8/`. Each owns its startup and gameplay rules. VI keeps its simulation, screens, loading and editor together. VII and VIII currently select their own installation and use the shared outdoor preview. They never initialize a VI party or save.

Keep Bevy setup, texture filtering, sky geometry and preview controls in `shared/`. Keep archive formats in `openmm-archive`. Put game-specific payloads in `openmm-data/src/games/<game>/`. Existing callers can still use `openmm_data::save` for the VI codec. Share additional rules only after checking how the games use them.

## D10 · Share geometry and keep map behavior local

**Adopted.** Read terrain grids and BSP models once through the common [outdoor reader](openmm-data-crate.md#tables-and-outdoor-maps). The edition selects the table archive, grid offset and normals layout. VI continues at the first billboard after the models.

`openmm/src/shared/world.rs` builds meshes and collects bitmap dimensions from decoded images. VI keeps its atlas, height-based diagonal choice, animated doors and per-face interaction IDs. VII and VIII use fixed diagonals and batch by texture for their previews. The shared renderer owns texture filtering and water mask preparation. Each game chooses its materials and supplies gameplay systems.

## D11 · Keep screen assets with their game

**Adopted.** Each edition has its own `openmm/assets/<game>/screens/menu.ron`.
VI retains its full screen schema and shaders. VII and VIII share a smaller
title layout reader and load their own button art from the selected installation.
This keeps the preview independent of VI gameplay and the editor. Revisit
the schema when more screens need shared controls. See the [menu checks](mm6/checks.md#openmm-outdoor-previews).

## D12 · Share shader code and keep water assets edition-specific

**Adopted.** `assets/shared/shaders` holds shader programs used by multiple
games. The preview loads each edition's `shaders/water.ron` to choose the
bitmap names and playback rate. VII uses the keyed hardware shoreline instead
of the baked blue coast. VIII has keyed shore textures under the standard names.
Terrain tiles and masks clamp at their edges. Models and repeating waves wrap.
VI retains its padded terrain atlas. See the [shoreline checks](mm6/checks.md#openmm-outdoor-previews).

## D13 · Distinguish fixed outdoor placements from preview encounters

**Adopted.** VII and VIII keep actor record layouts with the edition and
share sprite decoding and viewing angles. The DDM supplies fixed actors and
ground objects. The viewer marks representatives generated from ODM encounter
points separately. Future simulation must resolve those points using the
edition’s own encounter rules. See the [placement checks](mm6/checks.md#openmm-outdoor-previews).

## New decision template

Copy the next ID, a short title, status (proposed, adopted or superseded), affected games, problem, chosen behavior, reason, consequences, evidence link and condition for revisiting it. Link the replacement if superseded.
