# MM6 journal regression coverage

[Quest index](quest-index.md) · [Global events](global-events.md) · [Campaign tests](../../openmm/src/mm6/game/save/campaign_tests) · [Goblinwatch](../../openmm/src/mm6/game/save/goblinwatch.rs)

Each row follows one nonempty journal bit. The test column names one passing Rust regression with objective-specific assertions, cross-checked against the installed-data workspace run at `87f204e`. A test can exercise several rows. Supplied items, direct event invocation and scripted travel narrow the evidence. A dash means no dedicated check was identified. Its final column proposes a test. Neither script decoding nor a passing local scenario establishes original-game parity.

Bit | Objective | Rust test | Scope and remaining checks
--- | --- | --- | ---
81 | Show letter to Andover | letter_quest_survives_two_checkpoint_loads | G1 clears 81, keeps the letter and opens 82 after reload. Dialogue is invoked directly.
82 | Deliver letter to Humphrey | letter_quest_survives_two_checkpoint_loads | G9 consumes letter 505 and checks gold, XP, award 58 and bits after reload. Travel is skipped.
83 | Goblinwatch vault combination | goblinwatch_round_trip | Janice, D01 keypad and vault, return and reward across process restarts. Headless route.
84 | Chime of Harmony | goblinwatch_round_trip | Premature refusal, coach travel, T1 chest, G6 hand-in and saved rewards. Headless route.
86 | Retrieve Kilburn’s shield | six_council_objectives_share_one_party | OUTB2 chest 1 yields shield 499, G11 awards the party and clears 86. Map visits are staged.
88 | Rescue the damsel | paladin_promotions_return_the_escort_and_consume_proof | D07 event 56 recruits NPC 11. G14 returns her and grants promotion after reload. Map visit is staged.
89 | Longfang Witherhide | longfang_proof_marks_the_quest_until_humphrey_receives_it | Staged Longfang fight yields 455 and Q185. G16 consumes proof and clears Q89 and Q185. Check normal approach.
90 | Entertain Nicolai | - | Check G18 recruitment of NPC 13 and G20 transition from 90 to 95.
95 | Return Nicolai | - | Check OUTD3 event 43 clears 95 after G20, including a reload before return.
96 | Third Eye | quick_start_to_victory | OUTD3 event 231 and G26/G27 gate item 446 and exchange it for 461. Staged visit, no direct bit 96 assertion.
98 | Capture the Prince of Thieves | six_council_objectives_share_one_party | SEWER event 8 then G33 clears 98 and grants award 5. Scripted travel.
105 | Hire a stonecutter and carpenter | cleric_promotions_distinguish_relic_from_restored_temple | OUTC2 event 19 needs both hired builders. Checks dismissal, G36 and promotion. Scripted travel.
107 | Sacred Chalice | cleric_promotions_distinguish_relic_from_restored_temple | T4 event 13 gives item 434. OUTC2 restoration removes it before G38 promotion. Scripted travel.
110 | Hourglass of Time | six_council_objectives_share_one_party | D18 chest 5 yields item 433 before G52 award 3 and clearing 110. Scripted travel.
111 | Fountain of Magic | sorcerer_promotions_require_the_fountain_and_crystal | Directly queues OUTD2 event 220 before G58 promotion and reload. No walking to the fountain.
112 | Crystal of Terrax | sorcerer_promotions_require_the_fountain_and_crystal | G60 refusal then promotion consumes supplied crystal 457. Acquisition untested.
113 | Devil outpost | six_council_objectives_share_one_party | Staged ZDWJ02 carrier yields 506 and Q184 before G62 award 4. Reload checks Q184 cleared. No normal encounter approach or retaliation.
114 | Knight nomination | knight_promotions_follow_the_second_npc_and_consume_proof | NPCs 6 and 7, nomination dialogue, reload and first promotion. Direct topic choices.
115 | Defeat Warlord | knight_promotions_follow_the_second_npc_and_consume_proof | G71 refusal then supplied proof 508 consumed on promotion. No Warlord encounter.
116 | Fix prices at nine stables | stable_reward_changes_on_the_31st_midnight | All nine stable services and reward change at the 31st midnight. Map visits and time advances are staged.
118 | Altar of the Sun | druid_promotions_retire_each_altar_topic | G82 and G365 promotion and topic retirement. No OUTD1 altar access or time gate check.
119 | Altar of the Moon | druid_promotions_retire_each_altar_topic | G84 and G366 promotion and topic retirement. No T5 altar access or time gate check.
120 | End winter | six_council_objectives_share_one_party | Hermit dialogue G96 then G89 clears 120 and grants award 7. Seasonal visuals untested.
121 | Dragon Tower key | archer_promotions_require_all_six_towers | G92 refusal then first promotion with supplied key 486. Acquisition untested.
122 | Reset Dragon Towers | archer_promotions_require_all_six_towers | Six map tower events and G100 eligibility after reload. Supplied key and scripted travel.
124 | Kill Snergle | snergle_axe_is_retained_and_the_unlock_bit_persists | G291 retains supplied axe 498, sets bit 27 and gives award 37. No boss fight.
125 | Silver Helm stronghold | silver_helm_redirects_another_resident_after_payment | G293 consumes supplied proof 503 and changes another resident’s topic. No stronghold visit.
126 | Candelabra | candelabra_removal_survives_reload_without_replacing_the_letter_topic | G297 refusal, supplied item 449, reward and topic removal after reload. Acquisition untested.
128 | Harp | harp_delivery_leaves_the_flute_and_unrelated_topic_in_place | G304 refuses flute 478 and consumes harp 479. Both items supplied.
129 | Ethric’s skull | ethric_and_spider_queen_handins_clear_only_their_own_topics | G306 consumes supplied skull 464 and leaves 130 active after reload. Acquisition untested.
130 | Spider Queen in D02 | goblinwatch_through_abandoned_temple | Walk D02, defeat the queen, search for 481, return and verify G309 rewards after reload. Random packs remain open.
131 | Monolith altar | - | Check G311 before and after earning bit 23 at the altar.
134 | Temple of the Fist crystal | - | Check G316 with and without bit 21 from T2.
136 | Rescue Emmanuel | - | Check recruiting NPC 108, G318 dismissal and relocation to 254.
137 | Artifact in Dragoons’ Keep | - | Check acquisition of item 400 and G323 reward and topic removal.
138 | Rescue Sharry | - | Check recruitment of NPC 193 and G325 party removal after return.
139 | Rescue Angela | - | Check G329 removes NPC 195 and relocates her to 471.
140 | Rescue Sherell | - | Check G332 removes NPC 155 and relocates her to 297.
141 | Destroy the Werewolf altar | - | Check G335 before and after bit 17 from D17.
143 | Pearl of Putrescence | - | Check pearl 458 acquisition, G341 consumption and bit 35.
144 | Jewelled egg from Castle Kriegspire | - | Check egg 480 acquisition, G356 consumption and award 55.
145 | Hall of the Fire Lord wards | - | Check G360 gate on bits 71 and 359 and prevent repeated reward.
162 | Install crystal Alpha | oracle_crystals_and_cube_reward_survive_reordering_and_reload | Oracle sockets consume supplied crystal 550 across two orders and reload. Checks all four journal bits together. Acquisition skipped here.
163 | Install crystal Beta | oracle_crystals_and_cube_reward_survive_reordering_and_reload | Oracle sockets consume supplied crystal 551 across two orders and reload. Checks all four journal bits together. Acquisition skipped here.
164 | Install crystal Delta | oracle_crystals_and_cube_reward_survive_reordering_and_reload | Oracle sockets consume supplied crystal 552 across two orders and reload. Checks all four journal bits together. Acquisition skipped here.
165 | Install crystal Epsilon | oracle_crystals_and_cube_reward_survive_reordering_and_reload | Oracle sockets consume supplied crystal 553 across two orders and reload. Checks all four journal bits together. Acquisition skipped here.
166 | Control Cube | quick_start_to_victory | Pyramid key chain, chest 1, G76 consumes cube 456 and unlocks G77. Staged visits, no direct bit 166 assertion.
200 | Investigate Silvertongue | silvertongue_investigation_recovers_one_cloak_and_persists_exposure | G101/G102 cloak replacement and transition from 200 to 201. Evidence is supplied.
201 | Present evidence to council | silvertongue_investigation_recovers_one_cloak_and_persists_exposure | G380 removes evidence and clears 201 after reload. Evidence and prerequisite award are supplied.
204 | Book of Liches | - | Check CD2 bit 9 before and after destroying the book, then G123 reward.
219 | Five statuettes | - | Check G351 through statuette placements and G354 clearing 219 and setting 221.
235 | Archibald’s magic | quick_start_to_victory | G77 sets 235 and G30 clears it, granting item 544 after reload. Staged map visits.
