# Combat and spell investigations

[Queue](investigations.md) · [Combat evidence](checks.md#monster-decisions-and-initiative) · [Comparison procedure](validation.md)

## Party recovery in real time

For FIGHT-02, the installed MM6.exe initializes the party recovery factor to one at `0x45808A`. Melee at `0x42A237` applies the 30-unit minimum first. The real-time paths at `0x42A254` and `0x425D15` multiply the cost by 128/60 and truncate before setting recovery. Apply this conversion once when charging an action. Saved counters already use ticks. Turn-mode costs stay in initiative units.

The installed Master Bow test charges 196 ticks once for a two-arrow volley with cost 92. One tick remains after 195 ticks. The spell tests cover costs 60 and 97, which become 128 and 206 ticks. These checks cover the counters. A paired live fight is still needed for the full input-to-impact timeline.

## Physical hit checks

**K8 / FIGHT-02.** Windows VI b804fda03f56 checks armor in both directions. A swing or an arrow reaching its target can still miss. For a difficulty comparison, start both games with the same party, equipment, buffs and target. Launching with `--map` alone can load an existing autosave, including one in the original installation when there is no local save. Use Quick Start in an isolated copy for a level-one control.

The [accuracy equations](combat.md#accuracy-and-resistance-candidates-from-the-dump) match the comparisons at 0x421CB0 and 0x421D50. The synthetic test `physical_hit_rolls_cover_every_remainder_in_both_directions` enumerates remainders for a fixed pair of stats. These are counts of winning remainders, not a live fight sample.

| Attacker and target | Winning remainders |
| --- | --- |
| Party attack +10 against AC 10, melee or near | 35 of 60 |
| Same stats, range codes 2 and 3 | 23 and 10 of 60 |
| Level 5 monster against AC 10, melee or arrow | 15 of 30 |

VI reads armor from the target actor at +0x60 (0x421CBE) and its six resistance bytes at +0x50 through +0x55 (0x421DC0). OpenMM uses the populated DDM or DLV record for these defenses, retaining table defaults for placement-only rows. The installed test `actor_defenses_follow_the_source_slot_before_and_after_native_resume` stages AC 40 and physical immunity after a removed slot. With attack +10, 54 misses and 55 connects. Physical damage still resolves to zero. The test checks both map construction and resumed actions.

Blaster impact at 0x431505–0x431562 reads skill byte +0x67. Expert and Master use range code 1. Master also adds the rank to the rolled value, separate from the attack modifier. See `blaster_mastery_changes_the_impact_threshold`.

**Targeted shots.** At 0x404AE6 the direction record receives the truncated 3D distance. The firing member is offset sideways at one third of standing height and the aim point is at three quarters of actor height. The bow and blaster paths copy the low byte into the projectile (0x422D92, 0x422F59 and 0x42A79E). The hit check reads it at 0x431505. Only codes 2 and 3 increase the threshold. Zero selects the main-hand modifier. The synthetic test cycles all 256 codes. The installed volley test moves the target after a 1026-unit shot and checks that both arrows carry 2. OpenMM uses code 1 without a target because 0x4227A7 sets only yaw and pitch. Check untargeted shots, fractional coordinates and interceptions in live play.

## Monster hits and feedback

**K7, K8 and FIGHT-02/03, Windows VI b804fda03f56.** These comparisons use executable paths and OpenMM tests. A paired live encounter is still needed to check elapsed time, movement and overlapping audio.

- Real-time melee and missile hits set a minimum recovery of 20 minus the Endurance effect, converted to ticks (0x431DEC, 0x432084, 0x47DE14). At neutral Endurance this is 42 ticks. A longer pending recovery wins at 0x482C80. Turn mode skips the delay.
- MM6 releases a queued attack before checking morale at 0x401F93. Recoil replaces pursuit and its remaining duration, while 0x4037BD protects a windup or existing recoil. The separation angle at 0x402FDF and 0x402FF7 spans both sides of the reverse bearing. The quarter and half turns come from 0x44520A–0x445214.
- A landed melee attack checks intact body armor before damage (0x431C72–0x431D46). Chain and plate use a metal impact. Leather, broken armor and bare skin use the other set. An armor miss skips the sound. The party arrow impact sound at 0x4321DA also follows the hit check. Shooting an actor does not request that sound.
- Primary monster missiles carry equipment and condition effects through flight (0x432041). Secondary missiles skip them. Successful equipment attacks request reaction 40, sound 47 and an overlay (0x481822–0x48196D). Armor broken by severe HP loss at 0x47FFD9 has no extra break sound. Changed HP requests reaction 24. A melee blow reduced to zero by shrinking skips the low-HP warning at 0x431E2C.
- At 0x431A9C–0x431ACA, projectile kills use the original caster or shooter for the 20% kill reaction. The [reaction audit](reactions.md) covers the other physical attack outcomes. Installed tests check the sound archive and portrait frames for all twelve portraits.

### Hit splats

**FIGHT-02, Windows VI b804fda03f56.** Melee uses the resisted physical roll at 0x430F63 and requests overlay 905 at 0x431441, including on kills. A miss returns at 0x430EFD. The projectile path requests 904 at 0x431AE1. Spells write that damage slot at 0x431911. Plain arrows and blasters leave it zero and store their roll separately at 0x4315D9. Moon Ray subtracts HP directly at 0x429938. Elemental weapon bonuses request additional overlays at 0x43145E and 0x431AF6, even if the physical roll was resisted.

The zero check and scale interpolation start at 0x43276E and 0x432811. The client reads the curve and monster height corrections from the installation. DOVERLAY selects the DSFT animation and palette. Each DSFT time unit lasts eight game ticks (0x435E73, 0x444130). Both presentations attach the effect to the actor at the body height fraction used at 0x4363F8. OpenMM uses the species height where the native renderer reads the current actor height. Compare a resized actor and overlapping effects in a paired live fight.

[Actor::take_party_hit](../../openmm/src/mm6/game/actors/damage.rs) applies damage and queues death once. Its `ActorHit` event carries the cause and recoil outcome. The sound observer plays the hit slot only on recoil. The [overlay observer](../../openmm/src/mm6/game/actors/splat.rs) can still show damage during a protected windup or a previous recoil. Incoming monster attacks use `Incoming::hit` and `wound` for the affected member's HP, save state and portrait reaction. Loading a checkpoint emits no hit event.

After preflight run `cargo test -p openmm --lib -- --ignored a_hit_can_splat paused_physical_attack_respects_recovery destroy_undead_casts visible_spells_burst combat_feedback_uses`. These tests use scripted attacks and installed frames. They check repeated damage, a blocked repeat, kills, spell eligibility, expiry and the affected portrait.

A temporary OpenMM lighting sweep placed a goblin in front of the camera in Classic and Modern. Injecting a 100-point melee result produced a transient red patch in both views. This isolates rendering from actual attack rolls and original-game playback.

## Fight timeline

**K8 and FIGHT-02.** Start with one visible D01 goblin, a ready party and a known door. Record the actor’s native slot, HP, feet, facing and attack state. Keep weapons, conditions, buffs, target and relative angle fixed. Use a disposable save for each branch. Repeat in real time and turn mode.

1. Stand still and record acquisition, approach, start of windup, release, hit or miss, recovery and return strike. Keep portrait readiness separate from animation.
2. Reload the same start. Break sight with the door before release, then after release. Step just inside and outside contact range. Record whether an attack begins, whether it connects and whether recovery is paid.
3. Save during a windup where allowed. Reload, wait, count releases and record remaining recovery. Compare with uninterrupted playback.
4. Kill, search, leave and return. Check one XP payment, body state, actual loot and whether any queued attack lands after death.

For the turn-based pass, press Enter with a melee pursuer and a visible archer. Watch the approach, wait at the hand, then attack or pass with B. Check the hourglass through windup and missile flight. Open the spellbook during a windup, close it and count releases. Kill a monster, leave the next member ready and check that the body settles while the other actors hold position. Use Space to search nearby bodies. Repeat with Classic and Modern.

### Turn timing controls

MM6.exe at `0x404D71–0x404DAB` compares delays, then puts type 4 before type 3 on a tie and orders like types by ID. OpenMM uses map slots to break monster ties. A round has 64 movement ticks and 100 initiative ticks. Initiative jumps to the next event. A tie on tick 100 resolves before the next movement phase. The clock advances by 426 ticks at round completion.

The following controls used isolated x86 emulation of the installed MM6.exe routines with synthetic inputs. They measure individual calculations and scheduling. A paired live encounter is still needed to check terrain, crowd collisions, flight and rendered frames.

| Control | Observed result |
| --- | --- |
| Indoor and outdoor pursuit, four ticks, base speed 150 | +14 along X, −15 in reverse, (+10, +10) diagonally. Sixteen identical steps give +224 or −240 with no obstacle or stop. |
| Speed 150 over a full 30 Hz movement phase, eleven four-tick and four five-tick updates | +226 along X, −241 in reverse, (+162, +162) diagonally and (+192, +128) for a 3 to 2 heading. Rounding applies on every update. |
| Four ticks along +X, Slow at speed 151, then normal speed 400 | +6 and +30 respectively. Slow halves base speed before pursuit doubles it. The turn multiplier precedes the 1,000 speed cap. |
| Delays 1, 1, 2 with 100 ticks left at `0x40677A` | Delays become 0, 0, 1 with 99 ticks left. Recovery 90 gives 90 and 180 when the second actor has Slow. |
| Two due slots with injected melee and missile durations 8 and 12 at `0x406A13` | Both start together. The release paths are reached on the second and third four-tick updates. The probe intercepted attack selection and stopped at release, before damage. |

The opening dispatch at `0x406390` starts actions without aging them. Later dispatches count the current frame. Projectile flight can overlap enemy initiative. OpenMM gates player input and the next movement phase while combat missiles are in flight.

Choose the [encounter regression](../../openmm/src/mm6/game/actors/encounter_tests.rs) that matches the first difference.

| First difference | Local control |
| --- | --- |
| Combat continues while waiting for input | `turn_encounter_stops_for_input_and_resumes_after_pass` |
| Tied enemies take turns or ignore different windups | `tied_enemies_start_together_and_release_on_their_own_animation_ticks` |
| Pursuit stalls or a corpse never settles | `pursuit_spends_movement_and_death_finishes_while_choosing` |
| A last-tick tie advances the clock early | `final_tick_party_tie_precedes_enemy_and_clock_rollover` |
| An archer stands still or a missile stalls enemy initiative | `turn_archer_circles_and_advances_initiative_during_flight` |
| An attack or corpse shows the wrong frame | `turn_view_plays_attacks_and_holds_the_last_corpse_frame` |
| Recoil cancels or restarts a windup | `recoil_pauses_pursuit_without_restarting_or_cancelling_a_windup` |
| Leaving melee range still results in a hit | `leaving_queued_impact_radius_before_release_avoids_the_blow` |
| A saved cast restarts or releases twice | `native_spell_resumes_remaining_windup_and_releases_once` |

**K7.** Repeat with a crowd on both sides of the door. Track separate slots, target portraits and blocked paths. Use the [temperament thresholds](checks.md#monster-decisions-and-initiative) to test HP just below, equal and above each boundary. Hold distance fixed, then vary it. Record flight, pursuit and attack separately. For a multi-target attack log eligible portraits before the first hit and every affected member after it.

## Temple exit

**FIGHT-03.** Use `just route-diff live target/exit-01 --temple` under the [capture prerequisites](checks.md#paired-route-comparison). Inspect the spider-proof checkpoint’s encounter and combat fields. [The sampler](../../openmm/src/mm6/game/actors/trace.rs) logs nearby generated enemies, skipping placed actors. [The comparator](../../scripts/route_combat.py) allows up to eight party ticks of offset. Record the actual error. Recovery counters use 128 Hz units. Save clocks use 256 ticks per game minute.

| First difference | Next controlled change |
| --- | --- |
| Actor count, slot or type before movement | Compare the exported roster and original re-save before reasoning about AI. |
| Position or facing | Reduce to two pursuers on one floor. Then add a doorway, slope or second floor. |
| Same feet, different action | Check imported windup, interruption, recovery and transition between real time and turns. |
| Same action, different portrait | Compare eligible members, preferences, ordering and target changes during flight. |
| Only damage differs | Record hit frequency, resistance and damage conditional on a hit over repeated runs. Keep each engine’s draws separate. |

The [queued melee comparisons](checks.md#queued-melee-and-saved-actions) separate the decision to begin swinging from the impact check. Reuse SAVE-07, SAVE-08 and FIGHT-10 through FIGHT-12 for those narrow rules. The [historical samples](checks.md#temple-exit-combat) have different HP losses even at the same tick. Retain repetitions and compare the first divergent decision. A single similar damage total is weak evidence.

## Spell effects

**L7 and L8.** Start with the [effect inventory](spell-coverage.md), [casting handler](../../openmm/src/mm6/game/events/casting.rs) and [book audit](../../openmm-data/src/games/mm6/tables/spells/casting/audit.rs). For each spell record ID, mastery, effective skill, entry path, caster, target, map, conditions, SP, recovery, effect, expiry and reload. Flag unavailable combinations separately with the observed reason.

| First cases | Positive observation | Adverse branch |
| --- | --- | --- |
| Flame Arrow and Fireball | Count launches, direct contacts, blast victims and SP debits from a learned book. | Aim into space, move a bystander into the lane and add cover. A dungeon trap has no player cost. |
| Haste and Hour of Power | Record each recipient, actual attack delay and expiry before and after rest. | Include a weak member, recast with a different duration and reload near expiry. |
| Static Charge, MAGIC-03 | [Verified Expert debit](checks.md#spell-costs-and-beacon-expiry) on Windows VI b804fda03f56. One SP stayed at one, two dropped to zero and seven dropped to five. | Compare the displayed cost and projectile impact separately. Repeat the debit check for other editions. |
| Destroy Undead, MAGIC-04 | Place an eligible enemy on a clear sight line with a closer living hostile. Swap distances. | Compare with each alone. Inspect target selection before charging. |
| Cure, control and resurrection | Test a condition just inside the age limit or an eligible corpse. Inspect actual restored state. | Cross the exact limit, resist, cancel and repeat after reload. Check for duplicate XP or loot. |

Extend a single row through purchase, learning, equipment change, cast, cure, rest and restart before scaling the matrix. Compare book, quick cast, scroll and NPC paths only where supported. Record refusal cost and cooldown even on failure. Keep the [other open comparisons](../todo.md#combat-comparisons) for shot timing, civilian selection, draw distance and body eligibility.
