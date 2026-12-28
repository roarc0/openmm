# Save safety and cross-engine investigations

[Queue](investigations.md) · [Native layout](persistence.md) · [Comparison procedure](validation.md)

## What the probe can see

`just mm6-save-diff ORIGINAL.mm6 OPENMM.mm6` reads two files without installing or starting either engine. [The independent reader](../../scripts/route_state.py) selects the first matching native header and party entries. It compares map, pose, clock, money, food, reputation, deaths, quest bits, notes and per-member progression, HP, SP, recovery, active condition indices and possessions. A negative grid cell links to an item anchor. Inspect removed and added locations together.

For each member the probe also reports [beacon slots](checks.md#beacon-pitch) with nonzero expiry, including expired records still present. For example, `members[1].beacons.slot5.pitch` is the second member’s fifth slot. Compare signed pitch, yaw, position, raw expiry ticks and Games.lod index. UI availability still needs a separate check.

An empty list covers only those fields. It omits faces, names, base attributes, condition timestamps, NPC overrides, active buff details, beacon thumbnails, cursor ownership, actor and chest deltas, doors, screenshots and private session data. Inspect the matching record or in-game screen separately. A zero native running clock may be reconstructed from calendar fields. Preserve raw clock evidence when studying time.

## Automatic saves

At `12d1da2` OpenMM can discover, label and load an existing autosave. The runtime checkpoint writer is invoked from the save menu. Starting a campaign or leaving a map does not publish an automatic checkpoint.

On Windows MM6.exe `b804fda03f56`, the save routine at 0x44F320 conditionally copies the updated working archive to the autosave slot at 0x44FDF1–0x44FE01. MM6R describes the following triggers in its gameplay notes and `InGame::autosave`. Treat them as comparison cases pending live checks on a disposable installation.

1. Start a new party. Check for an immediate autosave with a black preview. Loading an existing manual slot should leave that autosave unchanged.
2. Leave a map by a door, map edge, event, coach or spell. Reload the autosave and check the departure map, position, clock and party. For a coach trip, check that the travel days have yet to pass.
3. Compare a cancelled trip and a move within one map. Record whether the autosave changes. Check death, the Arena and the interval between reactor destruction and leaving the Hive for suppressed writes.
4. Keep original saves read-only. When testing OpenMM, check replacement of the local autosave without overwriting a named slot or any imported file.

## J7 · Interrupt publication

[The interruption regression](checks.md#interrupted-replacement) covers an existing slot immediately before rename. For the other boundaries, start with disposable source S, a valid local destination A and replacement B with a distinct party and gold amount. Record digests and load A. Use a temporary directory and a controlled failure in the writer. Keep the installation read-only. Never fill a host disk to test storage errors.

| Inject failure at | Inspect after restarting a new process |
| --- | --- |
| Before the pending file completes | S and A still load. A partial write cannot appear as a selectable checkpoint. |
| After validation but before publication | Existing A remains usable. Retry a new slot with a competing writer and check exclusive creation. |
| After replacement, before preview | B loads with its own map and party. A missing preview must not roll back gameplay. |
| Two quick writes with delayed first preview | Delay A’s image until B occupies the slot. Check the preview and party together, including files with equal size and coarse timestamps. |
| Declined overwrite, invalid source, linked destination or simulated no space | Check the original digest, error shown, retry outcome, visible slot list and pending files. |

[The writer](../../openmm/src/mm6/game/save/write.rs) validates the pending archive, syncs its file and uses a hard link for exclusive creation or rename for replacement. When the source has a screenshot, the checkpoint replaces it with a blank 150 × 112 PCX until capture succeeds. Each capture stages its own file. [Preview tests](checks.md#checkpoint-previews) cover a missing capture and a delayed one. The preview revision includes an inode on Unix. Test replacement independently on Windows and on filesystems without hard links. Process interruption alone cannot establish power-loss durability. Extend `checkpoint_reloads_live_values_without_overwriting_source` and `invalid_patch_leaves_no_visible_or_partial_slot`.

## J8 and SAVE-03 · Exchange real items

1. Start with a partly discharged wand, enchanted equipped ring, a multi-cell item, a hireling and a changed chest. Photograph the paper doll and pack. Record each nonzero modifier, charge count, holder and anchor cell. The [staged readback](checks.md#recovery-and-equipment-readback) covers the wand, ring and pack. Repeat with a hireling and changed chest.
2. Make a no-action save in the other engine, exit, reopen and compare it with the source. Account for elapsed time before attributing differences. Inspect the hireling and chest separately.
3. Spend one charge, move the ring to another portrait and rotate through the pack. Save, restart in the first engine and use the wand again. Verify the effect as well as the displayed count. Repeat in reverse with a fresh source.
4. If UI and native bytes disagree, isolate the first failing step among decoding, runtime ownership, publication and reimport. Compare a native-only copy against a checkpoint with session data. Follow [stale encounter checks](checks.md#native-encounter-reimport) before changing precedence.

## LOOT-03 · Dynamic objects

[Native pickup evidence at aa03db3](checks.md#darkmoor-native-drops) covers the object table, placement, two pickups and repeat loads with staged party positions. For a separate continuous travel check, use the actual exit and entrance between collections.

[CD2 events 35 and 36](checks.md#discovery-and-dropped-items) already exercise airborne and settled items locally. Reproduce an uncollected object, collect one and leave another. Export, re-save in MM6 and return to the same map. Inspect the object count following the actor rows, object identity, position, velocity and removal. Verify the adjacent chest and actor data survived. Pick up the remaining object, leave and return again. The collected copy must stay gone. An OpenMM-only restore cannot close this native export gap.

## First bad field

- Wrong slot before reading any data → log selected path, local/imported origin and the displayed name. Test same-stem slots with different contents.
- Right slot, wrong equipment → compare logical links and all modifier fields before comparing allocation order.
- Correct immediately after import, wrong on revisit → compare native map delta, session precedence and refill deadline.
- Correct after reload until the next combat action → resume a mid-windup checkpoint using the [fight timeline](combat-runs.md#fight-timeline).
