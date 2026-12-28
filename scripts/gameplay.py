"""Run named MM6 routes against the installed data without a renderer."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import time

from mm6_fixtures import ROOT, check_output, installation, route_environment

# Use unique test names so moving a test between Rust modules is harmless.
ROUTES = {
    "campaign": [
        "autosave_both_creation_paths_keep_the_starting_party",
        "autosave_uses_departure_pose_on_entry_and_exit_and_skips_excluded_moves",
        "autosave_cross_map_spells_keep_the_source_and_same_map_recall_skips_writing",
        "autosave_new_game_replaces_only_the_local_slot_and_loading_does_not_save",
        "opened_chests_remain_map_local_and_keep_their_contents_on_reload",
        "native_resave_replaces_stale_openmm_encounters",
        "quick_start_is_not_the_previous_campaign",
        "direct_letter_delivery_searches_every_pack",
        "baa_head_rewards_each_eligible_character_once_across_reloads",
        "profession_removal_preserves_unrelated_paid_slot",
        "darkmoor_drops_survive_checkpoint_and_leave_without_replaying_pickups",
        "chime_turn_in_removes_one_item_and_awards_the_whole_party",
        "only_picking_up_a_proof_marks_its_quest_bit",
        "worn_wand_ring_and_pack_survive_checkpoint",
        "beacon_restores_camera_through_both_event_paths",
        "master_town_portal_routes_all_six_choices_through_map_events",
        "beacon_keeps_partial_minutes_across_checkpoint_and_expires_at_the_exact_tick",
        "beacon_rechecks_expiry_before_spending_mana_or_queueing_travel",
        "installed_party_creation_defaults",
        "creation_stat_columns_and_load_calendar_stay_separate",
        "load_preview_uses_two_calendar_lines",
        "checkpoint_reloads_live_values_without_overwriting_source",
        "named_slots_edit_scroll_and_never_treat_double_click_as_load",
        "save_confirmation_belongs_to_the_current_name_and_slot",
        "prologue_waits_then_stops_at_the_last_row",
        "letter_quest_survives_two_checkpoint_loads",
        "missing_letter_blocks_both_rewards",
        "goblinwatch_denies_entry_without_janices_key",
        "goblinwatch_corridor_preserves_standing_height_and_limits_ascent",
        "goblinwatch_round_trip",
        "goblinwatch_through_abandoned_temple",
        "goblinwatch_attacks_rotate_and_persist",
        "stable_reward_changes_on_the_31st_midnight",
        "council_admission_requires_each_of_the_six_awards_after_exposure",
        "six_council_objectives_share_one_party",
        "quick_start_to_victory",
        "expedition_pays_for_recovery_once",
        "candelabra_removal_survives_reload_without_replacing_the_letter_topic",
        "harp_delivery_leaves_the_flute_and_unrelated_topic_in_place",
        "silver_helm_redirects_another_resident_after_payment",
        "snergle_axe_is_retained_and_the_unlock_bit_persists",
        "ethric_and_spider_queen_handins_clear_only_their_own_topics",
        "kilburn_shield_can_complete_council_admission_only_after_exposure",
        "ankh_delivery_pays_once_whether_stone_or_fleise_receives_it",
        "silvertongue_investigation_recovers_one_cloak_and_persists_exposure",
        "seer_advice_tracks_letter_council_and_oracle_across_reloads",
        "oracle_crystals_and_cube_reward_survive_reordering_and_reload",
        "hive_missing_ritual_loses_at_reactor_or_exit",
        "hive_reactor_and_queen_survive_checkpoints_and_exit_consumes_ritual",
        "knight_promotions_follow_the_second_npc_and_consume_proof",
        "cleric_promotions_distinguish_relic_from_restored_temple",
        "sorcerer_promotions_require_the_fountain_and_crystal",
        "paladin_promotions_return_the_escort_and_consume_proof",
        "archer_promotions_require_all_six_towers",
        "druid_promotions_retire_each_altar_topic",
    ],
    "world": [
        "overland_cancel_confirm_and_shortage",
        "new_sorpigal_round_trip_preserves_slots_without_a_load",
        "failed_disarm_then_reopen_and_pick_up_once",
        "telekinesis_keeps_the_chest_origin_for_trap_damage",
        "saved_blast_resumes_and_hits_only_once",
        "interrupted_camp_wakes_one_member_and_replays_its_group",
        "waiting_with_food_does_not_progress_illness_or_drain_vitals",
        "inspect_potion_heals_recipient_and_returns_bottle_to_owner",
        "successful_potion_mix_keeps_inventory_open_without_a_blast",
        "inspect_scroll_uses_no_mana_and_consumes_only_on_success",
        "horseshoe_awards_the_right_clicked_character_once",
        "calendar_tracks_date_daylight_and_phase",
        "hud_upload_keeps_pixels_for_later_book_discovery",
        "outdoor_book_frames_the_center_then_zooms_and_pans_inside_it",
        "book_buttons_use_native_zoom_limits_without_affecting_the_hud",
        "active_character_tabs_use_highlight_art_and_award_arrows_scroll",
        "character_sheet_groups_follow_learned_order_and_fit_the_frame",
        "dungeon_transition_waits_for_confirmation",
        "dungeon_transition_respects_gate_and_exit",
        "dungeon_transition_does_not_intercept_unmarked_transfers",
        "orchard_each_tree_rewards_once_across_reload",
        "goblinwatch_teleport_and_trap_reset",
        "map_refill_retires_the_ambush_without_resetting_letter_progress",
        "dragon_tower_requires_live_flight_and_an_intact_tower_after_reload",
        "short_wait_is_free_sleep_charges_once_and_long_waits_cause_weakness",
        "sleep_is_bounded_by_duration_and_independent_of_fps",
    ],
    "combat": [
        "defeated_party_waits_for_the_movie_and_returns_exactly_once",
        "curing_weakness_in_flight_restores_the_full_arrow_roll",
        "destroy_undead_casts_at_living_targets_but_does_not_hurt_them",
        "master_bow_fires_two_arrows_for_one_recovery",
        "untargeted_arrow_can_provoke_a_passing_civilian",
        "leaving_queued_impact_radius_before_release_avoids_the_blow",
        "recoil_pauses_pursuit_without_restarting_or_cancelling_a_windup",
        "native_spell_resumes_remaining_windup_and_releases_once",
        "a_stun_impulse_cannot_skip_a_thin_door",
        "a_second_strike_during_flight_makes_the_monster_turn_and_fight",
        "a_dodge_avoids_damage_and_flights_become_animated_impacts",
        "moon_ray_rolls_once_for_visible_monsters_and_healing",
        "ring_of_fire_provokes_exposed_bystanders_but_respects_cover_and_paralysis",
        "faction_alert_hit_and_death_do_not_chain_or_charge_for_witnesses",
        "simultaneous_turns_start_at_left_and_pass_in_portrait_order",
        "static_charge_debits_the_executable_cost_at_each_mastery",
        "recovery_ring_advances_only_its_wearer_on_a_goblin_tie",
        "a_charged_wand_uses_the_attack_command_and_no_spell_points",
        "carnage_hits_visible_bystanders_without_harming_the_party",
        "goblinwatch_ambush_survives_combat_and_checkpoint",
        "turn_encounter_stops_for_input_and_resumes_after_pass",
        "tied_enemies_start_together_and_release_on_their_own_animation_ticks",
        "final_tick_party_tie_precedes_enemy_and_clock_rollover",
        "pursuit_spends_movement_and_death_finishes_while_choosing",
        "turn_archer_circles_and_advances_initiative_during_flight",
        "turn_click_targets_hostiles_only_on_a_ready_turn",
        "turn_view_plays_attacks_and_holds_the_last_corpse_frame",
        "turn_indicators_use_passive_timed_sprites_at_the_native_bounds",
        "ridge_cover_blocks_enemy_acquisition_and_interrupts_release",
        "hive_counterattacks_survive_windup_and_party_damage_reloads",
        "pursuit_waits_for_head_clearance_under_lifting_doors",
        "paused_physical_attack_respects_recovery_and_processes_lethal_hit",
        "outdoor_ridge_stops_targeting_and_blasts_at_the_projectile_surface",
        "blast_range_includes_party_extent_but_stops_at_cover",
        "casting_validates_mana_recovery_and_target_before_charging",
        "moon_ray_rolls_once_for_visible_monsters_and_healing",
        "surplus_food_spends_mana_and_recovery_with_failure_feedback",
        "a_learned_bolt_can_fire_into_empty_space",
        "armageddon_spends_mana_now_and_hits_after_two_unpaused_seconds",
        "telekinesis_collects_only_the_nearest_visible_drop",
        "scripted_conditions_reapply_and_clear_on_the_target_only",
        "severe_disease_changes_vital_limits_before_and_after_a_checkpoint",
        "dungeon_fireball_waits_for_contact_and_uses_no_party_resources",
        "potion_blast_commits_once_with_sound_reaction_and_impact",
        "turn_detection_promotes_visible_monsters_at_the_integer_radius",
        "goblin_melee_uses_native_diagonal_rounding",
        "noon_waiver_precedes_the_mana_check_and_keeps_recovery",
        "equipping_and_stowing_arthur_refreshes_maximum_health_without_healing",
    ],
    "town": [
        "autosave_paid_travel_keeps_departure_clock_and_does_not_repeat_after_rest",
        "purchased_weapon_can_be_sold_once_after_party_reload",
        "browsing_keeps_purchases_sold_until_the_first_minute_past_refill",
        "incapacitated_speaker_cannot_keep_a_shop_page_or_order_a_drink",
        "cycling_portraits_preserves_training_visit_pack_and_bank_entry",
        "training_charges_once_per_level_and_travel_rechecks_departure",
        "dialogue_offer_requires_confirmation_and_dismissal_is_not_a_refund",
        "follower_action_uses_native_topic_and_daily_clock",
        "temple_treats_rest_resistant_conditions_without_resetting_fatigue",
        "native_topics_recover_only_missing_items_and_renew_once_per_month",
        "native_topics_bounty_kill_credit_pays_only_once",
        "native_topics_arena_declines_early_claim_and_prevents_double_payment",
        "sleep_dispatches_nicolai_departure_once",
        "throne_entry_serves_a_sentence_at_the_reputation_boundary",
        "shop_repairs_then_identifies_loot_once_per_quote",
        "native_services_use_the_live_world_and_existing_transition_queue",
        "oracle_exit_requires_the_live_cube_quest_and_uses_the_control_center_spawn",
        "changing_pupil_refreshes_an_open_lesson_before_acceptance",
        "guild_hides_known_and_forbidden_skills_and_rechecks_after_payment",
        "shop_rejections_leave_backpack_and_gold_unchanged",
        "temple_rewards_use_each_donor_and_survive_party_roundtrip",
        "tavern_drink_unlocks_one_regional_tip_and_survives_reload",
        "regional_news_survives_a_checkpoint_without_replacing_quest_topics",
        "recruited_npc_remembers_move_and_returns_after_reload",
        "sword_might_counts_an_active_spell_but_not_an_expired_one",
        "mace_master_rechecks_might_at_payment_and_saves_only_one_lesson",
    ],
}


def test_binary():
    build = subprocess.run(
        ["cargo", "test", "--locked", "-p", "openmm", "--lib", "--no-run",
         "--message-format=json-render-diagnostics"],
        cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True,
    )
    for line in build.stdout.splitlines():
        artifact = json.loads(line)
        if (artifact["reason"] == "compiler-artifact" and artifact.get("executable")
                and artifact["target"]["name"] == "openmm" and artifact["profile"]["test"]):
            return artifact["executable"]
    raise SystemExit("Cargo did not provide the OpenMM library test executable")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("route", nargs="?", choices=["all", "goblinwatch", *ROUTES], default="all")
    parser.add_argument("--report", type=Path, help="Create a new JSON result file")
    args = parser.parse_args()
    try:
        root = installation(campaign=args.route in ("campaign", "all"))
        if args.report:
            check_output(args.report, root)
    except (ValueError, OSError) as error:
        parser.error(str(error))
    env = route_environment()
    env["OPENMM_PATH_MM6"] = str(root)
    binary = test_binary()
    cwd = ROOT / "openmm"
    listing = subprocess.check_output([binary, "--list"], cwd=cwd, text=True, env=env)
    names = [s.removesuffix(": test") for s in listing.splitlines() if s.endswith(": test")]
    results = []
    for group, cases in ROUTES.items():
        if args.route == "goblinwatch":
            cases = [case for case in cases if case.startswith("goblinwatch_")]
        elif args.route not in ("all", group):
            continue
        for case in cases:
            matches = [name for name in names if name.split("::")[-1] == case]
            duels = []
            start = time.monotonic()
            if len(matches) != 1:
                error = f"Expected exactly one registered test, found {matches}"
            else:
                try:
                    run = subprocess.run(
                        [binary, "--exact", matches[0], "--include-ignored", "--show-output"],
                        cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                        text=True, errors="replace", timeout=120,
                    )
                    duels = [line.removeprefix("HIVE DUEL ") for line in run.stdout.splitlines()
                             if line.startswith("HIVE DUEL ")]
                    passed = run.returncode == 0 and "test result: ok. 1 passed;" in run.stdout
                    error = None if passed else run.stdout or f"Exit code {run.returncode}"
                except subprocess.TimeoutExpired:
                    error = "Exceeded 120 seconds"
            elapsed = round(time.monotonic() - start, 3)
            results.append(dict(route=group, case=case, seconds=elapsed, error=error))
            print(f"{'FAIL' if error else 'PASS'} {group}/{case} ({elapsed}s)", flush=True)
            if duels:
                results[-1]["hive_duels"] = duels
                for duel in duels:
                    print(f"  Campaign combat — {duel}", flush=True)
            if error:
                print(error, file=sys.stderr)
    failed = sum(bool(row["error"]) for row in results)
    print(f"{len(results)-failed}/{len(results)} gameplay scenarios passed")
    if args.report:
        with args.report.open("x", encoding="utf-8") as file:
            json.dump(results, file, indent=2)
    return int(bool(failed) or not results)


if __name__ == "__main__":
    sys.exit(main())
