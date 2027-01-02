# MM6 delivery ledger

[Playability scorecard](acceptance.md) · [Compatibility map](coverage.md) · [Area status](../status.md#vi-tracker) · [Evidence](checks.md)

Run `just mm6-progress` for current counts and open work. Use `just mm6-progress --log PATH` to check named tests against the output of a successful installed-data `cargo test --locked --workspace --lib -- --include-ignored` run. Verify the fixture paths first. Cargo can print success for a test that returned early without game data.

**What the numbers mean.** Area status covers the 20 VI rows of the existing tracker. START and SKILL are narrow rules. FIGHT is a whole system. Counting rows measures review coverage, not how much game is finished. The cases below are an expandable acceptance list, not a random sample. Do not combine them into a completion percentage.

**Keep the case ID when updating evidence.** Verified requires the [tracker standard](../status.md#reading-and-updating-this-page). Tested means a named local check exists. Staged means the harness supplies a step. Difference is an observed discrepancy that needs a fresh matched comparison. Missing identifies a specific absent path. Open means we lack evidence either way. Add a row when discovering a separate gap. Change its state only with evidence for that exact scope. Keep verified and tested cases closed to implementation work unless a regression or new discrepancy appears.

Case | State | Acceptance case or remaining work | Evidence | Local regression
---|---|---|---|---
START-01 | Verified | Reset starting resources and clock | [C01](checks.md#c01) | reset_campaign_discards_developer_progress
START-02 | Verified | Set both initial quest flags | [C02](checks.md#c02) | reset_campaign_discards_developer_progress
START-03 | Verified | Place Quick Start party at the original position and yaw | [C03](checks.md#c03) | quick_start_is_not_the_previous_campaign
START-04 | Open | Separate random starter rolls from XP and inventory mismatches on independent starts | [Route](checks.md#paired-route-comparison) | -
START-05 | Tested | Generate a level-two starter ring and place initial items in native cells | [Starting items](checks.md#starter-equipment-and-inventory-size) | native_starters
START-06 | Tested | Keep four custom characters and Janice’s key through a cold restart | [Town checkpoint](checks.md#custom-party-restart) | custom_party_survives_town_and_cold_restart
SKILL-01 | Verified | Pay rank plus one, retain mastery and stop at 60 | [C04](checks.md#c04) | spending_skill_points_preserves_mastery_and_stops_at_sixty
DATA-01 | Tested | Read and reconstruct the native save template without altering the input | [Archive checks](checks.md#lod-and-save-round-trips) | native_snapshot_roundtrip
EVT-01 | Tested | Reproduce 14,477 records across 68 selected scripts, including duplicate labels | [C05](checks.md#c05) | original_scripts_keep_every_record_in_source_order
SCRIPT-01 | Tested | Apply EVT skill changes to the chosen saved character | [C05](checks.md#c05) | evt_skill_changes_follow_target_and_saved_slot
SCRIPT-02 | Tested | Create CD2 object bursts with scripted speeds and collectible items | [C14](checks.md#c14) | campaign_object_bursts_use_evt_speeds_and_drop_cd2_items
SAVE-01 | Tested | Restore a checkpoint without overwriting its source | [C06](checks.md#c06) | checkpoint_reloads_live_values_without_overwriting_source
SAVE-02 | Tested | Write a native chest and actor in the same delta | [Actor saves](checks.md#native-actor-checkpoint) | imported_chest_and_actor_share_one_native_delta
SAVE-03 | Open | Verify reverse exchange, live wand use and portrait transfers after the staged equipment re-save | [Equipment readback](checks.md#recovery-and-equipment-readback) | -
SAVE-04 | Tested | Preserve Q130, the heart, awards and payouts through MM6 re-saves of the temple route | [Readback](checks.md#temple-readback) | goblinwatch_through_abandoned_temple
SAVE-05 | Tested | Ignore a stale session when MM6 advances all three native clocks | [Reimport](checks.md#native-encounter-reimport) | native_resave_replaces_stale_openmm_encounters
SAVE-06 | Tested | Export fresh encounter slots to native map deltas for the paired route | [Readback](checks.md#matched-encounter-exports) | route_population_replaces_stale_roll_and_retains_map_tail
SAVE-07 | Tested | Resume a native cast for the remaining ticks and release once | [Queued melee](checks.md#queued-melee-and-saved-actions) | native_spell_resumes_remaining_windup_and_releases_once
SAVE-08 | Tested | Write the remaining native action and clear it after release | [Queued melee](checks.md#queued-melee-and-saved-actions) | native_cast_round_trip_counts_down_and_clears_after_release
SAVE-09 | Tested | Reload the previous slot after process exit before rename and retry | [J7](checks.md#interrupted-replacement) | interrupted_replacement_reloads_the_last_complete_slot
SAVE-10 | Tested | Clear the previous scene before capture and tolerate an abandoned preview file | [Previews](checks.md#checkpoint-previews) | interrupted_preview_never_shows_the_previous_checkpoint
SAVE-11 | Tested | Write a local autosave at campaign start and before map departure | [Automatic saves](save-runs.md#automatic-saves) | autosave_uses_departure_pose_on_entry_and_exit_and_skips_excluded_moves
TIME-01 | Tested | Preserve fractional time across calendar jumps | [Clock](checks.md#real-time-clock) | native_real_time_preserves_half_minutes_and_calendar_jumps
QUEST-01 | Tested | Withhold the letter and block both rewards | [C07](checks.md#c07) | missing_letter_blocks_both_rewards
QUEST-02 | Tested | Retain letter quest state through two reloads | [C07](checks.md#c07) | letter_quest_survives_two_checkpoint_loads
QUEST-03 | Open | Independently earn the vault code in both games and compare first and repeated hand-in after reload | [Route](checks.md#paired-route-comparison) | -
QUEST-04 | Tested | Accept Buford’s proof from a native cursor record and clear it on reload | [Cursor](checks.md#native-cursor-proof) | buford_accepts_native_cursor_proof_once_across_reload
QUEST-05 | Tested | Walk D02 after Janice, fight the queen and return to Buford with proof | [Temple](checks.md#abandoned-temple-route) | goblinwatch_through_abandoned_temple
QUEST-06 | Tested | Set Longfang proof flag on pickup and clear after delivery | [Proof](checks.md#proof-pickup-flags) | longfang_proof_marks_the_quest_until_humphrey_receives_it
QUEST-07 | Open | Complete the temple with random packs active throughout travel and revisit with the same party | [Temple](checks.md#abandoned-temple-route) | -
NPC-01 | Tested | Restore a recruited NPC after movement and reload | [NPCs](checks.md#npc-dialogue-layout) | recruited_npc_remembers_move_and_returns_after_reload
NPC-02 | Tested | Recover one missing item and renew pilgrimage flags once a month | [Seer](checks.md#town-services-and-arena) | native_topics_recover_only_missing_items_and_renew_once_per_month
ECON-01 | Tested | Preserve sold stock up to the refill boundary | [Services](checks.md#c20) | browsing_keeps_purchases_sold_until_the_first_minute_past_refill
ECON-02 | Open | Compare Circus admission, token consumption across portraits and repeat prizes | [Circus](world-runs.md#optional-activities) | -
ECON-03 | Tested | Pay one bounty after staged kill credit at house 89 | [Bounty](checks.md#town-services-and-arena) | native_topics_bounty_kill_credit_pays_only_once
ECON-04 | Tested | Repair and identify through a covered pack cell once per quote | [Weapon shop](checks.md#town-services-and-arena) | shop_repairs_then_identifies_loot_once_per_quote
PARTY-01 | Tested | Rest removes temporary conditions and applies illness penalties | [Rest](checks.md#rest-and-illness) | rest_removes_only_temporary_conditions_and_penalizes_illness
LOOT-01 | Tested | Prevent duplicate stable pickups on map staging | [Pickups](checks.md#ground-pickups-and-portrait-feedback) | staging_does_not_duplicate_stable_pickups
LOOT-02 | Tested | Save and restore CD2 drops across OpenMM checkpoints and map visits | [Drops](checks.md#discovery-and-dropped-items) | darkmoor_drops_survive_checkpoint_and_leave_without_replaying_pickups
LOOT-03 | Tested | Write dynamic CD2 drops to native DLV and verify collection in MM6 after reload | [Native re-save](checks.md#darkmoor-native-drops) | replacing_drop_suffix_preserves_native_slots_and_chest_tail
LOOT-04 | Open | Compare corpse eligibility, drops and reload for an air elemental and a goblin | [Reproduction](../todo.md#combat-comparisons) | -
LOOT-05 | Tested | Search a fallen Goblin once with Space while respecting cover | [Search](checks.md#combat-keys-and-space-search) | space_searches_opaque_corpse_pixels_once
LOOT-06 | Tested | Search the same fallen Goblin with controller West while respecting cover | [Controller search](checks.md#combat-keys-and-space-search) | gamepad_searches_opaque_corpse_pixels_once
LOOT-07 | Open | Compare Space and direct targeting between adjacent Control Center chests from matched poses | [Chest selection](checks.md#campaign-pickups) | -
WORLD-01 | Tested | Move door collision for both movement and rays | [Door checks](checks.md#weapon-and-cover-checks) | door_events_move_the_same_barrier_for_bodies_and_rays
WORLD-02 | Tested | Reject unsupported steps at the D02 cave bend | [Floor](checks.md#temple-floor-boundary) | temple_shortcut_cannot_walk_out_of_the_dungeon
WORLD-03 | Open | Follow Sunday route 3 to the Arena, exercise NPC 307 and verify reward and return | [Arena](world-runs.md#optional-activities) | -
WORLD-04 | Tested | Launch a grounded X jump on short and long frames and land | [Jump](checks.md#combat-keys-and-space-search) | free_cursor_allows_jump_takeoff_and_landing
WORLD-05 | Tested | Restore Classic map fog after a temporary clear override | [Weather](checks.md#classic-weather) | classic_weather_restores_map_fog_after_console_override
WORLD-06 | Tested | Reject early and repeated Arena claims with staged arrival and victory | [Arena](checks.md#town-services-and-arena) | native_topics_arena_declines_early_claim_and_prevents_double_payment
WORLD-07 | Tested | Refill an imported dungeon once at its deadline and retain the new seed | [Refills](checks.md#encounter-refills) | imported_dungeon_uses_native_day_until_refilled
AI-01 | Tested | Block acquisition and interrupt release behind a ridge | [AI](checks.md#monster-decisions-and-initiative) | ridge_cover_blocks_enemy_acquisition_and_interrupts_release
AI-02 | Open | Check whether draw distance changes enemy recovery and Moon Ray targets at a fixed pose | [Reproduction](../todo.md#combat-comparisons) | -
AI-03 | Tested | Pursue the party from the Self Guild balcony through the corridor to the street | [Outdoor movement](checks.md#self-guild-balcony-pursuit) | balcony_pursuit_uses_the_guild_corridor
FIGHT-01 | Tested | Resolve live enemy melee and ranged recovery | [Encounters](checks.md#monster-decisions-and-initiative) | live_encounter_sight_melee_and_ranged_recovery
FIGHT-02 | Open | Match one Goblinwatch attack, interruption, recovery and return strike in both real time and turn mode | [Combat](checks.md#monster-decisions-and-initiative) | -
FIGHT-03 | Difference | Match temple-exit movement, targets and damage across repeated equal-clock runs | [Exit](checks.md#temple-exit-combat) | -
FIGHT-04 | Tested | Distinguish adjacent goblin melee positions after integer rounding | [Melee](checks.md#monster-decisions-and-initiative) | goblin_melee_uses_native_diagonal_rounding
FIGHT-05 | Tested | Promote an existing real-time pursuit when entering turn movement | [Detection](checks.md#monster-decisions-and-initiative) | turn_detection_promotes_visible_monsters_at_the_integer_radius
FIGHT-06 | Tested | Include the casting animation in real-time monster recovery | [Timer](checks.md#temple-exit-combat) | mage_cast_includes_action_length_in_realtime_recovery
FIGHT-07 | Tested | Separate approaching melee pursuers on the same floor indoors and outdoors | [Contact](checks.md#temple-exit-combat) | pursuing_pack_separates_only_on_the_same_floor_and_in_front
FIGHT-08 | Open | Distinguish center-ray selection of civilians from explicit clicks and projectile interception | [Reproduction](../todo.md#combat-comparisons) | -
FIGHT-09 | Open | Compare arrow damage when Weakness is cured in flight | [Reproduction](../todo.md#combat-comparisons) | -
FIGHT-10 | Tested | Draw again on queued melee impact without launching a projectile | [Queued melee](checks.md#queued-melee-and-saved-actions) | queued_melee_draws_again_without_launching_a_projectile
FIGHT-11 | Tested | Use saved attack dice with the primary flat bonus at impact | [Queued melee](checks.md#queued-melee-and-saved-actions) | saved_goblin_reselects_its_own_attack_at_impact
FIGHT-12 | Tested | Separate the queued melee impact radius from swing initiation | [Queued melee](checks.md#queued-melee-and-saved-actions) | queued_melee_range_is_independent_of_swing_initiation
MAGIC-01 | Tested | Learn 99 books and check mastery costs, recovery and sound data | [Spells](spells.md#player-casting) | all_spellbooks_match_native_mastery_costs_recovery_and_sounds
MAGIC-02 | Tested | Split Ice Blast on contact and apply damage only from shards | [Ice Blast](checks.md#ice-blast) | ice_blast_splits_on_contact_and_only_shards_deal_damage
MAGIC-03 | Verified | Match Expert Static Charge SP debit at one, two and seven starting SP on Windows build b804fda03f56 | [Native debit](checks.md#spell-costs-and-beacon-expiry) | static_charge_debits_the_executable_cost_at_each_mastery
MAGIC-04 | Open | Check Destroy Undead with a nearer living enemy and a visible undead target | [Reproduction](../todo.md#combat-comparisons) | -
MAGIC-05 | Open | Compare pitched beacon recall on the same and another map and check fractional expiry | [Beacon](world-runs.md#travel) | -
MAGIC-06 | Tested | Preserve signed pitch when placing, reading and recalling a beacon without changing Town Portal | [Executable and headless recall](checks.md#beacon-pitch) | beacon_restores_camera_through_both_event_paths
MAGIC-07 | Tested | Charge Static Charge at each rank in the party and save and launch a projectile | [Cast costs](checks.md#spell-costs-and-beacon-expiry) | static_charge_debits_the_executable_cost_at_each_mastery
MAGIC-08 | Tested | Preserve a fractional-minute beacon deadline through placement and checkpoint | [Expiry](checks.md#spell-costs-and-beacon-expiry) | beacon_keeps_partial_minutes_across_checkpoint_and_expires_at_the_exact_tick
MAGIC-09 | Tested | Reject expired beacon choices before spending SP, starting recovery or moving | [Payment](checks.md#spell-costs-and-beacon-expiry) | beacon_rechecks_expiry_before_spending_mana_or_queueing_travel
UI-01 | Tested | Select map arrow by facing and blink the book marker independently | [Map](checks.md#classic-party-panels-and-map) | map_arrows_follow_player_on_hud_and_in_book
UI-02 | Tested | Retain discovered Goblinwatch outlines after turning | [Discovery](checks.md#discovery-and-dropped-items) | goblinwatch_reveals_only_seen_outlines_and_retains_them_when_turning
UI-03 | Difference | Recapture Castle Ironfist minimap and isolate scale, center and reveal differences | [Frames](checks.md#classic-frame-review) | -
UI-04 | Open | Compare thin faces and moving doors with native outline flags at matched poses | [Discovery](checks.md#discovery-and-dropped-items) | -
UI-05 | Tested | Default Classic to smooth turning and allow either stepped turn mode | [Preferences](checks.md#advanced-preferences) | classic_defaults_to_smooth_turning_and_allows_stepped_turns
UI-06 | Tested | Select a load slot beyond the end of a short name across all seven rows | [Load buttons](checks.md#custom-party-restart) | load_rows_select_beyond_the_end_of_a_short_name
GPU-01 | Difference | Match Goblinwatch wall edges at fixed effective pose, then measure wall brightness with identical Torch Light state | [Frames](checks.md#classic-frame-review) | -
GPU-02 | Difference | Match D02 corridor lighting and revealed minimap at the entrance | [Temple readback](checks.md#temple-readback) | -
MEDIA-01 | Tested | Trigger hurt speech on landing after a long fall | [Feedback](checks.md#ground-pickups-and-portrait-feedback) | a_long_fall_plays_the_hurt_voice_only_on_landing
END-01 | Staged | Walk between objectives, fight carriers with retaliation and cross the full Hive | [Pickup tracker](campaign-runs.md#campaign-pickup-tracker) | quick_start_to_victory
