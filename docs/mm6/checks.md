# MM6 verification records

[Status](../status.md) · [Evidence sources](evidence.md) · [Decisions](../decisions.md)

Reference for C01–C05 is the installed PE32 `MM6.exe`, 851,968 bytes, SHA-256 `b804fda03f56c38cfeecd1a620ac97c2eeebe916e3048189520b34d43688e3e6` and its companion archives. Addresses are preferred virtual addresses at base `0x400000`. The executable was inspected statically. No original gameplay session or original-engine save readback was performed.

## Reproduce

From the repository root with an owned installation, substitute the address range for each check. Record a different hash as a separate edition. The examples below use GNU objdump and an exclusive stop address.

```sh
sha256sum data/mm6/MM6.exe
objdump -d -Mintel --no-show-raw-insn --start-address=0x485f59 --stop-address=0x485fa2 data/mm6/MM6.exe
export OPENMM_PATH_MM6="$PWD/data/mm6"
just mm6-preflight --campaign
cargo test --locked --workspace --lib --no-fail-fast -- --include-ignored
```

On 28 December 2026, the [custom route](#custom-party-restart) based on `b3fe68a` passed 634 game, 17 archive and 446 data library tests on Linux with the VI installation above. `just mm6-progress --log PATH` found all 182 linked regressions passing. The [scorecard](acceptance.md) counts 96 of 128 player checks, including zero of 16 integrated runs.

## MM6 sprite loading

The installed archive checks use the companion data for the MM6 build above. Run
`numbered_werewolf_roots_load_all_standing_frames` to check all three tiers through
the actor sprite loader. Each has six standing frames under a numbered root.
`outdoor_null_billboards_are_skipped_without_renumbering` checks the four outdoor
maps with inert descriptor-zero placements and verifies that the next decoration
in OUTA3 retains its original script index. These checks cover loading only.
Original-engine rendering and collision at those positions remain unverified.

## Spell effect inventory

Each [spell row](spell-coverage.md) names a test with an observable result. The data tests check damage bounds, status slots and buff strength or expiry. The [casting tests](../../openmm/src/mm6/game/events/casting/effect_tests.rs) learn books and submit commands, including portrait choice for cures. They stage the target modal. L7 and L8 remain open for broader mastery, failure and UI coverage.

The [Town Portal regression](../../openmm/src/mm6/game/events/travel/tests.rs) stages each Master choice on an indoor map and compares the resulting load request and active save with the [six arrival records](travel.md#town-portal). G6 still needs visit history, lower ranks and actual picker input.

## C01

**Verified · START · initial resources.** At `0x485F59..0x485FA2` the party receives 0x21C00 ticks at +0x98 with a zero high word, 200 gold at +0xE0, zero bank gold at +0xE4 and 7 food at +0xBC. At 256 ticks per game minute this is 09:00.

`reset_campaign_discards_developer_progress` in `openmm-data/src/games/mm6/save/party/start.rs` checks the reset from installed `new.lod`. The template contains advanced progress. See [template inventory](persistence.md#template-inventory). See [C20](#c20) for stock on first browse. Custom party generation needs separate checks.

## C02

**Verified · START · quest initialization.** At `0x4862B6..0x4862DB` the game passes party +0xFD, IDs 0x51 and 0xB5 and value 1 to `0x43FDF0`. At `0x43FDF0..0x43FE3B` the byte index is `id >> 3` and mask is `0x80 >> (id & 7)`. Q81 sets mask 0x40 at +0x107 and Q181 sets 0x04 at +0x113.

Run `reset_campaign_discards_developer_progress` and `journal_ids_are_msb_first_and_only_notes_start_at_one`. The latter covers byte boundaries. Autonote numbering has separate dump evidence in [persistence](persistence.md#journal-bit-order) and falls outside this direct check.

## C03

**Verified · START · placement.** `0x4588B8..0x458905` stores −9728, −11319, 160 and direction 512 at consecutive words spaced four bytes apart from `0x908C98` through `0x908CA4`. `quick_start_is_not_the_previous_campaign` in `openmm/src/mm6/game/save/new_game.rs` checks OUTE3, Bevy position `(-9728, 160, 11319)` and yaw zero. This covers the starting pose only.

## C04

**Verified · SKILL · raising a learned skill.** At `0x42D0C7..0x42D114` the rank is the low six bits of the byte at character +0x60 + skill index. Compare points at +0x1410 with rank + 1 and enforce the rank 60 cap. Increment the skill byte and subtract the resulting rank. The high mastery bits survive.

`spending_skill_points_preserves_mastery_and_stops_at_sixty` in `openmm-data/src/games/mm6/tables/progression.rs` checks 0x43 with three points fails, eight points yields 0x44 with four left, and 0x80 + 59 with 60 points reaches the cap. A further attempt with 99 points fails. Scope assumes a learned skill and nonnegative points.

## C05

**Tested · EVT · original archive comparison.** On the integration of `76cef38` with `2111f1e`, run the following against the installation above.

```sh
cargo test -p openmm-data --lib assets::evt:: -- --include-ignored
objdump -d -Mintel --no-show-raw-insn --start-address=0x43c92f --stop-address=0x43c94f data/mm6/MM6.exe
objdump -s --start-address=0x43e3c8 --stop-address=0x43e474 data/mm6/MM6.exe
```

`original_scripts_keep_every_record_in_source_order` walks GLOBAL and all 67 matching map scripts independently of the parser. For every event ID, compare the original sequence including duplicate labels. Reconstruct the opcode and entire operand payload from the typed fields using an independent test encoder. The 68 files contain 2,860 groups and 14,477 records across all 43 opcodes. Any unhandled variant fails the check. The [archive selection](evidence.md) excludes 15 other EVT members.

At `2be71d6` the parser dropped 565 records. See the [corrected layouts](events.md) and `original_operands` for named examples. Byte agreement checks field widths and order. The effects of spells, timers, movement and scripts still require gameplay comparisons.

**Direct dispatcher check.** At 0x43C937 the executable reads byte 4, subtracts one and indexes a 43-entry pointer table at 0x43E3C8. Commands 0x14 (seven ZNWC 71 records), 0x1B (D09 21) and 0x1C (D09 39) all point to 0x43E1E2. This advances the step and scan index without reading operands. Retain the fields as i32 + byte, two bytes and one byte respectively. Other consumers and original authoring intent remain unknown.

**CheckSkill.** At 0x43C94F the threshold is assembled from record bytes 7–10. At 0x43CA65 the game compares the low six skill bits, selects unconditional success or the individual 0x40/0x80 mask using byte 6, then takes the jump from byte 11. See `t7_perception_uses_rank_not_mastery_bits`.

**EVT skill variables.** The installed text rows 299–301 label Thievery, Disarm Trap and Learning. The MM6.exe dispatch tables at 0x440634, 0x4411C0, 0x441FF0 and 0x442AE4 skip Thievery (0x54). Compare uses the packed byte at 0x44032B and a signed threshold at 0x440195. Set at 0x440FA1 and Add at 0x441D89 branch on operands above 63. Subtract at 0x44291F wraps the byte. Run `last_skill_rows`, `packed_skill_writes_preserve_native_masks_and_byte_arithmetic` and `evt_skill_changes_follow_target_and_saved_slot` with installed tests enabled. These exercise the target and in-memory save record. Live feedback and a disk reload still need comparison.

## C06

**Tested · SAVE · local restore.** `checkpoint_reloads_live_values_without_overwriting_source` in `openmm/src/mm6/game/save/write.rs` writes a distinct temporary checkpoint and compares source bytes. Check position [213, 86, 50], direction 1024, HP 7, condition mask 2, gold 654, bank 123, Q62, NPC 1 location 111 and second topic 123, active index 2, map variable 17 = 2 and dead OUTE3 actor 88.

The checkpoint test advances 137 minutes, verifies header and party ticks, reopens a 150 × 112 RGB preview and checks store 47’s separate deadline. `resizing_keeps_unindexed_trailer_outside_the_directory` exercises trailer preservation.

The menu writer stages, verifies and publishes a separate `openmm-*.mm6` checkpoint. A successful local restore leaves [native interchange](persistence.md) open. Back up originals, compare hashes and use only disposable copies for that test.

## Interrupted replacement

**J7 · synthetic VI archive.** `interrupted_replacement_reloads_the_last_complete_slot` starts a second process and exits it after validation and sync, immediately before rename. The pending archive holds 200 gold and 8 HP. The parent compares the previous slot byte for byte, reopens it with 100 gold and 5 HP, checks that the pending archive stays out of the save list and retries with 300 gold. The source must remain unchanged. This tests process interruption on the local filesystem. Power loss and simulated storage errors remain separate checks.

## Checkpoint previews

**J7 · synthetic VI archive.** At `938ba9e`, resuming a pictured slot and saving on a different map retained the earlier scene until capture finished. `interrupted_preview_never_shows_the_previous_checkpoint` reopens the replacement before capture, checks the new map and 200 gold instead of 100, and expects a blank native PCX. A later capture must succeed with an abandoned staging file present and leave the original archive unchanged. [C06](#c06) also rejects a delayed capture from an earlier save. These checks simulate the interruption in one process. See the [remaining failure cases](save-runs.md#j7--interrupt-publication).

## C07

**Tested · QUEST · letter delivery through the dialogue queue.** The installed `game::save::campaign_tests` use the real dispatcher and temporary checkpoint files. G1 and G9 reject a missing letter. G1 retains it, redirects to G2 and pays once even after advancing eight hours, reloading and selecting G2. G9 also accepts direct delivery from any pack. After both deliveries and a second reload, gold is 6,200, each character gained 3,000 XP and award 58, and the letter and Q81/Q82/Q181 are gone. These tests bypass house entry and mouse input. The table below tracks live playthroughs.

 The [campaign trace](campaign.md) supplies these script predictions. Fill the last two columns with actual observations. Use separate disposable runs for missing and present items. Record the active member, all four packs, starting flags and gold before each attempt.

Action | Expected from GLOBAL.EVT | Original run | OpenMM run
---|---|---|---
House 92, NPC 1, G1 without item 505 | Message 3, no reward or topic change | Pending | Pending
G1 with letter | Message 1, +1,000 gold, clear Q81, set Q82, retain letter, slot 0 becomes G2 | Pending | Pending
Quit, load and talk again | Message 2 via G2, no second reward | Pending | Pending
House 154, NPC 4, G9 without letter | Message 199, no reward | Pending | Pending
G9 with letter | Message 12, +5,000 gold, award 58, remove letter, clear Q181/Q82/Q81, party XP operand 3,000, slot 0 becomes G10 | Pending | Pending
Reload and revisit both NPCs | Compare both slots, letter count, individual XP and awards, gold and quest journal with uninterrupted control | Pending | Pending

Record how XP is distributed and whether an incapacitated character receives the award. The script operand alone cannot settle either question.

**Stable deadline.** MM6.exe at 0x44108E and 0x441EC0 stores the clock in party.bin at 0x5BEC through 0x5C1B. Subtract clears it at 0x4429C9. Compare at 0x44036C uses the difference between calendar days. Run `six_quest_clocks_count_midnights_and_survive_party_bin` and `stable_reward_changes_on_the_31st_midnight`. The latter runs G79, reloads, verifies G80 rejects an incomplete quest, supplies Q117 to isolate the deadline and runs G80 across both sides of midnight. The reward drops from 25,000 to 5,000 gold. Visiting the nine stables remains a separate check.

## Starter equipment and inventory size

At 0x4165C0 MM6 clamps each icon dimension to at least 14, subtracts 14, shifts right five and adds one. Placement and insertion at 0x486D28 and 0x486E6C use this rule. The same 13 pixels of overhang apply in chests. The boundaries 45/46 and 77/78 are covered by `native_item_footprint_changes_at_fourteen_pixels_of_overhang`.

At 0x4857D3 and 0x4528C2 both starters pass level 2 and kind 40 to 0x448790. A typed draw selects the first cumulative weight at least equal to the random remainder at 0x448A58. The generated ring occupies one cell and can have bonuses. Run `native_starters` and `reward_roundtrip_and_random_category`. A new Quick Start export matched the four backpack anchor and footprint sets in the historical original capture. The first member has a ring at 0, book at 1 spanning 1/2/15/16, and letter at 3 spanning 3/4. Individual rolls differ. This checks placement and bonus generation, not RNG sequence parity.

## Delivery ledger audit

At `87f204e`, ran the workspace library tests with installed data and an isolated copy of the 583,514-byte backup MM6 template. All 869 workspace library tests reported success, including 24 distinct named regressions in the [initial ledger](progress.md). Some tests can return early without fixtures. Keep the fixture identity with the result.

```sh
cargo test --locked --workspace --lib -- --include-ignored > target/mm6-tests.log && just mm6-progress --log target/mm6-tests.log
```

- **UI-02** · `prepare/build_indoor.rs::map_edges` filters invisible faces. `screens/indoor_map.rs` draws the remaining edges when loading the map. `screens/map_book.rs::texture` returns the unmasked source for indoor maps. No per-party discovery mask enters this path. Compare a first D01 entry with an explored save before implementing reveal rules.
- **LOOT-02** · `game/actors/projectile.rs` creates collectible EVT objects with no native slot. Placed objects in `projectile/ground.rs` have a slot. The [summoned object check](events.md#summoned-objects) covers creation, not the original lifetime. Save before collecting a CD2 sword, reload, then leave and return. Record both outcomes before changing persistence.
- **END-01** · A passing [victory regression](#council-through-hive-regression) still uses staged steps. Retain the staged label until continuous input covers those steps.
- **Scope** · The [runtime audit](events.md#runtime-audit) separates installed opcodes from unused generic handler stubs. Do not treat a warning in an unused arm as a confirmed missing quest.

## Finding a regression to extend

These are local tests. Use the test name as a Cargo filter, for example `cargo test --workspace --lib mm6_calendar_and_party_clock_agree -- --include-ignored`. Check that the named test actually ran. Add a numbered record when an independent reference is available.

Tracker | Existing test filters
---|---
TIME | `mm6_calendar_and_party_clock_agree`, `short_wait_is_free_sleep_charges_once_and_long_waits_cause_weakness`
NPC | `peasant_identity_follows_the_sprite_and_survives_roster_filtering`, `experience_hirelings_stack_by_profession_and_leave_on_defeat`
QUEST | `journal_resolves_live_asset_labels`
ECON | `training_costs_a_week_and_ends_at_nine`, `native_services_use_the_live_world_and_existing_transition_queue`
LOOT | `move_is_atomic_and_roundtrips_links`
SAVE | `saved_actor_preserves_full_hp_and_omits_removed_slots`
PARTY | `rotation_skips_sleepers_and_delayed_members`
FIGHT | `paused_physical_attack_respects_recovery_and_processes_lethal_hit`, `damage_reaches_the_intended_face_and_xp_is_shared`, `outdoor_missiles_stop_at_walls_with_or_without_grid`
PARTY | `defeated_party_waits_for_the_movie_and_returns_exactly_once` covers a party wipe only. The campaign ending needs its own fixture.
MAGIC | `casting_validates_mana_recovery_and_target_before_charging`, `native_damage_rolls`
GPU | `lighting_updates_ten_times_per_second_and_tracks_clock_jumps`

## Matched run template

Copy this section under the next C number. Keep both observations even when they disagree.

- **Scope** — tracker ID, exact behavior, edition hash, OpenMM commit, test name and result.
- **Setup** — map, event and step, party, items, flags, time, RNG state if known, disposable save digest and options.
- **Actions** — numbered inputs and elapsed times. Include cancellation or insufficient resources, success, repetition and restart.
- **Original** — observed message, values before and after, elapsed ticks, visible or audible feedback and persisted bytes. Give a VA range for static evidence.
- **OpenMM** — same measurements, differences and reproduction command. Keep private captures and assets outside Git.
- **Verdict** — verified scope, intentional difference with decision link, or outstanding mismatch with next test. Update [status](../status.md).

## C08

**Timers · data and scheduler integration.** Both timer opcodes use the same ten-byte layout. C05 covers 42 OnTimer and 23 OnRefillTimer records. Run `timer_operands_preserve_flags_interval_and_reserved_word` to check nonzero reserved bytes independently of the installed examples.

Run `trap_clock_resumes_after_marker_once_across_rest_and_map_changes` with ignored tests enabled. CD1 event 70 queues its spell once after ten game minutes, including when a rest spans multiple deadlines. D04 event 56 queues at noon. `simultaneous_deadlines_keep_each_script_and_rewind_rearms_them` checks stable order and rewinds. `t4_extended_hours_start_after_the_next_midnight` reads T4 events 16–18 and checks the three initial offsets and daily periods. These are local scheduling checks. Original execution of T4 events 16–18, refill timing and phase across saves remain open. See [timer behavior](events.md).

## C09

**Map effects · static inspection and local tests.** MM6.exe at 0x43D666 reads the signed light index and the byte at +9. The on path clears bit 3 at light +6 (0x43D6BF), off sets it (0x43D6E1). The stride is 12. The MM6 MapLight layout places brightness at +8 and radius at +10. Keep native indices across zero-radius entries.

At 0x43DB36 the game calls the indoor texture routine with a face and bitmap name. The indoor mask handler at 0x43D741 checks the map type and face index before setting or clearing bits. The outdoor helper at 0x43E730 checks model bounds and treats facet −1 as all faces at 0x43E765.

Run `mutable_faces_are_isolated_and_oracle_lights_resolve` with ignored tests enabled and `map_changes_roundtrip_without_crossing_map_boundaries`. They exercise CD2 face 4298, Oracle event 2, mask reversal and local serialization. Matched captures and native delta interchange remain open.

## C10

**SummonMonsters · static and archive checks.** At 0x43DCE3–0x43DCF7 MM6.exe passes count on the stack, pool in ECX and tier in EDX. At 0x43EA10–0x43EA75 it builds a type 3 spawn point with radius 32 and monster index pool + 3 × tier, resolves the current map and calls 0x455910 with the count.

`original_campaign_summons_resolve` exercises all 272 records using MapStats, monster tables, DSFT and the installed sprite archive. CD1 event 18 selects pool 3 tier 3. Its Air Elemental uses DSFT group aie3fla, sharing undirected frame aie1flA. Exact placement and RNG still require an original run.

## C11

**Event labels.** Run `cargo test -p openmm --lib event_label -- --include-ignored`. OUTE3 6 identifies The Common Defense without printing the unrelated STR 15 fountain message. OUTE3 2 keeps its welcome hint. CD2 28, OUTE3 104 and D02 12 expose no teleport sentinel, filename or chest index. Hive 60 keeps “Exit”, OUTC2 19 resolves Temple Stone and OUTC3 68 pairs hint 96 with house 352. Redirecting the orchard tree to global 415 drops the old hint and hiding it suppresses the label. These checks cover script dispatch and label selection, without rendering.

**Sword in the stone.** Run `cargo test -p openmm --lib sword_ -- --include-ignored`. In OUTE3 event 226, 24 Might triggers STR 19. At 25 Might the script sets Q302 and grants item 6. Reopening the checkpoint and interacting at lower Might gives neither the message nor another sword. The hover lookup falls back to the installed decoration names for the sword and empty rock. The separate reload test checks the backward jump to step 7.

**Decoration events and visibility.** Static inspection of MM6.exe at 0x455220–0x45527F shows a cap of 124 selectors for decorations without local events. The eligibility table at 0x455298 and roll dispatch at 0x4551D0 select 14 descriptor IDs. At 0x427D3B and 0x45BC20 the script number is the selector plus 400. ChangeEvent at 0x43CB48 stores the replacement byte or hides the source for zero. SetSprite at 0x43DBE3 uses flag 0x20 and treats the name "0" as a visibility-only operation.

Run the installed tests original_decoration_rolls_select_global_scripts and original_sprite_replacements_resolve. They cover all percentage inputs, global script existence and the 97 SetSprite operands. The installed test campaign_set_sprite_targets resolves each source placement and checks that replacement art retains its map slot, coordinates and local event. Equal-sized plain static replacements reuse the existing billboard with a preloaded material and matching hit mask. Changes to animation, lighting or collision use the shared spawner. Run `orchard_swaps` and `orchard_each_tree_rewards_once_across_reload` for OUTE3 111 and 112. Picking from placement 298 changes TREE06A to TREE06, sets map variable 9 and adds one food. The checkpoint unit test covers hiding, revealing and redirecting. The test `time_cues_follow_visible_replacements_once_per_transition` checks event emission for visible spawned decorations, including a replacement, with dawn at 06:00 and dusk at 18:00. Exact native transition timing and audible playback remain unverified. A live comparison of initial RNG, animated replacements, child lights and native save slots remains open.

## C12

**OnRefillTimer.** At 0x439A38 MM6.exe selects the previous visit timestamp by map type. At 0x439AE1–0x439BCE a zero interval for opcode 0x26 takes a special path. A zero previous timestamp or a whole elapsed day sets deadline zero. The test at 0x439BB6 also runs after the year, month and week checks. At 0x43E939–0x43E9C2 due deadlines advance by one period and dispatch the stored script.

Run all_refill_timers_check_previous_visit_and_resume_once against the installed maps. It isolates 23 records and compares first entry, one day away, one tick short and immediate reload. OpenMM coalesces missed periods. Check the original update loop for repeated catch-up and native visit timestamp import before declaring parity.

## C13

**Weather.** At 0x43D835–0x43D84A MM6.exe ignores nonzero effect selectors and stores the second byte as a boolean at 0x61A96C. Outdoor loading clears it at 0x469D8E. The draw gate at 0x4A7A10 checks that flag at offset 0xFA4 of 0x6199C8. The loop at 0x4A75D0 starts at 700. Test only_weather_selector_zero_changes_snow exercises both installed commands and the mesh size. Visual comparison remains open.

## C14

**SummonObject.** At 0x43D050 the dispatcher calls 0x42AA10. The lookup at 0x42AA94 compares the low word of the requested type against DOBJLIST +0x20 with a 52-byte stride. A miss selects index zero, the null descriptor in this installation. At 0x42AAED the pickup branch checks bit 0x10 before scanning the item table. At 0x42AB34–0x42ABB4 each random launch draws yaw modulo 2048 and pitch 256 + floor((rand modulo 512) / 2). The fixed branch uses yaw zero and pitch 512. The angle constants are initialized at 0x445200–0x44521E.

Run campaign_object_bursts_use_evt_speeds_and_drop_cd2_items. The 45 commands include one unavailable descriptor, ZNWC type 36. The other 44 produce 160 entities. The test checks CD2's two pickup IDs and heights, fixed and random direction, render mesh creation and 50 ms of straight flight at the scripted speed. Type 1000 has a particle trail flag and no sprite group. OpenMM draws a glow using the descriptor radius and RGB. A mesh check cannot establish visual parity.

## C15

**Goblinwatch movement and quest regression.** Run `just gameplay goblinwatch` with installed MM6 data. The Quick Start party walks to Town Hall, obtains Janice’s key and follows the ridge to the fort. The walker steers toward waypoints at 60 Hz with forward input, collision, gravity and game time. It checks the nearest outdoor door and aims interaction rays at indoor faces. In D01 it descends the stairs, retracts doors 1 and 17 and presses a keypad button. A fresh process resumes the moving-door checkpoint, walks to the exit, leaves and re-enters. It presses reset and NILBOG, follows the ramps through doors 2, 3 and 9, takes item 543 from chest 1 and returns to the exit. A second process checks the looted chest, leaves and walks back to Janice for the reward. A third process resumes the rewarded party before accepting the Chime quest. A separate test checks entry without the key.

The harness supplies steering, choices, transition confirmations and chest slot selection. It advances some animations directly. At the keypad the party fights three guards from seed 1234 with pursuit, attack windup, damage and XP. A damaging hit after windup must trigger a reaction on the wounded portrait. The walker searches a visible corpse after the fight and checks the resulting removals, gold and party HP through the restart. A separate close encounter checks the A binding, misses, portrait rotation, recovery and wounded actors through reload. Other roaming encounters and continuous rendered play remain open.

MM6.exe 0x42a048–0x42a1d1 uses integer foot coordinates and rounded distance (0x445310) less monster radius to decide when to switch to a bow. The threshold at 0x4b9418 is 407.2. The HUD proximity indicator has its own range.

The installed party.bin begins with standing heights 192 and eye levels 160. Ceiling clearance uses the 32 units above the eye. D01’s 256-unit passage previously forced the party below the floor. Check that interaction polygons follow moving panels and restored door positions. Door 3 travels 250 units at 50 units per second and needs a fractional tick allowance at 60 Hz.

**Follow-up quest.** After a failed G6 hand-in the party walks to the coach, waits for service, takes OUTE3 15 to Castle Ironfist and follows the ridge to OUTD3 94. Inside the Temple of Baa the walker activates 22, 19, 21 and 20, recovers keys 555, 563, 556, 561, 562 and 558, and checks their consumption at the locks. It collects item 475 from T1 chest 5, saves beside the chest, resumes, walks back to exit 50 and takes the return coach at OUTD3 8. Check the fourth pack, looted chest, fares, reward, item removal and G7 after reload. Temple combat remains untested.

**Named saves.** MM6.exe 0x44e247–0x44e2b7 enumerates numbered slots and 0x44e379 references `save_up`. The picker shows seven of 40 rows. A repeated click edits the existing name. OpenMM confirms replacement and writes local `data/Saves/openmm-slot-NNN.mm6` files. In an isolated Wine run, save013 imported into OpenMM. A new named slot 007 showed its preview and reloaded 207 OUTE3 actors via Load Game. With the same first row selected, the 640×480 panel crop (8,8,460,344) changed from 2.06% to 0.78% differing pixels at tolerance 8 after text alignment. This compares one save panel only. Original-engine readback of local saves remains open.

Observation | Executable evidence
---|---
Party search | 0x43D083–0x43D0BE loops over four records at stride 0x161C and stops on a match. Inventory comparison starts at 0x4401A9. Removal starts at 0x442693.
Award and XP | The party loops at 0x43D1BE and 0x43D392 call the Set and Add tables. Award set starts at 0x440B7C. Experience at 0x4416D1 updates the pair at character +0x1420. G4 changes the selector back to active before gold and reputation. At 0x441326 reputation adds the low byte.
Topic and relocation | 0x43CB9D and 0x43CD61 dispatch the slot and location operands. NPCData supplies Janice's house and initial topics. GLOBAL.EVT supplies the replacements and amounts.
Single face activation | 0x420880 rejects packed depth at or above 512 units. 0x4208AD tests the clickable bit. 0x4209AD reads the face extra event and calls the dispatcher once. OpenMM uses one nearest-hit pass for indoor and outdoor clicks.
Door and chest | 0x43DD0A reads door ID and action separately. 0x43FC60 searches 80-byte door records by ID. Action 0 returns toward state 0, action 1 moves toward state 2. State 2 is the displaced, passable position for the puzzle despite the Rust name Closed. At 0x43DD1E a false chest result ends the invocation.
Sliding door art | MM6.exe tests face bit `0x00040000` at 0x460676. Through 0x460732 it subtracts projected door travel from the initial texture offsets. `goblinwatch_door_art_moves_but_trim_stays_fixed` checks rising panel 1444 and sideways panel 1431 against trim 1445 and 1580. `sliding_door_carries_panel_art_past_a_fixed_lintel` checks mesh positions and texture coordinates during travel and reversal. Visual comparison remains open.
Map locals | 0x44035D reads an unsigned byte. Set at 0x44107A truncates, Add at 0x441E79 saturates, Subtract at 0x4429B0 wraps. See map_register_arithmetic_matches_native_byte_operations.
Map persistence | 0x44FB27 copies 0x3E80 bytes of door headers followed by door data. 0x44FB65 saves 200 bytes at 0x5B22FC. 0x46DD5F and 0x48C357 restore the block. OpenMM retains the 100 script registers separately from decoration selectors and stores door state and elapsed time by map and slot in openmm.ron.
Message scroll | 0x46806B loads scroll.txt. 0x459ADC–0x459B05 indexes items 500 through 552 from 500. 0x458ECC and 0x458F4E supply a width of 468 and inset of 12. 0x459010 reads the body table at 0x6A86A8. Font pointers at 0x41813B–0x41816C and 0x459017–0x459023 identify create and smallnum. OpenMM joins Mscroll items to nonempty rows by ID. The inventory uses a paged parchment panel.
Combat | 0x421520–0x421585 divides monster XP among eligible members. The ambush test checks an XP increase and persistence. It bypasses attack delays and does not establish exact XP division or timing.

The installed-data tests verify clickable BLV faces for events 19–34 and 41–51, run the map reload handler, check M's destination and advance the clock one day to check event 65 resets the event 64 latch. Event 47 opens chest 7 and summons three monsters once. A melee kill and checkpoint leave one corpse and two survivors. The scroll tests round-trip 82 messages and render the complete A–P code using the original fonts.

The tests drive the dispatcher directly. Walking, aiming, native save interchange, refill resets and a matched original-engine run are separate checks.

## C16

**Per-character quest flags and conditions.** MM6.exe tests player bits at 0x44016E and writes at 0x440CDB, 0x4417E7 and 0x442656. These bits start at character +0x1530 and use zero-based, most-significant-bit first numbering. Run `player_bits_use_zero_based_msb_numbering` and `baa_head_rewards_each_eligible_character_once_across_reloads`. The latter supplies T7 local variable 14, runs event 75 twice for the same character and once for another, and checks each earns 50,000 XP once.

At 0x440FC4 and 0x441DC3 the game stamps individual conditions with the current time. Subtract clears one at 0x442965. Set and Add for the main condition clear the block at 0x441025 and 0x441E23. The HUD and event comparisons share the priority order at 0x4C276C. Run `scripted_conditions_reapply_and_clear_on_the_target_only` to check reapplication, a time-limited cure, targeting and checkpoint reload.

**Stats and recovery.** Run `event_bonuses_and_full_vitals_follow_the_saved_character` and `electrical_and_cold_resistances_use_native_pairs`. At 0x4415C9–0x441638 the engine updates AC, level and age bonuses at +0x30, +0x34 and +0x36. 0x482920 includes birth year and magical aging. Full HP/SP Add clears the corresponding bonus pair (0x44153F, 0x4415A4). The resistance pairs at +0x125C and +0x1258 appear in the reverse order in EVT (0x441B1B, 0x441B46).

## C17

**Follower services.** At 0x4A2AB0 the engine dispatches healer and food actions. Movement and party buffs follow at 0x4A2C04–0x4A2ECB. 0x4A4021 records use in the follower record at +0x34. The 03:00 reset and transport modifiers are at 0x4881C4 and 0x49D920. Run `follower_action_uses_native_topic_and_daily_clock`, `hire_actions_survive_saves_and_reset_per_slot`, `hire_spells_preserve_cost_free_flight_and_party_blessings` and `transport_uses_matching_jobs_and_takes_at_least_one_day`. Gate Master still needs the destination picker.

**Follower locations.** Recruitment hides a fixed NPC from their house while retaining their return location in the save. At 0x44217E–0x4421DC profession removal clears matching NPC flags and paid slots. Run `recruited_npc_remembers_move_and_returns_after_reload` and `profession_removal_preserves_unrelated_paid_slot`.

**Combat.** At 0x431C65–0x431DAC the engine uses selected melee dice and damage type. At 0x431DC1 it rolls for a secondary effect. Projectile AC and Shield checks appear at 0x431EEE–0x431F54. Run `melee_damage_uses_selected_dice_and_target_resistance`, `cobra_bonus_checks_level_multiplier_then_poison_resistance` and `melee_status_respects_worn_protection_and_survives_reload`. See the gear tests below for theft and breakage. Complete modifier coverage remains open.

**Autonotes.** The five groups of 48 IDs at 0x4BC1F8 feed the reader at 0x40D78E. The artwork order is 1, 2, 3, 5, 4 at 0x40E446–0x40E648. Run `original_autonote_tab_order`, `journal_resolves_live_asset_labels` and `note_tab_switches_reset_the_page_without_reopening_the_book`. The quest and note loops at 0x40E330 and 0x40E878 advance 24 pixels after measuring an entry and draw DIVBAR at x=100, twelve pixels below the measured end. Run `entries_advance_past_dividers_and_move_to_the_next_page_intact`. The port keeps fitting entries together and continues oversized translations. Exact page breaks still need paired captures.

## C18

**Campaign hand-ins.** Run `cargo test --locked -p openmm --lib game::save::campaign_tests -- --include-ignored` against the installed data. The tests use the NPC's available topics, GLOBAL.EVT, native text and checkpoint archives. The handoffs suite supplies items in the fourth backpack. It covers the Candelabra, Kilburn's shield, Silver Helm, Snergle, harp, Ethric, Spider Queen and both Ankh routes. G297 clears only the second topic, which remains absent after two reloads.

**Council and Seer.** Party selection at 0x43D083–0x43D0BE exits on the first successful character comparison. G46 uses the base level at 0x4400FB with the threshold comparison at 0x440195. The test puts the fourth character at level 24 then 25 and checks all nine advice notes across reloads. G380 distinguishes exposure Q168 from admission Q167. The Council tests supply evidence and awards, with one missing award at a time and with awards distributed across party members. They check G101–103, cloak recovery, NPC removal and reputation.

**Promotions.** Class comparison at 0x440077 and assignment at 0x440AEA use character offset 0x12. All twelve hand-ins run with mixed, eligible-only and honorary-only parties. Checkpoints verify class, award, XP and maximum HP/SP using the same growth tables as a live load. The tests supply some objectives, including proof items and temple progress. They do not establish complete dungeon routes or altar timing.

**Dragon towers.** MM6.exe dispatches variable 0xDE through 0x440634 and 0x440510 to 0x43FFDA. It checks the flight flag at 0x908CE8 and Fly duration at 0x908EA4. The zero operand is not a numeric threshold. `dragon_tower_requires_live_flight_and_an_intact_tower_after_reload` dispatches OUTE3 230 and counts actual projectile spawns for a grounded party, flight after reload, Q156 and expiration. `flight_flag_is_distinct_from_the_fly_spell` checks the native flag. Flight upkeep restarts at the loaded game minute.

**Oracle.** `oracle_crystals_and_cube_reward_survive_reordering_and_reload` runs the installed panel scripts in two orders, leaves for OUTC2 mid-puzzle, checks the restored lights and socket flags, then completes G76 and checks G77/78. Four installations and the Control Cube pay a combined 900,000 XP per member. The test supplies the items and light entities. Dungeon acquisition and a visual comparison are separate checks.

## Monster packs

MM6.exe 0x455487 sends type 3 indoor points to 0x455910. The outdoor loop at 0x469E98 selects nonzero types. Indices 1–3 roll an inclusive group size for the corresponding MapStats slot. Indices 4–12 select one fixed A, B or C member unless an event supplies a count. At 0x455B24 the game skips an entire group that would reach 500 actors, before rolling its members. Existing placed actors count toward this threshold. Camp and event checks use loaded actors and include pending summons from the same script. Exact timing of the limit during streaming remains unverified.

### Group placement in four opening maps

I compared four forced repopulations per map in isolated MM6.exe (SHA-256 prefix `b804fda03f56`, Proton 11) with 128 deterministic OpenMM rolls per map. Set the population day in a disposable DDM or DLV to zero and let MM6 reload and save again. Exclude the installation's fixed slots. Read type at byte 52 and **initial** XYZ at 146 in each 548-byte row. Current XYZ at 126 can change before the save. Match the rows in marker order, checking each family's tier, legal count, first position and offset radius.

| Map | Random groups | Forced singles | MM6 generated members | OpenMM sampled range |
| --- | ---: | ---: | --- | ---: |
| New Sorpigal | 40 | 16 | 176, 177, 177, 168 | 160–191 |
| Castle Ironfist | 80 | 0 | 361, 363, 369, 362 | 346–386 |
| Goblinwatch | 47 | 4 | 203, 214, 207, 212 | 194–220 |
| Abandoned Temple | 57 | 0 | 222, 218, 219, 214 | 204–233 |

The 3,862 generated members comprised 976 leaders exactly on the marker, 2,867 offsets on the fixed-point ring and 19 indoor returns to the marker. MM6.exe writes the current member at 0x455CF6 before drawing the **next** angle at 0x455D40, even on the last iteration. The previous implementation displaced the first member and used each roll one member early. The guard radius field at 0x9E was 256 throughout. VI interleaves tier and angle rolls. OpenMM follows VI for seeded map rolls. Legacy slot ordering and scripted summons have separate compatibility paths.

At 0x48C3D0 the original determines the sector with the undisplaced polygon. At 0x45DDC1 it interleaves displaced starts and original endpoints for the floor test. The Z calculation at 0x45DF5E shifts each fixed-point product separately. With the recorded XY offsets as inputs, all 626 Goblinwatch and 632 Temple off-center heights matched the native initial Z. These samples cover accepted offsets. Saves omit the rejected angles, so the 19 fallback decisions cannot be replayed from these records alone. The comparison does not synchronize global RNG state or establish identical visibility after movement.

Run `native_pack_population_sample`, `native_pack_maps_resolve_every_tier`, `oute3_goblin_spawn_near_player_position`, `indoor_spawn_checks_sector_and_support` and `goblinwatch_seeded_offsets_stay_in_the_source_sector`. The population regression includes fixed slots in its stored totals, respectively 38, 33, 0 and 1. The Spider Queen is a separate fixed actor.

New Sorpigal has 22 random goblin groups of 3–5 plus eight fixed Kings, or 74–118 generated goblins. The difficulty-one row at 0x4C0388 gives each random member 90% Goblin (green, level 4, 13 HP), 8% Goblin Shaman (blue, level 6, 21 HP), and 2% Goblin King (red, level 10, 40 HP). Goblinwatch has 16 random goblin points on difficulty two, with 70/20/10 odds. Other families use the same draws with their own map slots.

**Self Guild balcony (K7).** On VI with MM6.exe `b804fda03f56`, a disposable copy of `new.lod` (`0b96b76dc662`) had 38 placed OUTE3 actors, population day zero and no balcony group. Marker 52 above the guild (event 25, house 139) uses random slot 1. MM6.exe rolls the count at 0x455945 and checks each member against the difficulty row at 0x455BB4–0x455BED. MM6r agrees on the odds. Run `native_pack_self_guild_balcony_rolls_each_goblin` with installed data to check all 100 tier rolls and the 3–5 range. Synthetic map seed 1 gives three green goblins here and a blue Shaman near Goblinwatch at marker 20. Seed 24 gives a red King and two greens on the balcony. Seed 438 gives three greens and two Shamans.

MM6.exe (0x4AE22B) and OpenMM both reduce a 15-bit draw by remainder. Across the 32,768 possible draws, 10,923 give a pack of three, 10,923 give four and 10,922 give five. For an individual tier draw, 29,498 give green, 2,616 blue and 654 red. This preserves the small rounding bias in the original game.

Three isolated Quick Starts produced 171, 184 and 172 generated OUTE3 actors. To compare the draw order, find candidate starting states for the map from the first group's count and first two offsets, then replay each candidate through `Monsters::load_seeded`. Each run had a match for the full roster in slot order, including all 527 monster IDs and initial XYZ positions across the three runs. This checks map generation from a matching state. The original seeds its global generator from the system tick count at 0x45725E. OpenMM derives a map stream from the campaign seed and refill generation. Compare colors on the same populated save when checking a specific encounter.

The lookup at 0x455C47–0x455C84 uses the DMONLIST row. MONSTERS.TXT spells DragonCaveA as DragonCave A. Rows 31–33 give Fire, Lightning and Thunder Lizards 280, 400 and 540 HP. Earth elemental rows 52–54 use directional standing images ertST0 through ertST4. Older checkpoints retain their generated indices until refill. Living lizards with the former one-HP maximum regain their proper profile. Dead ones stay dead.

Run both library suites with filter `native_pack` and `-- --include-ignored`. With synthetic state 224 restarted on each of 67 installed maps, 342 placed records and 2,615 monster points yield 8,391 generated actors including non-hostile groups. For D01, 47 packs and four forced singletons yield 211 actors. D02 rolls 218 from 57 packs plus the separately placed queen. T1 rolls 186 from 49 packs and four singletons. The audit checks group size, forced tiers, identity, stats, and standing sprite lookup. The renderer test compares all five directions against the archive palettes for nine variants. The totals describe this test stream. A matching live MM6 clock seed and global draw order have not been established.

## Monster decisions and initiative

These are static MM6.exe checks and OpenMM regressions. A paired run with matching random state is still pending.

- **Spawn draws.** 0x45725E seeds the generator using GetTickCount. At 0x4AE22B the 32-bit state advances by multiplying by 214013 and adding 2531011. Bits 16–30 supply the draw. 0x455945 selects group size, 0x455BB4 selects a variant and 0x455D40 chooses an angle from 2048 directions. 0x455B76 sets a radius of 128 outdoors or 64 indoors. New campaigns derive a stable stream per map from the saved seed. Legacy saves keep their slot order. The New Sorpigal test uses synthetic state 224 to exercise the observed CAAAA group. 0x455AD4 caps difficulty at four. At 0x455E1B–0x455E5F, indoor offsets fall back to the center on a sector mismatch, missing support or floor displacement over 1024. OpenMM checks the BLV floor polygons and tests placement with three seeds in Goblinwatch. Exact sector boundaries, global draw order and clock state remain unverified.
- **Pursuit.** VI 0x4608F9 indoors and 0x4616DB outdoors halve the integer speed for Slow, double it for pursuit or fleeing and cap it at 1000. A speed-160 pursuer now moves 10 units per 32 Hz update on a clear straight path. Combat and gravity no longer stop at the graphics draw distance. 0x401B5D advances inactive recovery. The 10240-unit simulation cutoff approximates the original sorted active lists. Their 30-actor prioritization and exact sector membership remain open. Check `realtime_pursuit_uses_double_walk_speed_up_to_native_cap`, `dungeon_pack_responds_to_contact_before_passing_through_a_neighbor` and `short_draw_distance_does_not_freeze_a_nearby_enemy`.
- **Movement.** 0x44748F loads temperament. At 0x4020B7 and 0x40755E Wimp, Normal and Aggress flee strictly below 40%, 20% and 10% HP respectively within 10240 units. Suicidal and flag 0x20000 suppress flight. 0x402135 subtracts body radius from integer distance. Melee reach is 307.2 (0x4B9310), pursuit 5120. At 0x407603 primary missile users hold within 1024. Short, Med, Long and Free patrol distances are 1024, 2560, 5120 and 10240.
- **Detection.** Outdoor and indoor real-time lists at 0x401117 and 0x401399 call 0x445420. The list at 0x4C9F44 supplies the proximity checks at 0x401DEE and 0x402036. Turn movement calls 0x445360 at 0x4074BE–0x407515. Both paths use the largest absolute integer foot delta plus 11/32 of the middle and 1/4 of the smallest, truncating each term separately, then subtract body radius. Real time promotes type 1 at 0x402052. Turn movement promotes types 1–3 at 0x407550, even during an existing pursuit. Run `turn_detection_promotes_visible_monsters_at_the_integer_radius`. For (780, 780, 0) and radius 32, proximity is 1016 and attack distance is 1071. Check both sides of the strict 1024 threshold.
- **Melee distance.** 0x402135–0x40217B uses integer feet and 0x445310 before subtracting actor radius. The root rounds up for a squared distance above one when the remainder is at least root minus one. The 307.2 reach test at 0x4021F8 therefore includes (339, 18, 0) for radius 32 and excludes (339, 19, 0). The previous floating-point floor started both attacks. Check `attack_distance_rounds_at_the_executable_remainder` and `goblin_melee_uses_native_diagonal_rounding`. These isolated boundary checks do not establish matched damage timing at the temple exit.
- **Standing ground.** 0x40302E writes fleeing state 7. Both 0x430EB2 and 0x4314EC set attribute 0x20000 on contact in that state, before resolving damage. 0x40375A repeats the check on a hit. OpenMM saves flight and the resulting suppression of morale checks. The encounter test `a_second_strike_during_flight_makes_the_monster_turn_and_fight` distinguishes a wound that starts flight from a subsequent zero-damage attack.
- **Recoil.** 0x4037BD skips actions 8, 3, 12, 13 and 2. At 0x403818 the game uses frame group 4, multiplies DSFT duration by eight and enters state 8 before sounding the hit and alerting witnesses. The installed goblin test checks movement, repeated hits and protected windups. OpenMM saves the remaining recoil time.
- **Pursuit routes.** At 0x40761E the turn loop compares against 5120, then checks the primary missile and 1024 before dispatching to 0x4026E0 or 0x402960. OpenMM adds bounded local A* after steering hits an obstacle. Its 64-unit grid uses movement probes for each edge. The encounter tests cover backing out of a U-shaped barrier, taking a newly opened shortcut and long steps against thin doors. Indoor routes distinguish stacked floors and reject missing support and drops over 60 units. The ramp fixture exercises ascent and descent to the same horizontal coordinates. Full dungeon routes and paired native trajectories remain unverified.
- **Targets and attacks.** 0x44754C parses KPADCSMF separately from numeric counts. 0x4219B0 scans class and sex bits in order, filtering conditions 12–16. Numeric multi-target behavior remains open. 0x421C50 rolls spells before a separate secondary attack roll. 0x447F6B maps unknown secondary missiles to melee. 0x448026 parses spell names by leading word. Check the dispatch at 0x4051CC, buff clearing at 0x40536F, mass curse at 0x405444 and outdoor meteor burst at 0x40546A.
- **Equipment.** 0x480B46–0x480E17 and 0x481822–0x4818E1 filter eligible gear and backpack anchors. Breakage sets bit 2 at item offset +20. Check material and modifier defense at 0x480CA9. Run `broken_and_stolen_items_preserve_other_links`.
- **Timing.** 0x404468, 0x403E5F and 0x4030BF take melee, missile and dying lengths from sprite groups 2, 3 and 5. Multiply DSFT +0x36 by eight for 128 Hz ticks. 0x401E56 completes the action before release. At 0x4040EC, 0x40450B and 0x403EFC Slow doubles recovery. Turn mode takes raw recovery, real time scales by 128/60 and primary missiles add action time.
- **Turns.** 0x4019D4 checks 0x908E30. The dispatcher at 0x405F3B handles phases 1 and 2. See 0x405859, 0x4061DE and 0x40672E for 64 movement and 100 combat ticks. 0x405ACB maps roll modulo 99 at thresholds 33 and 66 to delays 1, 3 and 5. 0x405B12 orders party members by melee recovery and assigns delays 2 through 5. The swaps at 0x405B61 can displace an earlier tied member. Later equal delays compare actor IDs at 0x404D96, so ready portraits act left to right. Recovery accounts for Expert weapon ranks at 0x481DF9, Haste at 0x481E3D and weapon speed bonuses at 0x481E48. Run `simultaneous_turns_start_at_left_and_pass_in_portrait_order`, `physical_attack_depends_on_actual_equipment` and `opening_order_skips_ineligible_members`.
- **Line of sight.** `door_events_move_the_same_barrier_for_bodies_and_rays` checks both directions through stationary and sliding panels. The projectile, AI and interaction rays use the collision pose. This is a local geometry regression.

Run `cargo test -p openmm --lib encounter_tests -- --ignored` for occlusion, simultaneous attackers, dodging, ranged recovery and waiting for input. Data tests include `installed_enemy_choices_cover_all_profiles`, `native_monster_casts`, `native_thresholds_and_preference_order` and `opening_order_skips_ineligible_members`.

## Free aim and civilian retaliation

MM6.exe 0x42A019 asks for an actor within 0x1400 units. If no actor is selected, the weapon branches at 0x42A276 include a bow at 0x42A32C. That branch queues spell 100 with a zero target. The melee fallback at 0x42A22F applies a 30-tick minimum. The damage paths at 0x43183B and 0x431942 reach 0x403730. At 0x403761 a change to hostility type 4 subtracts 50 from the party reputation register at 0x908D48.

OpenMM uses the camera direction for a free shot. Neutral actors never enter the automatic hostile list. A direct physical or spell hit can change their allegiance. The first damaging hit on a peaceful actor emits a reputation event. Comparing the exact aim volume, miss behavior, splash damage to bystanders and attack interruption timing with the original remains open.

MM6.exe calls 0x432550 on hits (0x4038D9) and deaths (0x40318B). Actor families use three consecutive one-based monster IDs each. Families 40, 41 and 44 share alerts. The routine checks eligibility at 0x409170 and uses the integer XYZ estimate at 0x445360 with a strict limit of 4096. It does not read EVT groups or trace a sight ray. OpenMM saves the resulting full hostility and checks sight during acquisition. The faction_alert tests cover the radius, family exceptions, paralysis, deaths and reputation.

The installed DDM and DLV audit (`placed_actor_factions`) resolves 342 placed actors. Five hostile indoor actors also carry NPC IDs. Hostility comes from the map record at +0x3E. DMONLIST indexes map to one-based MONSTERS.TXT IDs, including Peasantf1C and zDemonQueen whose names differ in case. The Hive campaign tests check the spawned bosses, Queen spell profile and death events.

Run these library tests with installed data and ignored tests enabled.

- `untargeted_arrow_can_provoke_a_passing_civilian` launches a bow into empty space before moving a civilian into the flight path. It bypasses the random armor roll, checks one penalty over two hits, and restores the profile for AI acquisition.
- `a_learned_bolt_can_fire_into_empty_space` reads book 301 and verifies spell 2 launches and costs SP and recovery without a target.
- `snapshot_tracks_source_slots_across_transitions_and_isolates_campaigns` reloads an aggressive actor into a peaceful base slot with zero sight range.
- `a_long_chase_step_cannot_skip_a_thin_door` deliberately exaggerates movement speed to test collision subdivision. The steering tests check detours and stopping at the destination. These cover local avoidance only.

## Corpse searches

**Castle Ironfist (LOOT-04).** In the [examined MM6 executable](evidence.md), Space (0x45BC45) and click (0x420AFC) route a dead actor in reach to 0x421670 before checking its dialogue ID. On OpenMM 0f5c2a9, actors with peasant sprites and zero dialogue ID had no interaction target. Space missed the Baa follower while the goblin control worked.

The installed headless test `space_searches_ironfist_baa_without_dialogue_once` stages all three Baa variants with a fixed item and the final death frame. A wall blocks search. With the wall removed, Space collects the item once. A living peaceful actor at the same spot only starts conversation with a nonzero dialogue ID. This covers the shared interaction code. Live Classic and Modern runs and reload comparisons remain open.

MM6.exe 0x421686–0x4216CC rolls the actor's gold dice through the found-gold path. A quest item (+0x58) takes priority over a carried item (+0xA4), then 0x4218A5–0x4218E0 checks the random item chance and passes level and type to the item generator. Only a generated item reaches the final roll at 0x42198A. Rolls 90–99 leave the corpse available for another search. Fixed items remove the body.

Run the installed-data tests `corpse_gold_fixed_items_and_repeat_boundary` and `goblinwatch_ambush_survives_combat_and_checkpoint`. OpenMM keeps a full-pack item pending on the corpse instead of attaching it to the cursor. Generated equipment currently uses the existing weighted base-item generator. Enchantments, native cursor transfer and a matched playthrough remain open.

## C19

**Indoor actors and Hive.** MM6.exe 0x44FA2E–0x44FA76 puts the count at 8 + 0x36B, followed by 548-byte records. The installed 52 DLV files have 76 actors across 19 nonempty tables. Run `native_indoor_rosters_preserve_hive_boss_slots` and `hive_reactor_keeps_numbered_frames_and_holds_after_preload` with ignored tests enabled. The Reactor and Queen occupy slots zero and one. Their one-based monster IDs are 173 and 172. The Reactor has six standing, six walking, fifteen attacking and seven dying frames including holds.

At 0x4031B3–0x4034D6, Queen death sets Q202 and plays sound 997. Reactor death without item 544 routes to 601. With it, Q180 precedes sixteen summons, five door actions, relocation preserving elevation, sound 232 and condition clearing. The call to 0x484D40 reuses party recovery. The map load checks at 0x455748 prevent boss respawns.

Run `cargo test --locked -p openmm --lib hive -- --include-ignored`. The two campaign tests spawn the installed bosses and inject duplicate lethal events. They check the doors, relocation, one set of reinforcements, early exit without the Queen, missing ritual at either decision, and HIVE 60 with the ritual in pack four. The success path checks item removal, award 36 and quest flags across checkpoints. Player attacks, actual escape and a continuous original playthrough remain separate checks.

**Endings.** 0x43C357–0x43C3A4 dispatches special houses 600–602. At 0x4A6D54 the shared Comped movie leads to End_dome and End_seq1 on success or Planetxp on loss. Case 602 skips the acknowledgement. Run the installed `ending_` tests for decoding, routing, story text and score. Compare playback, sound, score layout and post-result destinations against a live original run. OpenMM currently returns to the world after victory and the menu after loss. It does not write a commemorative PCX.

## C20

**Services · executable inspection and local integration.** Run `cargo test --workspace --lib -- --include-ignored service_tests refill_is_atomic scheduled_routes quoted_value merchant_jobs` with the installed data. See [economy](economy.md) and [routes](travel.md).

- Check all 47 shops and 22 guilds. Buy a weapon, reopen the shop, then cross the exact deadline by one minute. Check the first fire guild's last book after a visit to store 47 and reject a nonmember purchase.
- The item test follows a 50-gold sword with five bonus points through purchase and reload at 550 gold. A separate special modifier adds 1,000. The Merchant test uses two different professions, then two copies of the same job.
- Check all ten training limits and the 04:59 and 05:00 boundary. New Sorpigal charges 140 gold to advance an unpromoted knight from level 14 to 15. A second request at the cap leaves gold and time unchanged.
- Check 36 distinct scheduled routes, the Mist boat and the quest gate at house 59. A departure that expires while selected leaves gold, time and the transition queue unchanged.

These tests do not establish matched random draws or a live original-engine playthrough.

## Town services and Arena

The [installed service tests](../../openmm/src/mm6/game/events/houses/service_tests.rs) drive topic and shop actions with staged inputs. See [the Windows VI observations](campaign.md#native-services-and-story-triggers).

- `native_topics_recover_only_missing_items_and_renew_once_per_month` requests recovery twice and checks that one item remains. A second pilgrimage request in the same month leaves the flags set. Advancing the month allows renewal.
- `native_topics_bounty_kill_credit_pays_only_once` supplies kill credit at house 89. Two claims pay 100 gold per monster level in total.
- `native_topics_arena_declines_early_claim_and_prevents_double_payment` starts in ZARENA, checks four choices and spawns 20 hostile opponents. An early claim pays nothing. Setting all opponents to zero HP allows one 5,000 gold payment. [WORLD-03](world-runs.md#optional-activities) still requires Sunday travel, combat and return.
- `shop_repairs_then_identifies_loot_once_per_quote` selects a covered backpack cell at the weapon shop. Inspection is free and repeating a completed service leaves gold unchanged.

## NPC dialogue layout

MM6.exe 0x497A2C–0x497B11 measures the reply in Arrus with a 458-pixel frame and 13-pixel inset. It adds seven pixels to the measured height and switches to Create when the top would pass y=8. Leather ends at y=352. The line advance is the font height minus three at 0x442EB8. The name uses Create at 0x49744E. The right-hand choices use Arrus in a 148-pixel column starting at x=483. The two paths at 0x4977DF and 0x43B9B2 divide the spare space in 174 pixels between visible choices and cap spacing at 32.

0x497414 uses Global 429 for the name and profession. Preserve explicit blank lines when measuring a reply or the training limit message. 0x49E2A9–0x49E40C places the optional healing price above Donate and uses the NPC spacing rule. The travel menu starts the fare at y=146 and leaves a blank line before each destination (0x49D0EF and 0x49D55E). The bank uses y=146 and 176 for the two choices, y=186 for typed digits and y=220 for the balance (0x49E523, 0x49E66E, 0x49E68B, 0x49E8D8 and 0x49E904).

Check `service_rows_follow_wrapped_text_and_leave_the_exit_clear`, `building_variants_share_the_live_panel` and `active_portrait_changes_temples_and_departures_and_bank_prompts`. OpenMM also uses measured spacing for shop and guild choices. It reduces spacing and then scales exceptionally tall lists to keep the exit accessible. These fallback choices need comparison against individual original screens.

Run `cargo test --workspace --lib npc_reply -- --include-ignored` with MM6 installed. NPCText 374 exercises the Windows-1252 en dash and 12-line reply. Entry 93 exercises the smaller font. The screen test uses two sample topics and checks their positions and the empty reply state. A matched live comparison of individual conversations is still pending.

## Encounter refills

MM6.exe 0x455389 passes a one-based day and the MapStats refill interval. At 0x48BEBE and 0x46DAC1 elapsed days equal to the interval trigger regeneration. Check the population day on map load, including the current map. Fresh outdoor campaigns preserve placed NPCs and quest summons. Imported outdoor maps and indoor maps rebuild fixed slots and generated groups on expiry. Quest bits remain independent. The New Sorpigal test checks day 168, including serialization, early returns and same-map reload. All eight schedule records on each of the 342 installed actors are zero. No daily route is inferred from those records.

Run `map_refill_retires_the_ambush_without_resetting_letter_progress` for a fresh party with an injected ambush. It drives dialogue events, simulates travel via Goblinwatch, advances the clock to the refill deadline and reopens checkpoints. It checks that the encounter seed changes, the old ambush expires and delivery still awards all four party members.

`imported_dungeon_uses_native_day_until_refilled` supplies a native day in the dungeon header. The first due return rebuilds the encounter. Reloading the session and reading the old header again preserves the new seed until the next deadline.

## Overland travel

[Walking rules and executable evidence](travel.md#walking-across-a-border).
With the installed maps, `overland_cancel_confirm_and_shortage` checks
Classic and Modern, including cancellation, repeated confirmation, full
rations, shortages, destination and elapsed minutes. The data test
`transport_uses_matching_jobs_and_takes_at_least_one_day` checks party
hireling discounts. Run with `cargo test --workspace --lib -- --include-ignored overland_cancel transport_uses_matching_jobs`.

In a rendered Classic run from New Sorpigal toward Misty Islands, the
prompt showed five days and four food on hand. Cancel returned to the
source with the same four food and clock. Accepting the next offer
arrived on oute2 with zero food, exactly 7,200 minutes later. Compare
consecutive shortages with the original before claiming full parity.

With Modern open world explicitly enabled, `crossing_tests` checks
round trips through both a startup neighbor and a later streamed map.
A rendered oute3 → oute2 → oute3 run preserved the player and camera,
switched EVT tables and returned to the original set of actor slots
without a loading screen. These checks do not cover every map script.

## Monster conditions and revival

K and L, reference MM6 executable and installed archives. These are static observations and headless tests with injected party states. A paired live comparison of overlay placement, duration and audio mixing remains open.

- At 0x47FEF5 sleep clears before resistance. 0x47FFF7 requests the hurt reaction only for changed HP. The melee bonus roll at 0x431DC1 still runs after a landed hit with zero HP loss. At 0x47FF33 the death threshold includes worn Endurance. Armor breaks at −10 HP or on entering death, even above that threshold.
- At 0x4810C2 and 0x481114 fear and drunkenness occupy slots 3 and 4 respectively. Poison at 0x481269 skips the first reaction on repeat hits and preserves the onset. The sound and portrait overlay still fire (0x48129C, 0x48196D). OpenMM follows the executable for the first reaction. The installed final frame of the age and SP drain group is unavailable, so playback ends after the last available frame.
- The [voice check](#character-reactions) covers the twelve portraits. Sleep and paralysis have no monster reaction call. Fear, unconsciousness, stone, death and eradication request no voice in the installed reaction table. Death uses the gravestone, stone takes priority over death, and eradication overrides both.
- Raise Dead targets death at 0x42708C. Resurrection targets eradication at 0x4272FB. 0x484840 tests strict age against the saved tick. The shared path at 0x427B19 refreshes weakness even on an expired matching target, including Cure Insanity. OpenMM restores 1 HP on successful revival when no other fatal condition or stone remains. The exact post-cast HP still needs a live VI comparison.
- VI uses 3 minutes, 1 hour or 1 day per skill point for Stone to Flesh, Remove Curse and Raise Dead (0x426362, 0x426B0E, 0x427016). The other timed cures use 3 minutes, 3 hours or 3 days (0x424EDE, 0x427297, 0x427556, 0x427763, 0x427A1E, 0x427DAE, 0x42802F, 0x4282AA).
- Temple exceptions and fatigue are [below](#sleep-deprivation-and-temple-healing). Divine Intervention clears the party’s conditions. Expert Healer preserves death, stone and eradication. Master Healer clears them before calculating full HP (0x4A2B71–0x4A2B86).

After preflight run `cargo test --workspace --lib -- --include-ignored resisted_cobra hud_resolves_dead monster_conditions_resolve monster_overlays landed_hits_wake timed_cure_windows expired_revival revival_spells_only follower_action temple_treats intervention_restores fatigue defeated_party_waits`. The cobra test raises its bonus chance and shrinks damage to zero to isolate repeated contact.

## Sleep deprivation and temple healing

MM6.exe 0x41DE79 calls 0x41D330 once per rest-screen draw. Each step advances six minutes and picks the sky frame by hour and minute. OpenMM plays 60 steps per second regardless of render rate, so eight hours take about 1.33 seconds. This is a presentation choice. MM6's actual speed depends on draw rate. Escape finishes the remaining interval (0x42BB84). Waiting leaves the panel open. A successful camp restores the party before advancing 480 minutes, shows sleeping portraits and closes on waking (0x42C840 and 0x41D48B).

Ordinary play and waits pass the same 03:00 check (0x4879D1, 0x4881C4–0x4883C5). The Wait until Dawn button targets 05:00. The counter lives at party.bin +0xFC. A camp resets it at the start, so sleeping across 03:00 can leave it at one. Inn stays, training, paid travel and defeat reset fatigue. Temple healing leaves the counter alone.

| Check since rest | Effect |
| --- | --- |
| First | Refresh daily hireling actions. No fatigue penalty. |
| Second and later | Apply Weak and spend one ration for the party. With no food, replace each HP total with HP divided by (days + 1), truncated toward zero, plus one. |
| Fourth and later | Also clear temporary bonuses (0x484520). Skip death and insanity rolls for dead, petrified or eradicated characters. Each other member rolls death at 5% per day awake, then insanity at 10% per day awake on survival. Death zeros HP and SP. |

On check four, 20% die and 40% of survivors go insane. Weakness halves outgoing melee, arrow and spell damage before resistance (0x430F24, 0x4315BA, 0x4318D4). Only the primary condition scales base attributes using the seven rows at 0x4C27B4. For insanity, Might doubles, Endurance becomes 150%, Speed becomes 120% and Intellect and Personality fall to 10%. Bonuses are added afterwards.

Sleep clears weakness, sleep, fear, drunkenness and unconsciousness. Poison and disease limit restored HP and SP to half, a third or a quarter by severity. Insanity prevents SP recovery (0x485000–0x4850F6). Temple treatment checks eligibility at 0x49DAD0, clears conditions before restoring full HP and SP at 0x49E08A and applies the exceptions at 0x49E43C. Temple 78 cannot treat death, stone or eradication. Only temple 70 treats eradication.

Run the library tests with installed data and filters `fatigue`, `rest`, `paused_physical_attack` and `temple_treats` using `-- --include-ignored`. In a windowed New Sorpigal check, waiting from 02:50 through the second check made all four members weak and consumed one ration. A subsequent camp showed the sleeping portraits and returned to the world at 13:00. Original wall-clock timing and random sequences have not been compared side by side.

## Interrupted camps

After a successful ambush, MM6.exe posts Encounter! at 0x42C814 and plays DSounds ID 227 (0xE3, encounter) at 0x42C831. The rest panel binds RestAmbush to that name. Run `interrupted_camp_wakes_one_member_and_replays_its_group` with installed data and ignored tests enabled to verify one UI sound event and non-silent decoded samples from Audio.snd. The test injects an encounter and does not require an audio device.

MM6.exe 0x42C71F–0x42C83B and 0x454BD0 guide the encounter rolls, placement and wake-up. The New Sorpigal regression checks one awake member and group replay. Interrupted rest advances 60–65 minutes without healing or spending food. Placement uses engine collision and terrain checks. Exact sector matching and live parity remain unverified.

## Stun impulse

MM6.exe 0x4319BE–0x431A65 writes recovery and a scaled velocity. OpenMM applies horizontal recoil through the collision probes, stores residual velocity in the checkpoint and estimates drag using elapsed time. Run `a_stun_impulse_cannot_skip_a_thin_door` and `snapshot_tracks_source_slots_across_transitions_and_isolates_campaigns`.

## Native actor checkpoint

Run `imported_checkpoint_writes_only_the_native_placed_slot` with the installed save000. It reopens a temporary archive, compares every unrelated decompressed New Sorpigal byte and checks the source file byte for byte. `indoor_slot_update_rejects_truncation_and_preserves_tail` uses a synthetic DLV. Existing native slots receive HP, foot coordinates, alert escalation, death and removal. Fresh campaigns, extra encounters and unsupported map layouts rely on the session overlay. Original-engine loading still needs a separate check.

## Vertical pursuit and longer detours

0x460A6B–0x460A74 computes vertical velocity and 0x460B6F includes it for flyers. Test `flying_pursuit_changes_height_over_water_and_respects_ceilings`. The engine approximates steering with a shared speed budget and floor and ceiling probes. `pursuit_escapes_a_dead_end_for_a_distant_party` covers pursuit beyond a local search. Test in real dungeons before claiming path parity.

### Self Guild balcony pursuit

On VI (MM6.exe `b804fda03f56`), 0x461A67–0x461A93 checks the fly byte at actor +0x3B. Grounded outdoor movement uses radius 40. Flyers take the radius at +0x78. MM6r's outdoor mover uses the actor radius for both. OpenMM follows the executable for outdoor walkers. Indoor and flying collision still use the existing sprite approximation.

Before the fix, the goblin's padded sprite gave it an 88.75-unit radius. Its 177.5-unit footprint could never fit through the 128-unit opening. Run `balcony_pursuit_uses_the_guild_corridor` with installed VI data. The test stages one goblin at OUTE3 marker 52 and moves the party from the balcony to the street. It checks acquisition, passage through the upper opening and descent to the lower exit against the installed collision geometry. A separate headless check added outdoor sight polygons and staged the packs from map seeds 1, 24 and 2 at their rolled offsets. With goblin sprite dimensions and each member's movement speed, all three, three and five pursuers respectively reached the street in ten repeats. The party was repositioned between stages. K7 remains open for paired live play.

## Remote item pickup

Run `telekinesis_collects_only_the_nearest_visible_drop` to learn the spell from its book, miss, attempt a cast through an outdoor wall and collect the nearer of two drops. The successful cast charges 30 SP and updates the pack and item count. Check trap strength and original targeting distances separately.

## Abandoned Temple Sparks trap

D02 event 30 is an interval timer followed directly by four basic level-10 Sparks casts. No face or decoration in the installed BLV references event 30. The script has no proximity test, switch or persistent completion flag. MM6.exe 0x439ACC–0x439AEA copies the interval into the remaining and reset counts. The update at 0x43E8AF–0x43E92F counts elapsed units of 128 party ticks and reloads the full count before dispatch at 0x43E9C2. Ten units take about ten seconds during normal play. A time skip produces one volley and restarts the countdown.

MM6.exe 0x43F24A–0x43F3B4 spreads three projectiles per basic cast using integer angle steps. The indoor collision pass checks the party and then actors (0x462818–0x462855). The party check uses twice the radius from party.bin and the standing height (0x460030). A monster can intercept a map shot without taking its damage (0x431479). The direct hit passes a random target request at 0x4322AC. MM6 filters with 0x4876E0 at 0x432134, excluding sleeping or incapacitated characters, and skips damage when none qualify. OpenMM follows the executable for map spells. Sparks deals level plus two (0x432BDB), or 12 per contact before electrical resistance (0x4320EE and 0x47FF0B).

Installed regressions for F3 and D02 use scripted positions and the OpenMM simulation.

- `temple_timer_runs_without_interaction_and_restarts_after_a_skip` checks two ordinary deadlines and a late dispatch.
- `temple_sparks_are_silent_at_entry_but_still_fire` advances the clock from entry, checks all cast origins against the EVT axes, twelve sprite meshes and blocked sight. The volley expires without entrance audio or HP loss. On the chamber floor a descending spark hits one unprotected member for 12. A disposable checkpoint reload permits another volley.
- `temple_sparks_hit_one_active_member_and_stop_at_monsters` checks a high miss, a low hit, interception and no eligible recipient.

The tests do not compare a recorded play session, exact save phase, graphical output or speaker levels. OpenMM uses floating-point sweeps and sprite bounds for monster height.

## Sparks and bouncing objects

The installed DOBJLIST marks Sparks and Flare for bouncing. MM6.exe 0x4625B2 and 0x462EA4 apply gravity, 0x46293D and 0x462FE7 halve vertical speed and discard rebounds below 10. Run `sparks_rebound_without_impact_then_expire` for an indoor floor, outdoor terrain and six-second expiry. Slope response and partial-frame contact timing are approximate.

## Ice Blast

MM6.exe 0x45CAA6–0x45CB67 replaces object 3090 with seven copies of 3092 at speed 1000, advancing 45 degrees per shard. 0x45CB71 converts a shard to effect 3091 and dispatches damage. Run `ice_blast_splits_on_contact_and_only_shards_deal_damage` and `installed_spell_missile_and_impact_graphics`. Compare crowd hits and wall contact points in live play.

## Fan spell trajectories

Fire Blast at 0x423B8F–0x423BC7 converts 60 degrees to 341 MM6 direction units and divides by one fewer than the shot count. The loop at 0x423CAE–0x423D2A starts at −170 and adds the integer step. Seven shots therefore end at +166. Basic Poison Spray bypasses the division at 0x4251E2–0x425236. Fire Blast takes party yaw and pitch directly. Sparks, Poison Spray and Shrapmetal use the target direction or the fallback view at 0x42276C–0x4227C1.

The installed test `fan_casts_keep_the_native_arc_across_masteries` checks shot counts, actual launch angles and heights for all twelve combinations with no target. Fire Blast, Sparks and Poison Spray start 64 units above the feet, Shrapmetal 96 (0x423C18, 0x424532, 0x425136, 0x4252A4 and 0x4294E0). `fire_blast_keeps_camera_pitch_while_other_fans_aim_at_the_target` checks direction selection in isolation. Compare live target selection and overlapping hits in a paired run.

## Outdoor spell trajectories

In MM6.exe the player shower paths at 0x423D39 and 0x424AB3 use a 2048-unit fallback and vary the launch height by a roll under 1000 above 2500. Death Blossom uses one third of standing height and a 45° pitch at 0x426615–0x4266B7. Check meteor deflection in VI at 0x45C984, 0x463629 and 0x46375D. OpenMM integrates gravity continuously within each frame and tests the straight segment between positions.

Run the installed tests under `projectile::outdoor`. `outdoor_spells_launch_without_targets_and_burst_on_terrain` casts all three into empty space at Normal mastery over flat ground. `targeted_meteor_glances_off_before_ground_damage` keeps the vertical meteor, moves it just above a target and checks that damage waits for the terrain impact. `native_damage_rolls` checks shot counts and indoor restrictions at all three ranks. Paired live footage, building collisions and exact frame timing remain unchecked.

## Armageddon countdown

0x4299E1–0x429A73 checks location, a mastery limit of one to three daily casts per caster and one shared countdown of 256 ticks. 0x401857–0x4019B9 resolves Magic damage on expiry, skipping petrified and paralyzed actors. Run `armageddon_is_shared_persistent_and_map_local` and `armageddon_spends_mana_now_and_hits_after_two_unpaused_seconds`. The session stores pending damage.

MM6.exe rolls yaw and pitch offsets from −8 to +7 at 0x4017EC–0x401830 and selects alternate palettes at 0x46B760 and 0x46B8F0. OpenMM shifts the projection so saved facing stays stable and approximates the palette with a red viewport overlay. At 0x429A89–0x429B1C the game launches 50 copies of object 4070 from 16 units above the ground at speeds of 500–999. Spell 98 selects sound 18090 (9armageddon02) at file offset 0xC29A4.

The installed casting test checks the sound event and archive load, rock frames and count, paused projection and cleanup at impact. Compare tint, motion, audible timing and turn-based play in a paired live run.

## Shrinking Ray visuals

The billboard paths at 0x433D63–0x433D91 and 0x46B576–0x46B5A4 divide scale by the active shrink power. Run `shrinking_keeps_feet_and_pick_bounds_aligned_then_restores_the_quad` to check vertex positions and mouse bounds at all three powers and expiry. Physical collision stays unchanged.

## Spell power and timing

- MM6 0x4227E1–0x422B4E and 0x47D5A0 apply one intact school enchantment, then one school-family artifact. Each adds half of current power rounded down. Morgan covers elemental spells, Igraine self magic and Guinevere Light and Dark. Apprentice, Mystic and Spell Master add 2, 3 and 4 once per profession at 0x422B54. Run `school_items_stack_in_order_once_and_ignore_broken_links` and `casting_bonuses_and_free_minutes_keep_mastery_and_base_costs`.
- At 0x422BFE Light magic is free throughout 12:00 and Dark magic throughout 00:00. The quick key prechecks the base price at 0x42B1D1. Cast Create Food directly from the book with zero mana at 11:59 and 12:00. Only the latter should consume recovery. Run `noon_waiver_precedes_the_mana_check_and_keeps_recovery`.
- 0x426903–0x42693B rolls Healing Touch with two three-sided dice. Healing Touch, Create Food and Dispel Magic subtract effective power from recovery (0x426943, 0x428641, 0x428801). Divine Intervention subtracts five times power (0x4290CC). 0x425CF3 floors recovery at zero. Run `healing_touch_rolls_two_dice_and_power_reduces_recovery`. Live timing comparisons remain open.

## Spell impacts and portrait effects

- For MAGIC-04, MM6.exe 0x4318F3 checks the family on impact. In `destroy_undead_casts_at_living_targets_but_does_not_hurt_them` the caster spends 40 SP in five layouts. A living blocker stops the shot unharmed. Moving it aside or behind the skeleton lets the skeleton take damage. Each target alone gives the same respective result. Native targeting and recovery still need live comparison.
- `direct_missiles_use_the_native_launch_height` checks Fire Bolt at one third of standing height and Acid Burst, Blades, Flying Fist and Toxic Cloud at half height. Shrapmetal also uses half height in the fan test.
- The MM6 portrait overlay calls to 0x4358F0 select one of three sparkle variants. Check Cure Weakness on one portrait with `casting_validates_mana_recovery_and_target_before_charging` and all four portraits with `intervention_restores_healthy_maxima_and_daily_casts_reset_at_three`.
- `shrinking_ray_speeds_up_actor_sounds_only_while_active` checks playback rates of 1.5×, 2× and 2.5× and the return to normal at expiry. Compare pitch and duration by ear in live play.
- `telekinesis_keeps_the_chest_origin_for_trap_damage` triggers the same D01 chest at 800 and 1600 units. Only the nearer blast reaches the party. OpenMM uses the [delayed chest trap](#delayed-chest-traps) distance check.

## Area spell targets

MM6.exe 0x42416F, 0x428C4E and 0x4297FB call 0x45BE00 for up to 100 visible actors below 4096 units of view depth, including bystanders. OpenMM approximates sprite visibility with camera projection and sight rays, taking nearer actors first. Compare partially visible targets and crowded scenes in live play. Run `visible_spells_burst_once_per_actor_within_depth` for Inferno, Prismatic Light and Moon Ray. The installed object list has Prismatic Light art at 8070/8071, so OpenMM uses burst 8071 despite the executable’s missing 8060 object.

0x430CD3 calls 0x409170 to exclude removed, dying, dead, petrified and paralyzed actors. 0x430D23 adds the actor radius, 0x430D53 rejects the exact boundary and 0x430DC2 checks sight from 50 units above the feet. Run `ring_of_fire_provokes_exposed_bystanders_but_respects_cover_and_paralysis` for player spells. NPCs behind a wall, outside the radius or paralyzed keep their health and disposition. Test terrain occlusion and other spell delivery paths separately.

## Startup movie interruption

MM6.exe 0x453441 checks -nomovie. At 0x4A6B45–0x4A6B80 the shared interrupt flag bypasses the rest of 3DO, JVC and MM6Intro. A second Wine launch still played the intro. At 0x457B93 the Ran once registry value sets bit 0x4000, checked at 0x430249 and written after startup at 0x4534DF. OpenMM creates a .ran-once file beside the config when the menu opens. A fresh config ignored A during MM6Intro and a subsequent launch accepted A during 3DO. OpenMM preserves independent skip_logo and skip_intro options. In separate live 960×540 runs, A during 3DO or MM6Intro went straight to the full-window menu. Borderless 2560×1440 checks also showed the intro, loading screen and outdoor HUD covering the display. The screen editor exposes the separate on_skip actions. Any-key support is an OpenMM convenience. Wine did not confirm the original key set. Audio was unavailable on the test device.

## Delayed chest traps

MM6.exe 0x41E667 chooses 811/813/812/814. The expiration path at 0x46398B checks eye distance ≤1024 and applies 5 plus map d20 rolls once before individual resistance (0x430A34–0x430A7E). OpenMM stores that roll at trigger time to preserve it across saves. Checks cover all four installed sprite sets, D01 reopening, a serialized mid-flight blast, one-time damage and the remote boundary. Unplaced EVT calls fall back to the eye. At 0x41E938 a failed attempt queues reaction 5 for the opener after 256 ticks. The check at 0x48688B suppresses speech when incapacitated. Tests cover the original speaker, delay and installed voice and face alternatives. Random sequence and side-by-side chest playback remain unverified.

## Projectile trail sampling

MM6.exe 0x462D0B dispatches ordinary, fire and line trails by DOBJLIST flags. The particle ring wraps at 100 and starts with 256–319 timer units at 0x43491C–0x434975. OpenMM uses descriptor RGB, a 32 Hz sampling cadence and approximate drift and shape. Tests check equal fireball spacing at 15, 60 and 144 FPS, ring reuse, D03 fireball damage and particle cleanup. Visual parity still needs a matched recording.

## Right-click inspection

The installed MM6 manual describes context help and inventory actions on pages 20, 23–24, 32–35 and 56. Static checks against the local MM6 executable and tables give the following rules.

- The handler at 0x4113C0 pauses the game timer at 0x411468. Release at 0x42FAC0 guards the resume. OpenMM preserves a pre-existing virtual pause.
- **Corpse inspection (LOOT-04).** At 0x411657–0x411683 the right-click handler passes an actor pixel to the monster panel without checking HP or Perception. Left-click on a dead actor in reach calls the search routine at 0x420B20. The headless test `inspection_picks_a_visible_corpse_until_removed_then_the_nearest_civilian` checks that the body takes priority until removal. A live comparison with the original is still pending.
- The monster panel at 0x41CE20 draws the actor, name, health bar and effects. At 0x41D271 it searches four inventories of 138 records for 0x1B3, the Horn of Ros. The numeric HP line at 0x41D2A3 depends on that check. The actor path accepts friendly and hostile actors. The 256×256 panel starts at y=40, 30 pixels beside the pointer. The bar at 0x417AB0 uses maximum HP clamped to 25–200 for width and changes color near 34% and 67%. OpenMM shows only current HP with the Horn.
- The item path at 0x41C440 starts at y=40 with a 384-pixel frame. The party summary at 0x41A560 uses a 400-pixel frame. Compare the Fancy Hat, Serena and Kayleen captures with the installed-data inspection tests and a Classic session. A private New Sorpigal run confirmed the named civilian panel on Marsha the Teacher, dismissal off the sprite, party details and an inventory item. A second test save confirmed inspection of a hostile goblin during combat. Exact sprite timing and long descriptions still need paired capture.
- Item inspection at 0x41C556 checks Identify and Repair against the item difficulty. Multiply the low six skill bits by one, two or three according to mastery. The profession lookup at 0x467F30 supplies specialist overrides.
- Mixing at 0x410A40 uses the held row and clicked column in `USEITEMS.TXT`. See [potion explosions](#potion-explosions) for the four accident tiers. Recipe notes use the product ID minus 110.
- The use handler at 0x459040 covers drinks and scrolls. Scrolls use spell ID minus the item offset of 199 and Master rank 5 at 0x45973C. Items 228 and 278 are excluded. OpenMM leaves unsupported spells in the pack. Rest calls 0x484520 at 0x484D83 to clear temporary bonuses.

Run `cargo test -p openmm -p openmm-data --lib inspect -- --include-ignored` with installed data. Check targeting and occlusion, the fourth inventory, pause ownership, text tables, saved item flags, recipes, accidents, rest, cross-character potion use and scroll consumption. For manual comparison, hold right mouse on a monster during an attack, move across shop and spellbook entries and compare the selected character's quotes, conditions and remaining effects. Layout, animation timing and individual explosion rolls still need side-by-side comparison.

## Worn gear bonuses

MM6.exe 0x482EAA scans sixteen equipped links, skipping broken items. 0x4831BD compares STDitems indices before checking SPCitems. 0x482F44 handles artifacts and relics separately. 0x47D8B5 uses selector 4 for Accuracy at +0x28 and 0x47D8D5 uses 5 for Speed at +0x24. Selectors 10–13 cover Fire, Electricity, Cold and Poison. The Magic selector 23 falls outside the dispatch. Special 25 adds five levels at 0x48332E.

Run the inventory equipment bonuses tests and equipping_and_stowing_arthur_refreshes_maximum_health_without_healing with installed data. Check that the HP and SP limits, armor and resistance rolls change immediately with intact gear. Save and reload with a broken ring and a second ring in the backpack. Only the remaining equipped records should contribute. Compare the resulting combat rolls and the timing of maximum changes in a live original run. Passive regeneration and weapon procs need separate checks.

## Potion explosions

Pick up a potion and right-click another in the same inventory. Both ingredients are consumed on an accident. Only the mixer is hit. The three damage branches at 0x410BEE, 0x410CBF and 0x410D9C pass fire damage to 0x47FEE0 before any extra gear rolls. Fire resistance can reduce the hit. Normal wound rules still apply, including unconsciousness, death and armor damage.

| USEITEMS.TXT | Example held + target | Before resistance | Extra breakage |
| --- | --- | --- | --- |
| E1 | 164 + 168 | 10–20 HP | None |
| E2 | 164 + 170 | 30–100 HP | One roll |
| E3 | 164 + 178 | 50–250 HP | Five rolls |
| E4 | 170 + 178 | Eradication, HP and SP set to zero | All eligible gear |

At 0x410970 the game scans all 138 records for IDs 1–134. Rolls can select broken items and can repeat. The E4 path writes condition 16 at 0x410E88 and passes zero to the breakage routine to select every eligible item.

Each accident plays DSounds 8 (`fireBall`), queues UI message 113 and creates impact 1051 at a distance of 64 from the eye. OpenMM closes the character sheet and uses a visual impact without a second damage pass. The damage handler requests reaction 24 on HP loss. Mixing requests reaction 17 on failure or 16 on success. The footer reports the mixer and the actual HP loss or eradication.

Run `cargo test -p openmm -p openmm-data --lib potion -- --include-ignored` and the inventory tests above with installed data. Check the impact timing and voice overlap against the original manually.

## Classic outdoor lighting

MM6.exe 0x47B910 uses integer hours and minutes. Darkness goes from 60/60 to 0/60 between 05:00 and 06:00, stays zero until 20:00 and reaches 60/60 at 21:00. 0x46A1B2 and 0x47C120 refresh the sky table on minute changes. 0x457FF8–0x45803F stores RGB endpoints for day and night. 0x46E9F0 interpolates the bytes and fills a 200-entry gradient. The night branch at 0x47A4E1 can select that gradient at 0x4728D0 or a texture. OpenMM uses the gradient at night, the map cloud texture by day and a continuous blend through twilight.

Run `installed_classic_sky_colors` with ignored tests enabled, `classic_uses_whole_minutes_across_twilight_and_clock_jumps`, `classic_water_takes_priority_over_file_and_cli_opt_in` and `reflective_water_shares_terrain_geometry_and_only_masks_land`. Check the New Sorpigal pier with reflections requested at 05:30, 06:00, 12:00, 20:30 and 21:00, then switch Classic → Modern → Classic without reloading. The checks cover OpenMM renders and static evidence. Native palette quantization, night distance shading, gradient placement, daily sky selection and paired original captures remain open.

## Rest and illness

In the installed MM6.exe, monster attacks set independent onset times for poison (slots 6, 8, 10) and disease (7, 9, 11) at 0x481269–0x481481 and 0x4814CD–0x481571. Another hit of the same severity preserves its timestamp. Bottle poisoning at 0x4590D2 does the same. A stronger attack can add another severity. I found no clock-driven promotion or ongoing illness damage in the periodic equipment pass (0x487B49–0x488040) or daily update (0x4881C4–0x4883C5). The one-HP drain at 0x487FBA depends on equipped item 415 (0x487BC4), and missed meals can separately cost HP.

Cure Poison (0x42800D) and Cure Disease (0x428288) each use 180, 10800 or 259200 seconds per Body Magic point for Normal, Expert or Master. The conversion at 0x42807F and 0x4282FA multiplies by 128 and then by 1/30, giving 256 ticks per game minute. Each tier must have begun strictly after the cutoff (0x484840). At Expert level four the spell reaches back 12 hours. An older mild case can remain after a newer severe case clears.

Run `illness_cures_scale_per_skill_and_check_each_severity_separately`, `illness_from_a_bottle_keeps_the_first_tick_until_cured` and `waiting_with_food_does_not_progress_illness_or_drain_vitals` with installed data and ignored tests enabled. They cover the exact cutoff after a reload, repeated exposure and waiting through two mornings with food.

Use `severe_disease_changes_vital_limits_before_and_after_a_checkpoint` to check a condition applied by EVT, a refill to the reduced limit, reload, cure without free healing and another reload. Equipment, broken armor, training, timed effects and scripted changes use the same live calculation as restoring a save. Current HP and SP are preserved on a limit change.

At 0x484D83 a completed rest clears the secondary modifier fields, including temporary attack, damage and HP/SP bonuses at character +0x1570 through +0x157B. At 0x484DC4 sleep, weakness, fear, drunkenness and unconsciousness clear before choosing the primary condition. Endurance is scaled at 0x484F16 and the spell point limit computed at 0x484FFB. Poison or disease then divides the resulting vitals by two, three or four. Check the same limits on reload and after temple treatment.

Run sleep_removes_temporary_combat_modifiers_without_erasing_age_or_adjacent_fields and sleep_uses_remaining_illness_for_maxima_before_dividing_vitals with installed data. A level ten paladin aged 25 with base Endurance and Personality 20 wakes with severe disease, 7/28 HP and 7/28 SP.

## Real-time clock

At 0x420EC0 MM6.exe calls GetTickCount through 0x4B9080 and converts milliseconds to 128 Hz. 0x453B01 updates the timer at 0x4D5180. During normal play 0x453B50 calls 0x4880A0, which adds the delta at 0x4D519C to the 64-bit time at 0x908D08. 0x4880E4 multiplies the tick count by the float at 0x4B9374 (0.234375 game seconds per tick). This gives 256 ticks per game minute and 48 real minutes per game day.

Run `native_real_time_preserves_half_minutes_and_calendar_jumps` for one-second deltas, sub-minute reload, explicit calendar jumps and midnight. This verifies clock units, not the turn-mode and resting paths or wall-clock behavior under stalls.

## Linux desktop sound

On a host with PipeWire running and an installed but inactive ALSA PipeWire configuration, `wpctl status` showed both OpenMM channels connected to the default HDMI sink during live intro playback. The Linux startup fallback applies only to this process and leaves explicit ALSA configuration alone. No system mixer settings are changed.

## Original game under Wine

`just run-og` starts Proton 11.0 without asking. If that build is missing it uses system Wine, then Proton Experimental. `--choose` shows a menu of installed builds that contain Wine, `--proton "Proton Hotfix"` or OPENMM_PROTON selects one by name, `--list-protons` prints the names, and WINE bypasses Proton. Each build has its own prefix (`~/.wine-mm6-proton` for Experimental, `~/.wine-mm6-proton-<build>` otherwise). If gamescope is installed, it scales the native 640x480 desktop to fullscreen. Its cap_sys_nice capability strips LD_LIBRARY_PATH, so the launcher passes that variable to Wine again. Otherwise OPENMM_OG_DESKTOP changes the desktop size.

The launcher clears NoDefaultCurrentDirectoryInExePath. Wine honors it, cannot find MM6.exe in the working directory, and exits with status 0 after a few seconds. Run `python3 -B -m unittest discover -s scripts -p test_run_og.py` for the selection and environment checks.

Flatpak Steam builds use the matching i386 runtime. Set OPENMM_PATH_MM6 to the game root and WINEPREFIX to an isolated directory. Run `scripts/run_og.sh --isolated -nomovie` to skip startup and keep a private copy under TMPDIR. Quick Start can replace data/new.lod even if Saves is separate. The launcher prints the directory to retain for follow-up checks or remove after exiting. The supplied 32-bit PulseAudio client needs its private pulseaudio library directory. Avoid applications holding the output device directly. An earlier failed DirectSound reopen (8889000f) ended in MSS32+0x130b.

With intact GOG DLLs and two live PipeWire streams, loaded Warlord's Fortress and entered turn mode. A fresh prefix using the launcher also loaded New Sorpigal save004. In both, S fired Toxic Cloud down an empty sightline. Music and effects were routed to the desktop HDMI sink. This checks live playback and the free shot, without establishing exact audio balance or combat parity.

## Dungeon door audio

On Windows VI b804fda03f56, 0x4603EC indexes the installed door sound table by MapStats row. Both directions request the base sample while moving and the next sample at the endpoint (0x46046B–0x460547). The first vertex offsets locate the sound (0x48F2EE–0x48F384). The mixer keeps an identical sample on the same door and replaces it at the stop (0x48EDB2). The native update clears the transient silent-move bit at 0x460775. OpenMM starts sound only on live motion, skips restored poses and honors the map's NoSound flag. The latter is a conservative choice. The examined motion loop directly tests only the transient bit.

`door_events_move_the_same_barrier_for_bodies_and_rays` checks both directions, repeated requests and a restored moving panel. `world_sound_pools_preserve_ties_and_reuse_finished_slots` covers replacement. With the installed game, `dungeon_door_origins_use_installed_panels_and_ignore_silent_ones` checks the first panel of D01 and D02 and a staged silence flag. `dungeon_door_samples_decode_for_both_opening_dungeons` decodes both samples for each map. These checks do not compare live speaker volume.

## Building audio

MM6.exe requests sound 6 at 0x43E0DA after successful entry and sound 7 at 0x42BD03 after the exit handler. The movie record supplies the type at byte 12 and sound group at byte 13. At 0x43C71C–0x43C7A5 guild membership and route availability affect the greeting, and houses 204–550 trigger reaction 84. The owner line uses 30000 + 100 × group + slot.

The purchase path at 0x4A5164 calls the gold deduction routine at 0x487680. It requests sound 200 (`gold01`) at 0x4876C7. Sales at 0x4A54B0 and bank withdrawals at 0x49E627 call 0x487630, which requests the same sound. Deposits at 0x49E79E use the deduction routine. The house audio tests check one coin sound per purchase, silence on inspection and repeat attempts against empty stock, and replacement or muting through RON.

The shop refusal paths at 0x4A5053 and 0x4A520C use slot 2. At 0x496310, types 1, 2 and 4 use slot 4 after trading. Without a trade they use slot 3 only above 10,000 carried gold and queue reaction 80 for a capable party member after 384 ticks. Types 3 and 22 use slot 3 after trading. Type 23 uses slot 3 on exit.

`house_audio_follows_service_result_and_active_portrait` checks the active member on deposits (81 at 0x49E7C4), coach and ship departures (71 and 72 at 0x49D92F). Travel plays owner line 2 on departure and 3 when short of gold. The temple plays line 2 on insufficient gold (0x49DFB7 and 0x49E148). A successful donation triggers reaction 83 and a text reply. Training uses line 3 for missing experience and 4 for missing gold.

Run `cargo test -p openmm -p openmm-data --lib house_audio -- --include-ignored` with installed MM6 data. The tests dispatch an open and closed shop visit through the audio player, decode the door, merchant and party clips, cover the gold boundary and check that nested dialogue does not repeat the greeting. Compare mix levels and timing on an audio device during a live visit.

## Party launch positions and blast cover

In New Sorpigal save004, pressing 4 then S produced a right-side Toxic Cloud in MM6 and a centered cloud in OpenMM before the correction. The jump table at 0x42A9F4 and branches from 0x42A7B5 to 0x42A85E apply lateral offsets of −24, −8, 8 and 24. Tests check pitch-independent position and heading. Falling barrages keep their own origins.

0x45D99C increments the spell's base sound ID on impact. The tests resolve 15 impact descriptors in DSOUNDS and check the location and single sound event from a D03 fireball. The party range check adds 32 at 0x430BBE, followed by eye-to-impact visibility at 0x430C02. Player and trap blasts now use the same test for walls and floors. Vertical range is approximated from eye height. Exact sprite size, timing, weather and damage parity still need comparison.

### Active portrait

MM6.exe reads the active player at 0x496C90 for a lesson and again at 0x49699A on acceptance. Guild enrollment grants all four awards at 0x496AAD. Training selects the player at 0x499D36 before reading the hall ceiling at 0x499DE5.

- Open an expert lesson, switch between eligible and ineligible characters with Tab or a portrait, then accept once. Check the packed skill and gold in the save with `changing_pupil_refreshes_an_open_lesson_before_acceptance`.
- Train two characters in the same visit, change packs while selling, then enter 14 at the bank. Check `cycling_portraits_preserves_training_visit_pack_and_bank_entry` and `building_variants_share_the_live_panel`.
- Check an unconscious character at the hall and the temple with `incapacitated_portraits_can_receive_treatment_but_cannot_train`. MM6 calls the condition check at 0x49A211, centers the offer at 0x49A3EF and reports earned points at 0x49A05A. `npc_reply_reflows_the_shipped_screen_and_preserves_choice_targets` renders the wrapped XP message with the installed font and checks its vertical position.

### Temple blessings

At 0x43C445 MM6 clears four donation counters on entry. 0x49DDF7 compares the active member’s previous count to day modulo seven. Effective reputation strictly above 200, 400, 600, 800 and 1000 adds spells 50, 12, 83, 85 and 94 respectively at Master rank and level one plus the weekday. The Baa penalty follows this check. `temple_rewards_use_each_donor_and_survive_party_roundtrip` checks payment, selection, reset, duration and the saved buff records.

### Tavern drinks and tips

0x49F45C charges one gold, sets the MSB-first house bit at party.bin + 0x180, and rolls reactions 68 or 69 with a chance of drunkenness or a 5–10 attribute bonus. 0x49F716 requires that bit before a one-gold tip. 0x43BC20 uses the one-based Games.lod directory position for NPCNews. Reuse the byte at 0x183 plus the tavern index. OpenMM resolves wrapped indices within the region and excludes the zero sentinel. `tavern_drink_unlocks_one_regional_tip_and_survives_reload` and `tavern_flags_and_news_are_distinct_and_roundtrip` verify regional selection, payment, outcome branches and save bytes.

### Guild skill visibility

MM6 0x49C221 and 0x49CA81 skip unknown-to-class and already acquired skills, zeroing disabled hit regions at 0x49C23D. OpenMM retains stable command numbers and reflows visible rows. `guild_hides_known_and_forbidden_skills_and_rechecks_after_payment` checks switching from knight to sorcerer, a packed expert skill, spell browsing, repeated purchase and party.bin.

### Shop refusals

MM6 0x4A55BF and 0x4A576F check service flags before merchant acceptance. Keep refused items visible and issue reactions 76 or 79 without charging or removing them. Exercise shop_rejections_leave_backpack_and_gold_unchanged and verify the updated item after repair or identification.

### Promotion objectives

Run `cleric_promotions_distinguish_relic_from_restored_temple`, `paladin_promotions_return_the_escort_and_consume_proof` and `archer_promotions_require_all_six_towers` with ignored tests enabled. The cleric case hires NPCs 274 and 284, checks Free Haven event 19 with one and both builders and verifies the native profession removal at 0x44217E. Temple of the Sun event 13 gives item 434. Free Haven event 19 consumes it, clears Q188 and sets Q108 before GLOBAL event 38. Silver Helm Outpost event 56 recruits NPC 11 and records Q171. Six outdoor switch scripts test item 486 and Q156–161. The test still supplies the tower key and dragon proof directly. These are scripted checkpoint tests, with no navigation or combat simulation.

### Live trainer requirements

The event comparisons at 0x4402CB–0x44031F and master trainers at 0x496DEB and 0x496E82 call the same current stat functions. At 0x47D960–0x47E262, age scales the base before the primary condition, truncating twice. The rows at 0x4C2844 and 0x4C27B4 store Accuracy before Speed. Apply flat bonuses, equipment, active spells and hired Luck professions afterward. Light and Dark compare effective reputation including hirelings (0x496FAF and 0x496FCD). The fame check at 0x49709D uses the same wrapped total as Quick Reference.

Run `sword_might_counts_an_active_spell_but_not_an_expired_one` and `mace_master_rechecks_might_at_payment_and_saves_only_one_lesson` with ignored tests enabled. Check a temporary point of Might at the New Sorpigal sword and at the Master Mace fee prompt. Repeat after expiration and reload. Combat-derived stats and hit point recalculation require separate comparisons.

### Speaker eligibility and regional news

MM6 0x419774, 0x4197AA and 0x4197E6 test profession, recruitment and news separately. Compare the same conversation after a portrait switch and after loading. Fixed NPCs keep the full news slot at npcdata.bin + 0x38 per record (0x43BC20). Generated residents use a stable selection by identity and region. See npc_news_roundtrips_full_slot_without_touching_topics and npc_dialogue_rebinds_advice_and_preserves_script_replies.

Check a disabled speaker at a shop and tavern (0x49A856, 0x49EDE2), then switch back to a capable character. Keep temple treatment available. The travel tests advance elapsed time across 1500 ms for a coach and 2500 ms for a ship (0x49D93E, 0x49D958). Repeated input during the passenger line must result in one charge and one map event.

## Classic weather

The installed MM6.exe at 0x47C29B–0x47C38F indexes 15 outdoor maps by row
and column and compares a roll modulo 100 with cumulative probabilities
at 0x4C1F18. Light fog spans 4096–8192 units, medium 0–4096 and thick
0–2048. The outdoor daily check at 0x4881C4 calls this routine at 0x4883D3
when crossing 03:00. Overland arrival calls it at 0x42C248. The native
loader at 0x47BC49 reads the fog bit and ranges from the DDM visit record.

On base b7e713d the Classic profile always chose clear and the console
changed the profile to Custom. The Advanced selector now offers two styles.
`weather_style_never_selects_a_condition` checks both directions and rejects
conditions. `weather_rolls_and_saved_ranges_respect_map_and_dawn` covers
thresholds and restoration. `installed_weather_table_varies_across_outdoor_maps`
checks the executable table. `classic_weather_restores_map_fog_after_console_override`
checks the camera on a staged New Sorpigal fog day before, during and after
a temporary clear override.

OpenMM derives a stable roll per campaign, map and period. It does not replay
MM6's exact random stream or reroll a same-period return to the same map.
The imported current-map record survives in the OpenMM session. Native DDM
weather writeback and paired visibility captures remain open.

## Advanced preferences

Advanced is an OpenMM addition. The menu uses the installed calendar art and Book font in an egui overlay. `advanced_keeps_the_existing_menu_camera` checks the open action, `catalog_matches_serialized_settings` compares the catalog with persisted configuration keys and `welcome_saves_only_chosen_preferences_in_both_formats` checks partial TOML and YAML writes. `edits_apply_at_once_and_persist_after_a_quiet_period` checks live application, the write delay, invalid drafts and the write on close. `reset_applies_and_persists_defaults_but_keeps_the_game_folder` and `reset_restores_modern_defaults_except_game_folders` cover Reset to Modern. `presets_and_reset_wait_for_confirmation` covers cancellation. `presets_choose_their_tone_mapping_and_editing_it_leaves_the_preset` and `editing_an_option_classic_ignores_switches_to_custom` cover the switch to Custom. `sheet_offers_reset_and_done_but_no_save` draws the sheet at 640×480 and 1920×1080. For a live check, open Advanced at 1024×768 and 1920×1080, search for a key, change a value, confirm it takes effect and appears in the configuration file, then try Reset. Verify the title and window stay in place. `free_cursor_aim_ignores_hud_and_tracks_downscaled_targets` checks the center, an off-center target and HUD exclusion at two render scales. `classic_pointer_survives_overlay_and_map_changes` checks starting movement and temporary mouse look. Config tests cover saving, independent map boundaries and preservation of unrelated settings.

Classic defaults to running with a free pointer and smooth turning. These are OpenMM preferences. On 6ceb914 the preset disabled running and selected 16 steps. `presets_leave_independent_settings_and_draft_leaves_original` checks the pace and pointer defaults. `classic_defaults_to_smooth_turning_and_allows_stepped_turns` checks the selected overlay and switching between all three turn modes.

For a live comparison, select Classic, hold Shift to walk with the cursor free, hover a door and click it away from center. Check that the pointer stays visible after leaving. Repeat indoors and outdoors with F3, then compare the attack and inspection targets. Check the boundary lines separately with the debug HUD on.

### Stable agreements

After accepting Lady Fleise’s quest, check Price Fixing (NPCtopic 99) at houses 48–56, including on days with no departures. MM6 0x4992AA requires Q116 and a missing agreement bit (house + 99). Command 74 at 0x49D575 shows NPCtext 136 and records the agreement. Only the ninth unlocks Q117. The campaign test stable_reward_changes_on_the_31st_midnight now visits each stable, checkpoints midway and verifies both deadline rewards through GLOBAL.EVT. For the lake boat, see [transport](travel.md).

For fixed NPCs, regional_news_survives_a_checkpoint_without_replacing_quest_topics checks Maria’s saved news and quest topic in the same conversation.

## Combat keys and Space search

The installed MM6.exe initializes twelve keys at 0x44C7DF–0x44C859. The dispatch loop at 0x42AE47 uses the table at 0x42F580. Arrows test GetAsyncKeyState with 0x8001. X, Enter, S, A, Space and B test the low bit for a new press. This path does not establish a native held-repeat rate. OpenMM accepts keyboard repeat events in real time for A and S, at most once per frame. Exact repeat cadence on the original OS remains unverified. Character recovery still gates every attempt. Opening a menu or inspecting cancels repeat.

Key | Executable path | OpenMM behavior
--- | --- | ---
X | 0x42AFE3 queues movement 12 outside turn combat | Jump from the ground, including with a free cursor
Enter | 0x42B119 switches turn state | Toggle battle without also activating the world
S | 0x42B167 checks the active member’s byte at +0x152F and mastery cost at 0x4BDD70 against SP at +0x1418 | Queue a quick cast (0x19) or fall through to attack for no spell or insufficient SP
A | 0x42B24A queues 0x17 through 0x42B252 | Attack or shoot
B | 0x42B091 checks recovery and advances the action | Pass in turn mode
Space | 0x42B26C queues 0x194, dispatched at 0x42F382 to 0x45B8A0 | Search once per press. Turn mode currently restricts this to loot

The original scans every other pixel in a strip extending 50 reference pixels either side of center, sorts packed hits by depth and calls 0x421670 for a dead actor at 0x45BC45. OpenMM approximates this with the center ray and projected candidate points in the strip, using occlusion, sprite masks and a 512-unit reach. For fallen actors, Space samples the middle and ends of opaque runs from the bottom of the current sprite up. Thin or partially hidden objects and depth ties still need paired checks. Mouse and E retain precise aiming.

Headless regressions against 3c2cfe9 cover two input failures. With installed data, `space_searches_opaque_corpse_pixels_once` checks all five final Goblin facing masks. The previous three centerline samples hit padding on every one. A staged body behind a wall yields nothing, removing the wall allows one pickup, and a second press yields nothing. Native loot rolls and reload remain open under LOOT-04.

OpenMM controller checks on base `06ea846` use simulated Bevy button presses. West (Xbox X or PlayStation Square) previously used a single forward ray and failed the turn-mode search condition. It now shares Space's search. `gamepad_searches_opaque_corpse_pixels_once` repeats the installed Goblin check with West. The ground item test also uses West to take the second item below the crosshair. `gamepad_interaction_reaches_the_world_picker_once_per_press` checks the turn-mode search condition and excludes held buttons, East, South, inspection and attack. The jump test checks South takes off once while held and West stays grounded. Physical device mappings remain unverified.

The grounded X test checks 1, 16 and 150 ms launch frames and subsequent landing. At 1 ms the old floor tolerance cancelled the upward step. At 150 ms using only the final velocity lost the rise before the apex. These are OpenMM timing checks, without a paired native trajectory measurement.

Run `held_combat_keys_repeat_only_in_uninterrupted_real_time` and `free_cursor_allows_jump_takeoff_and_landing`. With installed data and ignored tests enabled, run `quick_spell_requires_a_readied_spell_and_enough_mana` and `space_searches_below_crosshair_once_without_enter_or_click_side_effects`.

### Gameplay regressions

Run `just gameplay` from the workspace with the installed MM6 data. Select `campaign`, `town`, `world` or `combat` to run a subset. For a machine-readable result use `just gameplay all --report results.json` with a new filename. The runner compiles the library tests once, resolves each scenario by its unique Rust name and runs it in isolation. Missing, ambiguous, failed and timed-out cases fail the run.

These routes drive headless systems, not screen coordinates. Goblinwatch opens checkpoints in three new processes so that only the save crosses those boundaries. Other scenarios can use seeded inventories and direct map setup. The victory test carries the same party into the Oracle and Hive. Standalone fixtures cover alternative endings and incoming fire. Later map visits still use scripted positioning.

### Combat and shop scenarios

The installed runner adds 40 cases to the previous 107. These include existing checks for interrupted attacks, chest traps, scrolls, party services and persistent quest rewards. Run each group with `just gameplay combat`, `town`, `world` or `campaign`.

- FIGHT-09 · `curing_weakness_in_flight_restores_the_full_arrow_roll` launches a bow shot with Weakness, cures the shooter before contact and replays the same impact with Weakness restored. Removing the armor roll isolates the damage change. The weakened result is half the cured result rounded down. This is a staged OpenMM check. The original-game comparison remains open.
- MAGIC-04 · [Five Destroy Undead layouts](#spell-impacts-and-portrait-effects) separate obstruction from immunity.
- D7/D8 · `purchased_weapon_can_be_sold_once_after_party_reload` buys the first weapon in New Sorpigal, serializes and reparses the party, then sells it twice from the same cell. The first sale pays the quoted amount. The second pays nothing. The rack stays empty and the pack loses the item. This covers the party record only. Compare a complete restart and shop visit in both games separately.

### Recovery and equipment readback

**K7/K8 regression setup.** On the Windows installation with MM6.exe SHA-256 prefix `b804fda03f56` and new.lod prefix `d9d2ec3acd76`, three template characters wore Recovery gear. At `421e775` the pass and pursuit scenarios assumed normal recovery and failed. Both now start with a fresh campaign. In the separate ring control, four delays start at three ticks. When a goblin becomes ready after two ticks, only the wearer is ready and wins the tie. Run `just gameplay combat`. The original game's interruption timing remains open.

**J8 / SAVE-03, staged no-action exchange.** Using the same installation, the [gear test](../../openmm/src/mm6/game/save/campaign_tests/gear.rs) started a fresh party and replaced the first portrait's gear. A seven-charge wand spent one charge before publication. A +7 Might ring occupied the first ring slot. The pack held a sword anchored at cell 0 with a continuation at 14 and another ring at cell 1.

A private test run retained the first checkpoint and loaded it in an isolated MM6.exe under Proton Experimental. After a native re-save in New Sorpigal, the clock had advanced 1,115 ticks. The independent [native reader](../../scripts/route_state.py) found equal inventory multisets, equipment links and located item fields for all four portraits, including modifier strength, charges, flags and footprints. OpenMM then imported the native save, resolved the wand spell, spent one more charge through the item API and reloaded a checkpoint with five charges and the ring bonus intact.

The permanent campaign regression exercises two OpenMM checkpoint loads. The cross-engine check above was a separate run. A reverse exchange, actual spell impacts, portrait transfers, hirelings and changed chests remain [J8 follow-ups](save-runs.md#j8-and-save-03--exchange-real-items).

### Native chest records

MM6.exe 0x46CDB9 and 0x48B3AB use 4204 bytes per chest. At 0x41E162 secondary cells store −1 minus the anchor index and 0x41E1C3 writes the one-based item slot. Run `native_chest_writes_only_selected_record_and_rejects_bad_links` and `imported_chest_and_actor_share_one_native_delta` with ignored tests enabled. The latter uses a copy of save000.mm6 and deterministic chest contents. It reads actor HP and remaining items directly from the rewritten OUTE3.DDM and checks the source file byte for byte.

Only available, supported imported deltas are patched. New campaigns and legacy entries without footprint data keep OpenMM session state. Original-engine readback on copies is still open.

## Character reactions

VI uses 0x488CA0 to select speech and portrait groups independently. With the reference installation, run `just mm6-preflight` and then `cargo test -p openmm --lib -- --include-ignored installed_reaction_variants speech_and_face keyboard_pitch_steps low_health_warning recipient_reacts inspect_potion weakness_reaction overland_cancel`.

The installed test visits 103 rows, including six empty ones, and checks initial frames, speaker identity and audio loading across all twelve portraits. Two duplicate DSOUNDS IDs would route different characters through the same cache entry. OpenMM uses the filename's portrait prefix to disambiguate these in memory. Three portrait and speech combinations lack samples in this installation. The debug log records the requested animation or expression, member index, speech, sound ID and group before condition filtering. A selected group can still be suppressed by a persistent condition.

| Action | VI executable observation | Control |
|---|---|---|
| Look up or down | 0x46434B, 0x464399 and 0x465A99 request 63 or 64 for the active member even at the pitch limit | Centering the view sends neither. |
| Take a direct monster hit | 0x431E2C–0x431E45 checks remaining HP after secondary effects and requests 48 at 1–5 HP | Zero and six are outside the range. The projectile path branches away. |
| Consume an item | 0x45908C–0x4596DE requests 36 for the recipient except for reagent 160. 0x459977 selects sound 210 for potions or 211 for reagents | Replaying a consumed item command does nothing. |
| Hand a book to an unskilled character | 0x459A98 requests 20 on the reader | The book stays with its owner. |
| Cast Raise Dead, Resurrection or Cure Insanity | 0x4270BA, 0x427329 and 0x427AB0 request 25 on an affected patient before checking condition age | No request if already weak or the relevant condition is absent. |
| Confirm travel without sufficient food | 0x42C192 and 0x42C1DB check each member for weakness after rest | Cancellation and supplied trips produce no weakness cue. |

See the [trigger audit](reactions.md) for individual callers, tests and open questions. The calls at 0x4A3EEB–0x4A41F1 cover street persuasion. The instrument selector at 0x459B3A routes items 461, 462, 475, 478 and 479 to sounds 218, 215, 219, 216 and 217 respectively, then requests reaction 93 at 0x459EA9. Timing of simultaneous voices and expression duration during speech remain unverified.

## Keyboard shortcuts

See [controls](../playing.md#controls) for the playable bindings. These checks cover static dispatch in the installed MM6.exe and automated OpenMM behavior. An interactive comparison of both games is still pending.

- WM_CHAR at `0x454553` calls `0x417F90` to find a button by its shortcut on the active screen. `installed_mm6_keyboard_bindings` checks the immediate key arguments at button construction sites in the installed binary. Run `cargo test -p openmm --lib installed_mm6_keyboard_bindings -- --ignored` with the original installation available.
- HUD `0x418743–0x418D2A` includes Tab, portraits 1–4, followers 5–6, Q/N/M/T, zoom, C/R and Z for quick reference. `0x4200E0` opens the active portrait. Ctrl in real time reaches `0x420178` and `0x48A470` to swap whole character records. Zoom doubles or halves at `0x42F39C/0x42F457` within 512–2048 outdoors and 256–4096 indoors.
- Shift reverses running at `0x42ADD5`. Ctrl changes horizontal arrows to sidesteps at `0x42AF20`. Home, Page Up and Insert at `0x42AE02–0x42AE2C` queue land, rise and descend. WM_KEYDOWN at `0x454592` handles F4 and Page Down/Delete/End. Indoor and outdoor pitch handlers `0x464308/0x465A21` use steps of 25 and limits of ±128 in a 2048-unit turn.
- Y at `0x42B00C` calls `0x4326A0` outside turn combat and requests reaction 65. OpenMM uses the 512-unit range for nearby non-hostile actors. Retreat paths and timing approximate `0x402FA2`.
- Character tabs S/K/I/A at `0x41FB11–0x41FC28`, rest R/D/H/M at `0x41D82E–0x41D911` and options R/N/L/S/C/Q at `0x42BF45–0x42C018` are screen-local. Spellbook Tab at `0x40CEA7` reaches `0x42CB53` to cycle studied schools. Space to ready comes from the manual. Menu, creation and continue/quit buttons are at `0x4507BF`, `0x452296` and `0x452EE8`.
- OpenMM retains F1 console, F3 mouse look, Ctrl+Home developer flight, Caps Lock pace toggle and direct E/I shortcuts. F3 no longer also saves. Dedicated confirmation screens at `0x419981–0x419B04` and `0x499957–0x499A22` still need matching popup behavior for Y/N/Space.

## Dungeon transitions

MM6.exe checks the house and icon bytes of MoveToMap at 0x43DE11 and
0x43DE1C. Either byte opens the passage dialog through 0x43A070. The
picture selects the panel and movie (0x43A12D, 0x43A1E2). The icon is
one-based in the table at 0x4BEFF8. The buttons appear at 0x43A39E and
0x43A3B5. The notice uses TRANS.TXT by house or a GLOBAL.TXT question
for leaving the current map (0x43A45A, 0x43A469).

The loading branch at 0x438C46 distinguishes loading.pcx from bardata.
The small frame starts at (80, 122) and its progress area at (174, 164)
per 0x439004 and 0x4390F9. MM6 fills 16 rows up to 113 pixels wide with
the framebuffer red mask at 0x9B1120. Check the solid fill with
`travel_progress_is_a_solid_red_strip`. OpenMM retains
UI images during travel. It does not capture the outgoing 3D framebuffer.

Run the installed-data campaign tests filtered by `dungeon_transition`
with `--include-ignored`. OUTE3 event 102 waits for confirmation before
changing the save and spawning in D02. Event 101 checks the Goblinwatch
key before showing the panel. D01 event 51 asks to leave. OUTE3 event 104
remains immediate. The `map_loading_captures_only_the_visible_panel_when_leaving_game`
test covers startup, save restoration and travel.

## Live menu comparison

Captured the installed GOG executable with Proton in a private 640×480 desktop and OpenMM on the same display. A private PipeWire sink allowed the original to start after an MSS32+0x130b crash. Use a copy of the game directory, a disposable Wine prefix, and an isolated working directory for OpenMM. A local data/Saves/autosave.mm6 shadows the original one even when OPENMM_PATH_MM6 points to a different copy.

Run `just visual original.png candidate.png --out report --tolerance 8` with Pillow and a new output directory. For a live pair use two unobstructed client rectangles such as `screen:0,0,640,480 screen:640,0,640,480` on a desktop that permits capture. Add `--region X,Y,W,H` to isolate a widget and `--max-changed PERCENT` to enforce a budget. A pixel differs when any RGB channel exceeds tolerance. Keep copyrighted data and capture files outside Git.

| Screen | Before | After |
| --- | ---: | ---: |
| Load (L) | 5.21% | 0.88% |
| New Game (N) | 53.30% | 4.01% |
| Create Party (N then C) | 18.85% | 6.86% |

These are single frame pairs. Controller focus, animation phase, first-run settings, palette conversion and text rendering can affect the result. The baseline Load frame had no selected preview. The final pair used the same Warlord’s Fortress autosave. The original highlights Autosave in yellow. The date appears below the weekday and time. On Create Party the original shows empty skills in cyan. Increasing Might turns the label and number green. Choosing Dagger makes the learned skill green and the available entry cyan.

### New Game and party controls

MM6 initializes the class and face roster at 0x485fd7–0x4861ac and starts with 50 points at 0x4848d8. See `installed_party_creation_defaults` for the six stat and skill rows at 0x4c2668 and 0x4c2694. The new game panel at 0x452c46–0x45321a uses the installed intro text and a 512×320 crop. The English MM6.exe build with SHA-256 prefix `b804fda0` calls music track 10 and narration 999. In an isolated Proton run the panel stayed still through 28 seconds, moved by 29.76 seconds and stopped by 61 seconds. The executable holds the first row for 29 seconds, then advances one pixel every 50 ms up to 580. OpenMM follows MM6.exe. `installed_prologue_playback` checks the installed narration, scroll position, music continuity into creation and teardown on return to the menu. Exact audio sync remains open.

For A1–A4 on the 14caedd baseline, use N, Escape, N, then Q or C. The native Create Party button opened on press. In creation, clicking a stat twice left the pool unchanged. Keypad plus and minus spent and returned points. Repeating an elective or trying a third left the choices unchanged. Removing the first moved the second up. Selecting the current class restored its base values and cleared electives.

For the custom comparison choose the bottom-right and top-left electives for each member. Spend 11, 18, 11 and 10 points on the first four displayed attributes of the leader. Confirm and compare the native opening save with the OpenMM creation result. Both this run and Quick Start matched all four names, faces, sexes, classes, stats, skills, HP, SP, learned spells and fixed item IDs. Random ring and reagent rolls were excluded. `installed_creation_controls` exercises the input sequence and allocation rules. The [custom restart run](#custom-party-restart) follows a different party beyond creation.

## Custom party restart

**A7 · installed regression.** `custom_party_survives_town_and_cold_restart` drives creation actions and Confirm, supplies four names directly, walks to Town Hall, obtains the key and selects the third portrait. A new process opens the checkpoint and checks all faces, names, classes, base stats, skills, the active portrait, the letter owner, the key and Janice’s next topic. This uses the checkpoint writer directly.

**A8 · live OpenMM, Linux Classic at 640 × 480, 28 December 2026.** On the branch based on `b3fe68a`, selected New and Create Party, changed all four faces, typed four names, selected eight skills and spent 50 points. Saved at the starting position through the menu. After restarting, loaded that slot, walked through the south gate to the fountain, selected portrait three and saved to another named slot. Restarted again and selected the town slot at (289, 285). The fountain view, four portraits, active third member, 200 gold and seven food returned. The native position changed from (−9728, −11319, 160) to (−9728, −7627, 160). The two saves matched on character identity, attributes, skills and all member fields in the [independent reader](save-runs.md#what-the-probe-can-see). The scorecard still needs a single automated menu run. Reuse this observation for the live opening route.

**UI-06 · wrong slot on load.** With Autosave selected and a five-letter name on row two, clicking (145, 285) left Autosave selected. Confirm opened the wrong party. Clicking the letters at (118, 285) worked. The text node shrank to its rendered width. Windows VI b804fda03f56 selects the title origin at 0x4509BC and 0x44E3F4, then creates seven 191 × 18 buttons at 0x44E640–0x44E76C. The first starts at (103, 258) with 20 pixels between rows. `load_rows_select_beyond_the_end_of_a_short_name` checks the seven rectangles and bindings. After the fix, clicks at (145, 285) and (289, 285) selected the intended slot. Row one at (288, 265) still selected Autosave. This is a static executable comparison and a live OpenMM check.

## Campaign pickups

**END-01, H7 and H8.** On the [examined MM6 edition](evidence.md), the installed headless run based on 902ab3a reached victory with all four members standing after 82 checkpoint reloads. The party equipped four rifles. Training and combat outcomes can vary. See the [pickup tracker](campaign-runs.md#campaign-pickup-tracker) for each remaining shortcut.

Run `just mm6-preflight --campaign` with the stock fixture. Then run the focused checks from the workspace root.

```sh
cargo test --locked -p openmm --lib -- --ignored quick_start_to_victory six_council_objectives_share_one_party longfang_proof queen_spider_carries_proof --nocapture
```

The previous run called corpse search directly and fired crystal and chest scripts by ID. The [pickup tests](../../openmm/src/mm6/game/save/campaign_tests/pickups.rs) now use the spatial index, current sprite masks, indoor occlusion and keyboard interaction. The Spider Queen search uses the walker's position. The Outpost, T7 and Longfang checks restore unsearched bodies, reject Space beyond reach, collect each fixed item once and verify removal and inventory on reload. These fights still start in melee range without retaliation.

Only the target crystal decoration is spawned in each prepared dungeon. Space must grant its item before reload. The repeat check calls the script directly. Indoor chests use E from a floor-supported view of a visible face. The harness selects the expected cell and uses the chest handler. Nearby camera placement omits the walk, party clearance and surrounding encounters. No live Classic, Modern or original-game playthrough is implied.

**LOOT-07.** During the Control Center check, Space selected chest 13 when the harness aimed near a face of chest 12. E also missed chest 8 from an unverified angle. Aiming along a ray whose first visible face belongs to the intended event and pressing E opened the selected caches. Compare the same player position and direction with MM6, first using Space and then a direct click. Record both targets, whether each was in reach and whether a second chest was closer in the search strip. This is an open targeting question. The tested route can proceed.

### Longfang and the Reactor

On the [English GOG build](evidence.md), MM6.exe 0x421CB0 checks the attack
roll against armor. Real-time melee recovery at 0x42A254 includes a 128/60
multiplier. MM6R's hit and recovery rules agree. In the staged **QUEST-06**
fight Longfang fell from 880 to 328 HP in one run before the former 500-second
cutoff. The party took no damage because this pickup test omits retaliation.
It now fails if a carrier takes no damage for 60 simulated seconds. The
attack cadence, recovery, death, corpse search and proof checks are unchanged.

For **END-01**, 0x4031F8 calls the inventory comparison for item 544.
The handler at 0x4401A9 checks character records and at 0x4401C4 checks
the cursor. MM6R's Reactor check also includes the held item. The old
pack-only check sent a living party to the losing ending and prevented the
Queen fight from starting. The victory test keeps the ritual on the cursor
through both bosses. Exit event 60 consumes it. Separate Hive checks cover
a backpack ritual and the losing ending without one. The installed headless
run reached victory after 82 reloads with four party members standing. The
Longfang check also completed the proof handoff to Humphrey.

## Council through Hive regression

Run `just gameplay campaign` with installed data. In `quick_start_to_victory` the Quick Start party completes the C15 walking route and hands its saved archive to the Council scenario. Award 54 must survive through victory. The party delivers Sulman’s letter, earns the six Council awards, gathers evidence, installs the four crystals, opens the Pyramid chests and exchanges the Third Eye.

After G77, ORACLE 3 opens house 170. The house checks quest bit 169 when listing and selecting the exit. 2DEvents points to map 50. The destination Party Start marker gives (-9280, 4160, 196) in game coordinates. SCI-FI 61 teaches Blaster. The route checks visible cache slots and available pack space, prefers rifles (65) over pistols (64) and uses the chest and equipment handlers. All four main hands must survive a reload.

The training limits at MM6.exe file offset `0xc3e80` are ten little-endian words (15, 60, 40, 65535, 20, 100, 200, 30, 80, 50). The route compares candidate halls and buys a level per eligible portrait per round. It checks the gold debits, unchanged XP, skill points and recovery through a reload. Skill sheet actions spend the points on Blaster. If rest or treatment is needed the party seeks an inn and then a temple. `expedition_pays_for_recovery_once` verifies that a healed party avoids a second bill.

The Devil’s Outpost and T7 carriers are staged at close range without retaliation. The Hive uses the installed geometry and both sides of combat. The party starts on the Reactor approach. At `0x403484` and `0x4034a1` the executable writes X 3328 and Y 25920. The Reactor death handler supplies that move. The party then strafes across the corridor while aiming at the Queen. Native checkpoints rebuild the bosses and check position, HP, recovery, deaths and XP. A wipe or timeout fails the campaign. The `hive_duels` report records whether each boss began an attack. Hits can interrupt attacks. The separate `hive_counterattacks_survive_windup_and_party_damage_reloads` case verifies windup and actual injuries against an idle party.

An installed Quick Start run reached level 35 and Blaster rank 20 for all four members, then won with four standing after 80 reloads. Later map travel remains scripted. [The ending movies now play through the decoder](#victory-movie-playback). The route records the Reactor summons but does not fight the reinforcement groups or navigate the whole Hive. Score parity remains open.

## Turn indicator comparison

The original Quick Start on Wine and an imported New Sorpigal save in OpenMM Classic were captured on separate 640×480 desktops. Enter showed a 22×41 hourglass at (434,306) followed by a 24×43 hand at (433,305). These are the visible bounds against a frame before entering turn mode. Both bounds matched in the new OpenMM captures. Repeated clicks on the original hand left the same portrait selected. B passed the turn. The prior OpenMM hand accepted a click as Pass.

MM6.exe loads the two DSFT groups at 0x42a610. The draw path at 0x435f33 tests flag 4 and uses reference coordinates (444,326). Frame lookup at 0x444130 shifts the timer by three. OpenMM uses the same timed sprite loader for the portrait rim and turn indicators. The readiness check waits for movement, recovery and combat flights. Exact phase timing, palette and world rendering still need comparison. Run `just gameplay combat` for the installed sprite sizes, input and counterattack checks.

## Weapon and cover checks

- The projectile table at file offset 0xbdbd4 maps slot 102 to object 590. Items 64 and 65 take priority over a bow when intact. Blaster shots roll to hit and use energy outside the six resistance columns. Check the installed weapon and projectile tests, including broken weapon fallback. Exact energy damage against a live original target remains unverified.
- MM6.exe 0x47e50b and 0x47e62f roll Master dagger criticals separately. The hand checks at 0x47e4b0 and 0x47e5ce and bow check at 0x47eb40 apply matching slaying effects. An arrow retains the rolled weapon bonuses until it hits a particular monster.
- `just gameplay combat` checks full-height pursuit clearance under rising doors. On outdoor maps, visibility, Reanimate, missile hits and blast cover share a terrain sweep with samples at most 64 units apart. The Moon Ray regression includes an enemy behind a ridge. These checks cover gameplay consistency. Visual comparisons of spell effects remain open.

## Classic party panels and map

Compared Wine and Classic Quick Start frames at 640×480 with `just visual`, region 8,8,460,344 and tolerance 8. Changed pixels fell from 31.37% to 13.01% on Stats and from 19.93% to 6.63% on Skills. These are individual captures including equipment and focus differences. Active portrait selection opens Stats. I still opens Inventory. Check that the selected tab stays lit after a second click and that both Awards arrows scroll.

The calendar uses the 28-day phase table at 0x4bc1dc read by 0x40eda8 and time labels from 0x40c540 and 0x40f04c. The outdoor book uses the six controls at 0x40d7f4–0x40da82, 512-unit pan and zoom limits from 0x438890–0x438a22. Discovery uses the two radii from 0x46e500 and a checkerboard fringe per 0x438775. The engine reads native outdoor discovery and persists it in checkpoints. Indoor exploration remains open.

At 0x438448 the map book selects a five-bit red mask of 15 or 31 using the UI clock at 0x4D51CC. The palette operation at 0x40A760 preserves the outline. The two New Sorpigal screenshots and live Classic captures have ten foreground pixels at red 123 or 255 and nine outline pixels at red 115. Press M and click both eye buttons to check zoom. The white HUD arrow should stay unchanged.

Open the book after the HUD has rendered. The map image must retain CPU pixels for masking after GPU upload. On the New Sorpigal Quick Start frame the 265×264 map area at (97,49) differed by 3.08% at tolerance 8. This region includes black, undiscovered terrain. The fringe pattern and terrain sampling still differ.


## New Sorpigal shop comparison

Run the original with `scripts/run_og.sh --isolated -nomovie`. Walk from Quick Start past the gate toward the fountain, turn to Traveler’s Supply and save outside. Load the isolated slot in Classic. In the English installation, house 42 has Buy and Sell (Global.txt 33 and 200). The original shows the proprietor and profession in blue and uses Arrus in the HUD hint strip. The dedicated equipment shops retain their separate services.

At 640×480 the right panel (481,0,152,353) differed by 18.42% before and 11.26% after the service and caption changes at tolerance 8. This sample predates the final eight-pixel action adjustment. Focus and hover differed. The exterior field of view, NPC placement and timing still need matching. Live comparison covered the town and shop. The dungeon route above used installed geometry and scripts.

## Chest HUD and defeat recovery

The chest draw call at MM6.exe 0x41000A enters 0x41EA30. It loads
`chest%02d` and draws to framebuffer offset 0x2810 at 0x41EB13,
which is (8, 8) at 640 pixels per row and two bytes per pixel.
The HUD draws the compass at 0x417E16 and the map separately at 0x43524C.
OpenMM keeps these bindings in the persistent HUD when opening a chest.

After defeat, 0x453EA6–0x453ED5 sets the return position and heading.
The comparison with `oute3.odm` at 0x453EF3 jumps past loading to
0x454095 when already there. Otherwise 0x453FA4 passes 1 to 0x438C30,
selecting `loading.pcx`. Ordinary travel passes 2 at 0x43DE83.

Run `chest_keeps_the_hud_map_without_world_controls` and
`map_loading_captures_only_the_visible_panel_when_leaving_game`.
With installed data, include ignored tests for
`defeated_party_waits_for_the_movie_and_returns_exactly_once` and
`map_arrows_follow_player_on_hud_and_in_book`.

## Classic frame review

[Compatibility map](coverage.md) · [Capture procedure](#paired-route-comparison)

Reprocessed two historical GOG versus Classic route folders (`verified` and `paired-run`, December 27). The original capture revisions were unrecorded. These measurements predate the current shared rendering code. Only New Sorpigal used independent starts. MM6 loaded OpenMM exports elsewhere.

Run `just mm6-review ROUTE --out NEW_DIRECTORY`. The table uses the later run, tolerance 8 per RGB channel at 640×480. Scene covers (8,8) with size 460×344. The minimap rectangle includes its frame. Controls cover the right panel below the map. Mean luma is Pillow L on the scene, range 0–255. Regions are diagnostic samples and do not partition the frame.

| Checkpoint | Scene changed | Scene luma MM6 → Classic | Minimap changed | Controls changed |
| --- | ---: | ---: | ---: | ---: |
| New Sorpigal | 89.2% | 68.3 → 69.4 | 36.9% | 0.3% |
| Janice key | 95.0% | 64.6 → 62.2 | 43.5% | 0.3% |
| Goblinwatch | 99.1% | 107.0 → 19.2 | 25.3% | 0.3% |
| Vault code | 95.9% | 96.1 → 54.3 | 25.3% | 0.3% |
| Janice reward | 96.3% | 72.7 → 62.2 | 43.5% | 0.4% |
| Castle Ironfist | 86.9% | 64.6 → 66.1 | 66.3% | 0.4% |

In the earlier run Goblinwatch luma was 107.0 → 17.7 and the Castle Ironfist minimap also differed by 66.3%. Check the effective camera, animation and discovery before attributing differences. Run `python3 -B -m unittest discover -s scripts` for tool regressions.

## Paired route comparison

Run from the repository root with an empty output location outside the game installation. Set `OPENMM_PATH_MM6` to the GOG folder containing MM6.exe and data. A local checkout with data/mm6 also works. Keep these outputs local because they contain saved parties, installation paths and captured game art.

```sh
just route-diff live target/route-run
just route-diff export target/route-saves
just route-diff compare target/route-run/original target/route-run/openmm target/recheck --require-frames --tolerance 8
python3 -B -m unittest discover -s scripts
```

The live command needs Linux, Sway with Xwayland, grim, PipeWire with its Pulse server, WirePlumber, libxkbcommon, Pillow, a working graphics driver, and Wine or a Proton build supported by `scripts/run_og.sh`. Set `OPENMM_PROTON` to select a build. Allow space for a disposable installation and Wine prefix. Input targets private headless seats. Wine uses `--isolated` with gamescope disabled. The Classic client uses its own working directory and local save slot. Use `--binary` to select an already built OpenMM client.

OpenMM walks the headless route, exporting the following native files in order. The original starts its own Quick Start for the first pair. For the other five pairs, it loads each exported file and saves again through the MM6 menu. This tests readback and presentation. It cannot verify whether playing the same quest in MM6 would generate the same rewards or door states. For an independent run, supply separate directories with matching names to `compare`.

| Stem | OpenMM checkpoint |
| --- | --- |
| new-sorpigal | Quick Start before movement |
| janice-key | Janice has given the key |
| goblinwatch | D01 entry before descending |
| vault-code | After collecting the code and returning to the stairs |
| janice-reward | First hand-in, before accepting the next quest |
| castle-ironfist | Arrival by coach on outd3.odm |

The standalone parser reads header.bin and party.bin. Open `diff/index.html` for linked frame pairs and heatmaps. Check `diff/report.json` for raw values, per-field differences, scene and HUD counts. Items are compared by owner, worn slot and backpack anchor. The independent probe reads both enchantment kinds, bonus strength, charges, flags and occupied cells. At 0x420340–0x420353 the original resolves negative grid links at character +0x105C as −1 − link. Moving a record without changing its logical location does not count as a difference. NPCs and map deltas are outside this comparison.

Reprocessing the six historical paired-run checkpoints found no location or modifier differences across the five re-saves (124 located item observations). None of these 124 held charges or enchantments, so an original re-save with a charged wand and enchanted gear is still needed. The independent Quick Starts exposed different item footprints and enchanted rings in the original. Add same-stem PNG files on both sides for pixel heatmaps. Changed pixels exceed the tolerance in at least one RGB channel. `--strict` fails on any reported difference, including clock drift and random starter rolls. Missing checkpoints, wrong maps, one-sided frames and failed captures are errors even without strict mode.

**Executable checks.** MM6.exe 0x44f2fc–0x44f307 divides the heading by TurnDelta and multiplies back, unless the increment is zero. Goblinwatch entry at 1400 loaded at 1280 with the original 16-step control. Select 16 steps in Controls to reproduce this readback. Selecting 32 yields 1344 and the smooth default preserves 1400. See `loaded_heading_matches_goblinwatch_readback`.

The coach and training paths at 0x49d9b0 and 0x49a040 call 0x496180, as does overland travel at 0x42c15b. At 0x4962c7 this calls 0x484d40 to restore the party. The installed service tests and `overland_cancel_confirm_and_shortage` exercise recovery and the shortage reset described in [travel](travel.md).

**Reading the differences.** A paired GOG run had zero pitch in all twelve party records. The OpenMM camera previously started ten degrees above level. The player camera now reads the signed pitch at party.bin +0x38 and writes it on save, within the engine’s ±45° camera range. The native Goblinwatch entry file retains the raw event direction 1400. With 16 steps selected, compare the client's `Player spawn` log (135° in Bevy coordinates after rounding) with the original's re-save at 1280. The archive comparison deliberately keeps that raw difference visible.

A second difference was a character still recovering from a dungeon attack at Janice's desk. The headless waypoint walk now uses the same elapsed-time recovery as live turns. The route checks for zero recovery at hand-in. Combat frames still run the normal update once. This change affects the regression driver.

The comparison is frame based. Rendering, exposure, field of view, NPC placement, map reveal state and animation phases can all change the measured area. An RGB difference percentage is not a measure of game completion.

## LOD and save round trips

The installed MM6 set passed the [in-memory rebuild](../openmm-data-crate.md#container-layout-and-verification)
for 9,188 raw members across SPRITES (4,314), BITMAPS (1,958), icons (2,703),
Games (134) and new (79). Compare names and bytes by ordinal because new.lod
contains a duplicate. Counts apply to this installation.

Run `cargo test -p openmm-archive -p openmm-data --lib -- lod:: archive_tests save::snapshot` for
directory offsets, truncated records, shared payloads, duplicate names,
opaque metadata, save time, trailing bytes and destination protection.
These checks cover OpenMM readback. Original-executable reload remains open.

## Ground pickups and portrait feedback

The GOG MM6 manual (Inventory Screen, p. 33) describes click to pick up and click again to place. Left-click the large figure to equip or use, left-click a face to transfer, or right-click a face to use the held item on that member. The installed executable handles the horseshoe reward at 0x459B58.

OpenMM also supports dragging and a double-click shortcut (within 400 ms and under four reference pixels). Double-click a Magic Horseshoe to spend it on its owner, or click once and wait before clicking the same spot to put it back. Double-click worn gear to stow it. Original double-click behavior is unverified.

**Held item.** Read from Windows VI b804fda03f56. The hand is the 28-byte record at 0x90E81C.

- 0x42067C moves a clicked pack item to the hand and clears its cells. 0x45A84D does the same for worn gear.
- 0x4204D8 puts the held item down with its top left cell under the pointer. An item already there comes to the hand. Without room at that cell it goes to the first free place, and without any nothing changes.
- 0x459FF0 handles the paper doll. Replaced gear comes to the hand. A two-handed weapon displaces a shield and a shield displaces a two-handed weapon. 0x45A6DB refuses a two-handed weapon while both hands are full. 0x45A1A7 swaps the sixth ring when all are worn. Other items go to the use handler 0x459040.
- 0x411419 uses the held item on a right-clicked portrait before looking at the open screen.
- 0x45979F empties the hand after a drink, so no bottle remains. Mixing two potions leaves one in the pack (0x410F9D).

`save::inventory::hand` covers moves, swaps, refusals and save reload with synthetic items. With installed data, `clicked_item_stays_on_the_pointer_until_the_doll_or_a_pack_takes_it` drives the sheet with mouse input, including closing it and a reward already in hand. The original selects a member whose pack is full (0x420134). OpenMM plays the error sound. Live comparison remains open.

Run `cargo test --locked --workspace --lib -- --include-ignored` with the installed MM6 archives.

- OpenMM’s `hover_names_the_nearest_reachable_drop` aims at overlapping placed and spawned pickups using installed names. Removing both clears the footer despite nearby off-axis and distant items. `inspection_picks_a_visible_corpse_until_removed_then_the_nearest_civilian` checks held inspection against actors and a wall. Both use the direct pickup ray and 512-unit reach. Ground cards show the base item, matching the identified item granted on pickup. Original executable tooltip behavior remains unverified.
- `stable_shoes_and_reagents` reads New Sorpigal's 42 placed objects. The 100-byte table follows the actors in DDM and DLV. Offset 0 holds the sprite, 2 the descriptor, 4–15 the signed position and 36 the item number. Slots 38 and 39 contain Magic Horseshoes at (-11272, -8968, 160) and (-10616, -8944, 160). `known_elevation_distinguishes_stalls_and_roofs` checks that outdoor loading respects the height of a saved position under a roof.
- `encounter_refills_use_elapsed_days_and_preserve_quest_slots` checks collected slots through session serialization and the 168-day New Sorpigal refill on re-entry. OpenMM saves this history in its session. Imported saves use their existing delta and retain the existing imported-map refill policy. Individual modifiers on imported loose items and native write-back of removals remain open.
- `horseshoe_awards_the_right_clicked_character_once` and `horseshoe_awards_its_owner_once` cover the 0x459B58 branch for item 463. Right-clicking a recipient consumes the held item, adds two skill points and plays sound 217, overlay 20 and reaction 93.
- `fountain_sparkles_only_on_the_drinker` runs OUTE3 event 150. The Set Might bonus path at 0x440F3C selects overlay 22, sound 20001 and reaction 91. DOVERLAY 20, 22 and 24 resolve to over01, over02 and over03. Each contains six 69×90 frames. At 0x4358F0 the total duration is eight 128 Hz ticks per DSFT unit. Some sprite rows are stored raw.
- `idle_glance_uses_the_native_duration_then_returns_to_neutral` checks DPFT duration at 0x484980 and 0x488F50. Idle portraits roll a variation one time in five after 32–287 ticks. The character sheet shares those portraits.
- `a_long_fall_plays_the_hurt_voice_only_on_landing` and `descent_warns_once_and_only_long_unprotected_landings_hurt` cover 0x4646B4 and 0x46601A. Below −500 native units per second, indoor falls request expression 46 and outdoor falls request animation 66. The installed outdoor row contains expression 5 and no voice. Drops exceeding 512 units can trigger damage and reaction 24 through 0x47FEE0. OpenMM scales speed for its gravity and signals the face once per descent. Exact recovery penalties and equipment exceptions still need comparison.

For a live check, use a disposable Classic checkpoint at (-10970, -8968, 160), heading 1024, pitch −150. In separate runs Space and a click near (234, 181) removed the visible horseshoe and logged one item 463. The first member's pack showed the shoe. In ten frames sampled with the pack open, portraits one and four changed while the other two stayed still.

MM6 0x410AB1 starts the backpack hit grid at (14, 17) and follows negative cell links at 0x410AE8. Check the empty center of a horseshoe and the lower cells of a large item. Only the original anchor should be painted and consumed. For the Might fountain, stand at (-8336, -5810, 160), heading 512, pitch −145 and click the water near (219, 157). The first use shows sparkles, adds autonote 3 and displays the script's short Might message. The repeat branch says “Refreshing!” and grants no second bonus.

## Original VII and VIII installations

The English GOG releases reached party creation in VII and character creation in VIII after selecting New Game with Proton 11.0
on isolated 640×480 desktops. Run `just run-og --game 7 --isolated` or
`just run-og --game 8 --isolated`. These checks use the shipped executables.
OpenMM gameplay for both games remains planned.

Game | GOG setup | SHA-256 of MM7-Rel.exe or MM8-Rel.exe | Raw LOD round trip
---|---|---|---
VII | 1.1 hotfix (10933) | `b746592b4823882882cfff0a1a9b1bc0bee1655b93b84850ca0e7c4517d702c2` | 15,548 members across five archives
VIII | 1.0 (22833) | `5326d56459ca74126447bcfd07a8cc85a419663e2281500f0f043f13ffe77a0b` | 20,215 members across six archives

Run the [round-trip example](../openmm-data-crate.md#container-layout-and-verification)
against `data/mm7/DATA` and `data/mm8/Data`. In VIII, 406 of 3,450 EnglishD.lod
records have no NUL in their first 16 bytes. Check that the entire name
`hammerhands_character-portrait.wav` resolves. The four base archives in VIII
and all five VII archives use classic container layouts.

## OpenMM outdoor previews

**Adventure HUD.** Launch VII and VIII on `out01`. Check the stone panel
at the right in VII and the map beside the party at the bottom in VIII.
Click +, press Tab and check the position at the starting dock or village.
Press Esc, B and H to compare the shoreline with and without the HUD.
Check that Esc returns to the title when launched through New.
The installed art includes 26 matching map images for 27 outdoor maps.
VIII's `out15` uses an elevation and water overview. The
`installed_huds_cover_outdoor_maps` test reads both layouts and checks the
maps for each available installation. The preview does not track explored areas.

**Party.** The original English GOG games were launched on disposable
copies. Accepting the defaults gave the following level-one characters.
The preview uses those starting sheets as fixtures, including XP from
the observed run. It does not derive combat results or read a saved party.

Game | Character | Class | HP | SP
--- | --- | --- | ---: | ---:
VII | Zoltan | Knight | 45 | 0
VII | Roderick | Thief | 39 | 0
VII | Serena | Cleric | 35 | 22
VII | Alexis | Sorcerer | 22 | 36
VIII | Marinie | Knight | 45 | 0

On `out01`, click the selected portrait, switch between Stats and Skills
and press Esc. In VII, press 3 and check Serena's selection and values.
In VIII, click an empty shield. Right advances from Devlin Arcanus to
Fredrick Talimere without filling a party slot. Check the skills and
return to the map. `default_party_sheets_and_selection` checks the layouts,
portrait animation and selection. `installed_named_companions` checks the
VIII table including the Accuracy and Speed column order.

**Starter inventory.** In the English GOG games and the previews, equip
the starter weapon and leather armor on each character. Leather adds 5 AC.
Melee damage in party order is 9–15, 2–4, 1–7 and 1–4 in VII and 5–11 in
VIII. Zoltan's crossbow shows 4–8 and Marinie's bow shows 5–10.
Check the ring with the magnifier and remove the weapon to restore the
unarmed sheet. `installed_starter_equipment_matches_original_sheets`
checks item placement and stat changes when data is present.
`moves_are_atomic_even_with_a_full_pack` checks failed drops.
The preview fixes one sample of the variable starting items. Disposable
starter saves had standard bonus 16 at strength 1 on Zoltan's brass ring
and 4 at strength 1 on the VIII knight's bronze ring. The standard item
tables identify Body Resistance and Endurance respectively.

**Item actions.** In VII give Zoltan's ring to Roderick. Equip it and
check Body 6 / 5 alongside his own plain ring. Remove only the enchanted
ring and check 5 / 5. `rings_fill_vacancies_without_shifting_other_fingers`
checks all six slots. Use Fire Bolt on Alexis
and check Skills. In VIII equip the bronze ring for Endurance 16 / 15.
Give the sword to an empty shield and return it via Marinie's portrait.
Companion storage is a preview convenience, separate from recruitment.

Pick up Roderick's root or Marinie's berries and right-click the bottle.
The sample packs produce Magic Potion in VII and Cure Wounds in VIII.
The installed item descriptions specify 10 plus strength. Drink via
right-click on a portrait. The preview starts full, so use
`installed_item_actions_follow_the_item` and
`restoration_clamps_and_leaves_other_pool_alone` to check depleted pools.
`transfer_preserves_rolls_and_never_loses_items` exercises a full recipient.
This covers the sampled gear, beginner books and single-reagent recipes.
Advanced alchemy, spellcasting, general enchantment generation and save
persistence remain open.

**Terrain and water.** In VII and VIII, use `--map out01 --profile modern --reflective-water --antialiasing off`.
Press B for a shoreline view, H to hide the HUD and T to check night.
Compare with `--profile classic` for the installed water sequence.
`tile_edges_clamp_and_building_textures_repeat` checks both sampling modes.
`installed_islands_keep_shore_masks_aligned_in_both_profiles` checks the
water material choice and matching texture and mask sizes and addressing.
Scripted 640 × 480 captures on Emerald Island and Dagger Wound Island
showed no straight seams across the sampled Modern shorelines with reflective
water enabled and AA off, FXAA, SMAA, TAA or 2×, 4× and 8× MSAA. The camera
used the same B viewpoint in each run. These checks cover selected views.
The animation rate of eight frames per second is a preview setting and has
not been timed against the original executables.

**VI smoke check.** Scripted Quick Start reached New Sorpigal with Modern
lighting and reflective water enabled after sharing the shaders. The startup
view checks sky, terrain and HUD. It does not show the VI coast.

`menus_cover_all_actions_and_match_installed_art` checks each preview menu
against the installed title artwork. `installed_title_and_decoration_frames`
resolves outdoor decoration frames from the English GOG installations.
It counts 4,586 placements in VII (141 on Emerald Island) and 7,160 in VIII
(731 on Dagger Wound Island). These are scenery counts, excluding actors.
The same test resolves DDM placements and ODM encounter previews across
all 27 outdoor maps. With the English installations, the expected counts are

Game | Fixed actors | Ground objects | Encounter markers
--- | ---: | ---: | ---:
VII | 414 | 484 | 621
VIII | 358 | 441 | 932

VII has seven additional null object records. These counts exclude random
treasure. Each encounter marker displays one example. Pack size, tier rolls,
AI and interaction remain unverified. Scripted checks visited actors, ground
items and encounter markers on both starting islands in Classic and Modern.
The first VII actor is ID 151 at (15696, 7864, 96). The first VIII actor
is ID 3 at (3440, 7960, 544). Both resolve five standing views.

`installed_lava_stays_separate_from_reflective_water` checks that VIII’s
Plane Between Planes uses animated lava edges while reflective water is on.
Use L on that map to see the animated surface. VII’s out03 header selects
sky13. Maps without an explicit sky still use the sky01 fallback.

Each installation is optional. For a visual check, open Load and Credits,
return with Esc, choose New, press T for night and Esc to revisit the title.

The VII and VIII map readers locate Party Start in the names following the
32-byte decoration records. The installed map test checks Emerald Island
at (12552, 800, 193) facing 512 and Dagger Wound Island at (3560, 7696, 544)
facing 0 in original coordinates. `installed_islands_start_on_foot_and_allow_forward_motion`
checks both opening routes when the data is present. Synthetic tests cover
wall sliding, support over deep water, the terrain diagonal and map bounds.
The preview uses shared building collision and its own camera movement.

`games::outdoor::tests::installed_campaigns_load_independently` loads terrain
and building geometry for 15 VI, 13 VII and 14 VIII outdoor maps in the local
English installations. Run `cargo test -p openmm-data --lib games::` with
the installation paths set. See [extraction](../openmm-data-crate.md#extract-and-inspect-an-installation).

Visually checked New Sorpigal in VI gameplay and the following previews with
`--game 7` and `--game 8`. A forward camera movement and Esc exit were checked
on each preview. The initial magenta shoreline pixels now sample WtrTyl.

Game | Map | Place | Building models
---|---|---|---:
VII | out01.odm | Emerald Island | 98
VII | out02.odm | Harmondale | 114
VIII | out01.odm | Dagger Wound Island | 128
VIII | out02.odm | Ravenshore | 121

With `OPENMM_PATH_MM7` pointing to an absent folder, the viewer returned
status 1 and reported the selected path. VI startup and save handling are
separate from the preview plugin. These checks cover static outdoor rendering.

## Discovery and dropped items

These checks supersede UI-02 and LOOT-02 in the historical delivery audit.

- MM6.exe 0x43734B–0x4373AD and 0x437FF4–0x437FFE check discovery for the HUD and book. 0x44FA21 saves 875 bytes of MSB-first DLV flags. The original marks drawn faces at 0x492ACD, 0x493410 and 0x494FEB. OpenMM samples first hits on a 17×13 camera grid every 100 ms against the current geometry. In D01 at (601, 6871, 177), yaw 1280 revealed 15 of 1743 eligible edges. Turning to 256 brought the total to 21. Run `goblinwatch_reveals_only_seen_outlines_and_retains_them_when_turning`. Compare thin faces and moving doors against native flags at matched poses before claiming parity.
- MM6.exe allocates objects at 0x42A730, compacts live descriptors via 0x42AD20 at 0x44F9EA, writes rows after actors at 0x44FA7E–0x44FAB8 and reloads them at 0x48C0D2–0x48C10B. Run `darkmoor_drops_survive_checkpoint_and_leave_without_replaying_pickups` for CD2 events 35 and 36. It stages one airborne and one settled sword, simulates removal after pickup and checks map isolation and refill. The session retains the full flight state and identifies the range of appended native copies to prevent double spawns.

### Darkmoor native drops

- **LOOT-03, baseline d21d04e.** Two live drops produced zero native swords. Run `cargo test --locked --workspace --lib drop -- --include-ignored` with the stock save template. The extended Darkmoor test executes both SummonObject steps directly, sets one settled pose and stages pickup by removal. Native sword counts after three successive checkpoints are 2, 1 and 0. The [DLV writer](../../openmm-data/src/games/mm6/save/inventory/ground/export.rs) preserves earlier slots and replaces only the session's appended range. MM6 caps the array at 1000 (0x42A75F). Unsupported descriptors and overflow remain in OpenMM session data.
- **Negative control.** The stock CD2 template had refill day 2448. With a day-one party the first export lost both swords and the actor count changed from 339 to 357. At 0x48BEBE–0x48BEC6 MM6 compares the unsigned day difference against the interval and also rejects day zero. Exporting the campaign refill day and visit clock preserved both drops. A no-click native control kept both after they fell to Z=1.
- **Isolated MM6.exe readback.** The checkpoint at (551, 13970, 1), yaw 512 had 84 objects including two sprite 1, descriptor 2, item 1 swords. Slot 82 started at (551, 14144, 320) with velocity (0, 0, 10), slot 83 at (1, 14144, 300) at rest. The 339 actor records, first 82 objects and all 20 chests were byte-identical to the template at export. Set HP to 2000 per member and pitch to −174 in a disposable copy for visibility and survival. Monsters remained active. Run with `scripts/run_og.sh --isolated`. Click (233, 201) in 640×480, save, reload, click again and re-save. The HUD reported a Longsword. Party item 1 count rose from one to two, then stayed at two. The sword at X=1 remained. Live combat changed projectile counts, so compare item IDs and positions rather than raw array lengths.
- **SHA-256.** Checkpoint `31c9705d5d1597544bd49a3779fc746a25118cf812cfba24ecfa1b5b7fe735aa`, staged input `246c1660e6baaa1d16b79fcec51ad594aabe48c00c550b0e8c425c6b934b0b5e`, pickup `9499d2e8341dd9fe818bb747ef5ff86b0f5d9c6fd5e441db3454d8fca806d4c3`, repeat `c86dbd546ebfb9122813f61a6cc3090b6394bf4171a064df38916eeb64857245`.
- **Second sword, implementation aa03db3.** Move only party X to 1 in the repeat save. At (290, 205) one click left the sword in place. After reloading and repeating the click, party item 1 count rose to three and neither sword remained on the floor. A further isolated restart and re-save kept all three inventory copies and zero floor copies at tick 140733. Input SHA-256 `64c9f4822107a4cbf7e4cff2c3a745c41835ff1c9e99555d0ed00cb7053d1b96`, final `ec5218d41989ed81cd4c380a6a3eadcd485e932d191eb49bd488b699beff9ea8`. The visits used native archive loads. Independent travel through the dungeon doors and natural trigger timing remain untested.

## Victory movie playback

MM6.exe 0x4A6D54–0x4A6DB5 orders the ending. The one-shot path at 0x4A605E–0x4A6084 closes at count minus one, skipping the loop bridge. In `quick_start_to_victory`, accelerated headless playback now decodes Comped (176 frames), End_dome (109) and End_seq1 (866) before winbg.pcx. This checks 1151 frames and the screen transition. Live timing, audio and continuous travel remain open.

## Native cursor proof

MM6.exe 0x4401A9 scans 138 item records and 0x4401C4 checks Mouse.Item at 0x90E81C. The party record starts at 0x908C70, so this item is at 0x5BAC in party.bin. Subtraction checks the cursor at 0x4426BC. The 0x45A910 routine clears six dwords and the body slot byte. The remaining three bytes are padding.

Run `buford_accepts_native_cursor_proof_once_across_reload`. This constructs an imported cursor record for item 481, accepts G308 and reloads. Before the fix G309 returned refusal 322. Check message 323, the 1000 gold increase, Q130 cleared, topic 309 gone and the cursor record cleared after another save. This covers native save import and script consumption.

**START-01, START-06 and QUEST-04.** The English GOG executable identified above
writes 0x21C00 ticks to both initial clocks at 0x485F59–0x485F70. Quick Start
and confirmed character creation both reach 09:00 on day 1 of month 1, 1165.
The native calendar stores zero for the first day and month.

Janice’s G3 and New Sorpigal wall event 225 both add an inventory item. The
Add and Set handlers at 0x44188C and 0x440D3E call 0x487750. GiveItem at
0x43E055 rolls treasure before applying an optional ID override. All three
put the 28-byte record on the cursor. The previous item goes to the active
pack, then the first pack with space, then the ground (0x41FE70).
A portrait click at 0x4200E0 transfers the record to that character and
clears the cursor on success. A world click with no target can throw it
(0x4208B9–0x4209A0). The supplied Town Hall image shows the held key during
dialogue. The executable and MM6R agree on the separate world throw.

Headless checks with installed data cover the following cases.

- `janice_and_the_hidden_wall_give_items_to_the_cursor` checks the clock, key,
  wall scroll, repeated interaction and checkpoint ownership.
- `reward_follows_pointer_until_a_portrait_has_room` drives both HUD layouts,
  checks pointer motion and the full-pack sound, then transfers to a different
  member without issuing a selection action.
- `empty_world_click_throws_the_wall_scroll_and_pickup_preserves_it` stages
  the wall event and recovery position. It checks dialogue clicks, throwing
  and picking up the same record. Live pointer placement and flight remain
  to be compared.

## Custom party through both dungeons

**C8 · live save continued headlessly.** The [custom party](#custom-party-restart) used its opening menu save. A local harness kept its encounter seed and accepted the four keypad guards rolled here instead of the three expected by the Quick Start fixture. It used the existing movement, door, combat, search and dialogue systems. After recovering the code, Janice paid 2,000 gold and granted award 53. One attempt without rest ended at the combat timeout with 3 HP left on the Queen. Combat outcomes varied across attempts.

On the successful run a member was unconscious after Goblinwatch. The rest handler advanced eight hours and used two food at Town Hall with a grounded player and no nearby actors. The party reloaded, walked the cave bends, killed and searched the Queen, left with the heart and returned to Buford. Gold rose from 2,209 to 3,209. All four gained 3,000 XP and award 42. The heart and Q130 cleared. Nine exported checkpoints retained the opening names, faces, sexes, classes, base attributes and skills.

A fresh process reopened the paid checkpoint and revisited the nest. The Queen stayed removed and Buford offered no further payment. The installed [Quick Start regression](#abandoned-temple-route) now branches from its own paid checkpoint for that return trip, leaving the onward campaign clock unchanged. The custom run used temporary instrumentation. **Still open** is a continuous run with live controls, random D02 packs and active enemies during travel.

## Live Goblinwatch cover

**C8 · Windows VI, Classic, base 12d1da2.** A disposable copy of the fountain save loaded 206 outdoor actors. Keyboard and mouse input drove the client with temporary read-only position and combat logging. No enemies were filtered. After waiting for Town Hall and taking Janice’s quest the party entered D01 with 211 actors. A Common Rat followed the retreat through door 2. Separate process restarts resumed its pursuit and then its corpse. Rest was refused with nearby enemies. Searching the body removed it. The party crossed door 2 again.

At the foot of the ramp facing east, three Blood Suckers attacked through a solid wall and wiped the party. From the party side the wall blocked the ray. From the attacker side OpenMM skipped the back of the polygon. Test the same segment in both directions with the wall in place and with a clear opening. No original combat replay was performed.

Run `single_wall_blocks_cover_from_both_sides_without_changing_picking` and the installed `goblinwatch_wall_blocks_attacks_from_the_bend`. The latter failed before the fix. All three sampled paths now block both ways and the clear hallway still passes. Replaying from the corpse checkpoint reached door 3 with HP unchanged at 22/8/20/20. A bat subsequently closed to 117 units. Opening door 3 admitted the guards. A new process restored goblin 3 at 11/13 HP, the first two portraits unconscious and 210 actors after the rat search.

A separate attempt from before opening door 3 reached door 9 and chest 1. Independent save readback found item 543 on portrait two and 329 gold, up from 200. The party fell on the return through the occupied aisle. Restarting at the chest and fighting back out also ended in defeat. After the movie the party returned to New Sorpigal at 1 HP each with no gold. Janice still accepted the proof. Save readback showed one death, 2,000 gold, 2,000 more XP each, award 53, Q83 clear and item 543 still in the second pack.

Rest outside Town Hall restored 25/25/20/20 HP and consumed two food. Buford refused payment on the repeat topic without the heart. Q130 was set and gold remained 2,000. The client restarted at his door.

**D02 · active packs.** After crossing the bridge the party entered with 21/25/12/10 HP. All 214 actors were present. Four Bats and a Vampire Bat pursued on the first flight. On the switchbacks Quick Reference showed disease and unconsciousness. A save readback and fresh process agreed on HP 13/5/2/−6, disease slots 7 and 9 on portrait two and unconsciousness on portrait four. Bat 4 remained at 6/9 HP. Farther down the stairs rest was refused with a second group closing. The last conscious member fell near (18048, 8539) in horizontal engine coordinates.

**Still open.** Leave Goblinwatch alive, exercise the keypad under pressure, revisit and compare with uninterrupted play. For the Temple resume from the paid town checkpoint, equip the party and train before the bridge. Check disease treatment, the cave bend, Queen, hand-in and return with the same active packs. The defeat branch does not close C8.

## Abandoned Temple route

Run `goblinwatch_through_abandoned_temple` with installed MM6 data or use `just gameplay goblinwatch`. The expanded Quick Start to victory test also uses this detour. The shorter Goblinwatch comparison retains its original six stops.

- The same party earns Janice's reward in D01 and reloads at Town Hall. Door 65 leads to Buford T. Allman (NPC 207, house 470). G308 gives message 321, Q130 and G309. Without proof G309 returns 322. The party crosses the bridge to event 102.
- From the D02 entry (16406, −19669, 865) the party follows 45 waypoints using the movement schedule and collision. The sole placed DLV actor is slot 0, Queen Spider, at (−29280, −10240, −2201). The test aims the HUD attack, backs away to stay near the edge of melee reach, then approaches and searches the corpse. MM6.exe 0x4216DB checks the quest item before 0x4217BD checks the carried item at +0xA4. This actor carries item 481.
- The return uses the same cave bends and exit face 50. The outdoor walker checks support beneath the porch instead of selecting the roof. An OUTE3 reload checks the D02 removal and the heart before returning to Buford. GLOBAL.EVT 309 selects all four characters, checks and consumes 481, gives award 42 and 3000 XP, then selects the active character to grant 1000 gold once, clear Q130 and remove the topic. After restart the remaining topic is 381. The party keeps Janice's award 53 and continues by coach to T1.
- The harness steers, selects topics, confirms transitions and spawns the placed boss for combat. It omits random D02 packs and continuous AI along the walk. It has no renderer or live mouse input. `queen_spider_carries_proof_once_across_reload` separately stages the approach and checks that spawning the roster after a save cannot resurrect the searched queen.

Use `just route-diff export --temple target/temple-route` to include abandoned-temple, spider-proof and buford-reward before Castle Ironfist. Select the same option with compare or live. A live re-save checks interoperability at that pose. Only the first Quick Start is independently generated by MM6.

## Temple floor boundary

Run `temple_shortcut_cannot_walk_out_of_the_dungeon`. Cutting across the cave bend from (−22600, 9750) toward (−22000, 8100) in engine X/Z coordinates previously lost the floor near (−22267, 8828). MM6.exe 0x4647EE–0x464830 queries 0x45DD10 and retries the sector via 0x48C3D0. Failure returns before the position stores at 0x464DB4–0x464DC9. OpenMM now checks indoor support after resolving pushes from a supported position. A lower floor remains a valid landing.

## Proof pickup flags

MM6.exe 0x421750, 0x421835 and 0x421932 flag items 506 and 455 during corpse searches. 0x420825 and 0x45BD37 cover world pickups. Q184 marks the Devil of Baa proof and Q185 marks Longfang's proof. Check `only_picking_up_a_proof_marks_its_quest_bit`, `six_council_objectives_share_one_party` and `longfang_proof_marks_the_quest_until_humphrey_receives_it`. Staged carrier encounters test delivery through G62 and G16, including bit removal on reload. Scripted grants, backpack transfers and failed pickups must leave these flags alone.

## Temple readback

Run `just route-diff live --temple target/temple-pair` on a new output directory. The optional detour adds three stops before Castle Ironfist. The exporter checks the native records for all four awards, quest state, heart count and payment. Live also checks the MM6 re-saves after writing the comparison report. Use `--temple` with compare for existing pairs.

The first nine-stop run used the installed GOG MM6.exe under Proton 11 in a disposable copy and OpenMM Classic at 640×480. OpenMM started with the stock new.lod backup. MM6 started its own party at the first stop, then loaded and re-saved the other eight OpenMM snapshots. The route export preceded the D02 shortcut fix. A fresh export after the fix also passed the same state checks.

Stop | Native observations | Changed scene / HUD pixels at tolerance 8
---|---|---
abandoned-temple | Q130 active, no heart, award 53 retained. Facing 500 became 384 after TurnDelta rounding. The OpenMM corridor is darker and its minimap reveals fewer outlines. | 89.35% / 5.37%
spider-proof | Q130 active, one heart in the fourth pack. Monsters are visible outside the temple in both clients. During the MM6 run HP changed from 31 to 24 and 21 to 12 for members one and three. | 94.37% / 11.20%
buford-reward | No heart, Q130 cleared, awards 42 and 53 on all four. Gold rose from 2210 to 3210 and every character gained 3000 XP. Only elapsed time differed in the compared fields. | 96.89% / 9.14%

Timing and encounter rolls were not synchronized. Compare matched scene geometry, discovery bits and lighting separately. Verify exit pressure from the same outdoor actor snapshot and elapsed time before changing combat balance. This run does not establish an independent original quest playthrough.

## Native encounter reimport

Run `native_resave_replaces_stale_openmm_encounters` with the installed MM6 archives. It preserves a Quick Start session when the header and party clocks alone advance, then requires native encounter loading when the current outdoor delta advances with them.

MM6.exe copies 14 dwords from 0x5F7D74 indoors (0x44FB74) or 0x689C78 outdoors (0x44FCB2). The common path at 0x44FCBC–0x44FCCA appends 56 bytes. In all nine native saves from the [temple comparison](#temple-readback) the first eight bytes of that trailer matched both header and party ticks. The eight imported checkpoints retained an older openmm.ron. At spider-proof the extension still recorded 230531 ticks while all three native clocks were 230834.

The original OUTE3 delta copied from the OpenMM template had 210 actors and refill day 3004. The unsigned check at 0x46DAC1–0x46DAC5 triggers a refill at day one. The MM6 re-save had 216 actors and refill day one. A Classic launch with a copy of that re-save loaded 216 native actors and generated zero additional ODM monsters. The Buford re-save loaded 210 native actors and the temple entry used the saved D02 DLV. This corrects reimport after native play. Fresh OpenMM exports still carry template deltas. Matching movement, AI attack phases and damage over time remains open.

## Matched encounter exports

Run `just route-diff live --temple target/mm6-encounters` with a new output directory. The route exporter rolls the map's saved seed, resolves indoor sector checks and outdoor ground heights, then places generated slots after the fixed ones. It builds fresh records from installed monster stats, descriptors and sprite groups, then applies saved positions, HP, deaths and removals. It preserves the map tail and writes the refill day and visit clock. Missing stats or descriptors fail the export.

**SAVE-06, English VI [reference build](evidence.md#scope-of-the-investigation).** The local `new.lod` had 342 placed records, including 38 in OUTE3, and no generated definitions. Looking for a previous roll in the archive failed first at monster 76. MM6R's `World::fillRecord` and `writeKindRecord` build records from tables. MM6.exe at 0x455C79–0x455D3B likewise initializes the stats, one-based ID, dimensions and placement. MM6R writes descriptor speed at +0x7C. MM6 initially does too, then replaces it with the stats speed at 0x44C005–0x44C009.

A comparison against disposable copies of eight native saves matched 154 distinct types including 76. It checked the terminated name, stats excluding the recovery countdown, type, body dimensions, speed, sprite indices and sounds. `fresh_native_stats_encode_attacks_without_starting_recovery` covers the zero countdown and abbreviated poison tokens. `route_population_replaces_stale_roll_and_retains_map_tail` checks seeded New Sorpigal and Goblinwatch records and the outdoor suffix. A scripted export reopened all nine checkpoints and checked active map counts and temple milestones. The earlier live readback below predates the table-based writer.

In a nine-stop Proton 11 and Classic run, all eight loaded checkpoints retained the count and monster type at every slot after MM6 saved again. OUTE3 and Goblinwatch each had 207 slots, the Abandoned Temple had 209 and Castle Ironfist had 398. The independent Quick Starts use different rolls. The exported temple exit still contained the three defeated or removed Goblinwatch slots and the removed queen in D02. This check covers the paired route. Ordinary menu saves, transient summons, ambushes, loaded buffs, ongoing actions and unrelated map state are outside this export check.

## Temple exit combat

Inspect `diff/report.json` at the spider-proof checkpoint under `encounter.combat`. The harness enables `OPENMM_TRACE_COMBAT=1` for this stop only, records generated actors within 2200 units and waits for the party clock to reach MM6's re-save. It rejects type or count drift and samples more than eight ticks away. Recovery and action counters are in 128 Hz ticks. The screenshots are still taken independently.

- At 0x404343 MM6 includes the animation in real-time spell recovery. An Apprentice Mage in state 13 had elapsed 75 of 96 ticks with 234 remaining, matching 213 + 96 − 75. Test `mage_cast_includes_action_length_in_realtime_recovery`. At 0x421D66–0x421D84 the armor check matches the current melee roll.
- The ordinary melee pursuit branch at 0x402619 takes the short direct path below 1024 and otherwise passes zero to 0x402B30. The action caps are 32 and 128 ticks. At 0x402CDF–0x402D0E the long path turns by ±256 of 2048 yaw units. Test `far_heading_lasts_one_second_then_closes_directly`. The outdoor collision branch at 0x46217A can invoke 0x402DD0 even at full health. The indoor branch at 0x46146C calls the same routine. OpenMM sweeps melee pursuers against a 40-unit neighbor radius and skips already interpenetrating bodies. Steering remains approximate. Test `pursuing_pack_separates_only_on_the_same_floor_and_in_front`.
- At tick 230476, 320 ticks after loading the same checkpoint, MM6 lost 7 party HP. OpenMM lost 27 before contact steering and 5 and 9 in two runs after it. All three samples matched the exact tick and covered the same twelve nearby enemies. Member targeting, positions and attack phases still differed. The engines draw independently, so these samples cannot establish a damage distribution or prove that steering alone explains the change.

## Queued melee and saved actions

Use an isolated copy of the New Sorpigal route save. In OUTE3.DDM retain
only goblin slot 69, moving it to slot zero and preserving the object and
map tail. Update both the compressed size and the archive directory length.
Omit the OpenMM session chunk to force a native import. Start with party HP
[31, 31, 24, 24]. Put the goblin due north at the same elevation, level 220
to reduce misses, state 2, animation 3, elapsed 92 of 96 ticks, recovery
1000. Give it physical melee 1d1+4 and 2d1+15, no spell, and force secondary
chance to 0 or 100. Re-save in MM6 before the next recovery and compare
the total HP loss with the OpenMM combat trace. The engines draw targets
independently.

Distance | Secondary chance | MM6 loss | Classic loss
---|---|---|---
205 | 0% | 5 | 5
650 | 0% | 5 | 5
205 | 100% | 6 | 6
650 | 100% | 6 | 6

- At 0x401F93 (real time) and 0x406CBF (turns), a queued swing draws again
  through 0x421C50. At 0x446C6B the secondary dice change. At 0x446CA5 the
  flat bonus always comes from the primary attack. Forcing Flame Arrow on
  a queued swing in MM6 gave 5 and 6, consistent with 1d2+4.
- The release at 0x402008 / 0x406D2C queues radius 5120. The party check
  at 0x430BBE–0x430C02 adds 32 and checks sight. At 1400 units the queued
  MM6 goblin hit for 6 while a standing control with the same recovery
  dealt zero. The vertical term at 0x430B91–0x430BAC shifts the party’s
  top elevation right by the low five bits of one minus impact elevation.
  Synthetic checks cover this quirk at high elevation. The four live
  comparisons above cover real time on level ground.
- At 0x430C4B one melee victim is selected. With preference count 4,
  MM6 still hit one member in each of four trials. Masks 6 and 48 hit
  the Paladin and Cleric respectively, consistent with 0x4219B0.
- Native save tests resume a Medusa cast with 21 ticks left and 234 ticks
  of recovery, verify a single release and check that saving again clears
  the completed action. The live goblin cases also exercise native timers
  and per-instance attack records.
- FIGHT-03 stays open as a difference. With 207 matched slots and 320
  elapsed ticks, MM6 lost 7 HP on member one. Classic lost 14 across two
  members at the exact tick in one run and 14 on member two at −2 ticks
  in another. Positions and attack phases still differ. These samples
  cannot establish a systematic damage multiplier.

## Spell costs and beacon expiry

`static_charge_debits_the_executable_cost_at_each_mastery` casts a learned Static Charge at three skill ranks. A projectile launches at each rank. Starting at 300 SP, the live party and save both end with 298, 298 and 300 respectively. The [table audit](spells.md#player-casting) checks the source values independently. The Expert boundary cases also check the flight count and both SP stores at one, two and seven SP.

**MAGIC-03 · Expert debit.** In an isolated Windows MM6.exe (SHA-256 prefix `b804fda03f56`, Proton Experimental), three disposable copies of the [native equipment re-save](#recovery-and-equipment-readback) started in New Sorpigal. The fourth portrait had Air skill 5 Expert, spell 13 learned and readied. Only starting SP varied. After each load, select portrait four with the number key, press S once, then save. The independent native reader measured 1 → 1, 2 → 0 and 7 → 5 SP. The other three portraits kept their SP. This confirms the executable's two-point price on this build despite the one-point text entry. The live comparison measured SP only. OpenMM launched zero, one and one projectiles respectively under the same skill and SP inputs. Tooltip wording, projectile impacts and other patches remain separate checks.

`beacon_keeps_partial_minutes_across_checkpoint_and_expires_at_the_exact_tick` places a Master beacon 37 ticks into a minute and reloads a checkpoint. Only the displayed duration rounds up. The slot is available one tick before expiry and unavailable at the deadline and one tick later. `beacon_rechecks_expiry_before_spending_mana_or_queueing_travel` stages a slot selection at those three times and submits the cast command. Only the valid recall spends 30 SP, starts recovery and queues a move. The deadline is exclusive in OpenMM. Keep MAGIC-05 open for the original game's exact boundary and arrivals.

## Beacon pitch

**MAGIC-06 · Static comparison.** On the [baseline executable](evidence.md), setting Lloyd’s Beacon copies the word at 0x908CA8 into record offset +0x16 at 0x42E467–0x42E46D. The map-name comparison at 0x42E256 selects between two recall paths. Same-map recall sign-extends that word and writes the party pitch at 0x42E28F–0x42E296. Cross-map recall sign-extends it into the pending transfer at 0x42E342–0x42E346. These addresses are virtual addresses. Recheck with GNU objdump from the repository root.

```sh
objdump -d -Mintel --no-show-raw-insn --start-address=0x42e241 --stop-address=0x42e34b "$OPENMM_PATH_MM6/MM6.exe"
objdump -d -Mintel --no-show-raw-insn --start-address=0x42e42c --stop-address=0x42e471 "$OPENMM_PATH_MM6/MM6.exe"
```

**Regression at cc9c32e.** Rewriting an imported +112 pitch produced bytes 00 00 at +0x16 instead of 70 00. The [native record test](../../openmm-data/src/games/mm6/save/travel.rs) now checks +112, −83 and 0, including the bytes outside the selected slot. The [travel spell](../../openmm/src/mm6/game/events/travel.rs) reads the child camera separately from player yaw. The [dispatcher](../../openmm/src/mm6/game/events/scripting/dispatch.rs) distinguishes absolute beacon poses from ordinary EVT moves. Same-map recall updates the camera immediately. A cross-map move carries the pitch through [player spawn](../../openmm/src/mm6/game/player/mod.rs) once, including a level view at the origin.

**Headless evidence.** Run `cargo test --locked --workspace --lib beacon -- --include-ignored` with a preflighted stock VI fixture. [beacon_restores_camera_through_both_event_paths](../../openmm/src/mm6/game/events/travel/tests.rs) injects Master picker choices and camera transforms at zero coordinates and heading, writes and reopens checkpoints, dispatches MoveToMap, and checks the camera at +112, −83 and 0. The control selects Town Portal to New Sorpigal and keeps +34. For each cross-map case the test stages the departure map as d01.blv and runs player spawn directly after checking the load request. It skips the full scene loader, spell cost and UI input. MAGIC-05 remains open for independent play, arrival after movement and fractional expiry.

**Native re-save.** The third headless checkpoint (SHA-256 `df8cf1bb56ddb356f8885cf0566b41c84240db290cc093cc441babdb9e32db31`) was loaded and saved again under isolated MM6.exe (output `cea7a45e0315274264eaea8dc7c11eb2c1c456a4080b2fa6d988c198bc089bc5`). `just mm6-save-diff` found only the party clock advancing from 138240 to 138557 and party Z rising from the staged origin to 384. All three beacon slots kept position [0, 0, 0], yaw 0, map index 39, pitches +112, −83 and 0, and expiry 25943040 ticks. This verifies record preservation. The original game did not cast Recall in this run.

The synthetic Python test `test_beacons_keep_signed_pitch_and_exact_expiry_per_slot` checks the independent reader, including a negative pitch and a fractional-minute expiry. It does not exercise gameplay. Compare native saves before and after recall with `just mm6-save-diff ORIGINAL OPENMM` and inspect both the member’s beacon and the party pitch.

## Asset loading

Run the installed-data tests `literal_effect_frames`, `original_autonote_tab_order` and `unavailable_samples_stay_silent` with ignored tests enabled.

MM6.exe at 0x49089B reads zero at sprite offset 0x1C as literal scanline bytes. Check EXPLO04F/G and SPARK01A/F with both embedded and overridden palettes. At 0x46848B the game loads AUTONOTE.TXT. Its liquid notes 117–128 belong to the fifth tab and notes 94–95 name Snergle’s Iron Mines. Keep AUTONOTES.TXT as a fallback for installations lacking the singular file.

The sample lookup at 0x48E0E1 searches Audio.snd by name. Playback at 0x48EF60 skips absent buffers. The English installation lacks samples for 1192, 1193, 1452, 5674, 6074, 18081 and 31405. Several civilian fidget slots including 1403, 1443 and 1453 have empty names. Check silence for these slots and playback for 227. A present sample that fails decoding still warrants a warning.

## HUD animations

`openmm-data/src/games/mm6/tables/interface/hud.rs` resolves the MM6 layout, timing and artwork from DIFT, DOverlay and DSFT at interface load. `openmm/src/mm6/screens/hud_effects.rs` displays those sequences and tracks their playback. Player movement supplies the current flight and water-walking state.

Use `hud_effects_follow_counters_and_saved_buffs` with installed data, plus `interface_frame_layout` and `opaque_sprite_corner_does_not_replace_the_transparent_index`.

* MM6.exe 0x457C90 initializes GLOW03 for food and GLOW05 for gold. Change either value in New Sorpigal and check for one sparkle over the apple or coins. The initial counter values should appear without a flash. DIFT stores duration, total, flags and runtime image index at +24, +26, +28 and +30. See 0x4895E0 and 0x435342.
* Activate Feather Fall and protections against fire, electricity, cold, poison and magic. The six symbols fill the stone strip above the books. Wizard Eye sits above the minimap. See 0x435500–0x4358E8 for DOverlay IDs and anchors, 0x444130 for sprite timing and 0x491959 for index-zero transparency.
* Water Walk, Guardian Angel and Fly use world slots 201–203 at 0x435BD8–0x435C04. Check the lower left, upper left and upper right corners respectively. Enter a building, leave, and advance beyond expiry. These indicators follow the party buffs in party.bin. Transient overlay.bin records and their saved animation phases remain separate work.
* At 0x436F01 flag bit 0 holds the current frame. The movement paths change this bit for Fly at 0x465CA2 and 0x465CD6, and for Water Walk at 0x466AEE–0x466B14. Run `water_walk_has_one_indicator_and_only_animates_on_water` and `fly_animation_pauses_on_landing_and_resets_on_expiry`. Look for one boots icon on open water and a held frame after stepping onto land or landing from flight.

## Water Walk and drowning

Spell 27 and WORLD. MM6.exe at 0x4883EB tests the drowning flag and requires the current clock to exceed the deadline. The next deadline is 128 ticks later, half a game minute. At 0x48856B the game multiplies each member’s maximum HP by 0.1 and passes the truncated amount to 0x47FEE0. A change in HP requests reaction 24 at 0x47FFF3. The reaction routine at 0x488CA0 selects portrait and speech variants. The upkeep pass at 0x4879F0 checks the Water Walk flag and skips free casts.

Run the following headless checks with the installed MM6 data after preflight.

- `shoreline_blocks_walking_in_but_allows_jumping_in_and_walking_out` and `water_timing_uses_game_ticks_and_resets_after_a_load` use synthetic inputs and clocks. Verify the boundary at 128 and 129 ticks, skipped five-minute intervals, rewinds and player replacement.
- `unprotected_water_hurts_each_member_but_not_on_a_bridge_or_in_air` uses installed portraits and audio with staged terrain. Before the fix all four members stayed at 30 HP. At maximum HP of 49, 59, 69 and 79 they now drop to 26, 25, 24 and 23 on contact. Check hurt frames, four loaded sound sources, hidden boots and the next hit.
- `water_walk_has_one_indicator_and_only_animates_on_water` seeds the buff and checks land, open water, SP depletion, restored mana and expiry. The boots hold while the buff is present without usable SP. They disappear at expiry.

A live comparison of the shoreline, sound mix and portrait timing with the original game remains open.

## Imported dungeon encounters

M7/M8 and P5. VI 0x48BEBE compares the unsigned difference between the one-based day and the DLV day at byte 4 with the map interval. A zero day also triggers a refill. OpenMM previously accepted a stale native actor table indefinitely. On expiry, reload the installation actors and generate new packs. A same-map load also checks the deadline. OpenMM stores the new generation and subsequent damage in its session. This does not rebuild the original game's entire native map delta.

In paired isolated MM6 loads with a removed Queen and a day-one population, 671 elapsed days preserved her removal and all 209 slots. At 672 days the Queen had 50 HP and the new table held 217 slots. Separate outdoor loads retained the original groups one day before expiry and replaced them exactly at 168 days for New Sorpigal and 672 days for Castle Ironfist. Run `dungeon_refill_replaces_fixed_and_generated_slots_on_load` and `imported_outdoor_refill_replaces_the_native_population_at_expiry` for the installed tables and loading path.

Run the installed tests imported_dungeon_uses_native_day_until_refilled and goblinwatch_transfers_render_data_and_keeps_door_geometry. Check one day before expiry, the exact deadline, a same-map load, a second visit after saving and a subsequent refill. A disposable imported checkpoint produced no living hostiles in Goblinwatch before the change and a populated encounter after it. A more recently populated dungeon kept its roster.

Enhanced lighting raises indirect light and the indoor sprite tint. Classic and daylight retain their previous values. Compare dark corners, a lit doorway and Torch Light in motion before considering P5 closed.

## VI loot generation and persistence

For LOOT-04, separate the reward roll from the search and inventory transfer. On the VI executable used for preflight (SHA-256 prefix `b804fda03f56`), 0x456353 combines a negative chest marker and the map tier. The six ordinary marker magnitudes across map levels 0 through 6 agree with the 42 inclusive ranges at 0x4C03A8. Each marker requests one to five attempts. A draw below 20 gives nothing, below 60 gives gold and the rest select an item. Fixed positive IDs keep their records. OpenMM generates when loading the chest. This does not establish identical RNG order.

The original category loop at 0x448A2B uses a zero draw when the total weight is zero. At 0x448A58 the first matching item therefore wins even with a zero weight. D02 event 17 step 2 exercises this for a tier-one amulet. Unrestricted selection at 0x448B2F stops on equality and 0x448B37 maps zero to item 1. For standard bonuses 0x448C56 also stops on equality. Special bonuses increment the draw before the comparison at 0x448E4E. Charge, condition, bonus and strength fields belong to the rolled item.

With VI preflight complete, run the focused checks from the workspace root.

```sh
cargo test -p openmm-data --lib -- --include-ignored inventory:: monsters::loot:: original_campaign_summons_resolve
cargo test -p openmm --lib -- --include-ignored chest drop loot corpse pickup ground_item space_searches_below only_picking_up
cargo test -p openmm-data --example resource_audit
```

The scripted chest sweep selects the empty, gold and item branches at all 355 distinct EVT chest targets, then checks each visible slot and the complete set of item records after native reload. The generated chest ring check rejects a full pack, patches a native chest, reopens with different rolls and transfers once. The ring test checks all 100 bonus percentile draws at each tier, then equips and reloads a representative of each outcome. The corpse check covers fixed items, repeat eligibility, typed treasure, charged wands and artifact history. The Darkmoor checkpoint check compares a modified sword with a plain control in both the session and the native DLV. MMExtension's VI MapObject stores the 28-byte item at offset 0x24 of the 100-byte object. Direct pickup and Telekinesis preserve that record. These are scripted tests. They do not compare a live original run, the exact random stream or every special effect in combat.

### Reanimate and corpse rewards

For LOOT-04, Windows VI b804fda03f56 checks the target at 0x429249. On success 0x42926F–0x429282 clears the random item chance, both gold dice fields, treasure tier and category at actor offsets 0x36 through 0x3A. OpenMM follows these VI writes, which leave quest and carried items intact. A reward already held for a full pack stays pending in the OpenMM snapshot.

Run the installed game tests above with the additional filter `reanimate_`. The regression casts spell 89 and stages the second death before searching. Before the fix a raised goblin yielded 10 gold. The control goblin still yields 4–16 and the raised one yields zero. The data tests check fixed and random items separately. The snapshot test reloads the pending roll and raised flag. The native slot test checks that writing the five cleared fields preserves the adjacent level and flight bytes. A live VI save exchange with a raised quest carrier remains untested.
