# LODs, new game and save compatibility

[MM6 guide](README.md) · [World lifecycle](world.md) · [Existing game state](../game-state.md)

OpenMM checkpoints write the same tick count into header.bin and party.bin. Fixed-size updates preserve any extra member bytes. Resizing keeps unindexed gaps and the archive trailer. After publication, a successful screenshot updates image.pcx in the new slot through a verified temporary archive. The preview uses 150 × 112 RGB pixels in three RLE planes. Older local PNG previews still load. The checkpoint regression reopens the slot and verifies pixels, time, session state and the unchanged source. Original-engine readback remains a separate check.

[Automatic saves](save-runs.md#automatic-saves) use the same validated staging and replacement path as named checkpoints. The writer freezes the party, map and clock before travel mutates them, then records live actors, doors and drops before teardown. Failure to publish logs an error and leaves the previous slot intact. Preview capture runs separately.

## Data ownership

Layer | Contents and policy
--- | ---
Installation | Games.lod owns original maps. Icons.lod owns EVT, STR, data tables, UI and other resources. Bitmaps and Sprites hold world art. Audio and video archives have their own indexes. The executable contains additional tables. Treat the installation as read-only.
New.lod | Initial archive structure and state. Instantiate into a separate slot and run the actual initialization rules. Do not equate every nonzero byte of the template with starting progress.
Save slot | A .mm6 LOD stores character and party state, NPC records, clock, header, previews, overlays and modified maps. A fresh load replaces the previous session, including cleared topic slots and empty collections.
Runtime | Own current mutable state once. Keep original member bytes for unknown fields. Save transitions must flush the current map even if it is about to be unloaded.

The current entry points are `openmm-data/src/assets/provider/archive/lod.rs`, `openmm-data/src/games/mm6/save/`, `openmm/src/mm6/game/save/` and `mm6/game/state/`. Archive read/write primitives, campaign reset, slot discovery, hydration and [local checkpoints](checks.md#c06) exist. Validate the entire round trip before claiming interchangeability.

## Data integration

MM6 preserves unknown archive members when it re-saves a checkpoint. If header, party and current map clocks agree and exceed the latest recorded OpenMM visit, load the file as a [native save](checks.md#native-encounter-reimport). The stale extension remains untouched on disk. Its OpenMM-only state cannot be recovered reliably for the newer game. Keep the prior OpenMM checkpoint for that state. Same-tick saves and extensions without visit history cannot be distinguished by this check.

Preserve duplicate directory entries and patch the first matching member. Prefer a usable header map over ambiguous padding. Fixed-width names use Windows-1252. Keep the menu checkpoint format and 1165 epoch. The data library can also write a snapshot with an optional runtime payload in `openmm.bin`. This does not enable an alternative F5 workflow. Both writers publish verified files without replacing existing destinations. Exercise `native_snapshot_roundtrip`, `patch_only_changes_requested_native_bytes` and [C06](checks.md#c06) together.

## Container rules

The observed MM6 directory starts at 0x100 with a 32-byte root descriptor. For these archives the entry area starts at 0x120. Each 32-byte entry has a 16-byte name field, relative offset at +16, size at +20 and two more fields at +24/+28. Use the root descriptor and archive version when resolving actual offsets. Preserve directory order, name casing, unknown fields and bytes after NUL. The existing loader uses the name tail in some save heuristics. The explicit current map in a valid header should be checked first.

- [ ] Validate file length, count, nesting, duplicate names, signed lengths, overflow, member bounds and decompression limits. Report file, member and offset on failure. Distinguish bare data, LOD compression wrappers, image records and empty members.
- [ ] Verify case-insensitive lookup on case-sensitive systems. Preserve lookup precedence between installation, user data and the active save. Never sort archive files before interpreting route indices.
- [ ] Test patching an existing member shorter, equal and longer. Preserve untouched entries, compression choices and metadata. Re-open with an independent reader. Keep thumbnail or optional overlay failure separate from inability to load core state.

## Template inventory

The NEWSORPI reference new.lod contains 79 entries with 78 distinct names. Two header.bin entries occur in order, first NEWSORPI and then an empty slot name. Count both when enumerating the six BIN entries, six PCX files and 67 deltas (15 DDM and 52 DLV). The template contains an advanced party in year 1173 and lacks Q81. A new campaign resets the party and quest state. See [C01–C03](checks.md#c01). Other editions and actual saves can differ. The save tests retain exact expectations for NEWSORPI and the unnamed reference. For other named templates they compare the parsed party and header with the native fields. The [Recovery regression](checks.md#recovery-and-equipment-readback) illustrates how inherited gear can affect tests.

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
0078 | Flying flag, i32 | [OUTE3 tower](checks.md#c18) checks active flight and the Fly buff at 0234 together.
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

### Journal bit order

The reader and writer now use MSB-first masks. See [C02](checks.md#c02) for executable addresses and tests. Dump lines 13731–13747 and 54879–54896 use 0x80 shifted **right** for QBits. Lines 13907–13920 subtract one first for autonotes. MMExtension declares both as reverse-order bit arrays. A symmetric serializer round-trip can pass while assigning the wrong quests.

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
4. **Indoors.** Resolve DLV with BLV counts and door data. Verify actual section order, mutable face flags, decorations, chests and doors with independent samples. The [fixed actor table](checks.md#c19) and scanned door data cover reading only. Fresh campaigns keep generated BLV snapshots separate from placed DLV snapshots. Older fresh campaigns move indoor actor records into the generated slots on load. Death IDs without snapshots cannot reliably identify fixed actors and are discarded during that migration. Test empty maps, translated names and partially moved doors.
5. **Leave.** Snapshot original actor slots and dynamically created actors, HP, AI, buffs, dead/looted state, items on ground, open chests, remaining traps, doors, changes to faces and lights, map variables, discovery, timestamps and refill counters. Update the old map before changing current map. Resolve pending projectiles and held items by original policy.
6. **Save.** Take a consistent snapshot between actions. Patch a temporary slot, validate it by reopening, and replace the destination only on success. Preserve recoverable old data through an interrupted write. Keep manual, quick and automatic slots distinct. The menu confirms overwrites. Check [preview recovery](checks.md#checkpoint-previews), simulated storage exhaustion, read-only paths and invalid archives.
7. **Prove interoperability.** Test original→OpenMM, unchanged load→save, single-field edits, full party changes, map round trip, quicksave, death, travel, reload after process exit, then OpenMM→original on copies. Compare unchanged bytes and semantic fields separately. No destructive tests on the user's original saves.

## Generated treasure

Windows VI b804fda03f56 rolls unrestricted level-six artifact candidates
at 0x448a97, then uses ordinary equipment generation at 0x448b6d.
A duplicate candidate falls back to normal treasure. The party can discover
up to 13 random artifacts. Discovery bytes live at party.bin offset 0x15b.

Chest slots, pending corpse rewards and ground objects keep the complete
28-byte item record, including charges and modifiers. Legacy item IDs
remain readable. Direct pickup and Telekinesis transfer the stored roll.
See the [VI loot checks](checks.md#vi-loot-generation-and-persistence)
for selection boundaries and the scripted chest sweep.
A scripted reward without storage reserves an artifact only on delivery.
Cross-check with MM6R 590da7fb item generation. Live save interchange with
an unclaimed reward remains to be checked.
