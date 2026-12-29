# VI portrait and voice trigger audit

The [reference build](checks.md#mm6-verification-records) has 143 direct calls to the reaction routine, five to the expression routine and four writes of a delayed cue. These are counts of instructions. Multiple paths share a call, and a single path can request multiple reactions. No live match is implied.

Run `just mm6-preflight`, then `just mm6-reactions --gaps` with `OPENMM_PATH_MM6` set. The checker fingerprints the executable, scans its code section for relative calls, checks the delayed cue stores and reconciles each address once. It checks address coverage, not the interpretation of arguments, indirect calls or reachability. Addresses below are hexadecimal, cue numbers decimal. The ledger records observations, not the contents of the game's reaction table.

- **Test** has a selected regression for the request or its selection rule. A test of one branch does not verify every call in a group.
- **Code** has a matching OpenMM path identified by inspection. Its full timing, eligibility and speaker still need comparison.
- **Partial** has a known limitation or an unresolved branch.
- **Gap** has no corresponding request located. Check the original before adding it.

## Character condition feedback

**Open issue.** Changing a party member’s condition does not guarantee a check for animation, voice or sound effects. `PartyMember::set_var` edits condition bits for EVT variables. Other callers write the mask directly. `SaveCharacter::sync_conditions` maintains onset times. None of these operations dispatches feedback.

Each frame, `Track::frame` in `events/reactions.rs` selects a standing portrait from the current conditions. That portrait can change silently. A separate `Reaction::animation` request looks up an optional expression and voice. The standing condition can take precedence over the expression. Callers request sound effects separately.

Examples from VI and OpenMM, by inspection

- **Monster attack.** In `actors/damage.rs`, newly applied insanity requests animation 29 and sound 224 through `Effect::feedback`. An unblocked repeat can play the effect and flash the portrait again without repeating the voice. The cobra regression exercises this distinction for poison.
- **Sleep deprivation.** At 0x488398–0x4883B3 the reference executable records new insanity without a direct reaction or sound call. In `events/rest/fatigue.rs` the 03:00 check updates conditions and reports changes in the footer. Wait Until Dawn crosses this check on the way to 05:00.
- **Weakness.** Haste expiry in `events/casting.rs` sets weakness without a reaction request. The revival and Cure Insanity paths separately check whether to request cue 25. Verify expiry against VI before treating silence as a defect.
- **Other writers.** Check trap paralysis, scripted condition writes, camp sleep and waking, cures and temple healing. Account for spell sounds and explicit script reactions before adding any cue. Loading an existing condition should restore the portrait without replaying its onset.

For L8, record the member, cause, old and new conditions, and outcome for each application or removal. Check the standing portrait, temporary expression, overlay, voice and effect sound independently, including intentional silence. Compare first application, repeat, blocked attempt, cure and reload. A shared gameplay entry point could report these outcomes to presentation while keeping audio out of save code. A mask comparison alone misses repeat hits and cannot distinguish combat from fatigue.

## Direct requests

Unless specified, each path requests one cue on the named member when the outcome occurs. Random choice of a recording and expression happens later in `events/reactions.rs`. Paths are relative to `openmm/src/mm6/game` unless noted.

Kind | Sites | Cues | Evidence | Original trigger and speaker | OpenMM path or control
--- | --- | --- | --- | --- | ---
animation | 410F72 411013 | 17 16 | Test | Mixer on explosion or success respectively | events/gear.rs, potion_blast_commits_once_with_sound_reaction_and_impact and successful_potion_mix_keeps_inventory_open_without_a_blast
animation | 41C655 | 7 8 9 | Code | Active appraiser, identified below 1000, at least 1000, or failed | gear::appraisal_feedback, compare combined broken and unidentified items
animation | 41C75F | 10 11 | Code | Active repairer on success or failure | gear::appraisal_feedback
animation | 41E0B5 486E2B | 15 | Partial | Active member on failed placement or exhausted inventory records | failed_disarm_then_reopen_and_pick_up_once covers chest refusal. Check EVT failures and record exhaustion
animation | 41E61E | 4 | Code | Opener when disarming a trapped chest | chest::open, skip ordinary chests
animation | 425CE4 | 43 | Code | Caster on failed spell | events/casting.rs, compare validation failures separately
animation | 4270BA 427329 427AB0 | 25 | Test | Raise Dead, Resurrection and Cure Insanity patient if affected and not weak | weakness_reaction_targets_only_a_newly_affected_patient
animation | 429B5E | 49 | Code | Caster after spell resolves | events/casting.rs
animation | 42A0FA | 50 | Test | Archer on firing, including an untargeted shot | master_bow_fires_two_arrows_for_one_recovery, once per volley
animation | 42B039 | 65 | Code | Active member yells outside turn combat | player/party/turns.rs
animation | 42C192 42C1DB | 25 | Test | Each newly weak traveler with insufficient or zero rations | overland_cancel_confirm_and_shortage
animation | 42C647 42C673 | 13 | Code | Active member on rejected campsite | events/rest.rs, compare enemies and bad terrain
animation | 42CB49 | 12 | Code | Selected spellbook owner sets quick spell | screens/spellbook.rs
animation | 42D114 | 14 | Code | Active member spends points on a skill | events/skills.rs
animation | 430585 | 102 | Partial | Chosen portrait when cycling characters in creation | ui/party_creation.rs uses speech 42 directly, compare both directions and variant choice
animation | 430B16 | 6 | Code | Each member avoiding a trap | chest/blast.rs
animation | 430EFD 43142C | 52 | Test | Melee miss or zero physical damage | attack_cues_use_melee_hit_and_kill_thresholds
animation | 4312D7 4312E5 431ACA | 1 2 | Test | Melee attacker or projectile owner on a roll below 20 out of 100, split at 100 maximum HP | attack_cues_use_melee_hit_and_kill_thresholds and destroy_undead_casts_at_living_targets_but_does_not_hurt_them
animation | 4312F5 43131F | 51 | Code | Attacker on damaging melee hit or kill without special reaction | actors/strike.rs and attack_cue
animation | 431E45 | 48 | Test | Direct monster hit leaves victim at 1–5 HP | low_health_warning_only_for_conscious_hp_range, compare pre-resistance roll with final damage
animation | 43A2C5 | 47 | Gap | Active member at indoor departure prompt with alarm bits set | event_handlers::show_passage, compare safe exit and canceled prompt
animation | 43C0A8 | 22 23 | Test | Speaker greets non-hired NPC, 23 below zero effective reputation, otherwise 22 | greeting_checks_reputation_and_skips_hired_npcs
animation | 43C546 | 3 | Code | Active member at a closed house | event_handlers::handle_speak_in_house
animation | 43C7A5 | 84 | Test | Active member entering houses 204–550 | house_audio_leaves_direct_greetings_to_speak_npc
animation | 440BF3 4416C2 44264A | 96 | Partial | EVT award change on affected character | scripting/dispatch.rs gates on Add, compare Set and Subtract
animation | 440CCC 4417D8 | 93 | Partial | EVT quest change on affected character | scripting/dispatch.rs gates on Add, compare Set
animation | 440E39 441A1C 4427BC | 92 | Partial | Permanent attribute or resistance change, EVT target | Sparkle::for_variable handles Set and Add, check Subtract
animation | 440F84 441CC7 442908 | 91 | Partial | Temporary stat change, EVT target | fountain_sparkles_only_on_the_drinker covers Set, check Subtract
animation | 4540E3 | 99 | Code | One randomly selected capable survivor after party defeat | actors/defeat.rs
animation | 459127 459161 459191 4591A6 4591DD 459210 459225 4592A4 4592DA 459311 45937C 4593E9 459455 4594C0 4594D9 459526 459553 45957E 4595A9 4595D4 459626 459668 459693 4596DE | 36 | Test | Consumer on eligible reagent or potion use, 160 bypasses this | inspect_potion_heals_recipient_and_returns_bottle_to_owner exercises 164 and replay
animation | 45996E 459A98 | 21 20 | Test | Spellbook reader learns or lacks skill | recipient_reacts_to_an_unlearnable_book_without_consuming_it
animation | 459B2B | 37 | Gap | Reader of a message item, IDs 500–552 in the panel path | Compare panel already open and invalid item paths
animation | 459BFA 459D3F | 93 | Code | Horseshoe or fate deck recipient | events/gear.rs
animation | 459EA9 | 93 | Test | Instrument recipient after playing the item sound | instrument_reacts_on_the_recipient_and_stays_in_the_pack
animation | 45A0CC | 39 | Test | Wearer lacks required equipment skill | equipment_refusal_reacts_without_consuming_the_weapon
animation | 46434B 464399 465A99 | 63 64 | Test | Active member looks up or down, outdoor paths share the last call | keyboard_pitch_steps_clamps_and_returns_to_level
animation | 46603B | 66 | Code | Party during outdoor fall | player/fall.rs, compare repetition on long descents
animation | 47D802 | 60 | Partial | Inventory recipient after successful party placement | space_searches_opaque_corpse_pixels_once covers corpse loot (421790, 421875, 421972 share 47D680). Check other callers including ground items
animation | 47FFF7 | 24 | Code | Member loses HP | actors/damage.rs wound, compare fully resisted hits
animation | 480FA9 480FFB 4810D7 481129 4811B8 | 30 25 65 31 29 | Code | Victim of curse, weakness, fear, drunkenness or insanity | monsters/bonus.rs Effect::feedback and actors/damage.rs
animation | 48127F 481347 4813F2 | 27 | Code | Poison victim, three severities | Effect::feedback
animation | 48146B 4814E3 48155B | 28 | Code | Disease victim, three severities | Effect::feedback
animation | 48169F 4816F8 481759 4817C8 | 34 32 33 35 | Code | Victim of stone, unconsciousness, death or eradication | Effect::feedback, empty rows need no fabricated sound
animation | 481827 481858 481889 4818B7 | 40 | Test | Equipment attack victim | primary_missile_breaks_gear_and_reacts_only_once
animation | 4818E8 4818FD | 42 41 | Code | Aged or drained victim | Effect::feedback
animation | 486902 | 5 44 46 80 | Partial | Delayed speaker must still be able to act | See pending requests below, check collisions across triggers
animation | 4968E7 4969B1 4A3C22 4A3CE6 | 38 61 | Test | Active speaker lacks hiring fee or completes hire, two dialogue paths | dialogue_offer_requires_confirmation_and_dismissal_is_not_a_refund, skip preview and dismissal
animation | 496A39 496B2F | 85 86 | Code | Active pupil purchases mastery or membership | events/guild.rs
animation | 49A055 | 87 | Code | Successful trainee | events/houses.rs
animation | 49D9BB | 71 72 | Test | Active traveler departing by coach or ship | house_audio_follows_service_result_and_active_portrait
animation | 49DF57 49E22D | 83 82 | Code | Donor or temple patient after service | events/houses.rs
animation | 49E7C4 | 81 | Test | Active depositor | house_audio_follows_service_result_and_active_portrait
animation | 49F50B | 69 | Code | Tavern drinker, hiccup outcome | events/houses.rs
animation | 49F591 49F5B5 49F5D9 49F5FD 49F621 49F645 49F666 | 68 | Code | Tavern drinker on attribute outcome | events/houses.rs, check outcome frequency
animation | 49F7B8 49F8B8 | 70 67 | Code | Active tip recipient or already supplied food buyer | events/houses.rs
animation | 4A3EEB 4A3F0C | 53 54 | Test | Active beggar, accepted or refused, repeat after success silent | street_reactions_follow_the_speakers_actual_outcome and street_dialogue_requotes_bribes_and_remembers_threats
animation | 4A3FD2 4A3FF3 | 55 56 | Test | Active speaker threatens, accepted or refused | street_reactions_follow_the_speakers_actual_outcome
animation | 4A419D 4A41C0 4A41F1 | 57 38 58 | Test | Active speaker bribes, paid, insufficient gold or refused | street_reactions_follow_the_speakers_actual_outcome
animation | 4A4D56 | 78 | Code | Pupil buys skill | events/houses.rs
animation | 4A519F 4A51B2 | 75 15 | Code | Buyer receives item or cannot carry it | events/houses.rs
animation | 4A54D6 4A54E9 | 77 79 | Code | Seller succeeds or wrong shop | events/houses.rs
animation | 4A5607 4A5683 | 73 76 | Code | Customer gets identification or no service needed | events/houses.rs
animation | 4A57AF 4A57EC 4A57FF | 74 79 76 | Code | Customer gets repair, wrong shop or no service needed | events/houses.rs

## Direct expressions and pending requests

Kind | Sites | Cues | Evidence | Original trigger and speaker | OpenMM path or control
--- | --- | --- | --- | --- | ---
face | 43CEF0 43CF0F 43CF2F 43CF78 | dynamic | Code | EVT ShowFace on explicit, active, all or random members | scripting/dispatch.rs, target_indices
face | 4646D7 | 46 | Code | Indoor fall, each member | player/fall.rs, no speech
delay | 41E948 | 5 | Test | Failed chest disarm, opener after 256 ticks | saved_blast_resumes_and_hits_only_once
delay | 4321CA | 44 | Gap | Party projectile source after party damage, 256 ticks if slot empty | Trace friendly fire, compare a monster projectile
delay | 45583B | 46 | Gap | Indoor load with nonzero loader flag, random capable member after 256 ticks | Compare new, respawned and revisited interiors
delay | 496404 | 80 | Test | Rude shop exit, random capable member after 384 ticks (0x49640D). The original schedules it even for a silent owner. OpenMM answers only an audible owner line, after the line ends | house_audio_rude_reply_and_resident_greeting

## Voice channels

The sound routine at 0x48EB40 checks a nonzero object ID against every playing sample. If one matches, it keeps the same sound or stops a different one (0x48EDB2–0x48EE0B). Members speak as 0x138 + 8 × index | 4 (0x488D87) and house owners as 0x326 (0x496385). One member therefore says one line at a time, while other members and the owner can overlap. `sound/effects.rs` gives each `Speaker` a channel with the same rule. Its test is `a_new_line_replaces_only_the_same_speakers_line`.

In VI, `SpeakNPC` requests the active member’s greeting once (22 or 23) and skips hired NPCs. Opening the dialogue screen adds no sound, so it also stays silent when inspecting a hireling. See `npc_greeting_is_owned_by_dialogue` and `outdoor_greeting_plays_once_for_the_selected_member`.

When a house opens dialogue automatically, reaction 84 and the EVT SpeakNPC greeting (0x43CB3E calls 0x43BE50) target the same active member. OpenMM can dispatch the conversation a frame after entry. To keep the first line from starting before the second replaces it, these visits leave the greeting to SpeakNPC. Houses with a resident selection still play reaction 84 on entry.

## Script coverage and live comparison

The installed player frame table references 52 of 53 portrait images. Image 09 is absent from every playable group (checked by `installed_reactions_and_spell_layout`). Reaction 9 is a separate identifier. Of 103 reaction rows, 97 carry speech or an expression. The audit found no listed source for 18, 19, 26, 45, 59, 62, 88, 89, 97, 98, 100 or 101. Indirect or computed requests could still use them.

The installed-data test `installed_reaction_commands` checks 68 scripts including GLOBAL. It found 47 ShowFace commands across 15 expression groups, with 15 active, 15 party and 17 random targets. No CharacterAnimation command was present. A command in a script may still be unreachable.

For a paired run, start from matching party and map state. Include a positive control and an action expected to stay silent. In a local debugger on the reference build, log entry to 0x488CA0 as `VI animation MEMBER CUE` and 0x488F50 as `VI face MEMBER CUE`. For party members the zero-based index is (ECX − 0x908F34) / 0x161C. Read the first argument at ESP + 4. Exclude character creation and unrelated setup from both captures.

Enable OpenMM debug logging for events/reactions.rs and retain the `portrait 2 Animation(50) speech ...` or `portrait 2 Expression(46) speech ...` lines. Run `just mm6-reactions --compare original.log openmm.log`. It checks order, speaker, request type, cue and duplicates. Random targets require matching rolls. Verify timing, selected frames and audible playback separately. Keep captures local.

No paired run has passed yet. The headless Wine attempt stopped at DirectDraw initialization and debugger attachment was denied.
