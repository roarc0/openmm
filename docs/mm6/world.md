# World simulation, travel and map lifecycle

[MM6 guide](README.md) · [Area inventory](maps.md) · [Routes](travel.md) · [Current loading pipeline](../loading-pipeline.md)

## A single calendar

MMExtension Core/ConstAndBits gives 128 engine ticks per real second and 256 ticks per game minute. One game minute therefore takes two real seconds at the reference rate. OpenMM uses the [same rate](checks.md#real-time-clock) for ordinary play across graphics profiles. Verify elapsed time against live MM6 under ordinary play, turn mode and rest.

Unit | Ticks | Test
--- | ---: | ---
Half-minute | 128 | EVT interval unit
Minute | 256 | No skipped fractional remainder
Hour | 15,360 | Shop open and close
Day | 368,640 | Midnight, dawn, daily charges
Week | 2,580,480 | Travel schedule repeats
28-day month | 10,321,920 | Monthly encounters, bounties, refresh
336-day year | 123,863,040 | Year rollover, birthdays, festivals

Dump lines 18964–19002 use a remainder of 28 days and 12 months. The reference calendar stores months 0–11, weeks 0–3 and days 0–27. OpenMM uses 28-day months and a 336-day year. Check consistency across simulation, saves, HUD, quests and shops. Confirm the epoch and weekday against a dated original fixture. Calendar weekdays feed Monday-first transport masks and Sunday-first ProfText through separate conversions.

- [ ] Advance one integral game clock. Derive dates, moon phases, seasons, sunrise, sunset and holidays. Verify month and day numbering at EVT boundaries and resolve the two altar quests Q118/Q119 against actual timestamps.
- [ ] Process deadlines in chronological order across waits, travel, training, prison, death and large time jumps. Define same-tick order, catch-up, one-shot events and rewinds explicitly. Validate 23:59 on day 28, month 12, then one minute later.
- [ ] Separate game time from render time and audio playback. Map switches, nested books, dialogues, pauses, movies, loading and focus loss should not leak elapsed host time. A fixed-noon lighting option should leave the calendar and schedules running.
- [ ] Trace periodic regeneration and damage from the last-regeneration timestamp, VA 0x90E83C, dump lines 179397–179892. See [Water Walk and drowning](checks.md#water-walk-and-drowning). Check poison, disease and other buffs. Compare worn equipment that restores HP, restores SP or drains HP against broken and unequipped controls. The original loop checks item IDs 407 and 415 and specials starting at 37. Test several intervals skipped by one rest.

## Rest, defeat and recovery

- [ ] Support short wait, hour, dawn, full rest and paid rooms. Distinguish time-only actions from healing sleep. Check dangerous surroundings, indoor restrictions, food required, terrain, hireling discounts and encounter chance. Test a zero-food party.
- [ ] An interrupted rest needs elapsed time, sleep status, partially consumed resources, generated enemies, blocked controls restored and the appropriate time mode. Verify death during sleep and exhaustion after extended wakefulness.
- [x] Trace [hunger, weakness, insanity, death and temple cures](checks.md#sleep-deprivation-and-temple-healing) through ordinary time and accelerated waits. The saved counter advances at 03:00.
- [ ] Full defeat must stop battle, resolve buffs, money, relocation, recovered HP/SP, conditions, time and the loss screen. The death path near lines 123543–123627 increments deaths, adds 0x276000 ticks (seven days), touches carried gold and party effects, and exits turn mode. Compare Guardian Angel, temple visits and normal recovery. Check bank funds, hirelings, party position and map persistence independently.

## Outdoor world

The installed game has 15 named regions. OUTE3 is New Sorpigal. Use the complete [map table](maps.md) to check refills, exits and script load. Base ODM includes 128 × 128 height, tile and attribute grids, BSP models, decorations and spawn markers. Apply mutable DDM state separately.

- [ ] Match axes, tile boundaries, diagonal triangulation, interpolated floor height, normal, slope and traction. Resolve walking from terrain onto a model, bridge over water, vertical walls, roof, overhang, stacked surfaces and the nearest valid floor.
- [ ] Walk, run, turn, strafe, look, jump, crouch or other actions only where confirmed by original input. Test gravity, sliding, fall distance and individual fall damage, Feather Fall, swimming or drowning, Water Walk, fire/lava, splash and footstep surfaces.
- [ ] Flight requires valid ability, altitude ceiling, resource drain, vertical movement, landing and forced descent. The reference identifies the fly ceiling at VA 0x465243. Test disallowed areas, ceilings, a transition while flying, fall protection and restoring a flying save. Keep debug flight separate.
- [ ] Handle map-edge proposals, blocked borders, cancellation, walking time, food, weather, encounters, destination coordinates, orientation and arrival safety. Compare all four edges and corners. A seamless visual transition must still apply travel consequences exactly once.
- [ ] Load fog chances, sky, sun and moon, snow, precipitation where supported, day/night lights, animated tiles, terrain materials, building windows, decorations and environmental audio. Reference MapFogChances is at 0x4C1F18. Test visibility changes independently of AI sight rules.
- [ ] Populate monsters, civilians, treasures and ground objects from markers and map data. Reconcile with saved actors rather than spawning both populations. Support periodic schedules, quest visibility and scripted replacements.

## Interiors

BLV defines geometry, facets, extra data, rooms/sectors, portals, lights, decorations, spawn points, BSP and door geometry. DLV overlays persistent state. Use [existing movement notes](../player-physics.md) as the current implementation reference.

- [ ] Resolve sector membership and visibility through portals, including camera at a boundary, multi-floor rooms, vertical portals and moved doors. Cross-check sight, aim, movement and audio when a door closes.
- [ ] Support opening, closing, toggling, reversing mid-travel, timed return, moving floors, lifts, crushers, buttons and pressure plates. Update attached vertices, UV motion, affected colliders and interaction bounds together. Check a player or monster standing on a lift.
- [ ] Implement click, contact, monster and object triggers. Honor blocking, hidden and event flags independently. Pick the nearest unobstructed target within interaction range, including small buttons behind a door. Avoid firing a touch event every frame unless specified.
- [ ] Handle traps, keys, riddles, signs, fountains, barrels, pedestals, altars, levers, treasure rooms, teleporters, environmental hazards and one-way transitions. Test quest versus per-map versus per-character persistence.
- [ ] Support indoor lighting changes, torch radius, spell flashes, animated faces, hidden passages, special sky surfaces and indoor map exploration. Keep presentation and interaction coordinates aligned.

## Travel and revisits

The [route matrix](travel.md) contains raw schedules and arrival transforms. New Sorpigal stable 48 repeats route 0 in all three slots. Offer Castle Ironfist on Monday, Wednesday and Friday, with a two-day base duration. Boat 57 uses route 15 to Misty Islands on Tuesday, Thursday and Saturday, with a three-day duration. Verify each weekday in the original. Routes 2, 19, 20, 21 and 23 have nonzero gates. Confirm quest state, boat 59 and the special house 68 independently.

- [ ] Validate entry, cost, destination availability, passenger effects, food, weather and travel reduction. Charge at most once and return to the same selection state on cancellation. Snapshot source delta before relocation.
- [ ] Handle Town Portal discovery and restrictions, six target regions and Lloyd’s Beacon destination, preview, age, expiration and recall. Verify special exclusions in zArena and Hive. Dump lines 41798–41825 contain explicit map comparisons in a spell path.
- [ ] Track last-visited, refill time and reset number. Compare a first visit with re-entry just before and after the threshold. MapStats gives 168 days for OUTE3, 672 for D01, 7 for Hive and 1 for zArena. Confirm which clocks trigger a reset. Preserve global quest progress, unique artifacts, exploration and special permanent overrides as the original does.
- [ ] Test recovery from an absent optional asset, malformed delta or failed destination without leaving a half-loaded party. Drop stale timers, dialogues, targeted entities, audio and render objects when changing maps.

### Player arrival

An explicit map launch can load party data from a checkpoint on another map. Use the saved position only when its map matches the destination. Otherwise use the prepared entrance. For example, OUTC2 supplies the Oracle entry (7059, −6153, 1) and heading 128. This produces Bevy yaw −67.5°. Map arrivals and saves share the 2,048-unit heading conversion. Same-map teleports preserve each zero position component and zero heading, following MM6.exe 0x43deed–0x43df14. Pitch and vertical velocity still need hookup.
