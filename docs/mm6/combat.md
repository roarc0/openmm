# Combat, monster AI and spellcasting

[MM6 guide](README.md) · [Monster profiles](bestiary.md) · [Spell matrix](spells.md) · [Party](party.md)

## Implementation scope

OpenMM has pursuit, physical and ranged attacks, spell damage, recovery, death, XP and persistent actor state. Compare actual rolls, timing, turn order and reload behavior with the original. See [FIGHT, AI and MAGIC](../status.md#vi-tracker) and the [spell inventory](spells.md).

## One action, from input to recovery

1. **Select an actor.** Resolve the active ready character or scheduled monster. Validate life, disabling conditions, remaining recovery, equipment, spell knowledge, resources and current mode.
2. **Select a target.** Resolve manual aim and automatic choice separately. Check distance, collision volume, intervening walls, open doors, sector visibility and faction. A click on a corpse should loot it. A click on a speaking civilian should follow interaction policy.
3. **Commit the action.** Choose melee, bow, blaster, wand, spell, scroll, item, hireling ability, pass or movement. Define when charges and SP are spent and when a cancellation is still possible. Attach a stable source and action ID.
4. **Create impact.** Melee tests reach at the appropriate frame. Projectiles carry velocity, owner, attack kind, payload, lifetime and collision policy. Perform swept tests so fast objects cannot skip a thin wall. Test impacts on terrain, moving actors, allies, doors and water.
5. **Resolve once.** Apply hit check when applicable, roll weapon or spell damage, add permitted bonuses, apply resistance, conditions, interruption and death. Split mixed damage types. Emit feedback from the resolved result, even if a sound or effect cannot play.
6. **Schedule recovery.** Use the actor's recovery clock for the next eligible action. Keep its duration separate from sprite animation and audio duration. Update ready portraits, target state, status messages, threat and corpse interaction.

### Accuracy and resistance candidates from the dump

These equations are testable interpretations of the named functions in [evidence](evidence.md). Confirm caller inputs, signed values, branch direction and edge cases with the original. Let R(n) denote the engine's nonnegative random remainder modulo a positive n. Log the draw and denominator in replay tests.

Path | Candidate rule | Discriminating test
--- | --- | ---
Player → monster, 0x421CB0 | Let A be monster AC, B attack bonus and T = A + 15. Roll R(A + 2B + 30) plus the separate caller bonus. Hit at ≥ T for melee/near, ≥ T + floor(T/2) for range code 2, ≥ 2T for code 3. | A=10 and B=10 gives denominator 60 and thresholds 25, 37, 50. Check one below and exactly at each.
Monster → player, 0x421D50 | With player armor C and monster level L, hit if 1 + R(C + 2L + 10) > C + 5. | At C=10 and L=5 the first winning one-based roll is 16 of 30.
Monster damage taken, 0x421DC0 | For mapped resistance r ≥ 200 return zero. Otherwise attempt up to four halvings. Continue while R(r + 30) ≥ 30. Stop on first failure. | 31 with four successful halvings becomes 15, 7, 3, 1. Resistance zero never halves.
Effect against monster, 0x421E90 | Immunity at r ≥ 200. Otherwise compare R(level + r + 30) < 30. | Test a damage spell and a disable with equal resistance against different levels.
Party damage, 0x47FEE0 | Separate routine. Trace damage type, Luck, protection, armor, disabling effects, HP and condition changes. | Compare identical incoming damage on two characters with different gear and buffs.

The player hit routine switches from melee attack to ranged attack for a nonzero range code. MMExtension describes distance boundaries around 1024 and 2560 game units. Verify at −1, exact and +1 around each boundary, including elevation and large targets. Test invalid denominators in a harness before accepting modded stats.

MM6 damage kinds are physical 0, magic 1, fire 2, electricity 3, cold 4, poison 5 and energy 6 per ConstAndBits. The monster resistance columns are in another order. The player save uses yet another order. Map through typed identities, including energy and immunity. Do not copy the numeric index between formats.

For incoming objects 500 and 590, MM6.exe 0x431EEE–0x431FE2 halves damage once for each active source. These are the Shield spell, an intact special enchantment 36, intact armor 408 and intact item 423 in either hand. Two matching enchantments or two qualifying hand slots count once each. The gear scan at 0x47D5A0 skips broken items. Shrinking Ray divides the result at 0x431FE4. See `missile_protections_stack_once_per_source_and_ignore_broken_gear`.

Outdoor walkers use a [40-unit movement radius](checks.md#self-guild-balcony-pursuit) for wall clearance, detours and recoil. Combat reach still uses the actor’s body radius.

Enemy acquisition, pursuit stopping distance, attack selection and release use the same terrain and face occlusion test as party targeting. In `ridge_cover_blocks_enemy_acquisition_and_interrupts_release` an archer loses sight during windup. This verifies consistency within OpenMM. A live original comparison of the interrupted shot remains open.

### Attacks, speed and time modes

OpenMM cycles monster movement and combat, pauses for a ready player and waits for combat missiles. The [dispatcher and opening initiative checks](checks.md#monster-decisions-and-initiative) establish two handled phases. A separate party movement phase is unconfirmed in MM6. Real-time attacks recheck reach at release. Turn attacks currently resolve on the action tick before the animation finishes.

- [ ] Resolve wielded hand, other hand, weapon dice and flat damage, unarmed fallback, shield, bow, blaster, wands, enchantments, broken gear, buffs and condition modifiers. Compare character-sheet ranges at 0x47EB80 and 0x47EEB0 with actual rolls at 0x47E410 and 0x47EAD0.
- [ ] Read the signed 16-bit recovery table at file offset 0xC2750. The 13 raw values are 100, 100, 90, 60, 100, 80, 100, 80, 30, 10, 10, 20, 30. Trace the indexing in 0x481A80 before mapping every entry. Inspect Speed, weapon/armor mastery, two hands, Haste, enchantments and a candidate melee minimum of 30 at file offset 0x2A239. Verify converted recovery units through 0x482C80.
- [ ] **Real time** advances all eligible actors, recovery, missiles, buffs and effect deadlines from simulation time. The [keyboard checks](checks.md#combat-keys-and-space-search) cover held input and quick spell fallback. Verify automatic selection, pass, movement while attacking and simultaneous hits in paired sessions.
- [ ] **Turn mode** needs paired traces of initiative ties, enemy actions, pass, queued missiles and movement limits. Verify the original sequence of phases, allowed rotation, strafing and retreat, when the world clock runs and when mode changes are legal. Switching modes must never reset recovery, duplicate an impact or grant free actions.
- [ ] Decouple attacks from per-frame sound caps, draw distance and render FPS. Test 30/60/144 FPS, hidden actors behind portals and skipped AI ticks. A gameplay hit must be independent of whether the attack sound was allowed.

## Enemy behavior and populations

The source profiles in [the bestiary](bestiary.md) give the test matrix. Monsters.txt supplies family/variant, stats, experience, treasure, flight, movement, AI, hostility, speed, recovery, preference, bonus attack, two attacks, spell use and resistances. DMonList supplies body dimensions, frame roots and sounds. DSFT supplies frame timing and directions. A placed or saved actor carries per-instance HP, flags, position, state and schedules.

- [ ] **Spawn.** Resolve placed actors, random markers, scripted summons and saved populations separately. Pick the correct MapStats group, count, level and variant. Check legal ground, flight height, ceiling, water, occupied space and guard anchor. Assign stable IDs before sorting or culling.
- [ ] **Acquire.** Distinguish neutral, alerted and hostile actors. Check visibility and reachable sectors, hearing or proximity where confirmed, faction and group response, attacking civilians, retaliation, charm and target loss. Trace 0x4219B0 for preferred party targets and fallback when preferred members are incapacitated.
- [ ] **Decide.** Exercise all raw AI categories, 83 Aggress, 43 Suicidal, 30 Normal and 17 Wimp. Verify thresholds for fleeing, pursuing, returning, assisting, maintaining ranged distance and resuming a schedule. Test movement profiles Free, Short, Med and Long independently of temperament.
- [ ] **Move.** Respect speed, tether, obstacles, stairs, portals, changing doors, terrain, other actors, airborne targets, collision separation and stuck recovery. Track facing and action timing while stationary. Test enemies on different floors at the same XY.
- [ ] **Attack.** Choose a legal spell or secondary or primary attack using actual probabilities. Recover the priority and roll order. ArcherC is a useful fixture with an arrow, secondary fire attack and Fireball. Test lost line of sight during wind-up and spell suppression.
- [ ] **Apply specials.** Cover status ailments, paralyze, stone, instant death, eradication, fear, item/armor/weapon breakage, theft, aging and SP drain. Trace resistance, saves, immunity, protection and application timing individually.
- [ ] **Resolve death.** Stop AI and motion, finish dying animation, create persistent corpse, award XP once, change kill/quest/reputation state, generate eligible treasure and apply the [corpse search and repeat rules](checks.md#corpse-searches). Verify no-loot bodies, reanimation, removal, summons and map reset.
- [ ] **Persist state.** Trace numeric states 0–19 against `actor_enums.rs`. Include standing/active, melee, ranged variants, dying/dead, pursuit, flee, stun, fidget, interact, removed, cast, stone, paralysis, resurrection and summoned. Check disputed labels for 1, 13, 18 and 19 against actual transitions rather than assuming other editions use identical meanings.

## Magic system

Use [the 99-row spell list](spells.md) as the per-effect checklist. Nine schools contain eleven slots each. Fire, Air, Water and Earth form the elemental set. Spirit, Mind and Body form the self set. Light and Dark require separate access checks. Books, scrolls, wands, quick spells, NPC services, monster casts and EVT emitters share effects but supply different owners, mastery, cost and targeting.

- [ ] Learn from books with class/school checks. Persist known spells, selected page, selected quick spell and ready feedback. Test duplicate learning and a cancelled cast.
- [ ] Implement single-character, party, monster, corpse, inventory item, ground, directional, area, line-of-sight and map-wide targets. Verify indoor, outdoor, time, terrain, alignment and daily restrictions before consuming resources.
- [ ] Implement dice, fixed additions, per-rank scaling, mastery changes, caps, immunity, partial resistance, duration, stacking, dispel rules and post-expiry effects. Distinguish party, member, actor and map buff owners. Restore remaining time and charges on load.
- [ ] Exercise movement and travel magic, including Fly upkeep, Water Walk, Jump, Feather Fall, Town Portal, Lloyd’s Beacon and Telekinesis. Test collision while a movement buff expires and map changes while an effect is active.
- [ ] Exercise status removal and resurrection windows, Shared Life redistribution, Guardian Angel, power combinations, undead-only spells, healing, aging, terrain-dependent attacks and map-wide damage. Trace the original treatment of allies and civilians.
- [ ] Exercise visual and sound feedback, projectile variants, overlays, travel previews and failure reasons. Animation is an output of a cast. Damage and resource changes must be reproducible without a renderer.

## Charged attacks and weapon powers

Windows VI b804fda03f56 uses equipped wands before regular attacks
(0x429fab). An accepted cast consumes one charge without using SP.
The final charge removes the item. Curse can fail an attack or an ordinary
spell at the 50 percent boundary (0x430ec2, 0x431531 and 0x422c56).

Elemental additions bypass resistance (0x430fba–0x431419 and 0x431615).
An elemental addition alone does not trigger a flinch. Killing blows do not
heal the attacker. Force checks worn items on melee hits. Exploding arrows
use individual targets within sight at impact (0x45cd5d). Live comparisons
of displacement, cues and projectile timing remain open.
