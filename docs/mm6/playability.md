# What stands between OpenMM and a full VI campaign?

[Investigations](investigations.md) · [Engineering work](../todo.md) · [Production checks](../production.md) · [Live ledger](progress.md)

**Start with a player-created party, take it through both opening dungeons and resume it in a new process.** That run joins character creation, the world, combat, quest state and saves. When it fails, keep the last good save and the inputs that broke continuity. A reliable opening route gives every subsequent investigation a known starting point.

## What we can already investigate well

| Strength | What it buys us | Limit to keep visible |
| --- | --- | --- |
| [Independent native save reader](../../scripts/route_state.py) and [encounter comparison](../../scripts/route_combat.py) | A Rust writer and reader can share a bug. A second reader can catch a moved item, a changed award or an actor mismatch after MM6 re-saves. | The probe reads selected fields. An unchanged multiset of items can hide location changes. Check logical cells, equipped slots and modifiers too. |
| [Route with consequences](checks.md#abandoned-temple-route) | Movement, door geometry, battle, proof collection and hand-in cross system boundaries. Save before each step to narrow failures. | Steering and some choices come from the harness. A visible control can still be unreachable. |
| [Installed script corpus](checks.md#c05) | Ordered records, duplicate steps and decoded operands let us start with an actual event and its caller. | An executed branch can still choose the wrong character or lose its mutation on unload. |
| [Classic frame review](checks.md#classic-frame-review) alongside state comparisons | Separate a camera error from a saved pose error, and HUD drift from world drift. | Old screenshots lack reliable revision metadata. A frame cannot establish input timing or sound. |
| [Edition boundaries](../decisions.md) and [content inventories](acceptance.md) | Shared archive fixes can be tested independently of VI combat formulas. Each journal bit, map and spell can be traced to a specific test. | Several inventory rows can share one staged scenario. Counts overlap. |

## Where the evidence is weakest

Link counts after the [J7 interruption check](checks.md#interrupted-replacement). Refresh with `just mm6-progress --gaps`. The [installed suite](checks.md#reproduce) passed all 180 linked regressions on the J7 branch.

| Surface | Evidence at review | What remains uncertain |
| --- | --- | --- |
| [Playability v1](acceptance.md) | 95 of 128 linked. The 33 gaps consist of 17 focused checks and all 16 integrated runs. | Can a player connect the proven actions without supplying state, including failure and restart? |
| [Journal](quest-coverage.md) | 37 of 52 objectives linked | Fifteen have no dedicated regression. Rescue, timed or multi-location objectives expose dependencies that single hand-ins miss. |
| [Spells](spell-coverage.md) | 99 of 99 effects linked | Some checks cover only formulas. L7 and L8 still require failure cases, all masteries and the full UI through rest and reload. |
| [Maps](map-coverage.md) | 26 of 67 records linked | Forty-one lack a linked exercise. Some records may be unused. Classify their entrances before estimating work. A map load leaves exit, revisit and refill untested. |
| [Victory](checks.md#council-through-hive-regression) | The staged party reaches results and the movie decoder runs. | Late travel, close-range carriers, the Reactor approach and reinforcements leave gaps in the route a player must survive. |
| [Save exchange](checks.md#paired-route-comparison) | A [staged re-save](checks.md#recovery-and-equipment-readback) covers charged and enchanted gear. [CD2 drops](checks.md#darkmoor-native-drops) survive native export and pickup. | Reverse the equipment exchange, fire the wand and transfer gear between portraits. |
| [Delivery](../production.md) | Cross-platform packaging and local test commands exist. | Publication can proceed independently of the test jobs. An archive needs a clean-machine trial without a source tree. |

## Order of work

1. **Protect the player’s progress.** A7 and A8. Take a custom party through a cold restart. Repeat [J7](save-runs.md#j7--interrupt-publication) under simulated storage errors. Stop on any source mutation or silent fallback to another slot.
2. **Prove the opening loop.** B7, B8, C8 and K8. Complete the letter and dungeon routes separately. Keep fights active. Verify a second hand-in after reload. Investigate the earliest difference before changing balance.
3. **Prove sustained play.** D through G and L through N. Train and promote the same characters, buy and use equipment, travel, endure conditions, rest, recover from defeat and return to persistent maps. Run J8 with items that actually exercise the fields being compared.
4. **Remove late shortcuts one at a time.** H7, H8, I7 and I8. Replace each supplied transition or proof with its actual trigger. Retain the short staged test for diagnosis. Restart before the last irreversible choice.
5. **Check every advertised way to play.** O and P apply at each milestone. Repeat key inputs on keyboard, pointer and controller. Keep Classic fidelity, optional Modern presentation and hardware performance separate.

A campaign win establishes one route. Full VI coverage also needs optional objectives, alternative orders, recovery paths, unreachable-content decisions and repeatability on a packaged build. Keep those claims separate in [status](../status.md).
