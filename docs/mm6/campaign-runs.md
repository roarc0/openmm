# Campaign continuity investigations

[Queue](investigations.md) · [Quest coverage](quest-coverage.md) · [MM6.exe procedure](validation.md)

Use one continuing party for the main route and separate disposable branches for failure cases. Keep normal saves and deaths in the record. When bypassing a blocker to investigate downstream behavior, label every later stop reached through that bypass as staged.

## Campaign pickup tracker

**END-01 remains staged.** The installed [victory run](checks.md#campaign-pickups) follows one Quick Start party. The table distinguishes how it gets each item from how it reaches the room. Keep the first failed action and the last working checkpoint when replacing a shortcut. A passing pickup alone cannot close H7, H8 or I8.

| Stop | What the run exercises | What still needs ordinary controls |
| --- | --- | --- |
| Opening and D02 | Walk to the Spider Queen, fight, press Space for the proof and return to Buford | C8 and QUEST-07. Repeat with random encounters active and restart outside |
| Council | Take Kilburn’s shield through a scripted chest event. Aim at the Forge chest with E. Search the Devil’s Outpost corpse with Space after reload. Check all six awards | H8. Start with the outdoor shield chest, then walk to the Forge and fight the Outpost carrier with retaliation |
| T7 evidence | Search both carriers after reload, open the seal with E and deliver the evidence | H8. Fight through the guards and repeat with the keys in separate packs |
| Four crystals | Use Space on each installed crystal sprite. Check inventory across reload, repeat the script and consume each crystal at the Oracle | H7. Walk from each entrance with enemies active. Aim at the sockets instead of selecting their events |
| Pyramid and Control Center | Open the two key chests, cube chest and selected weapon caches with E. Equip and reload | H8 and LOOT-07. Navigate the locks, learn Blaster through the room and compare adjacent chest selection |
| Ritual and Hive | Invoke the Ironfist pickup event and exchanges directly. Fight the Reactor and Queen from the staged approach | I7 and I8. Find the ritual ingredients in play, traverse the Hive, fight reinforcements and compare both exits |

Longfang is a separate promotion check under QUEST-06. It uses the same corpse search and reload checks without making the promotion a campaign prerequisite.

## Custom start

[A7 passed and A8 has a live observation](checks.md#custom-party-restart). Use the following procedure to automate A8 or investigate a regression. Make all four characters distinguishable by choosing different portraits, names, attributes and optional skills. Capture each creation panel, then the character sheets at first control. Verify which member owns the letter and inspect Q81, resources and clock. Change the active portrait, enter town, save from the menu, quit the process and reopen that named save.

Compare creation → first control → reloaded party in each engine before comparing across engines. A wrong initial portrait suggests creation or binding. A correct portrait that changes after restart points to persistence or load. Use the character sheets for faces and attributes omitted by [the save probe](save-runs.md). Keep random starter equipment separate from missing gear. Retain the Quick Start regression as a control.

## Opening quests

**B7 and B8.** Use [C07](checks.md#c07) as a prediction sheet. From two fresh starts, visit Andover before Humphrey on one and go directly to Humphrey on the other. Keep travel costs separate from reward deltas. Record the visible topics before and after each interaction.

- Try G1 without item 505 on a disposable branch. With the letter, inspect the G2 redirect, Q81 to Q82 change and predicted 1,000 gold. Confirm the party still owns the letter.
- At G9 inspect the predicted 5,000 gold, award 58, each member’s XP and consumption of the letter. Repeat immediately, then after a process restart. Revisit Andover and exercise the candelabra topic in both orders. A topic that disappears after an unrelated hand-in needs the NPC slot and event ID in the report.

**C8, QUEST-03 and QUEST-07.** Resume the [live run](checks.md#live-goblinwatch-cover) at the vault. First get out alive with item 543. Keep random encounters active throughout. For a fresh uninterrupted comparison use the [custom run](checks.md#custom-party-through-both-dungeons). Try D01 before accepting the key. Then accept, enter, move a door and cross it after turning back. Take damage, loot a body, leave a wounded enemy and save. Restart, check collision and actor state, complete the keypad and vault, return and repeat the hand-in. Use [the opening regression](checks.md#c15) to localize any failure.

The [live branch](checks.md#live-goblinwatch-cover) checked Buford’s refusal, disease persistence and the first bat packs. Resume from the paid town save for training, equipment and a return to the switchbacks. For the complete route, [visit Buford](../../openmm/src/mm6/game/save/goblinwatch/buford.rs) in house 470. Accept G308 from NPC 207 and check Q130. Try G309 without item 481, restart and enter D02. Keep random packs active. Rest, take the actual bend, fight the Queen and obtain item 481. Record Q130, corpse and pack state before leaving. Save outside and return to Buford. Compare the local G309 predictions of 1,000 gold, 3,000 XP per portrait, award 42 and removal of Q130 and item 481. Repeat after restart and revisit the dungeon. Compare the [temple route](checks.md#abandoned-temple-route) with [its re-save](checks.md#temple-readback). A successful re-save does not show that the quest was independently earned.

## Promotions and Council

**E7 and E8.** Use the [promotion regressions](../../openmm/src/mm6/game/save/campaign_tests/promotions.rs) to identify supplied proofs. Start with the Archer key and six towers or the Druid altar time gate. Walk to the actual prerequisite, try the trainer one step early, return eligible, retrain and reopen. Record real and honorary recipients separately. Repeat both promotion steps for all six base classes over enough parties. Carry one party through a teacher, book purchase and successful cast to test the downstream skill check.

**H7 and H8.** Work backwards from the first blocked transition in [the staged endgame](../../openmm/src/mm6/game/save/campaign_tests/endgame.rs).

| Stop | Replace this setup | Check before continuing |
| --- | --- | --- |
| Council | Direct map visits, topics and supplied proofs | Withhold the last award, expose the traitor, then earn the missing award. Repeat in another order. Check advice and admission after reload. |
| T7 evidence | Close-range fights and staged views of both bodies and the seal | Trigger the seal twice without keys, defeat carriers in place, split the keys across portraits and try again with both together. Confirm the evidence and consumed keys. |
| Oracle | Staged views of T6/32, CD1/59, CD2/57 and CD3/62 | Reach each trigger under pressure. Track items 550–553 and flags 191–194 through a return visit. Install in a different order and revisit each socket. |
| Pyramid and Control Center | Direct visits and selected cache slots | Obtain the cube, check the Oracle exit before and after access, learn Blaster and equip from the cache. Try a full pack and recover without losing a weapon. |

## Hive and results

**I7, I8 and END-01.** Start outside the Hive with the continuing party. Navigate to the Reactor, handle the reinforcements and reach the Queen. Keep a save before each irreversible action. Compare the two ritual branches in [the Hive tests](../../openmm/src/mm6/game/save/campaign_tests/hive.rs). Check the relocation, reset doors, Queen state, ritual count and outcome after exiting. Record whether each result permits continued play or reload.

Compare the displayed elapsed time and score with the same XP just before and after a complete additional day. [OpenMM’s calculation](../../openmm/src/mm6/game/ui/ending.rs) uses elapsed whole days with a minimum divisor of one. Use the second day boundary to distinguish rounding rules. Verify credits and input return with normal playback and skip. A save at the Reactor proves only the ending segment. I8 starts at creation.

## Optional objectives

**N8.** The [journal inventory](quest-coverage.md) has fifteen useful first investigations at the review revision. Each needs an absent prerequisite, actual acquisition, completion, repetition and reload.

| Family | Bits | First discriminating experiment |
| --- | --- | --- |
| Nicolai | 90, 95 | Recruit through G18, reach G20, save before OUTD3 event 43 and verify the child’s next location and party membership. |
| Rescues | 136, 138, 139, 140 | Try occupied hire slots, free one and escort the correct NPC. Check departure and destination after re-entering the house. |
| Site flags | 131, 134, 141, 145, 204 | Visit before triggering the altar, crystal, ward or book. Change one prerequisite at a time. Test the final ward with only one of its two bits. |
| Proof items | 137, 143, 144 | Retrieve item 400, 458 or 480 from its actual location. Change carrier before hand-in. Check consumption, topic and award separately. |
| Statuettes | 219 | Save with one placement left. Revisit an occupied site, finish in a different order and check G354, 219 and 221. |

A linked hand-in test can still skip the hardest step. Repeat this method for supplied items in the other journal rows.
