# Compatibility status

[Project goals](README.md) · [Decision log](decisions.md) · [MM6 mechanics](mm6/README.md) · [Checks and reproduction](mm6/checks.md) · [Engineering tasks](todo.md)

**Gameplay review at `2111f1e` with an [event audit](mm6/events.md#runtime-audit) on the `4736d79` baseline.** VI has a playable subset. No whole gameplay system has a recorded matched playthrough here. The strongest evidence is for [four narrow rules](mm6/checks.md#c01). VII and VIII are planned separately. The next useful milestone is a repeatable trip from New Sorpigal through Goblinwatch and back, including quitting the process.

## Reading and updating this page

- **Planned** means the acceptance case is defined. **Partial** means some paths work and the listed behavior remains open. **Tested** means a named local scenario passes. **Mismatch** means a specific discrepancy is known.
- **Verified** means basically complete for the stated scope and edition. A deterministic rule needs a direct executable observation and a regression with independent expected values. An interaction needs matching original and OpenMM runs, including failure, repeated use and reload where applicable. A system needs coverage of all its required cases and documented exceptions.
- Keep IDs stable. Update the row, proof link and reviewed revision together. Split out a narrower result when only one case passes. Reopen on a mismatch. A mechanics checklist describes intended behavior. Its checkbox alone cannot close a row.

## What to tackle first

1. **EVT + SAVE + TIME** — Replay decoded effects against original behavior. Keep the menu checkpoint and year 1165 calendar. Test original-engine interchange on copies before claiming compatibility.
2. **QUEST + NPC** — Start fresh, withhold item 505, then present it to NPC 1. Compare message, gold, Q81/Q82 and replacement topic G2. Repeat after rest and restart. Exercise G9 separately with NPC 4 and compare item removal, award 58, XP and gold. See [dialogue data](mm6/global-events.md) and the [letter run sheet](mm6/checks.md#c07).
3. **WORLD + FIGHT** — Enter Goblinwatch, use a door, take damage, loot, leave a wounded enemy and a corpse, save and quit. Reload, exit and return. Compare objects, timers, enemy state and rewards with an uninterrupted run and the original.
4. **Campaign** — Extend by quest dependency through promotions, Council, Oracle and ending. Include side quests and alternative orders. Use the [campaign](mm6/campaign.md), [quest index](mm6/quest-index.md) and [release criteria](mm6/release.md).

## VI tracker

Use the [regression index](mm6/checks.md#finding-a-regression-to-extend) to find tests by tracker ID.

ID | State | Working scope or evidence | Next comparison
---|---|---|---
START | Verified | [C01](mm6/checks.md#c01) initial resources and time, [C02](mm6/checks.md#c02) two quest flags, [C03](mm6/checks.md#c03) spawn | Track custom party setup, inventory and shop seeding under PARTY.
SKILL | Verified | [C04](mm6/checks.md#c04) learned skill cost, mastery preservation and rank cap | Track acquisition and promotion separately under PARTY.
DATA | Partial | [LOD inventory and edition](mm6/evidence.md), maps, tables and sprites read from disk | Test duplicate names, truncated payloads and edition differences without losing unknown bytes.
EVT | Tested | [C05](mm6/checks.md#c05) reproduces all 14,477 command payloads from typed fields across 43 opcodes | Repeat the corpus check on each parser change.
SCRIPT | Partial | [Dispatch](mm6/events.md) and [map timer tests including extended T4 hours](mm6/checks.md#c08) | Check [EVT skill changes](mm6/checks.md#c05) in play. Compare effects separately, including [refill catch-up](mm6/checks.md#c12) and spell damage. Verify [map effects](mm6/checks.md#c09), [summons](mm6/checks.md#c10), [orchard harvesting, decoration replacements and time cues](mm6/checks.md#c11), [snow](mm6/checks.md#c13) and [object bursts](mm6/checks.md#c14) in play.
SAVE | Tested | [C06](mm6/checks.md#c06) local checkpoint, embedded preview, source preservation and imported actor slot updates | Verify native DDM/DLV deltas, doors, overlays, beacons and original-engine readback on copies. See [persistence](mm6/persistence.md).
TIME | Partial | [Calendar](mm6/world.md), [real-time rate](mm6/checks.md#real-time-clock), rest, waiting, training, clock jumps, persistent camp encounters and [quest progress through refills](mm6/checks.md#encounter-refills) | Measure seconds per game minute, pause, midnight, travel, interrupted rest and respawn.
QUEST | Partial | [Branch catalogs](mm6/events.md), [Council, Seer, Oracle and promotion hand-ins](mm6/checks.md#c18), [Hive bosses and endings](mm6/checks.md#c19), variable dispatch and [Goblinwatch through the Chime hand-in](mm6/checks.md#c15) | Compare Goblinwatch and the [automated letter delivery and stable deadline](mm6/checks.md#c07) with an original playthrough.
NPC | Partial | [Conversations and services](mm6/services.md), [active pupil selection](mm6/checks.md#active-portrait), [dialogue and building panel layout](mm6/checks.md#npc-dialogue-layout), roster filtering, recruitment and [follower actions and relocation](mm6/checks.md#c17) | Compare fixed and generated names, sex, portraits, voices, professions, topics, hire fees and schedules by source ID and seed.
ECON | Partial | [Economy](mm6/economy.md), [stock, valuation, Merchant, training and scheduled travel](mm6/checks.md#c20), [portrait-based services, training eligibility and level feedback](mm6/checks.md#active-portrait), banking, [Temple blessings](mm6/checks.md#temple-blessings) | Compare generated items, prices, restock boundaries and trip outcomes in paired runs.
PARTY | Partial | [Party](mm6/party.md), creation, equipment, inventory links, [potion explosions](mm6/checks.md#potion-explosions) and [personal quest flags and conditions](mm6/checks.md#c16) | Compare class limits, training, resistances, conditions, promotions and death penalties.
LOOT | Partial | Inventory moves and [map state](mm6/persistence.md), [delayed chest traps and portrait reactions](mm6/checks.md#delayed-chest-traps) | Compare chest traps, overflow, ground pickups and corpse loot across reloads.
WORLD | Partial | [Goblinwatch route, sliding door textures and door persistence](mm6/checks.md#c15), [Outdoor and indoor maps](mm6/maps.md), collision, doors, [flight and dragon towers](mm6/checks.md#c18) and [travel](mm6/travel.md) | Compare slopes, falls, obstruction, portals, boundary spawns and time charged on cancellation.
AI | Partial | [Monster profiles](mm6/bestiary.md), [fleeing, pursuit, target preferences and initiative](mm6/checks.md#monster-decisions-and-initiative), family alerts, seeded encounters, placed actor hostility, hit recovery, morale, multi-floor pursuit, persistent enemies, encounter refills, Stun recoil, vertical flight and longer detours | Compare global RNG order, indoor sector edges, recoil frame timing, sight, long dungeon routes, targeting, fleeing and recovery.
FIGHT | Partial | [Melee, missiles, attack windup, turn scheduling and XP](mm6/combat.md), [free aim and civilian retaliation](mm6/checks.md#free-aim-and-civilian-retaliation), [initiative ties and moving door sight](mm6/checks.md#monster-decisions-and-initiative), [secondary effects](mm6/checks.md#c17), [corpse searches](mm6/checks.md#corpse-searches), [projectile trails](mm6/checks.md#projectile-trail-sampling), [party launch positions and blast cover](mm6/checks.md#party-launch-positions-and-blast-cover) | Trace real-time and turn-based order, misses, projectiles, interrupted actions, party wipe and recovery.
MAGIC | Partial | [99 spell targets and implemented effects](mm6/spells.md), including [area damage](mm6/checks.md#area-spell-targets), remote pickup, Sparks, Ice Blast, Shrinking Ray and Armageddon | Record each mastery, target, SP cost, expiry, failure and immunity. Check monster and scripted casts too.
UI | Partial | Menus, HUD, [quest and autonote pages](mm6/checks.md#c17), inventory, [right-click inspection](mm6/checks.md#right-click-inspection), dialogue and input | Replay mouse and keyboard actions at 4:3 and 16:9. Check edge targeting, modal pause, text and portrait feedback.
GPU | Partial | Terrain, interiors, sprites, [Classic day/night and water](mm6/checks.md#classic-outdoor-lighting), shadows and experimental reflective water | Capture [paired views and timings](README.md#modern-presentation) on a fixed route with moving and fixed sun. Compare gameplay state.
MEDIA | Partial | [Linux desktop audio](mm6/checks.md#linux-desktop-sound), [Wine replay](mm6/checks.md#original-game-under-wine), spatial audio, [building visits, transaction sounds and service reactions](mm6/checks.md#building-audio), movie playback and [first-run and repeat startup checks](mm6/checks.md#startup-movie-interruption) | Check music transitions, speech, combat cues, movie interruption and return to input.
END | Planned | [End-to-end acceptance](mm6/release.md) | Complete a clean campaign, reload milestone saves and verify ending, score and credits.
VII | Planned | [Independent target](README.md#what-we-are-building) | Pin the executable and record the first map, dialogue and save fixtures.
VIII | Planned | [Independent target](README.md#what-we-are-building) | Pin the executable and record the first roster, map and save fixtures.
