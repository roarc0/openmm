# Implementing Might and Magic VI in OpenMM

[Playability review](playability.md) · [Investigation queue](investigations.md) · [MM6.exe comparisons](validation.md) · [Production readiness](../production.md)

[Playability scorecard](acceptance.md) · [Open work](progress.md) · Run `just mm6-progress --gaps` to list missing evidence.

## Pick the next task

Start with `just mm6-progress --gaps`. [The ledger](progress.md) owns current case status. [The scorecard](acceptance.md) tracks player actions with linked tests. A gap in one does not automatically imply a missing feature in the other.

| Goal | Start here | Evidence to bring back |
| --- | --- | --- |
| Fix a confirmed implementation gap | [MAGIC-06 · Beacon pitch](checks.md#beacon-pitch) | Reproduce loss of signed pitch in a saved slot, then follow it through recall and the final camera pose. Include level pitch and both map paths. |
| Prove the next playable segment | [A7, A8 and C8 · Custom start](campaign-runs.md#custom-start) | Take one custom party through a cold restart and both opening dungeons. Record the first action requiring assistance. |
| Reproduce an observed difference | [FIGHT-03 · Temple exit](combat-runs.md#temple-exit) | Match roster and time. Report the first changed actor decision before comparing damage. |
| Investigate a possible feature gap | [WORLD-03 and ECON-02 · Arena and Circus](world-runs.md#optional-activities) | Establish the original entry condition, reward and repeat behavior. Check the same path in OpenMM. |
| Make a build safer to distribute | [Production checks](../production.md) | Verify a clean launch, recovery from missing data and a checkpoint through process restart. |

Use [the comparison procedure](validation.md) for private fixtures and [the matched run template](checks.md#matched-run-template) for results. Recheck case status before picking an example. Checkboxes in mechanics pages describe acceptance work.

## Where to look

System | Mechanics and required work | Coverage tables
--- | --- | ---
Archives, new game, persistence | [LOD and save compatibility](persistence.md) | [Map files and deltas](maps.md)
Party and advancement | [Character rules and leveling](party.md) | [18 classes, 31 skills, 10 training halls](progression-tables.md)
Combat, AI and magic | [Combat and magic](combat.md) | [173 monster rows](bestiary.md) · [99 spells](spells.md)
Scripts and variables | [Event execution and parser defects](events.md) | [43 opcodes and 127 used selectors](opcodes.md)
Quests and ending | [Campaign and worked quests](campaign.md) | [52 journal objectives and 208 referenced bits](quest-index.md) · [278 global events](global-events.md)
Items, NPCs and towns | [Inventory, services and hirelings](economy.md) | [NPC topic owners](global-events.md) · [557 houses and 77 professions](services.md)
Maps and simulation | [World, movement and time](world.md) | [67 maps](maps.md) · [36 routes and 6 portals](travel.md)
Presentation and release | [UI, controls, media and verification](release.md) | [Existing engineering docs](../todo.md)

## Find an event

Use the [map index](maps.md) to jump directly to a map. The individual tables cover [outdoors](outdoor-events.md), [dungeons and temples](dungeon-events.md), [castles and special areas](special-events.md) and [global topics](global-events.md). Each event has a source record count and selected operands. See [the Hive](special-events.md#hive) and the [campaign walkthrough](campaign.md) for a case where script behavior depends on an executable death handler.

## Implementation and proof

Start with the [Classic compatibility map](coverage.md). Use the [status tracker](../status.md) to choose work and the [verification records](checks.md) to see which rules have been checked directly against MM6.exe. Record lasting tradeoffs in the [decision log](../decisions.md).

The catalogs describe original content and acceptance cases. Older implementation observations describe the revision inspected at the time. Recheck them against the tracker and source before treating them as current defects.

## Delivery sequence

1. **Compatibility baseline** — Archive inventory, edition checks, read-only fixtures, event coverage report, canonical IDs, deterministic random streams, tick clock, safe save staging. Keep a clean original save and a separately generated test save.
2. **New Sorpigal** — Create four members, initialize the original starting state, enter house 92, present the letter, accept the candelabra quest, shop, bank, travel and reload. Negative cases include missing item, closed door, full pack and cancelled dialogue.
3. **Goblinwatch** — Enter D01 from OUTE3. Fight using real time and turn mode, use a spell, trigger a trap, solve switches, take loot, rest, exit, train and return. Verify doors, bodies, pickups and timers through a restart.
4. **Regional systems** — All equipment categories, shops and services, hirelings, wilderness encounters, border travel, boats and stables, flight, teleportation, all schools and persistent conditions. Verify a resurrection and a full-party defeat.
5. **Campaign systems** — Six double-promotion paths, council, Oracle, temple and castle puzzles, artifacts, special weapons, endgame choices, escape, score and credits. Include optional content and alternative quest orders.
6. **Compatibility pass** — Exercise all catalog rows, compare representative results in the reference game, separate confirmed bugs from deliberate modern options, and validate both aspect ratios and performance with populated maps.

## Ownership and definition of done

- **openmm-data** owns formats, decoding, raw provenance, edition detection, tables and round-trip tests. Keep editable values in the installation. Use these Markdown numbers as test evidence.
- **Game simulation** owns a single authoritative party, calendar, RNG state, persistent world and action outcomes. Scripts, UI and AI must request the same underlying transactions.
- **Presentation** owns input, layout, animation and feedback. A closed overlay, dropped audio voice or invisible entity must never cancel an earned effect.
- **Verification** needs a named fixture, expected result, failure case, save/load behavior and an observable gameplay result. Record unresolved differences by edition. Archive availability alone proves neither reachability nor behavioral parity.
