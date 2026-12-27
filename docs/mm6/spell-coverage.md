# MM6 spell effect coverage

IDs and names follow the [spell table](spells.md). Each named regression checks at least one spell-specific result. Some exercise a formula or a seeded effect directly. None of these entries alone establishes visual or end-to-end parity.

A dash means no dedicated effect assertion was located. Book data, costs, eligibility, targeting flags and shared helpers alone do not qualify. The last column identifies the next check, including for spells that may already work.

ID | Spell | Regression | Scope and remaining check
---|---|---|---
1 | Torch Light | casting_validates_mana_recovery_and_target_before_charging | Buff power and expiry after casting. Check scene lighting.
2 | Flame Arrow | a_learned_bolt_can_fire_into_empty_space | Untargeted launch and resource use. Check damage on contact.
3 | Protection from Fire | protections_affect_only_matching_damage_and_expire | Seeded protection reduces fire damage until expiry. Check cast.
4 | Fire Bolt | direct_missiles_use_the_native_launch_height | Launch height. Compare damage across skill levels and fire resistance.
5 | Haste | basic_target_expert_party_and_combined_effects | Expert party buff skips a weak member. Check recovery and expiry.
6 | Fireball | dungeon_fireball_waits_for_contact_and_uses_no_party_resources | Dungeon impact and party damage. Check player cast.
7 | Ring of Fire | ring_of_fire_provokes_exposed_bystanders_but_respects_cover_and_paralysis | Bystander aggression and cover. Check radius boundary.
8 | Fire Blast | fan_casts_keep_the_native_arc_across_masteries | Launch height and angles at each rank. Check live camera pitch near enemies.
9 | Meteor Shower | targeted_meteor_glances_off_before_ground_damage | A staged meteor glances off a monster and damages it on ground impact. Compare live spread.
10 | Inferno | visible_spells_burst_once_per_actor_within_depth | Per-target burst and depth. Check damage through cover.
11 | Incinerate | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range against a resistant enemy.
12 | Wizard Eye | learned_party_buffs_expire_on_the_expected_minute | Learned cast, mastery and expiry minute. Compare revealed markers across mastery levels and expiry.
13 | Static Charge | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. [Mana debit](checks.md#spell-costs-and-beacon-expiry) at all ranks. Expert debit matched live MM6 at one, two and seven starting SP.
14 | Protection from Electricity | protection_spells_write_only_their_resistance_until_expiry | Resistance slot, power, mastery and expiry. Check electrical damage before and after expiry.
15 | Sparks | sparks_rebound_without_impact_then_expire | Projectile bounces and expires. The [fan test](checks.md#fan-spell-trajectories) covers launch angles. Check actor contact.
16 | Feather Fall | learned_party_buffs_expire_on_the_expected_minute | Learned cast, mastery and expiry minute. Compare landing damage with and without the buff.
17 | Shield | defensive_and_attack_boons_expand_at_expert | Power, party targeting and expiry at each rank. Compare ranged damage to the selected member and party.
18 | Lightning Bolt | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check lightning damage and resistance.
19 | Jump | jump_requires_support_and_keeps_heading | Grounded spell impulse, heading and airborne rejection. Check height and landing near an obstacle.
20 | Implosion | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range and resistance.
21 | Fly | flight_flag_is_distinct_from_the_fly_spell | Seeded flight buff and airborne state survive reload and expire. Check takeoff.
22 | Starburst | outdoor_spells_launch_without_targets_and_burst_on_terrain | Eight untargeted stars reach flat terrain. Check impacts near buildings.
23 | Awaken | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check sleep age boundaries for each party member.
24 | Cold Beam | native_damage_rolls | Fixed roll yields six damage. Check live resistance.
25 | Protection from Cold | protection_spells_write_only_their_resistance_until_expiry | Resistance slot, power, mastery and expiry. Check cold damage before and after expiry.
26 | Poison Spray | fan_casts_keep_the_native_arc_across_masteries | Launch height and angles at each rank. Check multiple hits on a nearby enemy.
27 | Water Walk | water_walk_has_one_indicator_and_only_animates_on_water | Seeded buff protects until SP depletion or expiry. Check a live crossing from casting through landing.
28 | Ice Bolt | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check impact damage against cold resistance.
29 | Enchant Item | touch_enchants_then_prices_the_same_record_and_failures_break_it | Item mutation and repeat enchantment guard. Check inventory selection.
30 | Acid Burst | native_damage_rolls | Level four damage endpoints. Check impact.
31 | Town Portal | master_town_portal_routes_all_six_choices_through_map_events | Six staged Master choices through map events to saved arrival and facing. Verify destination, party position and resource use after travel.
32 | Ice Blast | ice_blast_splits_on_contact_and_only_shards_deal_damage | Contact produces damaging shards. Check spread.
33 | Lloyd's Beacon | beacon_roundtrip_preserves_adjacent_records_and_expires | Slot persistence, [expiry and payment](checks.md#spell-costs-and-beacon-expiry). Compare native arrival and expiry.
34 | Stun | stun_adds_recovery_and_pushes_away_from_the_caster | Attack delay and push direction after casting. Check knockback from a cast instead of a seeded impulse.
35 | Magic Arrow | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check projectile damage against magic resistance.
36 | Protection from Magic | protection_spells_write_only_their_resistance_until_expiry | Resistance slot, power, mastery and expiry. Check magic damage before and after expiry.
37 | Deadly Swarm | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range and resistance.
38 | Stone Skin | defensive_and_attack_boons_expand_at_expert | Power, party targeting and expiry at each rank. Compare armor before casting and after expiry.
39 | Blades | direct_missiles_use_the_native_launch_height | Launch height. Check damage and impact against an armored enemy.
40 | Stone to Flesh | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check petrification age limits and recovery.
41 | Rock Blast | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check rebound and detonation near a wall.
42 | Turn to Stone | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check resistance and duration of immobilization.
43 | Death Blossom | outdoor_spells_launch_without_targets_and_burst_on_terrain | Fixed launch angle and landing distance. Compare blast radii across mastery levels.
44 | Mass Distortion | native_damage_rolls | Level four against 100 HP yields 33 damage. Check other HP values.
45 | Spirit Arrow | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check projectile contact with an eligible target.
46 | Bless | basic_target_expert_party_and_combined_effects | Basic buff affects one member and expires. Check party cast.
47 | Healing Touch | healing_touch_rolls_two_dice_and_power_reduces_recovery | Healing dice at skill three. Check applied HP.
48 | Lucky Day | attribute_spells_select_the_right_stats_and_recipients | Attribute slots, power, recipients and expiry at each rank. Check Luck bonus per member and duration.
49 | Remove Curse | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check curse age limits and unrelated conditions.
50 | Guardian Angel | learned_party_buffs_expire_on_the_expected_minute | Learned cast, mastery and expiry minute. Compare party defeat outcomes with and without the buff.
51 | Heroism | defensive_and_attack_boons_expand_at_expert | Power, party targeting and expiry at each rank. Compare melee damage before casting and after expiry.
52 | Turn Undead | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check fleeing behavior of undead and living targets.
53 | Raise Dead | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check death age limits and resulting conditions.
54 | Shared Life | shared_life_excludes_incapacitated_members | HP redistribution excludes unconscious and dead members. Check live cast.
55 | Resurrection | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check recovery from death and eradication.
56 | Meditation | attribute_spells_select_the_right_stats_and_recipients | Attribute slots, power, recipients and expiry at each rank. Compare affected stats before casting and after expiry.
57 | Remove Fear | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check fear age limits and unrelated conditions.
58 | Mind Blast | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range and resistance.
59 | Precision | attribute_spells_select_the_right_stats_and_recipients | Attribute slots, power, recipients and expiry at each rank. Compare Accuracy before casting and after expiry.
60 | Cure Paralysis | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check paralysis age limits and recovery.
61 | Charm | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check enemy hostility on cast and after damage.
62 | Mass Fear | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check fleeing behavior across a group with cover.
63 | Feeblemind | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check monster spell use before and after expiry.
64 | Cure Insanity | learned_cures_clear_the_matching_condition_and_apply_revival_penalties | Learned cast, recipients, condition removal and preservation of poison. Check insanity age limits and recovery.
65 | Psychic Shock | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range and resistance.
66 | Telekinesis | telekinesis_collects_only_the_nearest_visible_drop | Nearest visible pickup and remote trap reach. Check moving away during the delay.
67 | Cure Weakness | casting_validates_mana_recovery_and_target_before_charging | Selected member loses weakness and caster spends mana. Check age boundary.
68 | First Aid | healing_and_cure_scale_with_rank | Master at skill four gives ten healing to one target. Check applied HP.
69 | Protection from Poison | protection_spells_write_only_their_resistance_until_expiry | Resistance slot, power, mastery and expiry. Check poison damage before and after expiry.
70 | Harm | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Check damage range and resistance.
71 | Cure Wounds | cure_wounds_heals_only_the_selected_portrait | Selected member HP in party and save after casting. Check healing amount and max HP cap.
72 | Cure Poison | illness_cures_scale_per_skill_and_check_each_severity_separately | Poison age limits by severity and rank. Check live targeting.
73 | Speed | attribute_spells_select_the_right_stats_and_recipients | Attribute slots, power, recipients and expiry at each rank. Check Speed bonus per member and duration.
74 | Cure Disease | illness_cures_scale_per_skill_and_check_each_severity_separately | Disease age limits by severity and rank. Check live targeting.
75 | Power | attribute_spells_select_the_right_stats_and_recipients | Attribute slots, power, recipients and expiry at each rank. Check Might bonus per member and duration.
76 | Flying Fist | direct_missiles_use_the_native_launch_height | Launch height. Check damage range and resistance.
77 | Power Cure | healing_and_cure_scale_with_rank | Expert at skill four gives 18 party healing. Check individual HP caps.
78 | Create Food | noon_waiver_precedes_the_mana_check_and_keeps_recovery | Noon cast grants food without mana and keeps recovery. Check other ranks.
79 | Golden Touch | touch_enchants_then_prices_the_same_record_and_failures_break_it | Item conversion value and failure breakage. Check gold balance.
80 | Dispel Magic | hostile_spells_obey_native_slots_and_save_rolls | Clears actor effects. Check selection across multiple enemies.
81 | Slow | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Compare movement and attack delay before and after expiry.
82 | Destroy Undead | destroy_undead_casts_at_living_targets_but_does_not_hurt_them | Living blocker and clear shot. Compare live recovery.
83 | Day of the Gods | basic_target_expert_party_and_combined_effects | Master grants 26 to seven stats on one member. Check remaining party.
84 | Prismatic Light | visible_spells_burst_once_per_actor_within_depth | Per-target burst and depth. Check damage through cover.
85 | Hour of Power | master_hour_of_power_skips_weak_members_for_haste_only | Five Master buffs, separate Haste expiry and weakness exclusion. Check combined buffs and their expiry times.
86 | Paralyze | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check resistance, immobilization and recovery.
87 | Sun Ray | direct_spell_damage_bounds_at_each_mastery | Skill four damage bounds before resistance at all ranks. Daylight gate is tested. Check damage.
88 | Divine Intervention | intervention_restores_healthy_maxima_and_daily_casts_reset_at_three | Vitals, conditions and daily reset. Check aging.
89 | Reanimate | reanimate_restores_a_visible_corpse_and_clears_its_dead_state | HP, recovery, AI, animation and corpse flag after casting. Eligibility cap is tested. Check revived actor health and allegiance.
90 | Toxic Cloud | native_damage_rolls | Level four high roll yields 65 damage. Check live hit.
91 | Mass Curse | control_spells_keep_distinct_statuses_until_their_expiry_tick | Status slot and expiry tick at each rank on a susceptible enemy. Check cursed targets and attack failures.
92 | Shrapmetal | fan_casts_keep_the_native_arc_across_masteries | Launch height and angles at each rank. Check overlap at melee range.
93 | Shrinking Ray | hostile_spells_obey_native_slots_and_save_rolls | Shrink factor, sound speed and expiry. Check actual attack damage.
94 | Day of Protection | basic_target_expert_party_and_combined_effects | Magic protection power and expiry plus Eye mastery. Check other protections.
95 | Finger of Death | native_damage_rolls | Adjacent rolls produce lethal and zero damage. Check death handling.
96 | Moon Ray | moon_ray_rolls_once_for_visible_monsters_and_healing | Shared roll for visible enemies and healing. Check other ranks.
97 | Dragon Breath | native_damage_rolls | Level four high roll yields 100 damage. Check splash.
98 | Armageddon | armageddon_spends_mana_now_and_hits_after_two_unpaused_seconds | Mana and delayed party hit. Check distant enemy damage.
99 | Dark Containment | hostile_spells_obey_native_slots_and_save_rolls | Petrification expiry and fear on zero rolls. Check remaining effects.
