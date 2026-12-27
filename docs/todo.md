# Engineering backlog

Start with [compatibility status](status.md) for priorities. This page holds implementation ideas and supporting work. Before taking a task, check the current branch for newer work. Close a task by linking the test, trace or decision that resolves it.

## Combat comparisons

These [open cases](mm6/progress.md) describe code paths to reproduce. The linked tests cover nearby behavior. They do not establish the original outcome for these cases.

- [ ] **AI-02 · Draw distance and combat.** [ActorClock::elapsed](../openmm/src/mm6/game/actors/timing.rs) stops before processing turn ticks beyond draw distance. [CombatTargets::visible](../openmm/src/mm6/game/actors/target.rs) also uses that setting. Replay the same recovering archer with draw distance just below and above its range. Compare the next attack tick in both modes and the Moon Ray victim list. Use `beyond_draw_distance_never_ticks` and `moon_ray_rolls_once_for_visible_monsters_and_healing` as controls. Establish the Classic simulation range before changing culling.
- [ ] **FIGHT-08 · Civilian under the crosshair.** [CombatTargets::aim](../openmm/src/mm6/game/actors/target.rs) checks the center ray before its hostile-only fallback. Put a civilian in melee reach and a hostile slightly off center. Compare keyboard attack, explicit click and a bow shot with the civilian moving into the lane after release. Record selected actor, actual victim and reputation separately. [The passing civilian test](mm6/checks.md#free-aim-and-civilian-retaliation) covers only interception.
- [ ] **FIGHT-09 · Weakness during arrow flight.** [Weapon strikes](../openmm/src/mm6/game/actors/strike.rs) roll weapon damage at launch and read the shooter's conditions at impact. [Spell shots](../openmm/src/mm6/game/events/casting/impact.rs) capture conditions at cast time. Use the [arrow interception setup](mm6/checks.md#free-aim-and-civilian-retaliation) with fixed damage and a guaranteed hit. Clear Weakness on the shooter between release and contact. Compare HP lost with always weak and never weak controls. Label the condition change as staged.
- [ ] **MAGIC-04 · Destroy Undead in a mixed group.** [Spell targeting](../openmm/src/mm6/game/events/casting/impact.rs) picks the nearest visible hostile before checking whether it is undead. Put a living enemy closer than a visible skeleton on a separate sight line, then swap their distances. Compare target, refusal feedback, SP and recovery with a lone skeleton and a living-only group. Start from `casting_validates_mana_recovery_and_target_before_charging`.
- [ ] **LOOT-04 · Death without a visible body.** [dying_to_dead_system](../openmm/src/mm6/game/actors/combat.rs) marks every expired death timer as a corpse. Compare an air elemental and a goblin after the animation ends. Check search and Reanimate eligibility, ground items and reload. Use a staged carried item if needed and label it. [Corpse search tests](mm6/checks.md#corpse-searches) start after eligibility has already been decided.

## Agent testing

- [ ] Make [the route runner](../scripts/gameplay.py) resolve the installation before launching Cargo and pass an absolute `OPENMM_PATH_MM6` to child tests. Check required files per route. Test a relative path from the workspace root, missing archives and a missing executable. A fixture failure should identify the missing path before any PASS line.
- [ ] Extend the [spell checks](mm6/spell-coverage.md) through the [casting handler](../openmm/src/mm6/game/events/casting.rs). Start with Flame Arrow, Fireball and Haste at each mastery. Drive the spellbook action, assert SP and recovery once, then advance to impact or expiry and assert the effect. Report the first failing spell, mastery, target and tick. Keep table checks and staged effects separate.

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
