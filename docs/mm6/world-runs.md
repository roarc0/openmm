# Town, travel and world investigations

[Queue](investigations.md) · [Test procedure](validation.md) · [Map inventory](maps.md)

## Town services

**D7 and D8.** Start in New Sorpigal with a damaged, unidentified item and a second item of known value. For each eligible shop type record which operations it actually offers. Try a wrong item class and insufficient gold, then identify, repair, sell and try to buy back the same object. Establish whether the original offers repurchase. Compare quotes, actual debits, flags and item identity. Save and reopen before restock, at its deadline and one minute later. Use [C20](checks.md#c20) for existing controls.

Train two eligible members during one visit. Repeat with a visit between purchases. Compare gold per level and the elapsed week, then attempt a capped member. Change only the time from 04:59 to 05:00. Inspect [the house handler](../../openmm/src/mm6/game/events/houses.rs) if a refusal advances time or a second member charges the party another week.

**N7.** Build a row for each eligible [profession](services.md). Start with a Guide on a long route, a Healer with one injured member and a Merchant quoting one item. Record fee, displayed promise, measured benefit, share on found gold, repeated use, midnight reset, reload and dismissal. Compare no hire, one hire and two overlapping bonuses. Keep scripted followers separate from hired professions.

In Classic and Modern, open the inventory and spellbook with both hire slots filled. Check that neither portrait covers the window and both return on closing it. Dismiss one hire and repeat to check that the empty slot stays hidden.

## Travel

**G6.** [The six portal records](travel.md#town-portal) describe destinations. `master_town_portal_routes_all_six_choices_through_map_events` checks the six Master transfers from a staged dungeon. Test availability before and after each visit. For lower mastery record last visited town and cast success separately. At Master compare keyboard selection with a click near each button edge. Cancel, try indoors, then complete a trip. Compare destination, supported feet, facing, SP, recovery and whether one or two transfers occurred.

**G7.** Use an Expert or Master caster. Set a beacon while looking up, then set a second one facing down on another map. Switch portraits, close the panel and reload. Reselect the original caster before recall. Compare the signed pitch from [the saved record](../../openmm-data/src/games/mm6/save/travel.rs) with [the travel command](../../openmm/src/mm6/game/events/travel.rs) and the camera after the first movement tick. Check original pitch at placement and after both same-map and cross-map recall. Compare with a level-view control. [The executable reads signed pitch](checks.md#beacon-pitch) in both branches. Capture the effective view after loading as a separate observation.

Use `beacon_roundtrip_preserves_adjacent_records_and_expires` as a starting point. For an imported record with fractional-minute expiry compare the last valid tick, the deadline and the next tick. [OpenMM checks the exact deadline](checks.md#spell-costs-and-beacon-expiry) and rounds only the remaining display time up to minutes. Record UI time, actual recall eligibility and charges separately. Label any edited deadline as staged.

**G8.** Travel by coach and ship with a hireling. Compare departures before and after a day change by exiting the house, waiting and re-entering. [The house 57 regression](../../openmm/src/mm6/game/events/houses/service_tests.rs) advances the clock directly while the menu is open. Label that stale selection as staged. Test the gate at house 59. Return through a portal, then a saved beacon. On a branch, die and reload. Reconcile elapsed time, missed rests, hireling availability, bank, cash, inventory and destination. Use the normal Classic border prompt. Record seamless Modern traversal separately.

## Traps and timers

**F7 and F8.** Start at [CD1](special-events.md#cd1) event 18. Its script compares map variable 0 against 5, requests a group of five and increments the variable. Record the counter, created actors and survivors for attempts one through six. Repeat after killing the first group and after a restart. Distinguish a script limit from failed placement or a full roster.

Use event 70 as a separate timer and spell experiment. Record cadence before and after a pause, rest, unload and return. Check impact, damage, sound and time of the next cast. Compare [timer scheduling](../../openmm/src/mm6/game/events/scripting/timers.rs) against `trap_clock_resumes_after_marker_once_across_rest_and_map_changes`. Repeat T7 with different Perception ranks, then T1 and CD3 with combat active. Track event ID, original step, trigger, selected member and pending continuation.

[Dispatch](../../openmm/src/mm6/game/events/scripting/dispatch.rs) includes warning-only actions and an assumed failure for a bounty comparison. Check [the installed opcode list](opcodes.md) and actual callers before treating any such branch as a campaign gap. A Rust enum variant by itself cannot establish a reachable VI event.

## Map lifecycle

**M7 and M8.** For every [map record](maps.md), list its inbound trigger, prerequisite, arrival and return. Record special transport or scripted entrances separately. Classify unresolved records as unknown until data or live play establishes reachability. Start with a normal outdoor edge, OUTE3 to D01, the D02 bend and an exit gated by a quest.

Walk across the trigger and back. Try a closed door first. Record supported feet, facing, sector, clipping, return prompt and event count. Leave a moved door, opened chest, wounded actor and uncollected item. Compare immediate return, reload across midnight and return before and after refill. Identify which objects reset and which quest changes survive. [Map coverage](map-coverage.md) tracks visits only.

## Optional activities

- **Arena.** [Stable 49, route 3](travel.md#scheduled-houses) points to ZARENA on Sunday. [Event 5](special-events.md#zarena) speaks to NPC 307. Try another weekday, arrive on Sunday, speak, decline, accept, win, ask again and leave through event 1. Record available options, opponents, reward, repeat eligibility and persistence. The [service test](checks.md#town-services-and-arena) stages arrival and victory. Play the fight and return from the Arena with the same party.
- **Circus.** Compare an open and closed visit to [house 166](services.md). Follow [G107 and G105](global-events.md) from entry fee to prize exchange. [The tally](../../openmm-data/src/games/mm6/save/inventory/rewards.rs) weights items 470, 471 and 477 by 1, 3 and 5. Try equal totals with different compositions across portraits. Compare which tokens are removed, the reward, full-pack behavior and retry.
- **Calendar and escorts.** Use Nicolai’s [journal cases](campaign-runs.md#optional-objectives) as the control for NPC relocation. Leave a region with a follower and return after a date change. Compare NPC availability, retained topic and active objective before pursuing a rendering fix.
