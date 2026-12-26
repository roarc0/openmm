# LODs, new game and save compatibility

[MM6 guide](README.md) · [World lifecycle](world.md) · [Existing game state](../game-state.md)

## Data ownership

Layer | Contents and policy
--- | ---
Installation | Games.lod owns original maps. Icons.lod owns EVT, STR, data tables, UI and other resources. Bitmaps and Sprites hold world art. Audio and video archives have their own indexes. The executable contains additional tables. Treat the installation as read-only.
New.lod | Initial archive structure and state. Instantiate into a separate slot and run the actual initialization rules. Do not equate every nonzero byte of the template with starting progress.
Save slot | A .mm6 LOD stores character and party state, NPC records, clock, header, previews, overlays and modified maps. A fresh load replaces the previous session, including cleared topic slots and empty collections.
Runtime | Own current mutable state once. Keep original member bytes for unknown fields. Save transitions must flush the current map even if it is about to be unloaded.

The current entry points are `openmm-data/src/assets/provider/archive/lod.rs`, `openmm-data/src/save/`, `openmm/src/game/save/` and `game/state/`. Archive read/write primitives, template copying, slot discovery, hydration and partial serializers exist. Validate the entire round trip before claiming interchangeability.

## OpenMM quicksaves

F5 saves the current session to a fresh `data/Saves/quiksave-YYYYMMDD-HHMMSS-mmm.mm6`. The directory lookup used for loading never chooses the write target. The save layer builds the archive in memory, creates a temporary file beside the destination, syncs it, reopens it and verifies each changed member. A hard link publishes the new slot without replacing any existing path. Filesystems without hard-link support will report a save failure. The temporary name is removed after success or failure.

- `header.bin` and `party.bin` share one tick count. The latter also stores zero-based calendar fields and sub-minute time. The saved position represents the party's feet. The runtime captures party statistics, skills, currencies, quest flags and notes, retaining character inventory, spell and shop records from the active party buffer. Ongoing condition timestamps survive.
- `npcdata.bin` retains pointers and unrelated flags. Mutable locations and all three topic slots include explicit zeros. A hired NPC's hidden location does not erase their stored residence.
- `openmm.bin` is an OpenMM-specific RON tuple containing version 1, active member, 100 current map locals and runtime variables including script item counts and dead actor IDs. Native slots without this member reconstruct item counts from backpacks. Native fields remain authoritative on reload.
- Untouched previews and map deltas still come from the source archive. The screenshot may show the previous scene. There is no full serializer for live enemy positions, partially damaged enemies, moving doors or loose objects. Script counts can still differ from the physical inventory. Loading this extension in the original executable is unverified.

Run `cargo test -p openmm --lib game::save` for the headless F5 and reload checks. For additional native fixtures, set `OPENMM_TEST_SAVE_DIR` to a directory of backed-up saves and run `cargo test -p openmm --lib native_slot_corpus -- --ignored`. It loads each slot through the game, saves to a temporary directory, reloads it and compares the native members. It never writes to the input directory.

## Container rules

The observed MM6 directory starts at 0x100 with a 32-byte root descriptor. For these archives the entry area starts at 0x120. Each 32-byte entry has a 16-byte name field, relative offset at +16, size at +20 and two more fields at +24/+28. Use the root descriptor and archive version when resolving actual offsets. Preserve directory order, name casing, unknown fields and bytes after NUL. The first matching header supplies the map. A unique matching directory tail is a fallback for an unusable map name.

- [ ] Validate file length, count, nesting, duplicate names, signed lengths, overflow, member bounds and decompression limits. Report file, member and offset on failure. Distinguish bare data, LOD compression wrappers, image records and empty members.
- [ ] Verify case-insensitive lookup on case-sensitive systems. Preserve lookup precedence between installation, user data and the active save. Never sort archive files before interpreting route indices.
- [ ] Test patching an existing member shorter, equal and longer. Preserve untouched entries, compression choices and metadata. Re-open with an independent reader. Keep thumbnail or optional overlay failure separate from inability to load core state.

## Template inventory

The inspected NEWSORPI new.lod has 79 directory entries with 78 unique names. The first header.bin contains the slot name and current map. The second has an empty name. Reading into a dictionary that keeps the last entry hides this difference. This template contains an advanced party in year 1173 and lacks Q81. Preserve it on import. A new campaign requires independent initialization. The 67 deltas comprise 15 DDM and 52 DLV entries.

Run `cargo test -p openmm-data --lib save::` and `cargo test -p openmm-data --lib archive::lod`. Tests use temporary output files. They compare a fixed-size edit to native bytes, check duplicate headers and unchanged directory fields, resize a member and reopen the result. If the sibling Saves directory exists, native slots also exercise calendar, map and party round trips. Running the original executable on an edited copy remains a separate interoperability check.

Member | Decompressed size | Work
--- | ---: | ---
header.bin | 100 | 20-byte slot name, 20-byte map name, i64 play time at +0x28. Preserve remainder. Local template names OUTE3.ODM.
party.bin | 64,720 | Account for all mutable sections, including inventory, flags, characters, hirelings and stocks.
clock.bin | 40 | Preserve raw state. Establish pause, real-time and simulation offsets separately.
npcdata.bin | 24,000 | 400 records of 60 bytes. Override fixed NPC state, preserving cleared fields.
overlay.bin | 1,008 | Restore active effect overlays with valid owners. Verify layout and stale references.
image.pcx and lloyd*.pcx | Variable | Save preview and beacon views. Verify indexing across characters, expired beacons and missing images.

### Party fields

Offsets are hexadecimal relative to party.bin. The reference uses VA 0x908C70 as the party base. These fields are a working map, not a serialization whitelist.

Offset | Meaning | Required validation
--- | --- | ---
0028–0038 | XYZ, direction and look angle as five i32s | MM6 Z is vertical. Compare coordinates before and after the engine transform. A turn is 2,048 units.
0098 | i64 game time per reference | Reconcile with header, clock and broken-down calendar without losing fractions.
00A0–00B8 | Year, month, week, day, hour, minute, second, i32 each | Month 0–11, week 0–3, day 0–27. Convert once for display.
00BC, 00D8, 00E0, 00E4, 00E8 | Food, reputation, carried gold, bank gold, deaths | Preserve signs, caps, separate bank and carried transactions.
00F0, 00F4 | Prison terms, bounties collected | Compare before and after jail and a reward.
00FD | Quest flags, 64 bytes | Zero-based bit operands, MSB first. See below.
013D | Autonotes, 16 bytes | One-based IDs, MSB first.
014D, 0155, 0158 | Arena state, three town bounty targets and three kill flags | Check refresh, completion and cancellation.
015B | Artifact discovery bytes for IDs 400–429 per reference | Ensure unique drops and reset behavior.
01C4 | 16 party buff slots per reference | Expiry, power, mastery, caster, overlay.
02C4 | Four characters, stride 0x161C | Never use MM7 character layout.
Later data | Hirelings, refill deadlines, merchant and guild stock, additional state | Locate by independent reference and byte diffs. Preserve all unowned fields.

### Quest and autonote bit order

The reader and writer now use MSB-first storage. Dump lines 13731–13747 and 54879–54896 use 0x80 shifted **right** for QBits. Lines 13907–13920 subtract one first for autonotes. MMExtension declares both as reverse-order bit arrays. A symmetric serializer round-trip can pass while assigning the wrong quests.

`byte = base + floor(index / 8)` and `mask = 0x80 >> (index mod 8)`. For QBits use the script index. For notes use ID minus one after checking bounds.

Fixture | Expected location | Independent test
--- | --- | ---
Q0, Q7, Q8 | FD masks 80 and 01, FE mask 80 | Set each independently. Do not compact empty IDs.
Q81 → Q82 | 107 mask 40 → 20 | G1 must clear one bit and set the next, preserving unrelated bits.
Q511 | 13C mask 01 | No spill into notes. Quests.txt numbering includes 512. Check table and storage domains independently.
Note 1, 8, 9, 128 | 13D masks 80 and 01, 13E mask 80, 14C mask 01 | No spill into arena state. Reject zero as a note ID.

Test imported saves with a known journal entry, then apply a raw one-byte change in an isolated fixture. Confirm in-game text and EVT predicates agree. If prior OpenMM saves exist, identify their version before converting them. A blind global reversal would corrupt original saves.

### Character fields

Offset | Meaning
--- | ---
0000, 0001, 0011, 0012 | Face, 16-byte name, sex, class
0014, 0032, 0034 | Seven pairs of i16 base and bonus stats, base level and level bonus
0060, 007F, 00BF | 31 skill bytes, award bits, 100 spell-known bytes per reference. Verify reserved slots.
Before 0144 | Seven permanent potion-use flags for IDs 181–187 per reference
0144 | 138 item records × 28 bytes
105C | 126 signed inventory cells × 4 bytes, 14 by 9
1254 | Five resistance pairs in Fire, Cold, Electricity, Poison, Magic order
1268 | 16 personal buff slots per reference
137C, 1380 | Recovery delay and 17 signed 64-bit condition timestamps
1410–141C | Skill points, HP, SP and birth year
1420, 1428 | 64-bit XP, then 16 equipment references
152E, 152F, 1530 | Spellbook page, quick spell and personal bits
Remaining bytes | Intrinsic bonuses, expression state, travel beacons and unknowns. Preserve until identified.

## Delta and slot lifecycle

1. **Start.** Copy the template into a private staging area. Initialize party, letter, Q81, resources, NPCs, stock, calendar and map entry from verified rules. Ensure imports never overwrite the installation.
2. **Load.** Validate header and members before replacing the active session. Clear old map events, clocks, topic overrides, held objects, active effects, UI state and pending interactions. Hydrate data before spawn. Distinguish a missing delta from a valid empty one.
3. **Overlay.** Original outdoor DDMs have 1,944 bytes before the actor count. The observed size is 86,292 + 548 × actors + 100 × objects, across all 15 base files. Six have zero actors. This is a validation rule for this corpus. Reconstruct the other sections for saves. Preserve unknown prefix and suffix bytes.
4. **Indoors.** Resolve DLV with BLV counts and door data. Verify actual section order, mutable face flags, decorations, chests and doors with independent samples. Current partial readers and actor-name scanning are insufficient for writing arbitrary deltas. Test empty maps, translated names and partially moved doors.
5. **Leave.** Snapshot original actor slots and dynamically created actors, HP, AI, buffs, dead/looted state, items on ground, open chests, remaining traps, doors, changes to faces and lights, map variables, discovery, timestamps and refill counters. Update the old map before changing current map. Resolve pending projectiles and held items by original policy.
6. **Save.** Take a consistent snapshot between actions. Patch a temporary slot, validate it by reopening, and replace the destination only on success. Preserve recoverable old data through an interrupted write. Keep manual, quick and automatic slots distinct. Implement overwrite confirmation, full disk, read-only path and invalid archive handling.
7. **Prove interoperability.** Test original→OpenMM, unchanged load→save, single-field edits, full party changes, map round trip, quicksave, death, travel, reload after process exit, then OpenMM→original on copies. Compare unchanged bytes and semantic fields separately. No destructive tests on the user's original saves.
