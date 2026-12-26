# Implementing Might and Magic VI in OpenMM

The goal is a complete campaign using the player's MM6 installation. The first useful milestone is **a quest that survives a save, an excursion and a reload**. The second is **one entire dungeon played without debug kills**. Both exercise more of the engine than another isolated screen or spell.

This guide separates observations from the installed game, current OpenMM behavior and work to do. [Evidence and method](evidence.md) identifies the edition, references, counts and limitations. All checkboxes are **acceptance work**. A partial implementation may already exist. Check a box after a reproducible test passes. The working tree was changing during review, especially houses, dialogue and inventory.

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

## Fix these before expanding content

Priority | Finding | What it breaks | Proof to require
--- | --- | --- | ---
P0 | Quest masks run in reverse within each byte in the current save reader. Autonotes also have a different index origin. | Imported quest log and flags | Check raw masks against known quest outcomes and reload in both engines.
P0 | Five EVT length guards alone exclude 612 records in this edition. | Damage, summoned encounters, spells, expressions, one-use decorations | Decode every record and preserve unsupported operands. Check [fixtures](events.md).
P0 | Outdoor face opcode 0x18 currently reaches actor logic. | Switches may change an unrelated actor | OUTC3 220 changes model 4, leaves actors unchanged.
P0 | Empty or non-UTF-8 STR entries are filtered before indexing. | Hints and messages can drift together | Decode by original slot with a Windows-1252 fixture.
P0 | Calendar helpers mix Gregorian months with the game's 28-day months. | Training, holidays, timers, travel, respawns | One authoritative timeline, boundary tests and one-week waits.
P0 | An event item count, party inventory and shop records can diverge. | Duplicated rewards or missing quest items | Move item 505 across members and turn it in once. Save and reopen.
P1 | Attack animation and click-to-kill bypass full combat resolution. | Difficulty, experience, loot and death | Deterministic accuracy, damage, recovery and a persistent corpse.

## Current implementation boundaries

Use the paths below to find the first code to inspect. This is a working-tree review, not a passing test report. Paths are relative to the repository. The detailed guides have the acceptance cases.

Area | Starting point | Existing foundation | First missing proof
--- | --- | --- | ---
Installation | `openmm-data/src/assets/provider/` | Archives, static tables, actor and sprite resolution | Edition-specific executable tables, missing-data policy and bounds
Saves | `openmm-data/src/save/`, `openmm/src/game/save/` | Slot discovery, template handling, parsing, hydration, partial serializers | Native cross-engine save with changed quest, NPC, party, loot and map
World | `openmm/src/game/map/`, `openmm/src/game/player/physics.rs` | Outdoor and indoor loading, collision, doors and travel paths | Re-entry and refill with original mutable state and all trigger types
Party | `openmm/src/game/player/party/` | Four character records, creation and variable access | Derived stats, exact skill permissions, conditions, full promotion and aging
Battle | `openmm/src/game/actors/{ai,combat,physics}.rs` | Movement, aggro, animations, sound and death | Legal player actions, damage, AI decisions, outcome scheduling and turn mode
Magic | `openmm-data/src/assets/spells.rs`, `openmm/src/game/events/scripting/dispatch.rs` | Spell text and event types | One shared effect resolver for party, monsters, objects and traps
Events | `openmm-data/src/assets/evt/`, `openmm/src/game/events/scripting/` | Decoder, queue, dispatch and variable operations | Lossless MM6 instruction coverage, continuations and deterministic state
NPCs | `openmm/src/game/actors/npc_dialogue.rs`, `openmm/src/game/ui/` | Portrait and profession resolution, topic and journal work | Hirelings, dynamic topic persistence and quest chains across reloads
Shops | `openmm-data/src/save/inventory.rs`, `openmm/src/game/events/houses.rs` | In-progress stock, services, training, bank and transfers | Full equipment, generation, repair, selling, ownership and restock
Presentation | `openmm/src/screens/`, `openmm/src/game/{rendering,sound}/` | Data-driven screens, world rendering, audio and media | All input paths, original action semantics and completion flow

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
