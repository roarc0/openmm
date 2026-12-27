# Evidence, edition and repeatable checks

[MM6 guide](README.md)

## Scope of the investigation

The installation examined was `data/mm6/MM6.exe`, 851,968 bytes, PE32 little endian, preferred image base `0x400000`. SHA-256:

`b804fda03f56c38cfeecd1a620ac97c2eeebe916e3048189520b34d43688e3e6`

See [verification records](checks.md) for direct executable observations and test results. This was a static review. It used the local executable's data, existing decompilation, extracted archive records and OpenMM code. No original-game playthrough or binary compatibility certification was performed. Other regional editions, community patches and mods may differ. The local new.lod is a template fixture whose provenance needs checking. Its state should not be assumed to match an untouched new campaign.

**Evidence levels**

- **Read directly** means bytes or rows inspected in this installation, including the catalogs. File offsets in the tables are raw offsets for this image. Validate PE sections, sizes, bounds and record plausibility before using them on another build.
- **Dump** means a behavior inferred from the local `../openmm_dev/mm6_dump.c`. Search by function VA in the `mm6/MM6.exe @` comments. Line numbers refer to the 208,716-line copy. The dump is approximate pseudo-C. Register recovery, signedness, jump tables, arguments and loop bounds can be wrong. The associated `mm6_dump.txt` reports a May 1999 build. The dump has not been independently proven byte-identical to this executable.
- **Reference** means an interpretation from `../openmm_dev/MMExtension/Scripts/`. Use `Structs/00 structs.lua` for party, character and data tables, `Structs/01 common structs.lua` for items, travel, monsters and spells, and `Core/{evt,ConstAndBits,offsets,RSMem}.lua` for commands, enums, addresses and bit handling. Use only MM6 branches and the first MM6 argument of mmv. Patches sometimes change behavior. OpenEnroth and merged-game engines are comparison aids.
- **Current** means a code observation on main around `3de59d9` with concurrent local edits. **Verify**, tests and checkboxes describe work, proposals or unresolved rules. These are not assertions of observed gameplay.

## Executable investigation map

VA or dump lines | Subject | What to compare
--- | --- | ---
0x44CBC0, 0x44D3F0 | LOD lookup and save member write per offsets.lua | Name lookup, original file ordering, replacements
0x420DB0, 0x420DF0, lines 18964–19002 | Pause, resume, time decomposition | Nested pauses, 28-day months, 12 months
0x421520 | Kill XP | Condition exclusion, split, Learning, hirelings
0x4219B0, 0x421CB0, 0x421D50 | Targeting and hit checks | Target preference, accuracy and range thresholds
0x421DC0, 0x421E90 | Damage and effect resistance | Halving, immunity, level
0x47E270, 0x47E410, 0x47E810, 0x47EAD0 | Melee and ranged stats | Weapon, attack and actual damage
0x47F010, lines 182557–182730 | Training | XP, price, level ceiling, points and time
0x47FB60, 0x47FEE0, 0x480010 | Healing, party damage, adverse effects | Death thresholds, protection and resistance
0x481A80, 0x482BB0, 0x482C80 | Recovery | Attack delay, action eligibility and time units
0x481EA0, 0x482090, 0x482700 | Maximum HP, SP and armor | Derived values and clamps
0x482D30, 0x482E80, 0x483800, 0x483930 | Main condition and bonus sources | Stacking, equipped items, magic, skills
0x485340, 0x4853E0 | Merchant and disarm totals | Effective skills versus displayed rank
0x487750, 0x45A910 | Add and remove inventory entries | Grid references, equipped items and cursor
0x469210, lines 87250–87281 | Street identity creation | Sprite sex, weighted profession, speaking flags
0x4A35F0 | Summon monster reference | Spawn group, placement and owner
Lines 13731–13747, 13907–13920, 54879–54896 | Quest and note bits | MSB-first addressing and index origins
Lines 64883–64897 | Skill increase | Low six bits, cost, cap
Lines 189945–189964, 190354 | Travel menu | Route selector, repeat filtering and departure

## Reproducing the catalogs

1. Record the executable hash and inventory of the installation. Use the existing LOD reader in `openmm-data/src/assets/provider/archive/lod.rs`. Read decompressed members. Keep original directory order for travel. Decode English TSVs using Windows-1252, including short rows, tabs and empty columns.
2. In this snapshot Games.lod has 134 entries, comprising 15 ODM/DDM and 52 BLV/DLV pairs. Join MapStats by case-insensitive filename, with no attempt to infer file IDs alphabetically. Icons.lod has 2,703 entries, including 83 EVT and 76 STR members. New.lod has 79 directory entries and 78 distinct names, including two entries named header.bin. See [persistence](persistence.md).
3. For each of the 67 matched stems plus GLOBAL, scan EVT **before** the Rust action conversion. Advance by 1 + length, require at least 5 bytes and stay inside the member. Count every record. Group by file and little-endian event ID. The observed total is **14,477 records, 2,860 event groups, 68 files**, including 2,832 records across 278 global groups. Distinct opcodes are 1 through 43 decimal.
4. Exclude the other 15 EVT members from campaign counts. In particular OUT and DBM1–5 contain values above 43 and D4BM did not yield an ordinary instruction stream. Keep them for separate investigation. A filename match still does not prove that the engine reaches the script.
5. For Cmp, Add, Subtract and Set, group by first payload byte. For selector 0x10, group by the following little-endian 32-bit operand and retain the operation and file/event pair. Join with the **current** text column of quests.txt. For global dialogue owners match NPCData columns 10–12, then scan SetNPCTopic and MoveNPC separately. Branches in one group may be mutually exclusive.
6. Read the indicated executable tables and compare counts, boundaries, signed fields and chosen rows with the archive tables. The maps, spell, progression, route, monster, quest, global and opcode tables are documentation snapshots. Never parse the Markdown into the game.
7. For behavioral confirmation, record original build, save, map, party, active player, time, trigger, input, visible result and before/after state. Replay in OpenMM. For random outcomes use distributions or controlled draws, not a single lucky hit. Keep private assets and saves out of commits.

## Open compatibility questions

- Do other patches change baked-in spell costs during startup? [Expert Static Charge](checks.md#spell-costs-and-beacon-expiry) followed the executable table on the tested build.
- Which template fields does new-game setup clear or override? Inspect Q81, initial inventory, bank, map state and time.
- Which map and script records are unreachable, and what do the three unknown opcodes do?
- Which formulas depend on original integer overflow, rounding or bugs? Track a compatibility option only after measuring the difference.
