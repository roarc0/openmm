# Event execution and compatibility defects

[MM6 guide](README.md) · [Opcode and selector counts](opcodes.md) · [Global events](global-events.md) · [Quest cases](campaign.md)

## From a click to a state change

A face, decoration, NPC, house, timer or map entry identifies a script context. A local event number resolves against that map's EVT and STR. A conversation topic can select GLOBAL.EVT and NPC text. Keep the source together with the ID. An event numbered 1 can have unrelated meanings in different files.

Record layout is size byte, little-endian u16 event ID, byte step, byte opcode, then operands. Size omits itself. Operands in the [inventory](opcodes.md) use widths in bits. XYZ means three signed 32-bit coordinates. Preserve signed sentinels, original byte offsets, parameter tails and opaque records. A malformed record needs a diagnostic naming the file and offset. A known but unsupported operation must remain visible in traces.

**Interaction labels.** Hover and click share the current decoration’s event source. A global redirect replaces the local lookup and hidden decorations have no label. Map Hint and LocationName supply metadata. Only standalone screen hints write directly to the footer. Chest slot numbers and MoveToMap operands are never display names. For a single house, use its 2DEvents name even if SpeakInHouse follows Exit. For multiple houses, match the hint byte against the low byte of a destination ID, falling back to explicit hint text if none matches. This rule fits the installed examples in [C11](checks.md#c11). Exact executable parity is unverified.

**Sword in the stone.** The label resolver ignores StatusText (0x1D). Only the dispatcher shows it when execution reaches that step. OUTE3 event 226 has no Hint, so hover and click use the current decoration name. Slot 339 changes from “a sword in a stone” to “rock” after collection. The failure message belongs to an attempt below 25 current Might while Q302 is clear. See [the regression](checks.md#c11).

**Labels repeat.** The scan found 2,133 distinct (file, event, step) keys with more than one record. CD1 event 1 step 0 carries Hint, MazeInfo and SetDoorState. A dictionary mapping step to just one action loses information. Separate passive metadata and registration from executable instructions. Retain source order and test branch entry into a repeated label.

Current implementation lives in `openmm-data/src/assets/{evt/mod.rs,event_enums.rs}` and `openmm/src/mm6/game/{events/scripting,state/variables.rs}`. The dispatcher has a program counter and a 500-iteration safety bound. Check the [runtime audit](#runtime-audit) for remaining limitations. An enum variant by itself gives no evidence that the game effect runs.

## Decoder checks

The [corpus regression](checks.md#c05) compares every typed command with its original bytes. The table shows the earlier guards at `2be71d6`.

Opcode | Installed payload | Parser at baseline | Required test
--- | --- | --- | ---
08 | 2 bytes × 47 | Retained | Expression byte belongs to the selected member.
09 | 6 × 123 | Requires 8 | T7 event 1 encodes active target 4, fire type 2, amount 50.
13 | 15 × 272 | Requires 20 | CD1 event 18 selects MapStats pool 3, tier 3, count 5, XYZ −2194, 4048, 225.
15 | 27 × 129 | Requires 36 | CD1 event 70 casts ID 6, raw mastery 0, skill 10 along a coordinate segment.
2A | 4 × 41 | Requires 8 | Replace the originating decoration's event, including zero, and retain across reload.

The decoder now retains all **565 previously lost instructions**. The following gameplay checks remain separate.

- [ ] **18** has 13 bytes. OUTC3 220 step 2 encodes model 4, facet −1, mask 0x2000, off. Step 5 reverses it. Verify the all-facets convention and test collision, visibility and triggers. Reject the MM7 monster-flag interpretation in MM6.
- [ ] **2B** has seven bytes. T7 event 1 uses skill 26 (Perception), raw mastery 0, threshold 8 and jump 4. Decode the full signed threshold after the mastery byte. Compare 7 and 8, normal and higher mastery. Zero accepts any mastery. One and two test individual mastery bits.
- [ ] **0A** has independent effect and switch bytes. OUTC1 211 is 00 01 and OUTD3 203 is 01 00. **0D** carries a visibility byte before the sprite name. Verify invisible replacements.
- [ ] **06** retains pitch, vertical velocity and the two transition bytes before the filename. Test a literal 0 destination, a same-map teleport, fall momentum, cancelled entrance and a different map.
- [ ] **22** carries motion, multiplicity and random-angle controls beyond position. See [C14](checks.md#c14) for object resolution and remaining physics checks. **03** includes coordinates in addition to the sound ID.
- [ ] **19** now samples weighted destinations. Verify padding, repeated targets, branch weights and the all-zero case.
- [x] STR decoding preserves empty slots and Windows-1252 characters. Use the archive decoder instead of locating an arbitrary zlib signature inside a useful payload.
- [ ] Check whether ZNWC 71 and D09 21 and 39 are reached in play. [C05](checks.md#c05) establishes that the dispatcher advances past Cmd14, Cmd1B and Cmd1C.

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

**Timer fixture.** OnTimer uses three recurrence flags followed by hour, minute, second, a little-endian u16 interval in half-minutes and two reserved bytes. The map scheduler uses the party clock (128 ticks per half-minute). CD1 event 70 starts with interval 20 and casts a spell after ten game minutes. D04 event 56 runs at noon. Each timer queues the continuation after its marker, preserving earlier labels for jumps. Simultaneous events run in ID order. After a time skip, each overdue timer queues once. Relative intervals restart from dispatch, while calendar events keep their scheduled time. See the [Abandoned Temple Sparks trap](checks.md#abandoned-temple-sparks-trap).

These scheduling choices still need comparison with MM6. A rewind or map entry starts relative intervals again, including after loading a save. Calendar timers use the game epoch. T4 events 16–18 use hour bytes 88, 208 and 244. MM6.exe zero-extends the hour at 0x439AA8 and advances the day at 0x439CE0. OpenMM schedules these offsets from the next midnight and repeats daily. The installed test `t4_extended_hours_start_after_the_next_midnight` checks the initial deadlines. [OnRefillTimer](checks.md#c12) uses the last map departure or checkpoint time. First entry and a return after at least a full day make the continuation due immediately. This runs the script and does not regenerate the map.

**Exit criterion.** For every row of the opcode inventory, record the number of source records, decoded records, executed fixtures, persistently correct outcomes and deliberately unresolved records. Report metadata separately. Never silently turn a failed check into unconditional execution.

### Questions and message windows

MM6.exe dispatches 0x1A at 0x43d451. It saves the event and step at 0x43e2bc, compares both local STR answers using ASCII case folding at 0x4af370 and reads the success label at record offset 17. Spaces are significant. OUTD3 event 210 checks two pairs in succession with the same reply. Opcode 0x21 stores the following step at 0x43e35e. The runtime keeps the pending message, party selector and full step list while waiting. A map change clears the continuation. Escape cancels a typed question. The exact original cancellation behavior still needs verification.

The event_prompt screen anchors its leather and border at y=352 and 347 (0x43a91e). ARRUS draws the message. LUCIDA draws the question and current response together at (13,355), using the format string at 0x4bf5cc and draw call at 0x43aa58. Six-line paging, fixed line spacing and the caret are approximations. The installed-data test checks all 19 question records. A Bevy input test covers typing, backspace, submission, cancellation and preserving the selected recipient.

## World effects

[Map checks](checks.md#c09) cover the native light layout, face operations and tests. The loader isolates indoor faces referenced by SetTexture or SetFacesBit, keeping other surfaces batched. Indoor texture changes cache materials. Light switches retain the original light index. Map-local changes are serialized with the OpenMM session and replayed on entry.

SetFacesBit can remove and restore static collision through DONT_BLOCK. Fluid and animated flags are recorded but rendering and movement still need separate checks. Outdoor invisible masks affect spawned submeshes. Test previously invisible geometry and collision separately.

### Summoned groups

[SummonMonsters](checks.md#c10) uses the current map's pool and a forced tier. Store ordered groups per map with their original coordinates, count and tier. Give each member a distinct (group, member) origin so actor history can restore its HP and position independently of static slots. Initial spread follows the existing deterministic monster placement. Check original spread, placement rejection and refill behavior separately.

### Light and sound events

SetLight (0x20, executable 0x43d666) reads a zero-based BLV light slot. The 12-byte record holds flags at byte six. The executable clears bit 3 to turn a light on and sets it to turn it off. Preserve the full light table through preparation so dark slots never shift later IDs. Runtime switches restore the original point light intensity and checkpoint the override per map and slot. The installed archive test resolves all 312 references across ORACLE, PYRAMID, SCI-FI, SEWER and T4. The renderer still approximates MM6 light attenuation.

PlaySound (0x03, executable 0x43df77) supplies two signed map coordinates. At 0x48f40f each zero component defaults independently to the party position. Seven installed records are centered. OUTE3 event 220 emits sound 26 at (-14600, 13500). OpenMM uses the listener's height and converts map Y to negative world Z for this spatial sound.

### Decoration scripts

Clicks and Telekinesis carry the source billboard index through the global script and prompt continuation. All 41 ChangeEvent commands occur in GLOBAL.EVT. A zero replacement hides the source. Nonzero replacements change its next script. OpenMM saves selectors and SetSprite overrides per map and source slot, so outdoor lazy spawning and checkpoint reloads can restore them. A named replacement uses the map decoration spawner for animation, lighting and collision. The 22 visibility-only commands preserve the previous image. See [C11](checks.md#c11) for executable addresses and limits.

### Weather

OUTC1 211 enables viewport snow. OUTD3's selector 1 leaves the state unchanged. A single transparent mesh animates 700 flakes in the vertex shader. Map exit clears snow. Motion, size and opacity are approximations. See [C13](checks.md#c13).

### Summoned objects

[SummonObject](checks.md#c14) feeds the EVT position, speed, count and angular mode into the projectile simulation. It uses DOBJLIST gravity flags, descriptor duration and level collision. CD2 events 35 and 36 create collectible swords. Picking one up uses the party inventory and leaves the object in place if full. ZNWC type 36 is logged and skipped. Uncollected drops [survive map unload and OpenMM checkpoints](checks.md#discovery-and-dropped-items) until refill. Indoor checkpoints also [export collectible drops to native DLV records](checks.md#darkmoor-native-drops). Verify gravity, bouncing, particle trails, impact damage and the original null-descriptor result in play.

### Runtime audit

The [43 installed opcodes](opcodes.md) all have a dispatch path or a documented reason to advance without an effect. Hint and MazeInfo supply metadata. Timer and load markers register continuations. The nine records across 0x14, 0x1B and 0x1C follow the original advance-only branch [C05](checks.md#c05). Remaining explicit stub warnings such as StopAnimation, NPCSetItem and date timers refer to variants outside this MM6 dispatch table.

Execution coverage remains partial. Prioritize a matched quest and dungeon run, then compare variable selectors, spell impacts, animated and fluid face changes, outdoor collision and native map deltas. Keep the 14,477-record decoder regression separate from gameplay verification.
