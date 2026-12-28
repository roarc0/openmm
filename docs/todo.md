# Engineering backlog

Start with [compatibility status](status.md) for priorities. This page holds implementation ideas and supporting work. Before taking a task, check the current branch for newer work. Close a task by linking the test, trace or decision that resolves it.

[Next task by goal](mm6/README.md#pick-the-next-task) · [Production](#production-engineering) · [Tools](#agent-testing) · [Refactors](#engine-structure)

## VI playability priorities

[Strengths and gaps](mm6/playability.md) · [Investigation queue](mm6/investigations.md) · [MM6.exe procedure](mm6/validation.md)

Use the IDs below to find the acceptance criteria. Investigate before changing a rule. A missing regression alone does not establish a missing feature.

- [ ] **A8** — Automate the [live menu and town restart](mm6/checks.md#custom-party-restart) as one sequence. The four-character checkpoint regression already passes.
- [ ] **B7, B8, C8** — [Walk both letter branches and the opening dungeons](mm6/campaign-runs.md#opening-quests). Continue the [custom route](mm6/checks.md#custom-party-through-both-dungeons) with all enemy packs active and live controls. Record the first player action that requires assistance.
- [ ] **K7, K8, FIGHT-03** — [Compare a fight by action](mm6/combat-runs.md#fight-timeline). Start with one target and one interruption before testing a crowd. Repeat the temple exit at matched party ticks after the native windup changes.
- [ ] **D7, D8, E7, E8, N7** — Follow an item, a hireling and a promotion from purchase or recruitment through use and reload. Test shared training time, honorary awards and failed transactions against [town controls](mm6/world-runs.md#town-services).
- [ ] **G6–G8, M7–M8, MAGIC-05** — [Compare portal availability, lower ranks and map returns](mm6/world-runs.md#travel). Verify pitch and expiry on imported beacons. Exercise travel, defeat and return with the same party.
- [ ] **F7, F8** — [Count CD1 summons and timer firings](mm6/world-runs.md#traps-and-timers).
- [ ] **H7, H8, I7, I8, END-01** — [Remove campaign shortcuts](mm6/campaign-runs.md#promotions-and-council) one at a time. [Track each pickup](mm6/campaign-runs.md#campaign-pickup-tracker), walk to the carriers with retaliation enabled, enter all crystal dungeons, traverse the Hive and compare score, failure and credits.
- [ ] **N8** — [Cover the fifteen journal gaps](mm6/campaign-runs.md#optional-objectives). Begin with Nicolai, a rescue with full hire slots and the last statuette after restart.
- [ ] **WORLD-03, ECON-02** — [Compare Arena travel and Circus prizes](mm6/world-runs.md#optional-activities). Reach the existing Arena fight by coach, win through combat and verify return and repeat eligibility. Compare Circus admission, token removal and rewards.
- [ ] **O7, O8, P5–P8** — [Replay focus loss, device changes, lighting and discovery](mm6/presentation-runs.md). Compare gameplay outcomes and frame times at several caps and aspect ratios.

## Production engineering

See [production review](production.md) for the current workflow and acceptance checks.

- [ ] Reproduce the disabled lint and test jobs in a clean, data-free checkout. Separate synthetic checks from installed tests. Enable passing checks for proposed changes and verify a deliberate failure blocks the build. Update [the local CI runner](../scripts/test_ci.sh) so skipped jobs cannot be reported as passed and installation of dependencies is explicit.
- [ ] Build locked release candidates once per target. Validate contents, launch outside the checkout and publish only after every target passes. Test a failed target without publishing.
- [ ] Test upgrades and fallback using disposable older saves. Keep a digest manifest, support matrix and recovery instructions with each candidate.

## Combat comparisons

These [open cases](mm6/progress.md) describe code paths to reproduce. The linked tests cover nearby behavior. They do not establish the original outcome for these cases.

- [ ] **AI-02 · Draw distance and combat.** [ActorClock::elapsed](../openmm/src/mm6/game/actors/timing.rs) stops before processing turn ticks beyond draw distance. [CombatTargets::visible](../openmm/src/mm6/game/actors/target.rs) also uses that setting. Replay the same recovering archer with draw distance just below and above its range. Compare the next attack tick in both modes and the Moon Ray victim list. Use `beyond_draw_distance_never_ticks` and `moon_ray_rolls_once_for_visible_monsters_and_healing` as controls. Establish the Classic simulation range before changing culling.
- [ ] **FIGHT-08 · Civilian under the crosshair.** [CombatTargets::aim](../openmm/src/mm6/game/actors/target.rs) checks the center ray before its hostile-only fallback. Put a civilian in melee reach and a hostile slightly off center. Compare keyboard attack, explicit click and a bow shot with the civilian moving into the lane after release. Record selected actor, actual victim and reputation separately. [The passing civilian test](mm6/checks.md#free-aim-and-civilian-retaliation) covers only interception.
- [ ] **FIGHT-09 · Weakness during arrow flight.** [Weapon strikes](../openmm/src/mm6/game/actors/strike.rs) roll weapon damage at launch and read the shooter's conditions at impact. [Spell shots](../openmm/src/mm6/game/events/casting/impact.rs) capture conditions at cast time. Use the [arrow interception setup](mm6/checks.md#free-aim-and-civilian-retaliation) with fixed damage and a guaranteed hit. Clear Weakness on the shooter between release and contact. Compare HP lost with always weak and never weak controls. Label the condition change as staged.
- [ ] **MAGIC-04 · Destroy Undead in a mixed group.** Compare [the scripted collision check](mm6/checks.md#spell-impacts-and-portrait-effects) with live MM6. Record SP, recovery and both health totals with a living blocker on and off the shot path.
- [ ] **LOOT-04 · Death without a visible body.** [dying_to_dead_system](../openmm/src/mm6/game/actors/combat.rs) marks every expired death timer as a corpse. Compare an air elemental and a goblin after the animation ends. Check search and Reanimate eligibility, ground items and reload. Use a staged carried item if needed and label it. [Corpse search tests](mm6/checks.md#corpse-searches) start after eligibility has already been decided.

## Agent testing

- [ ] Add a strict installed-test mode that fails on skipped fixtures inside Rust tests. Prove a missing executable or optional table cannot be reported as a successful assertion. Keep data-free tests runnable.
- [ ] Save a private run manifest alongside route reports with revision, dirty state, fixture digests, exact commands, effective pose, input source and staged steps. Retain the first mismatching checkpoint and a minimal replay.
- [ ] Trace actual event callers before prioritizing stub handlers. Report map, event, original step and selected actor. Distinguish an unreachable command from a reachable no-op and a failed persistence check.
- [ ] **L7, L8** — Extend the [spell checks](mm6/spell-coverage.md) through the [casting handler](../openmm/src/mm6/game/events/casting.rs). Start with Flame Arrow, Fireball and Haste at each mastery. Drive the spellbook action, assert SP and recovery once, then advance to impact or expiry and assert the effect. Report the first failing spell, mastery, target and tick. Keep table checks and staged effects separate.

## Save safety and diagnostics

- [ ] **SAVE** — Diff a no-op restore and a one-field edit by archive entry. Preserve duplicate headers, unrecognized members and trailing bytes. Cover party, clock, NPC overrides, active overlays, beacon images and mutable map records. Use the [field map](mm6/persistence.md).
- [ ] **SAVE** — After the [interrupted replacement test](mm6/checks.md#interrupted-replacement), use the [J7 failure matrix](mm6/save-runs.md#j7--interrupt-publication) for corrupt input, simulated storage errors and rapid saves with equal timestamps. Check source bytes and reload the last usable slot.
- [ ] **SAVE** — Compare the [named slot and preview](mm6/checks.md#c06) with the original load screen after a cold restart. Decide how quicksave, profiles and configurable autosave rotation interact before enabling writes on transitions.
- [ ] **AI / WORLD** — Check living, wounded and dead actors, moved objects, opened chests, partially moved doors and timer state on map exit, re-entry and refill.
- [ ] **EVT** — Report decoded, opaque, dispatched and observed effects separately. Include map, event ID, original step, byte offset and operands on failures.
- [ ] **TIME / AI** — Trace RNG state, actor identity and ticks at encounters, combat rolls and interrupted camping. Verify aggression type 4's proposed 6656 range, factions, crowd collision and generated street NPC identities.

## Engine structure

Use a regression or profile to choose the next refactor. Keep [simulation and presentation boundaries](decisions.md) intact.

- [ ] **Party member conditions (L8).** Give the party one interface to apply and clear conditions. Route monster hits, fatigue, sleep and waking, traps, spell effects, cures and EVT writes through it. Keep onset times and derived stats consistent. Report the member, cause and outcome once to a shared [feedback handler](mm6/reactions.md#character-condition-feedback). Compare combat insanity with silent exhaustion, including death. Check blocked hits, repeated poison, cure and reload for missing or duplicate cues.
- [ ] **Party healing and revival.** [Spells](../openmm/src/mm6/game/events/casting.rs), [temples](../openmm/src/mm6/game/events/houses.rs) and [rest](../openmm/src/mm6/game/events/rest.rs) each update live and saved vitals. Give the party responsibility for applying the recovery result. Preserve each treatment’s eligibility, condition removal and recovery limits. Compare a partial heal, revival and a refused treatment before and after reload.
- [ ] **Party rations.** Tavern purchases, Create Food and camping each update both `game_vars.food` and `save.party.food`. Centralize replenishment and consumption alongside the [fatigue check](../openmm/src/mm6/game/events/rest/fatigue.rs). Preserve the different rules for surplus food and insufficient rations. Check that camping charges once, a rejected camp consumes nothing and the next dawn sees the same balance after reload.
- [ ] **Placed outdoor actors.** [spawn_npc_actors](../openmm/src/mm6/game/map/outdoor/spawn_actors.rs) handles both NPCs and monsters. Rename it to `spawn_placed_actors` when combining the duplicated ground probe, spawn parameters and batch counting. Keep street NPC registration conditional and generated ODM encounters separate. Pair an NPC and a monster on a BSP floor and check factions and saved origin on revisit.
- [ ] **Actor hover.** [hint.rs](../openmm/src/mm6/game/interaction/hint.rs) repeats the masked billboard calculation for NPCs and monsters. Share the distance, display bounds, mask and occlusion test. Preserve NPC precedence on the same entity and nearest-hit selection across entities. Test overlapping sprites, a transparent pixel and a wall alongside `billboard_hit_transparent_pixel_misses`.
- [ ] **Shorter module paths.** Use the existing `events::MapEvents` and `state::WorldState` re-exports where callers currently reach through `events::events` or `state::state`. Consider re-exporting `GameVariables` from [state](../openmm/src/mm6/game/state/mod.rs). Check all consumers before making inner modules private. Avoid renaming files just to shorten imports.
- [ ] **Separate building artwork from map loading.** [events/events.rs](../openmm/src/mm6/game/events/events.rs) loads map events and chooses building panels and backgrounds. Move the panel and image lookup together beside the house UI when next changing that mapping. Keep the event loader responsible for map data. Run `building_variants_share_the_live_panel` and `native_services_use_the_live_world_and_existing_transition_queue`.
- [ ] **Screen action dispatch.** [interaction.rs](../openmm/src/mm6/screens/interaction.rs) handles hover, key input, button animation and queued actions. Isolate the EVT proxy parser first. Keep action order and modal continuation in one executor. Protect with `scripted_reactions_survive_a_modal_without_resuming_map_events` and `modal_children_receive_input_but_covered_layers_do_not`.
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
