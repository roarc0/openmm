# Event execution and compatibility defects

[MM6 guide](README.md) · [Opcode and selector counts](opcodes.md) · [Global events](global-events.md) · [Quest cases](campaign.md)

## From a click to a state change

A face, decoration, NPC, house, timer or map entry identifies a script context. A local event number resolves against that map's EVT and STR. A conversation topic can select GLOBAL.EVT and NPC text. Keep the source together with the ID. An event numbered 1 can have unrelated meanings in different files.

Record layout is size byte, little-endian u16 event ID, byte step, byte opcode, then operands. Size omits itself. Operands in the [inventory](opcodes.md) use widths in bits. XYZ means three signed 32-bit coordinates. Preserve signed sentinels, original byte offsets, parameter tails and opaque records. A malformed record needs a diagnostic naming the file and offset. A known but unsupported operation must remain visible in traces.

**Labels repeat.** The scan found 2,133 distinct (file, event, step) keys with more than one record. CD1 event 1 step 0 carries Hint, MazeInfo and SetDoorState. A dictionary mapping step to just one action loses information. Separate passive metadata and registration from executable instructions. Retain source order and test branch entry into a repeated label.

Current implementation lives in `openmm-data/src/assets/{evt/mod.rs,event_enums.rs}` and `openmm/src/game/{events/scripting,state/variables.rs}`. The dispatcher has a program counter and a 500-iteration safety bound. Several handlers only log or manipulate UI state. An enum variant by itself gives no evidence that the game effect runs.

## Decoder regressions

Run `cargo test -p openmm-data --lib assets::evt` with the original MM6 archives. The tests independently walk the length-prefixed records in 67 map scripts and GLOBAL.EVT. They compare 2,860 event groups, repeated labels and the nine opaque instructions with their original payloads. The exact counts are for the installation documented here. A mod or another edition may require a separate baseline.

Opcode | Installed payload | Former minimum | Regression case
--- | --- | --- | ---
08 | 2 bytes × 47 | Required 5 | Expression byte belongs to the selected member.
09 | 6 × 123 | Required 8 | T7 event 1 encodes active target 4, fire type 2, amount 50.
13 | 15 × 272 | Required 20 | CD1 event 18 selects MapStats pool 3, tier 3, count 5, XYZ −2194, 4048, 225.
15 | 27 × 129 | Required 36 | CD1 event 70 casts ID 6, raw mastery 0, skill 10 along a coordinate segment.
2A | 4 × 41 | Required 8 | Replace the originating decoration's event, including zero, and retain across reload.

These five corrections restore **612 instructions**. The checks below distinguish parsing from runtime behavior.

- [ ] **18** has 13 bytes. OUTC3 220 step 2 encodes model 4, facet −1, mask 0x2000, off. Step 5 reverses it. Verify the all-facets convention and test collision, visibility and triggers. Reject the MM7 monster-flag interpretation in MM6.
- [ ] **2B** has seven bytes. T7 event 1 uses skill 26 (Perception), raw mastery 0, threshold 8 and jump 4. The decoder reads the full level and branch. Tests compare ranks 7 and 8 with and without mastery bits. Verify party selection in play. Reference describes zero as accepting any mastery and higher values as exact matches.
- [ ] **0A** has independent effect and switch bytes. OUTC1 211 is 00 01 and OUTD3 203 is 01 00. **0D** carries a visibility byte before the sprite name. Verify invisible replacements.
- [ ] **06** retains pitch, vertical velocity and the two transition bytes before the filename. Test a literal 0 destination, a same-map teleport, fall momentum, cancelled entrance and a different map.
- [ ] **22** carries motion, multiplicity and random-angle controls beyond position. Resolve the correct MM6 object namespace. **03** includes coordinates in addition to the sound ID.
- [ ] **19** samples nonzero destinations with fastrand, preserving repeated targets. An empty list falls through. Verify the weighting and original RNG sequence in play.
- [x] STR decoding preserves empty Windows-1252 slots. The regression includes an ellipsis between empty and nonempty fields. EVT loading uses the archive compression headers.
- [ ] Investigate Cmd14 in ZNWC 71 and Cmd1B/1C in D09 21 and 39. Preserve their bytes and identify whether execution reaches them.

## Interpreter contract to implement

1. **Build a script index.** Validate lengths, store source instructions, resolve jump labels, collect hover and location metadata, and register load and timer handlers. Analyze missing references without modifying IDs.
2. **Create an invocation.** Capture map generation, trigger type and object, global/local source, NPC and topic slot, active player, effective selector, pending text, step and continuation. A new invocation should not inherit the previous conversation's player target.
3. **Run until a boundary.** Execute in order. Cmp follows its branch when its predicate succeeds. GoTo is unconditional. Exit and falling off a sequence end it. Use step labels rather than vector indexes. Trace invalid targets and runaway loops with the last few operations.
4. **Suspend and resume.** Question needs prompt, two candidate strings and a success destination. Test case folding, whitespace, cancellation and repeated attempts. Differentiate SetMessage, status text, simple message and global conversation responses. Do not select or award a dialogue option merely by opening the window.
5. **Commit side effects once.** Route damage, spells, loot, purchases and movement through the same rules as ordinary gameplay. Handle a blocked transfer, insufficient space, death and a transition while a dialogue is open. Retire queued work for old map instances. Changing the UI must not consume unrelated pending events.
6. **Persist durable effects.** Record NPC moves, replaced topics, one-shot events, door state, object visibility, changed textures, lights, map variables, timers and rewards. Restore prior state before firing load handlers. Compare loading from disk with returning on foot.

## Variable semantics

Category | Required behavior
--- | ---
Selectors 0–3, 4, 5, 6 | Individual player, active player, party and random respectively. All four fixed slots occur 40 times each. Party occurs 149 times, active 46, random 4. Verify any/all comparisons and when a random target is sampled.
Stats, skills, conditions | Distinguish current and base, additive bonuses, packed mastery, timestamps and main condition. Implement full HP/SP predicates and setters, level, class, age and gender.
Party resources | Gold, food, random additions, reputation, hirelings, flight, circus totals and day counters. A shared resource operation executes once even when a party selector is active.
Membership | Quest, autonote, award and character bits test membership. Set/Add enable and Subtract clears as appropriate. Inventory needs possession and removal by member, equipped state and quest rules.
Map variables 0x69–0xCC | 100 scoped indices. Confirm storage width, signedness and overflow against delta bytes. Isolate maps and test reset at refill.
Calendar and special predicates | Hour, weekday, month, day of year, base-vs-effective stats, NPC profession, days elapsed and skill points. Validate equality, threshold and bit predicates independently.

**Timer fixture.** OnTimer and OnRefillTimer each use ten bytes. Three recurrence flags are followed by hour, minute, second, a little-endian u16 interval in half-minutes and two reserved bytes. CD1 event 70 starts with interval 20, a ten-minute cadence. Both timer variants expose this layout. Scheduling remains separate. Test one tick before and after the deadline, a full rest, several skipped cycles, map leave/re-entry and a save exactly on the deadline. Establish catch-up and refill behavior separately.

**Exit criterion.** For every row of the opcode inventory, record the number of source records, decoded records, executed fixtures, persistently correct outcomes and deliberately unresolved records. Report metadata separately. Never silently turn a failed check into unconditional execution.
