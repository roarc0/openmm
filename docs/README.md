# OpenMM development guide

[Pick the next VI task](mm6/README.md#pick-the-next-task) · [VI playability review](mm6/playability.md) · [Investigation queue](mm6/investigations.md) · [Agent validation workflow](mm6/validation.md) · [Production readiness](production.md)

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

Start with a classic capture. Compare enhanced lighting, shadows, filtering, render scale and reflective water one change at a time. Look for clipped highlights, unreadable nights, water seams, disappearing reflections and shadows that obscure doors or monsters. Replay the same route with effects disabled. Movement, event results, time, AI perception and saves should agree.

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

1. Pick one [status](status.md) row. Write the smallest observable pass condition and one failure case. Check the revision and other worktrees before relying on an implementation.
2. Identify the edition, original source, fixture and expected outcome independently of the Rust implementation. Record uncertainty. Keep proprietary assets and personal saves out of Git.
3. Reproduce a bug with a failing test. Put native archive layouts in `openmm-archive` and game-specific records and tables in `openmm-data`. Keep rules callable by input, AI and events through the same simulation path. UI presents results.
4. Run the focused regression, then `just test` and `just lint`. Run the relevant installed-data tests explicitly. Compare against the original where the claim requires it. Record skips and mismatches.
5. Update the mechanics page, check record and affected status row in the same change. Add a decision only for a durable choice. After integration, rerun affected checks against the merged revision. Reopen a row when contrary evidence appears.
