# MM6 playability scorecard · v1

[Delivery ledger](progress.md) · [Release runs](release.md#release-test-runs) · [Journal](quest-coverage.md) · [Spells](spell-coverage.md) · [Maps](map-coverage.md) · [Compatibility map](coverage.md)

**What counts.** A–J split the existing release runs into checkpoints. K–P cover the rest of the player experience. Each group has eight equally weighted checks, including one continuous or paired exercise at the end. Use `just mm6-progress --log target/mm6-tests.log` after the installed-data suite. A named regression earns one point only if it passes in that log. A dash earns zero. The test names are exact Rust function names. A test can count only once. Keep the denominator fixed in v1. Replace dashes with tests when the stated scope passes, retain failures, and version any scope changes.

**Limits.** This measures reproducible coverage of playable behaviors. A test may supply preconditions, use headless input or exercise only one branch. No score overrides an open campaign blocker. The last check of each group tracks integrated proof separately. A gap in proof does not imply the feature is missing. For original fidelity see the ledger, and for breadth see the quest, spell and map inventories. Do not mix Modern screenshots into Classic evidence.

## Baseline and next run

At the first installed-data check, 93 of 128 checkpoints had passing evidence (72.7%). No group had its eighth check proven. Independent inventories linked 37 of 52 journal entries, 36 of 99 spell effects and 24 of 67 map records. Several entries share a test. Treat these inventories separately.

[C7 now passes with a Quick Start party](checks.md#abandoned-temple-route). For the next playability milestone, start a custom party through menus, restart from a save, then play New Sorpigal, Goblinwatch and the Abandoned Temple. Record the first failed action, map and save. Check the key, door collision, damage, loot, rest, Spider Queen proof, turn-in and repeat reward after a second restart. Close A7, A8 or C8 only for the steps actually proven.

Use the original MM6 archives including the stock new.lod. Keep any modified installation untouched and set OPENMM_PATH_MM6 to a separate stock fixture. From the repository root in Bash run

```bash
set -o pipefail
cargo test --locked --workspace --lib -- --include-ignored 2>&1 | tee target/mm6-tests.log
just mm6-progress --log target/mm6-tests.log --gaps
```

A successful log alone cannot prove that optional data tests found their fixtures. Keep the revision and fixture identity with each published result. The command without a log reports links only.

## A · Starting a party

Check | Scope | Local regression
---|---|---
A1 | Apply installed party creation defaults | installed_party_creation_defaults
A2 | Reset party resources and opening quest flags | reset_campaign_discards_developer_progress
A3 | Spawn at the correct map pose | quick_start_is_not_the_previous_campaign
A4 | Supply both starter kits with skills, rings and a single letter | native_starters
A5 | Scroll and edit named save slots | named_slots_edit_scroll_and_never_treat_double_click_as_load
A6 | Confirm only the intended save name and slot | save_confirmation_belongs_to_the_current_name_and_slot
A7 | Verify all four custom characters retain chosen appearance, attributes and skills after a cold start | -
A8 | Create a custom party through menus, visit town, save, exit and resume with the same party | -

## B · Opening quests

Check | Scope | Local regression
---|---|---
B1 | Block both letter rewards without the letter | missing_letter_blocks_both_rewards
B2 | Find the letter in any backpack | direct_letter_delivery_searches_every_pack
B3 | Keep quest state through two reloads | letter_quest_survives_two_checkpoint_loads
B4 | Preserve the letter topic on candelabra turn-in | candelabra_removal_survives_reload_without_replacing_the_letter_topic
B5 | Update the journal from EVT changes | journal_tracks_evt_changes
B6 | Resolve player-facing objective labels | journal_resolves_live_asset_labels
B7 | Compare both recipients' gold, award, XP and topic changes after repeat clicks with MM6 | -
B8 | Complete both routes from separate fresh saves via visible dialogue, reopen and rule out repeat payment | -

## C · First dungeons

Check | Scope | Local regression
---|---|---
C1 | Reject Goblinwatch entry without the key | goblinwatch_denies_entry_without_janices_key
C2 | Synchronize door movement and collision | door_events_move_the_same_barrier_for_bodies_and_rays
C3 | Reset the Goblinwatch trap after teleport | goblinwatch_teleport_and_trap_reset
C4 | Retain opened chest contents across reloads | opened_chests_remain_map_local_and_keep_their_contents_on_reload
C5 | Preserve the ambush through combat and a checkpoint | goblinwatch_ambush_survives_combat_and_checkpoint
C6 | Return from the vault with proof and claim the reward | goblinwatch_round_trip
C7 | Walk D02 from entrance to Spider Queen and back without staged loot | goblinwatch_through_abandoned_temple
C8 | Complete both dungeons with doors, damage, loot, rest and return through live controls after restart | -

## D · Services and money

Check | Scope | Local regression
---|---|---
D1 | Spend a week on training and finish at nine | training_costs_a_week_and_ends_at_nine
D2 | Charge per level and recheck departure | training_charges_once_per_level_and_travel_rechecks_departure
D3 | Respect the first minute past shop refill | browsing_keeps_purchases_sold_until_the_first_minute_past_refill
D4 | Preserve item data and backpack footprint on purchase | purchase_moves_one_complete_record_and_reserves_the_footprint
D5 | Leave inventory and gold unchanged after rejection | shop_rejections_leave_backpack_and_gold_unchanged
D6 | Reject partial bank transactions | bank_never_creates_gold_or_partially_commits
D7 | Test sell, repair, identify and repurchase at each eligible vendor class | -
D8 | Buy, train to a facility cap, wait through restock, reload and reconcile money and gear | -

## E · Party development

Check | Scope | Local regression
---|---|---
E1 | Charge correct skill points and retain mastery up to rank 60 | spending_skill_points_preserves_mastery_and_stops_at_sixty
E2 | Switch the pupil in a pending lesson | changing_pupil_refreshes_an_open_lesson_before_acceptance
E3 | Recheck temporary Might at mastery purchase | mace_master_rechecks_might_at_payment_and_saves_only_one_lesson
E4 | Hide forbidden and known guild skills | guild_hides_known_and_forbidden_skills_and_rechecks_after_payment
E5 | Equip native gear and learn a book | native_gear_and_books
E6 | Apply enchanted gear to vitals, armor and resistance | enchanted_gear_changes_vitals_armor_and_spell_resistance
E7 | Check all twelve promotions with real acquisition and honorary awards | -
E8 | Train, promote, learn and cast through the same custom party without injecting proofs | -

## F · Advanced scripts and traps

Check | Scope | Local regression
---|---|---
F1 | Decode every selected installed EVT record in source order | original_scripts_keep_every_record_in_source_order
F2 | Read T7 Perception without mastery bits | t7_perception_uses_rank_not_mastery_bits
F3 | Resume trap clock once across rest and travel | trap_clock_resumes_after_marker_once_across_rest_and_map_changes
F4 | Resolve aimed dungeon fireball on contact without player mana | dungeon_fireball_waits_for_contact_and_uses_no_party_resources
F5 | Create collectible CD2 summon bursts | campaign_object_bursts_use_evt_speeds_and_drop_cd2_items
F6 | Persist an airborne and settled drop in an OpenMM checkpoint | darkmoor_drops_survive_checkpoint_and_leave_without_replaying_pickups
F7 | Compare CD1 summon groups, caps and reinforcement time with the original | -
F8 | Run T7, T1, CD1 and CD3 traps and summons under load without skipping script effects | -

## G · Travel and survival

Check | Scope | Local regression
---|---|---
G1 | Match scheduled route and training tables | scheduled_routes_and_training_limits_match_executable
G2 | Cancel or confirm border travel and handle shortages | overland_cancel_confirm_and_shortage
G3 | Keep following NPC actions and reset each slot | hire_actions_survive_saves_and_reset_per_slot
G4 | Keep party bank and inventory on defeat | defeat_keeps_bank_sp_and_inventory_and_sets_award
G5 | Refill encounters without replacing protected slots | encounter_refills_use_elapsed_days_and_preserve_quest_slots
G6 | Test Town Portal destination availability and travel across all six towns | -
G7 | Recall a saved beacon across maps and verify expiry | -
G8 | Travel by ship and coach with a hireling, return by portal and beacon, die, reload and reconcile time | -

## H · Council and Oracle

Check | Scope | Local regression
---|---|---
H1 | Assemble six Council objectives on one party | six_council_objectives_share_one_party
H2 | Require each award after exposure | council_admission_requires_each_of_the_six_awards_after_exposure
H3 | Recover one cloak and retain the traitor proof | silvertongue_investigation_recovers_one_cloak_and_persists_exposure
H4 | Obtain crystals and cube out of order across reloads | oracle_crystals_and_cube_reward_survive_reordering_and_reload
H5 | Gate Oracle exit and reach Control Center spawn | oracle_exit_requires_the_live_cube_quest_and_uses_the_control_center_spawn
H6 | Update Seer advice across campaign milestones | seer_advice_tracks_letter_council_and_oracle_across_reloads
H7 | Retrieve all four crystals from the appropriate dungeons under live enemy pressure | -
H8 | Reach the blasters from first Council visit without teleports or supplied quest inventory | -

## I · Hive and victory

Check | Scope | Local regression
---|---|---
I1 | Resolve native Hive boss roster slots | native_indoor_rosters_preserve_hive_boss_slots
I2 | Resolve reactor targets | hive_reactor_targets_resolve
I3 | Persist pending counterattacks and party damage | hive_counterattacks_survive_windup_and_party_damage_reloads
I4 | Preserve Queen and reactor flags and consume the ritual on exit | hive_reactor_and_queen_survive_checkpoints_and_exit_consumes_ritual
I5 | Lose without the ritual at reactor or exit | hive_missing_ritual_loses_at_reactor_or_exit
I6 | Decode installed ending movies and results assets | ending_movies_and_results_decode_from_the_installed_archives
I7 | Compare score, postgame gate and reload after both outcomes | -
I8 | Reach credits from fresh party using ordinary controls, no scripted jumps or staged carriers | -

## J · Saves and interchange

Check | Scope | Local regression
---|---|---
J1 | Round-trip a native template and leave the source intact | native_snapshot_roundtrip
J2 | Restore an OpenMM checkpoint without modifying the source | checkpoint_reloads_live_values_without_overwriting_source
J3 | Preserve native actor HP and removed slots | saved_actor_preserves_full_hp_and_omits_removed_slots
J4 | Merge imported actor and chest changes in one map | imported_chest_and_actor_share_one_native_delta
J5 | Write only the selected native pickup slot | imported_checkpoint_writes_only_the_native_placed_slot
J6 | Reject bad chest links on native write | native_chest_writes_only_selected_record_and_rejects_bad_links
J7 | Interrupt a save and reload the last good slot without partial writes | interrupted_replacement_reloads_the_last_complete_slot
J8 | Re-save enchanted equipment, charged wands, hirelings and map changes through both engines | -

## K · Combat and AI

Check | Scope | Local regression
---|---|---
K1 | Stop turn combat for input and resume after pass | turn_encounter_stops_for_input_and_resumes_after_pass
K2 | Resolve simultaneous turns in portrait order | simultaneous_turns_start_at_left_and_pass_in_portrait_order
K3 | Let an untargeted arrow provoke a civilian | untargeted_arrow_can_provoke_a_passing_civilian
K4 | Interrupt enemy release behind cover | ridge_cover_blocks_enemy_acquisition_and_interrupts_release
K5 | Pursue through a lifting door only with sufficient clearance | pursuit_waits_for_head_clearance_under_lifting_doors
K6 | Distinguish melee and ranged recovery | live_encounter_sight_melee_and_ranged_recovery
K7 | Verify multi-target attacks, fleeing and morale against the original in crowded rooms | -
K8 | Compare a complete fight in both modes with matched initial state including hits, interruptions, death and loot | -

## L · Magic, equipment and conditions

Check | Scope | Local regression
---|---|---
L1 | Learn all books and validate native cost, recovery and sound data | all_spellbooks_match_native_mastery_costs_recovery_and_sounds
L2 | Check mana, recovery and target before charging | casting_validates_mana_recovery_and_target_before_charging
L3 | Pay immediately and delay Armageddon damage until unpaused | armageddon_spends_mana_now_and_hits_after_two_unpaused_seconds
L4 | Apply potion blast and feedback once | potion_blast_commits_once_with_sound_reaction_and_impact
L5 | Move gear atomically and round-trip cell links | move_is_atomic_and_roundtrips_links
L6 | Preserve severe disease penalties over reload | severe_disease_changes_vital_limits_before_and_after_a_checkpoint
L7 | Exercise each spell effect across valid mastery and failure states | -
L8 | Learn and equip through UI, cast and cure, then compare active effects and expiry through rest and reload | -

## M · Time, navigation and map lifecycle

Check | Scope | Local regression
---|---|---
M1 | Wait for free and charge once for sleep | short_wait_is_free_sleep_charges_once_and_long_waits_cause_weakness
M2 | Wake a character for interrupted camp and replay the group | interrupted_camp_wakes_one_member_and_replays_its_group
M3 | Preserve native clock fractions | native_real_time_preserves_half_minutes_and_calendar_jumps
M4 | Warn once and damage only on an unprotected long fall | descent_warns_once_and_only_long_unprotected_landings_hurt
M5 | Reveal and retain viewed Goblinwatch outlines | goblinwatch_reveals_only_seen_outlines_and_retains_them_when_turning
M6 | Reset encounter map without clearing letters | map_refill_retires_the_ambush_without_resetting_letter_progress
M7 | Verify every map entrance and exit with supported arrival and return under live collision | -
M8 | Cross outdoor and indoor thresholds, rest through midnight, save and return with matching encounter and map state | -

## N · NPCs, services and side quests

Check | Scope | Local regression
---|---|---
N1 | Retain a recruited NPC after movement and reload | recruited_npc_remembers_move_and_returns_after_reload
N2 | Confirm offers and dismiss without a refund | dialogue_offer_requires_confirmation_and_dismissal_is_not_a_refund
N3 | Preserve regional news and quest topics together | regional_news_survives_a_checkpoint_without_replacing_quest_topics
N4 | Bind temple and departure actions to the active portrait | active_portrait_changes_temples_and_departures_and_bank_prompts
N5 | Pay once for guild enrollment | enrollment_grants_the_whole_party_membership_for_one_fee
N6 | Unlock a regional tavern tip after a drink | tavern_drink_unlocks_one_regional_tip_and_survives_reload
N7 | Check hire fees and actual passive or active effects across every eligible profession | -
N8 | Complete the side objectives through their original triggers with prerequisite and duplicate-reward checks | -

## O · Controls, menus and media

Check | Scope | Local regression
---|---|---
O1 | Respect independent intro and logo preferences | startup_respects_independent_logo_and_intro_preferences
O2 | Route menu hotkeys and buttons consistently | menu_hotkeys_match_button_actions
O3 | Block input behind modals | modal_children_receive_input_but_covered_layers_do_not
O4 | Preserve clock and menu behavior during inspection | inspection_respects_existing_pauses
O5 | Bind building sounds to outcomes and the active speaker | house_audio_follows_service_result_and_active_portrait
O6 | Confirm gamepad interaction with NPC topics and layered dismissal | gamepad_selects_visible_npc_topics_and_b_closes_only_the_top_screen
O7 | Verify speech, ambience, effects and movies return cleanly after skip or device loss | -
O8 | Run startup through first town at 4:3 and widescreen with keyboard, mouse and controller, including focus changes | -

## P · Classic presentation and reliability

Check | Scope | Local regression
---|---|---
P1 | Update Classic daylight on whole minutes and clock jumps | classic_uses_whole_minutes_across_twilight_and_clock_jumps
P2 | Keep native sky colors | installed_classic_sky_colors
P3 | Blink the book marker while retaining HUD direction | map_arrows_follow_player_on_hud_and_in_book
P4 | Draw solid travel progress | travel_progress_is_a_solid_red_strip
P5 | Reproduce indoor camera and torch brightness at matched poses | -
P6 | Resolve Castle Ironfist minimap differences after matching discovery and zoom | -
P7 | Profile repeated map loads, dense combat and flight for stalls or retained memory | -
P8 | Replay the same route at multiple frame rates across Classic and Modern settings with identical gameplay state | -
