# Quest state, campaign and endings

[MM6 guide](README.md) · [Quest-bit index](quest-index.md) · [Global topic index](global-events.md) · [Maps](maps.md)

**Spoilers throughout.** G numbers refer to decimal GLOBAL.EVT groups. Q numbers are party quest bits. An award belongs to a character. Item IDs, house IDs, event IDs and NPC IDs have separate namespaces.

## What counts as a quest

A quest is distributed across several records. A resident in NPCData has a location and three topic IDs. A topic can start a global program that checks an item, installs another topic, moves a resident, sets a bit and awards a character. A dungeon can then change a local switch or drop a required item. A later branch removes the quest bit while another flag, award, NPC location or inventory item records completion. Some essential state is set directly in the executable.

Use quests.txt's current text column only for visible journal entries. The old text and notes columns provide investigative clues. Neither is a replacement for current localized content. Keep hidden bits even if the UI has nothing to display. Autonotes, awards, per-player flags, bounties, discovered map tiles and the active quest log each need their own persistence and filtering.

## First playable regression sequence

### 1. The letter

1. Start a verified new game with Q81 and item 505. Confirm that the template was initialized. Inspect all four packs before diagnosing an event failure.
2. NPC 1, Andover Potbello, starts in house 92 in NPCData with topics 1 and 296. G1 chooses the party and checks item 505. Without it, select message 3 and exit. On success select message 1, target the active character, add 1,000 gold, replace NPC 1 slot 0 with G2, clear Q81 and set Q82. **The letter stays in inventory.**
3. Save, quit, reopen and choose the same slot. G2 only selects message 2. Verify there is no second payment and the other topic still works.
4. NPC 4, Wilbur Humphrey, starts in house 154. G9 checks item 505. Without it, select message 199. The successful branch selects message 12, adds 5,000 gold, selects the party, sets award 58, removes the letter, clears Q181, Q82 and Q81, adds 3,000 XP under the party selector, and changes slot 0 to G10.
5. Test taking the letter directly to Humphrey. G9 checks the item rather than requiring Q82. Verify the resulting dialog and remaining topics. Test the item in each pack. Do not silently duplicate the shared gold or assume kill-XP splitting for an EVT reward.

### 2. Candelabra and local dungeons

- [x] G296 adds Q126 and sets NPC 1 slot 1 to G297. G297 checks item 449. Absence selects message 306. Success selects 307, consumes the item, adds award 39 and 2,000 XP, switches to the active target, adds 1,000 gold, subtracts 200 reputation, clears Q126 and removes the topic. Test both outcomes and verify persistence of an explicitly zero topic.
- [ ] NPC 291 starts G3. It sets Q83, gives Goblinwatch key 489 and installs G4. Explore D01. G4 checks code 543, handles award 53, XP, gold and reputation, clears Q83 and installs G5. Its other mutations include moving NPCs 296 and 43. Verify the two branches independently.
- [x] G5–G7 verify the Chime of Harmony hand-in after Goblinwatch. The [regression](checks.md#c15) takes the coach to Castle Ironfist, retrieves item 475 from T1 chest 5 into the fourth backpack, checks Q84 and award 54, and revisits Janice after reloading.
- [x] [Walk D02 and earn the Spider Queen reward](checks.md#abandoned-temple-route) through G308 and G309 with the Goblinwatch party.
- [ ] In D02 check civilian rescue, random encounters, chests and cure paths. Re-enter immediately to check killed actors and emptied loot through normal controls.

## Council and advancement

The council checks **six awards**. Use these evidence-backed milestones as separate, independently reorderable integration tests. Cross-check final predicates against G380 and the Seer's G46.

Award | Objective | Primary journal bit | System exercised
--- | --- | --- | ---
2 | Recover Kilburn's shield | 86 | Object retrieval, ownership and delivery
3 | Recover the Hourglass of Time | 110 | Gharik's Forge, puzzles and persistence
4 | Destroy the Devil's Outpost | 113 | Monster objective, completion trigger
5 | Capture the Prince of Thieves | 98 | Transfer a quest NPC and deliver to a lord
6 | Fix prices at nine stables | 116 | Distributed progress, revisits, travel and counters
7 | End winter | 120 | World state and report-back

See the [installed hand-in tests](checks.md#c18) for promotion, Council and Seer coverage. The remaining route checks include acquisition, travel and objective timing.

- [ ] Complete all 12 [class promotion scripts](progression-tables.md) in eligible, ineligible and mixed parties. Include escort objectives, castle and temple state, tower resets, stonecutter and carpenter, altar dates, deadline boundaries and honorary awards. Verify permanent changes separately from temporary level boosts.
- [x] Exercise the Silvertongue branch. G101 sets Q200, grants Cloak of Baa 485 and changes NPC 4's topic. G102 checks evidence 502 and cloak possession, with recovery and Q201 paths. G380 on NPC 304 contains tests for awards 2–7, Q200 and item 502. Distinguish exposure Q168 from admission Q167. Include missing evidence, early council visits and return after proof.
- [ ] Test G46 after every milestone. Its branches inspect the opening letter, council awards, Oracle progress, weapons 64/65, item 544 and final award 36. Validate hint priority and the Seer's separate missing-item recovery behavior.

## Oracle through Control Center

[Checkpoint coverage](checks.md#c18) includes two crystal orders, a map revisit, the Control Cube and the follow-up topics.

- [ ] Resolve NPC 8 in house 170, G73 and G74. G73 introduces Q162–Q165. Collect Alpha from T6, Beta from CD1, Delta from CD2 and Epsilon from CD3. Test inserting crystals in different orders, leaving mid-puzzle and loading after the last insertion.
- [ ] Trace how the Oracle switches to G76. Its first branch adds award 33 and Q166, removes Q162–Q165 and selects message 90. When Q166 is already set, check Control Cube 456 from the Tomb of VARN. A successful turn-in adds 500,000 XP and award 34, removes Q166, item 456 and Q195, installs G77 and G78 and selects message 91. Verify the reward is issued only once.
- [ ] Implement VARN locks, keys, passwords, damage zones, timers and radiation-related protections. Exercise entry to SCI-FI, ancient weapon training and the use of Blaster 64 and Blaster Rifle 65. Compare attack recovery and energy resistance to ordinary bows.
- [ ] G77 tests Q305 and Q96 and can involve Q235, Q169 and NPC 13's topic 26. Follow Nicolai, the Third Eye, the Ironfist well and Archibald. G30 on NPC 12 can grant item 544, Ritual of the Void. Keep the ritual item distinct from the learned-spell array.

## The Hive crosses the script/engine boundary

The [HIVE event index](special-events.md#hive) shows the scripts. The [boss death and ending tests](checks.md#c19) cover the engine path at 0x4031B3 and the exit script. A search of only the map scripts would miss the source of two required flags.

Trigger | Observed operation | Verification
--- | --- | ---
Death of monster ID 172 (0xAC) | Set Q202 (0xCA), the Demon Queen flag | Check the one-based monster ID, including saved actors.
Death of ID 173 (0xAD) | Check [character inventories and the cursor](checks.md#longfang-and-the-reactor) for item 544 (0x220). Missing item invokes 601. Otherwise set Q180 (0xB4) and execute further encounter logic. | Test ritual in each pack, absent ritual and already defeated Queen.
HIVE 100 | On load with Q180, operate doors 28, 30, 51, 52 and 53 | Reload during the finale without respawning a second reactor or granting duplicate progress.
HIVE 60 | Without Q202, status 25 and exit. With Q202 and no ritual, invoke 601. With item 544, set Q237, clear Q198, consume 544, set award 36 and invoke 600. | Compare ending presentation and post-game return with an original playthrough.
OUTA1 90 | Q237 prevents the normal entrance transition | Check the post-victory world and map availability.

Dump lines 123442–123460 and 123788–123808 independently check a Hive map context, Q180 and absence of Q237 before invoking 601. Trace the precise callers, allowed escape paths and restrictions on teleportation and saving. Test all Queen/reactor orders. HIVE 60 itself has no direct Q180 predicate. Establish what gates access through the geometry and doors before adding any artificial condition.

## Completion audit

- [ ] For every [journal entry](quest-index.md), identify accepting and reporting NPC, actual prerequisites, intermediate map action, negative branch, rewards, cleanup, replay guard and load test. For each unreferenced visible bit find the engine writer or document why it is unused.
- [ ] Verify optional rescues, artifacts, statues, obelisks, fountains, shrines, circus, arena, bounty boards, guild access, unique bosses, secret levels and developer areas. Test permanent bonuses by character and by party.
- [ ] Finish ending movies, score calculation, completion certificate or result screen, credits, return to menu and any continued-play state. Compare an early and a late campaign and different death counts before committing a scoring formula.

### Goblinwatch route

[Installed campaign test and executable checks](checks.md#c15). Start in New Sorpigal. NPCData places Janice (291) in Town Hall (house 89, OUTE3 28). Its 2DEvents row admits the party from 10:00 until 14:00. Her first topic runs G3, gives the key (489), sets Q83 and replaces slot zero with G4. Before collecting the code, G4 shows message 5 and leaves the quest active.

OUTE3 101 checks Q300 before looking for the key. A locked party sees local string 18. A successful first entry consumes the key, sets Q300 and enters D01. D01 51 returns to OUTE3. Subsequent visits bypass the key check.

D01 41 opens chest 1. Its contents include item 543. Click the code in the backpack to read it. Left-click to advance or close the last page. Right-click closes it early. Reading keeps the item. The code is the turn-in condition. Solving the vault is optional. The letter controls use local hints. P resets 13 latches, textures and 14 door panels. N, I, L, B, O, G displace the six door groups in order. A triggers a spell and M teleports within the map. A repeated button does nothing until reset.

Opening chest 7 triggers event 47. A failed opening stops before the ambush. Once the chest opens, a map register prevents the group from spawning again. The separate trap in event 64 uses a latch reset by timer 65. On re-entry, event 66 restores button textures from the map registers. Its two consecutive checks of register 0x6B are in D01.EVT itself.

Back at Janice, G4 finds the code anywhere in the party and keeps it. Message 6 accompanies award 53 and 2,000 XP per character. Gold increases by 2,000 and the reputation register by 50 once. Q83 clears, NPC 296 moves to 0, NPC 43 moves to 486 and the next offer becomes G5. Accepting G5 displays message 7, sets Q84 and advances to G6.

## Native services and story triggers

For Windows VI b804fda03f56, topics 41 and 45 handle monthly pilgrimage
renewal and recovery of missing items (0x4a2f20 and 0x4965a4). Topic 399
keeps separate monthly targets for three halls (0x4a30b0). Topic 400
offers four arena tiers (0x4a3350 and 0x4a37c0). The game reads the recovery
list and ring positions from the installation. OpenMM keeps the current
fight in its session and stores win counters in the native party record.

Entering an open throne room with reputation at or below −1000 serves a
336-day sentence, resets reputation and grants award 83 (0x43c598).
After sleep, returning to world mode queues installed global event 20
when Nicolai is still hired and quest 90 is active (0x410808). A brief wait
does not qualify. Full live routes and original-save interchange remain open.
