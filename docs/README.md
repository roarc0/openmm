# OpenMM development guide

[Pick the next VI task](mm6/README.md#pick-the-next-task) · [VI playability review](mm6/playability.md) · [Investigation queue](mm6/investigations.md) · [Agent validation workflow](mm6/validation.md) · [Production readiness](production.md) · [Tag and publish a release](../RELEASING.md)

**Goal** — Play Might and Magic VI, VII and VIII from the original installations in one maintainable Rust engine. A returning player should recognize the pace, controls, art, sound and consequences of every action. Modern screens and GPUs should make the world easier to see and smoother to explore.

[Status and next work](status.md) · [Engineering backlog](todo.md) · [Decisions](decisions.md) · [MM6 mechanics](mm6/README.md) · [Original executable checks](mm6/checks.md)

## What we are building

| Target | First proof | Completion goal |
| --- | --- | --- |
| VI · The Mandate of Heaven | New Sorpigal → Goblinwatch → town, including a restart | Play from creation through the ending, with repeatable checks for quests, optional content, failures and saves. |
| VII · For Blood and Honor | Identify an owned reference build, load one map and party, run a dialogue and round-trip one disposable save. | Give VII its own campaign, rules, presentation and verification records. |
| VIII · Day of the Destroyer | Identify a reference build, load one map and exercise roster changes across a restart. | Verify VIII's party lifecycle, content and full campaign independently. |

The [runtime split](decisions.md#d09--keep-gameplay-in-each-games-module) follows the game selected by `--game`. VI is the active target. VII and VIII support read-only outdoor previews. Use real differences from the next installation to decide which abstractions to share. A successful VI test establishes a VI result only.

## What should feel original?

- Preserve movement distances, turning and collision, line of sight, encounter timing, recovery, randomness, damage, prices, quest consequences and puzzle solutions. Measure elapsed game time and action results at different frame rates.
- Preserve the original artwork, palette relationships, silhouettes, typography, portrait reactions, voices, music cues, screen hierarchy and feedback. Keep hover information, shortcuts and clickable areas consistent with what is drawn.
- Treat original quirks as observations. Reproduce gameplay-relevant behavior by default. Record a deliberate fix, accessibility option or visual deviation in [decisions](decisions.md), including how to compare with the baseline.
- Treat the installation as read-only. Keep new checkpoints separate. Test imports and original-engine readback on disposable copies with verified backups.

## Modern presentation

The reference view is 4:3. Also test 16:9 at the same game state. Preserve the shape of artwork and the relationship between the world view, HUD and pointer. Document any extra visible world area and test edge picking. Verify text wrapping, minimap, portraits, inventory grid, book pages, menus and movies. Check 640×480, 1280×960, 1920×1080 and 3840×2160 where supported.

Start with a Basic lighting capture. Compare Classic and Modern lighting, shadows, filtering, render scale and reflective water one change at a time. Look for clipped highlights, unreadable nights, water seams, disappearing reflections and shadows that obscure doors or monsters. Replay the same route with effects disabled. Movement, event results, time, AI perception and saves should agree.

Keep the game clock and authoritative rules in simulation. Send compact inputs such as time of day, sun direction and camera position to the renderer. Use GPU work for shading, ripples, reflections and shadow sampling. Profile CPU simulation, render submission and GPU time before moving work. Record build, device, map, camera, entity count, resolution, settings, VSync and frame cap. Compare median and 95th percentile frame times after warm-up, plus the first traversal for loading stalls. An uncapped FPS number alone is insufficient.

## Where a change belongs

| Question | Home |
| --- | --- |
| Which behavior needs work and how close is it? | [Status](status.md) owns the current answer. Use the stable row ID in issues and commits. |
| How does the original work? | [MM6 guide](mm6/README.md) and its per-system catalogs. Record the input, rule, state change, exceptions and unresolved cases. |
| What proves it? | [Checks](mm6/checks.md) contains observations. [Evidence](mm6/evidence.md) identifies builds and source types. |
| Why did we choose this behavior or boundary? | [Decisions](decisions.md). Supersede an earlier decision explicitly when evidence changes. |
| How does OpenMM implement it? | [Data](openmm-data-crate.md), [state](game-state.md), [loading](loading-pipeline.md), [physics](player-physics.md), [actors](actors-and-sprites.md), [terrain](terrain-tileset.md), [HUD](hud-rendering.md), [sound](sound-system.md) and [quirks](quirks.md). |

## One change from discovery to merge

1. **Scope.** Run `just mm6-progress --gaps` before proposing VI work. Choose a [case ID](mm6/progress.md) or [maintenance task](todo.md). State the player action, expected change and a negative control. Record the revision and check other worktrees for overlap.
2. **Investigate.** Follow the [comparison procedure](mm6/validation.md). Identify the installation, build, patches and starting state in the [evidence guide](mm6/evidence.md). If the tooltip, table and executable disagree, record each prediction alongside OpenMM’s result. Try an input where the predictions diverge. Leave unresolved behavior open with a specific next probe.
3. **Implement.** Reproduce the first divergent input, tick or saved field in a failing regression. Use the [engine boundaries](engine.md#architecture) and route input, AI and events through the same simulation rule. Isolate unrelated refactors. Record durable choices and intentional deviations in [decisions](decisions.md).
4. **Verify.** Run the regression, then the checks in [AGENTS.md](../AGENTS.md#before-a-pr). For installed runs use `just mm6-preflight --campaign` when movies matter. Use `just mm6-save-diff ORIGINAL OPENMM` for selected save fields and `just mm6-review ROOT --out NEW_DIRECTORY` for paired captures. Record Classic and Modern separately.
5. **Close or hand off.** Update the feature page, [status](status.md) and [verification record](mm6/checks.md) together when changing a compatibility claim. Link the regression or observation in the ledger. Validate a complete Cargo log with `just mm6-progress --log PATH`. Keep the [scorecard](mm6/acceptance.md) scope fixed per version. Exercise changed tools directly. A focused result cannot close an integrated route. Report the case ID, revision, commands, injected setup, first mismatch and remaining uncertainty. Recheck after integration and reopen on contradictory evidence.

## Keep private content local

Use environment variables and relative paths. For new distributed assets record origin and redistribution permission. Keep extracts, disc images, executable listings, original media and personal saves outside tracked files, including snapshots and encoded test data. Report mechanics in your own words with the smallest numerical examples needed to reproduce a result.

After staging, `just repo-check` scans the Git index, including forced additions. It checks private directories, file extensions, LOD and Smacker headers and personal home paths. An unstaged correction cannot fix a staged file. Review unexpected entries with `git diff --cached --stat`, unstage private additions with `git restore --staged -- PATH` and rerun the check. It cannot recognize every copied image or text, inspect history or certify a [release package](production.md).

## Test the behavior

- Keep default regressions runnable without an installation. Mark new Rust tests requiring private data with `#[ignore = "requires installed game data"]`. When explicitly selected, fail with the missing prerequisite instead of returning early.
- Document layouts beside the tests. Assert independently verified outcomes instead of printing values. Test binary readers with short records, invalid counts and out-of-range references. Check bounds before allocating or indexing. Report the member and offset. Preserve unknown bytes through a save edit and verify untouched fields after reopening.
- Control time and random draws at the rule boundary. Exercise both sides of thresholds. For persistent effects, repeat after save and reload.
- A player workflow test should use the command the UI sends and assert a downstream consequence. For a spell, check the target effect as well as the cost. Include a rejected cast and verify what stayed unchanged. Label injected party state, teleports and direct handler calls in the evidence.


## Documentation Index

Run `just dev-check` after adding, removing or renaming a page. Link each other Markdown page under `docs/` once below.

### Playing and building

- [Installation, VI controls and VII and VIII previews](playing.md) · [Modern, Classic and Custom input profiles](playing.md#input-profiles) · [Controller bindings](playing.md#controller)
- [Dungeon lighting](playing.md#optional-effects) · [VI developer console commands](console.md) · [Weather styles and forecast probabilities](game-state.md#weather-and-graphics-profiles)
- [Building, profiling and running the original games](building.md)

### Development and delivery

- [Current scope, verification levels and next comparisons](status.md)
- [Gameplay state changes](../AGENTS.md#gameplay-state-changes), [engineering backlog](todo.md), [VI follow-ups](todo.md#vi-follow-ups) and [save interruption checks](mm6/save-runs.md#j7--interrupt-publication)
- [Custom town restart](mm6/checks.md#custom-party-restart) and [opening dungeon results](mm6/checks.md#custom-party-through-both-dungeons)
- [Release workflow audit, candidate checks and archive trials](production.md)
- [Design choices, rationale and conditions for revisiting them](decisions.md)

### VI workflow and evidence

- [Implementing Might and Magic VI in OpenMM](mm6/README.md)
- [Strengths, gaps and route priorities](mm6/playability.md)
- [Playability case index and controls](mm6/investigations.md)
- [Stable delivery case IDs](mm6/progress.md)
- [Versioned playability scorecard](mm6/acceptance.md)
- [Classic comparison priorities](mm6/coverage.md)
- [Evidence, edition and repeatable checks](mm6/evidence.md)
- [Fixture checks, independent play and save readback](mm6/validation.md)
- [Executable observations, data comparisons and regression results](mm6/checks.md) · [MM6 sprite loading](mm6/checks.md#mm6-sprite-loading) · [Castle Ironfist corpse searches](mm6/checks.md#corpse-searches)
- [Portrait and voice triggers](mm6/reactions.md), [Voice channels for house and NPC greetings](mm6/reactions.md#voice-channels) and [character condition feedback](mm6/reactions.md#character-condition-feedback)
- [Abandoned Temple trap timing, collision and damage](mm6/checks.md#abandoned-temple-sparks-trap)
- [Inventory gestures, ground pickup hints and inspection](mm6/checks.md#ground-pickups-and-portrait-feedback) · [Quest items on the cursor](mm6/checks.md#native-cursor-proof)
- [Monster conditions and revival](mm6/checks.md#monster-conditions-and-revival)
- [Character reactions and voice coverage](mm6/checks.md#character-reactions) · [Dungeon door audio](mm6/checks.md#dungeon-door-audio)
- [New Sorpigal goblin variants and pack placement](mm6/checks.md#group-placement-in-four-opening-maps)
- [Player-facing features and release verification](mm6/release.md)

### VI investigation procedures

- [Campaign pickup tracker](mm6/campaign-runs.md#campaign-pickup-tracker) · [Longfang and the Reactor](mm6/checks.md#longfang-and-the-reactor) · [Custom party, live Goblinwatch checkpoints, Hive and promotions](mm6/campaign-runs.md)
- [Real-time party recovery, fight timelines, movement distances, simultaneous attacks and spell validation](mm6/combat-runs.md) · [Physical hit checks](mm6/combat-runs.md#physical-hit-checks) · [Monster hits and feedback](mm6/combat-runs.md#monster-hits-and-feedback) · [Charged attacks and weapon powers](mm6/combat.md#charged-attacks-and-weapon-powers)
- [Hit splats, elemental overlays and recoil sounds](mm6/combat-runs.md#hit-splats)
- [Classic frames, controls, audio, map loading, streaming and frame times](mm6/presentation-runs.md)
- [Slot lookup](mm6/save-runs.md#slot-lookup) · [Interrupted writes, native transfers and probe limits](mm6/save-runs.md)
- [Services, hireling portraits, travel, timers and optional content](mm6/world-runs.md)

### VI content inventories

- [Map exercises and staged visits](mm6/map-coverage.md)
- [Journal objective regressions](mm6/quest-coverage.md)
- [Combat and shop scenarios](mm6/checks.md#combat-and-shop-scenarios) · [Campaign and departure autosaves](mm6/save-runs.md#automatic-saves)
- [Recovery timing and enchanted equipment after an MM6 re-save](mm6/checks.md#recovery-and-equipment-readback)
- [Static Charge cost and Lloyd’s Beacon expiry](mm6/checks.md#spell-costs-and-beacon-expiry)
- [Effect assertions for all 99 spells](mm6/spell-coverage.md) and [impact and portrait checks](mm6/checks.md#spell-impacts-and-portrait-effects)
- [All 67 maps and their script workloads](mm6/maps.md)
- [Quest log and bit cross-reference](mm6/quest-index.md)
- [Creation, class growth and training data](mm6/progression-tables.md)
- [Monster behavior test matrix](mm6/bestiary.md)
- [MM6 event instruction inventory](mm6/opcodes.md)
- [Dungeons and temples](mm6/dungeon-events.md)
- [Outdoor events](mm6/outdoor-events.md)
- [Castles, endgame and special maps](mm6/special-events.md)
- [Global dialogue and event index](mm6/global-events.md)

### VI mechanics

- [Quest state, campaign and endings](mm6/campaign.md) · [Native services and story triggers](mm6/campaign.md#native-services-and-story-triggers)
- [Outdoor pursuit through the Self Guild corridor](mm6/checks.md#self-guild-balcony-pursuit)
- [Combat, monster AI and spellcasting](mm6/combat.md) · [Group placement](mm6/checks.md#group-placement-in-four-opening-maps) · [Imported dungeon encounters](mm6/checks.md#imported-dungeon-encounters) · [Native encounter exports](mm6/checks.md#matched-encounter-exports)
- [Items, containers, towns and NPCs](mm6/economy.md) · [Choosing a speaker](mm6/economy.md#choosing-a-speaker) · [Street bribes](mm6/economy.md#street-bribes) · [Identify and repair](mm6/economy.md#identify-and-repair) · [Portrait items](mm6/economy.md#portrait-items)
- [Event execution and compatibility defects](mm6/events.md)
- [Party, chest inspection, character development and training](mm6/party.md) · [Worn effects and Wizard Eye](mm6/party.md#worn-effects-and-wizard-eye) · [New Game and party controls](mm6/checks.md#new-game-and-party-controls)
- [Skill effects and executable comparisons](mm6/skills.md)
- [LODs, new game and save compatibility](mm6/persistence.md) · [Generated treasure](mm6/persistence.md#generated-treasure) · [Loot and reload checks](mm6/checks.md#vi-loot-generation-and-persistence)
- [House and profession coverage](mm6/services.md)
- [All 99 spell implementation targets](mm6/spells.md)
- [Scheduled transport and portals](mm6/travel.md)
- [World simulation, travel and map lifecycle](mm6/world.md)

### Engine reference

- [Crate boundaries, archive access, terrain meshes, sprite shadows, render scale and runtime conventions](engine.md)
- [VI resource inventory and gameplay traces](engine.md#vi-resource-coverage)
- [Actor/NPC/monster sprite system, DSFT palettes, sprite filtering, billboard updates, sprite padding, caching, wander AI, interaction, party defeat and revival](actors-and-sprites.md)
- [WorldState, GameVariables, Party, MapEvents, save system](game-state.md)
- [HUD camera, compact layout, pointer input, elements, minimap, lighting, sky, terrain shaders](hud-rendering.md) and [Classic bitmap fonts and colors](hud-rendering.md#classic-bitmap-fonts-and-colors)
- [LoadRequest, pipeline steps, PreparedWorld, shared bitmaps, indoor meshes and background uploads](loading-pipeline.md)
- [Full openmm-data crate module listing](openmm-data-crate.md)
- [PlayerSettings, camera, Classic and Modern movement speeds, input, gravity, building and decoration collision, slopes, doors, drowning](player-physics.md)
- [Engine quirks and workarounds](quirks.md)
- [SoundManager, events, live menu and map music volume, caching, monster voices, footsteps, spatial channels and temple traps](sound-system.md)
- [Tile table format, tileset enums, atlas generation](terrain-tileset.md)
