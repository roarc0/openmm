# Player-facing features and release verification

[MM6 guide](README.md) · [HUD implementation](../hud-rendering.md) · [Audio implementation](../sound-system.md)

The simulation and UI need the same action rules. An enabled button should represent a legal command for the displayed player or target. After submission, render the actual result. A UI prototype, parsed record or visible animation is partial coverage.

## Screen and control inventory

Surface | Acceptance work
--- | ---
Startup | Locate installation, validate mandatory archives, select edition and language, initialize optional media, play or skip logos and intro, recover gracefully from missing content.
Main menu | New, load, acknowledgements or credits, exit and resume. Test keyboard, cursor and focus after skipping a movie.
Party creation | Four character panels, face and name controls, class descriptions, attribute pool, mandatory and optional skills, reset, invalid-party feedback and entry into the initialized world.
Exploration HUD | Viewport, compass, minimap, date, time, gold, food, status text, named target, threat indicator, ready portraits, HP/SP, conditions, hirelings, party effects and action hints.
Character sheet | Select member, inspect stats and effective modifiers, spend points, display skill rank/mastery, awards and conditions, inspect equipment and inventory. Switch members with a held item.
Inventory | Paper doll, pack, hover descriptions, comparison, drag/drop, equipment swaps, use, read, learn, mix, identify, repair, split ownership across members and return cursor item on cancellation.
Combat | Ready action, melee, bow, pass, quick cast, aimed targeting, turn toggle, enemy phase, movement allowance, combat feedback, death, looting and defeat.
Spellbook | Nine school tabs, learned spells, rank text, cost, target and location constraints, quick spell, cancellation, target cursor, Town Portal, beacon set/recall and expiry.
Books | Quest log, autonotes grouped by category, awards, history or journal where confirmed, calendar and map. Test pagination, category selection, blank pages, localization and immediate event updates.
Map | Outdoor and indoor discovery, zoom, panning, current orientation and party location. Check Wizard Eye, hidden markers, reveal persistence and travel information.
Conversations | Portrait, correct name and role, dynamic topics, branch response pages, beg/bribe/threat, news, hire/dismiss, ability use, questions, prompts and return to the correct parent.
Buildings | Lobby, multiple residents, hours, closed or restricted entry, stock pages, inspection, transactions, training, learning, donations, temple cure, rest, bank entry, guilds, travel, bounty, circus, arena and special services.
Containers | Picture-specific cells, trap feedback, gold, take/return, no-room behavior and persistent state. Include loot with an occupied cursor.
Time and travel | Wait, rest, interruption, route selection and cost, border prompt, loading screen, cancel, arrival, time-dependent effects and new-map feedback.
System | Pause, settings, sound mix, controls, save/load, slot names, thumbnails, overwrite confirmation, quick actions, quit and failed-load recovery.
Finale | Special house events 600 and 601, playable outcome, media, final statistics, awards, credits, replay or post-ending return. Verify behavior against the reference.

- [ ] Build an input matrix for walk/run, look, turn, strafe, jump, ascent, descent, land, use, attack, cast, pass, party selection, menus, pause, screenshot and quick actions. Confirm original bindings before describing a shortcut as classic. Keep debug and experimental bindings separate.
- [ ] Test left-click, right-hold inspection, keyboard shortcuts, number selection, press/release, held keys, drag, numeric and string entry, Escape and focus loss. A modal must consume the opening input and restore cursor capture exactly once. No attacks or map clicks behind a book.
- [ ] Verify map interaction reach, wall occlusion, hover name, accessibility of small targets, target priority and timed status messages. Resolve simultaneous input and event outcomes deterministically.
- [ ] Validate alignment and hit testing at 640×480, 1024×768, 1280×720 and 1920×1080, with aspect and stretch choices. Confirm portrait frames, book tabs, text clipping, tooltip position, minimap and world aiming share the correct transform. Include window resizing and high DPI.
- [ ] Use local fonts, palette indices and text control codes. Preserve explicit line breaks, alignment, color changes, substitutions, long names and accents. Do not expose debug notes, raw tokens, file names or event IDs as ordinary UI text.

## Rendering and audio

- [ ] Compare reference scenes outdoors, in caves, at night, indoors with a torch, during weather and while flying. Check terrain seams, texture orientation, animated water and lava, sky, fog, palette variants, sprite facing and occlusion, transparency, decals, particles, icons, spell trails and lights.
- [ ] Preserve visibility and collision when a script changes the texture, sprite or face bits. A transparent door can still block movement. A reflected actor should not gain a second simulation entity.
- [ ] Treat reflective water, dynamic shadows, modern lighting, fixed sun and widescreen choices as optional presentation modes. Verify a baseline classic view and ensure the gameplay clock is unaffected.
- [ ] Verify DSounds and SND lookup, spatial sounds, distance rolloff, surface-dependent steps, indoor ambience, looping decorations, voices, portraits, attack and injury cues, spell effects, UI sounds, cutscenes and track selection from the installed library. Handle missing optional tracks. Confirm audio cleanup during travel.
- [ ] Verify intro, house scenes, relevant quest sequences and endings with original local media. Test palette and frame timing, audio sync, skipping, volume, focus changes and safe continuation on decode failure. Never lose a quest mutation because a movie failed.

## Performance and robustness

- [ ] Record build profile, CPU/GPU, driver, resolution, refresh cap, vsync, renderer, settings, save and camera path. Report median and 95th/99th percentile frame times, CPU simulation/render preparation, GPU time, allocations and load stalls. Compare identical scenes.
- [ ] Profile stationary town, crowded pursuit, projectile barrage, indoor portals, large terrain views in flight, reflected water, map transitions and repeated modal open/close. Test one option at a time. Track peak and retained memory after a ten-map loop.
- [ ] Cache immutable geometry, textures, fonts and decoded tables. Update UI bindings on state changes. Cull by sector and view. Batch sprites, particles and instances. Use shaders for visual time interpolation and material animation. Preserve authoritative AI, collisions, clock deadlines, damage and RNG outside the rendering path.
- [ ] Stress variable frame rate, pause, loading, slow storage, a lost audio device, missing optional files, corrupt saves, absent portrait tables and unsupported versions. Compare action results with effects disabled.

## Release test runs

Run | Starting fixture | Must prove
--- | --- | ---
A | Fresh custom party | Four chosen characters, correct starting world, item 505, Q81, common services and first save
B | OUTE3 house 92 | Both letter branches and candelabra topic, no second payout after restart
C | D01 and D02 | Doors, puzzles, chest traps, real damage, loot, rest, return and a persistent map delta
D | Training and shops | Rank cost, facility cap, price, inventory ownership, shared visit time, restock after time jump
E | Mixed-class party | All twelve promotions, honorary awards, skill teachers, equipment changes and spell learning
F | T7, T1, CD1 and CD3 | Perception branch, large summons, timed casts, wall collisions, AI and effects under load
G | Long trip | Weekday route, blocked gate, optional hireling, portal, beacon recall, death, refill and bank balance
H | Council through Oracle | All six awards, competing orders, traitor proof, four crystals, Control Cube and weapon access
I | Hive branch saves | Queen flag, ritual presence and absence, reactor, door reset, successful and failed outcomes and post-game gate
J | Interoperability | Original and OpenMM saves, untouched bytes, edited fields, corrupted member, interrupted write and full process restart

For every run record the build, original edition, initial save identifier, map, event ID, action order, expected and actual state, screenshots where useful, and unresolved differences. Keep tests independent of proprietary content where synthetic records suffice. Make local fixture tests report when they are skipped.
