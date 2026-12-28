# All 99 spell implementation targets

[MM6 guide](README.md) · [Evidence and method](evidence.md)

Rows join Spells.txt with 14-byte SpellInfo entries at file offset 0xBDD70 + 14 × ID. Triples use Normal, Expert, Master. SP columns show both archive and executable values. Delay is the raw executable value. The last column names an implementation test, not a validated formula. Consult the local spell descriptions for each mastery. See [combat and magic](combat.md).

Run `cargo test -p openmm-data --lib all_spellbooks_match_native_mastery_costs_recovery_and_sounds -- --ignored` with the installed data. It learns all 99 books individually, round-trips each character, compares all 297 mastery prices and adjusted delays plus 99 sound IDs against the executable, checks damage dispatch using the byte selectors at 0x47f604 and jump table at 0x47f56c and compares the level-five Master version with scroll preparation. The [effect inventory](spell-coverage.md) tracks separate assertions for all 99 spells and the remaining runtime comparisons.

## Player casting

Press C to open the current character’s book. Click the same learned spell twice to cast it. The spell button sets the selection as that character’s quick spell, shown in blue. S casts the quick spell in real time and turn mode. With no readied spell or insufficient SP, [S falls back to an attack](checks.md#combat-keys-and-space-search). For single-character spells, click a portrait or use 1–4. Escape cancels targeting without spending SP. The handler checks learned flags, school skill, ability to act, recovery and available SP again when the target is chosen. A missing required target, an unsupported effect or missing native data leaves SP and recovery untouched. Map EVT traps have their own caster and coordinates.

The engine reads three 16-bit SP values followed by three 16-bit recovery values from each executable row. The last two bytes are unused here. The spellbook shows the base price. [Casting modifiers](checks.md#spell-power-and-timing) include equipment, hirelings, recovery reductions and free Light or Dark casts at noon or midnight respectively. This matters for Static Charge at Expert, which costs two SP although Spells.txt says one. The spell sound is the 16-bit entry at file offset `0xc28e0 + 2 × ID`. MM6 calls CharacterAnimation 49 at `0x429b5a` and reads the sound at `0x429b73`.

Current coverage includes the following effects.

- Torch Light, Wizard Eye and Water Walk use party.bin buff slots 11, 10 and 6. The sixteen 16-byte entries begin at 0x1C4. The first eight bytes are the expiry in game ticks. Power, mastery and overlay occupy two bytes each, then one byte each for the one-based caster and flags. 0x423021 sets Torch Light power to 2, 3 or 4. The renderer approximates this with brighter party lights. Wizard Eye adds actors to indoor and outdoor minimaps and event decorations at Master. Expert treasure dots still need world items. [Water Walk](checks.md#water-walk-and-drowning) costs one SP per five game minutes on open water. When the caster runs out of SP or the spell expires, the party loses protection.
- Awaken, Stone to Flesh, Remove Curse, Remove Fear, Cure Paralysis, Cure Insanity, Cure Weakness, Cure Poison and Cure Disease apply the mastery time limit to each condition’s onset. 0x484840 uses a strict age check. Healing Touch, First Aid, Cure Wounds and Power Cure clamp to the character maximum. Shared Life follows the eligibility and single division at 0x427142, then caps each member individually.
- All 99 IDs map to a player-casting handler. The spellbook still checks the character’s learned flags and school skill. Coverage of the dispatch table does not establish that all spells are obtainable in a normal campaign.
- Bless, Heroism, Haste, Shield, Stone Skin and the seven attribute bonuses occupy 16-byte character records starting at 0x1268. Haste removes 25 recovery ticks (0x481e3d) and leaves Weak when the timer expires. Day of the Gods writes the seven attributes at 0x428a43. Hour of Power uses the 3840-second base and Master duration multiplier 12 at 0x428daf. Day of Protection uses a four-hour base at 0x42962e. Party protections feed the live sheet, incoming missile saves and spell splash. Guardian Angel uses the expiry and mastery in party slot 8 on defeat.
- [Raise Dead and Resurrection](checks.md#monster-conditions-and-revival) target death and eradication respectively. Both apply Weak on a matching target even after the time limit. Create Food uses the rank-weighted result at 0x428627. If the party already carries more food, 0x428656 still charges SP and 0x428682 sends the failure cue (209) and reaction through the recovery path.
- Divine Intervention checks 05:00 and 20:00, increments the per-member count at 0x1618, restores healthy HP and SP maxima after clearing conditions (0x429053–0x429078) and adds ten years of unnatural age up to 120. Armageddon uses the adjacent count at 0x1619 and applies 50 plus skill damage after two unpaused seconds to spawned actors and party members. Casting Armageddon raises 50 harmless rocks and plays 9armageddon02. The world view shakes and turns red until the blast. Both daily limits reset at 03:00 (0x4881c4 and 0x4883d8).
- [Fire Blast, Sparks and Shrapmetal](checks.md#fan-spell-trajectories) spread 3, 5 or 7 shots across approximately 60°. Poison Spray fires one straight shot at Normal and fans out to 3 or 5 at Expert and Master. Fire Blast follows the view even with a target.
- [Meteor Shower and Starburst](checks.md#outdoor-spell-trajectories) drop 8, 12 or 16 shots over a visible hostile or 2048 units ahead. They glance off monsters before bursting on scenery. Death Blossom arcs upward at 45° along the party’s facing and passes through monsters. All three are outdoor-only player casts.
- Damage rolls follow 0x47f0a0. Cold Beam uses 2d3 and Acid Burst adds 0–8 per skill point. Fireball has a 512-unit radius (0x45d584) and can wound party members. Ring of Fire uses a 512 or 1024 unit radius (0x423999). Monster defenses use MONSTERS.TXT. Destroy Undead skips resistance at 0x4318f3 after the family check. The dispatch table at 0x429c70 selects Sun Ray at 0x423323 and Moon Ray at 0x4297a1. Outdoors Sun Ray works from 05:00 through 20:59. Moon Ray covers the other hours. It rolls 1d4 per level once (0x42988f), subtracts the total directly from each visible target (0x429938) and heals eligible party members by the same amount (0x4299a8). Both reject indoor maps. Inferno and Prismatic Light require an indoor map. Missile spells with a mapped projectile defer impact until arrival.
- Status magic reads actor slots, including fear, charm, slow, curse, shrink, petrification, paralysis and feeblemind. The magic save at 0x421e90 includes the monster’s level and resistance. Dark Containment makes eight independent duration, power and resistance rolls (0x45d119–0x45d3d4). Telekinesis aims through the camera at a clickable face or decoration, respects indoor occlusion and pushes the selected map script into the EVT queue.

See [spell impacts and portrait effects](checks.md#spell-impacts-and-portrait-effects) for launch heights, Destroy Undead collisions, buff and healing sparkles, Shrinking Ray audio and remote traps.

**Remaining checks.** Compare spell durations, splash radii, spread angles, impact visuals, bounce and shatter behavior, neutral targets, daily resets and Armageddon’s screen effects against MM6. Stun adds recovery and a horizontal impulse. Verify drag and vertical motion. Shrinking Ray reduces damage and scales the sprite and pick bounds. Verify in-game alignment. Feeblemind suppresses monster spell choice and release. Verify interruption timing. Telekinesis collects loose drops. Remote traps retain the chest location and check party distance at detonation. Map EVT CastSpell and ReceiveDamage use separate trap and scripted damage paths without spending party mana.

## Fire

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
1 | Torch Light | none | 1, 1, 1 | 1, 1, 1 | 60, 60, 60 | Light radius
2 | Flame Arrow | Fire | 2, 1, 0 | 2, 1, 0 | 100, 90, 80 | Arrow accuracy
3 | Protection from Fire | none | 3, 3, 3 | 3, 3, 3 | 120, 120, 120 | Fire resistance
4 | Fire Bolt | Fire | 4, 4, 4 | 4, 4, 4 | 110, 100, 90 | Single projectile
5 | Haste | none | 5, 5, 5 | 5, 5, 5 | 120, 120, 120 | Expiry weakness
6 | Fireball | Fire | 8, 8, 8 | 8, 8, 8 | 110, 100, 90 | Explosion and allies
7 | Ring of Fire | Fire | 10, 10, 10 | 10, 10, 10 | 110, 100, 90 | Party-centered fire
8 | Fire Blast | Fire | 15, 15, 15 | 15, 15, 15 | 110, 90, 70 | Spread
9 | Meteor Shower | Fire | 20, 20, 20 | 20, 20, 20 | 120, 110, 100 | Outdoor impacts
10 | Inferno | Fire | 25, 25, 25 | 25, 25, 25 | 140, 120, 100 | Indoor group damage
11 | Incinerate | Fire | 30, 30, 30 | 30, 30, 30 | 150, 130, 110 | Single-target fire

## Air

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
12 | Wizard Eye | none | 1, 1, 1 | 1, 1, 1 | 60, 60, 60 | Map detection
13 | Static Charge | Elec | 2, 1, 0 | 2, 2, 0 | 100, 90, 90 | [Expert debit](checks.md#spell-costs-and-beacon-expiry)
14 | Protection from Electricity | none | 3, 3, 3 | 3, 3, 3 | 120, 120, 120 | Electrical resistance
15 | Sparks | Elec | 4, 4, 4 | 4, 4, 4 | 110, 100, 90 | Bounce lifetime
16 | Feather Fall | none | 5, 5, 5 | 5, 5, 5 | 120, 120, 120 | Landing immunity
17 | Shield | none | 8, 8, 8 | 8, 8, 8 | 120, 120, 120 | Missile mitigation
18 | Lightning Bolt | Elec | 10, 10, 10 | 10, 10, 10 | 110, 100, 90 | Electric bolt
19 | Jump | none | 15, 15, 15 | 15, 15, 15 | 110, 90, 70 | Jump impulse
20 | Implosion | Phys | 20, 20, 20 | 20, 20, 20 | 120, 110, 100 | Direct damage
21 | Fly | none | 25, 25, 25 | 25, 25, 25 | 250, 250, 250 | Flight control and upkeep
22 | Starburst | Elec | 30, 30, 30 | 30, 30, 30 | 150, 130, 110 | Outdoor spread

## Water

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
23 | Awaken | none | 1, 1, 1 | 1, 1, 1 | 60, 60, 60 | Wake age window
24 | Cold Beam | Cold | 2, 1, 0 | 2, 1, 0 | 90, 80, 80 | Cold hit
25 | Protection from Cold | none | 3, 3, 3 | 3, 3, 3 | 120, 120, 120 | Cold resistance
26 | Poison Spray | Pois | 4, 4, 4 | 4, 4, 4 | 110, 100, 90 | Spray geometry
27 | Water Walk | none | 5, 5, 5 | 5, 5, 5 | 150, 120, 120 | Water checks
28 | Ice Bolt | Cold | 8, 8, 8 | 8, 8, 8 | 110, 100, 90 | Ice impact
29 | Enchant Item | none | 10, 10, 10 | 10, 10, 10 | 140, 140, 140 | Item eligibility
30 | Acid Burst | Pois | 15, 15, 15 | 15, 15, 15 | 110, 100, 90 | Poison hit
31 | Town Portal | none | 20, 20, 20 | 20, 20, 20 | 200, 200, 200 | Portal destinations
32 | Ice Blast | Cold | 25, 25, 25 | 25, 25, 25 | 120, 100, 80 | Shard split
33 | Lloyd's Beacon | none | 30, 30, 30 | 30, 30, 30 | 250, 250, 250 | Beacon slots and expiry

## Earth

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
34 | Stun | Magic | 1, 1, 1 | 1, 1, 1 | 80, 80, 80 | Interrupt
35 | Magic Arrow | Phys | 2, 1, 0 | 2, 1, 0 | 100, 90, 80 | Projectile
36 | Protection from Magic | none | 3, 3, 3 | 3, 3, 3 | 120, 120, 120 | Magic resistance
37 | Deadly Swarm | Phys | 4, 4, 4 | 4, 4, 4 | 110, 100, 90 | Swarm hit
38 | Stone Skin | none | 5, 5, 5 | 5, 5, 5 | 120, 120, 120 | Armor bonus
39 | Blades | Phys | 8, 8, 8 | 8, 8, 8 | 110, 100, 90 | Physical blades
40 | Stone to Flesh | none | 10, 10, 10 | 10, 10, 10 | 140, 140, 140 | Petrification age
41 | Rock Blast | Phys | 15, 15, 15 | 15, 15, 15 | 110, 100, 90 | Ricochet
42 | Turn to Stone | Magic | 20, 20, 20 | 20, 20, 20 | 130, 130, 130 | Petrification save
43 | Death Blossom | Phys | 25, 25, 25 | 25, 25, 25 | 120, 110, 100 | Outdoor trajectory
44 | Mass Distortion | Magic | 30, 30, 30 | 30, 30, 30 | 140, 120, 100 | Fractional HP damage

## Spirit

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
45 | Spirit Arrow | Magic | 1, 1, 0 | 1, 1, 0 | 90, 80, 80 | Single projectile
46 | Bless | none | 2, 2, 2 | 2, 2, 2 | 100, 100, 100 | Accuracy buff
47 | Healing Touch | none | 3, 3, 3 | 3, 3, 3 | 100, 100, 100 | Heal ceiling
48 | Lucky Day | none | 4, 4, 4 | 4, 4, 4 | 120, 120, 120 | Luck
49 | Remove Curse | none | 5, 5, 5 | 5, 5, 5 | 120, 120, 120 | Curse age
50 | Guardian Angel | none | 8, 8, 8 | 8, 8, 8 | 120, 120, 120 | Party defeat handling
51 | Heroism | none | 10, 10, 10 | 10, 10, 10 | 120, 120, 120 | Damage buff
52 | Turn Undead | Magic | 15, 15, 15 | 15, 15, 15 | 140, 120, 100 | Undead flee
53 | Raise Dead | none | 20, 20, 20 | 20, 20, 20 | 240, 240, 240 | Death window
54 | Shared Life | none | 25, 25, 25 | 25, 25, 25 | 150, 150, 150 | HP redistribution
55 | Resurrection | none | 30, 30, 30 | 30, 30, 30 | 1000, 1000, 1000 | Eradication window

## Mind

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
56 | Meditation | none | 1, 1, 1 | 1, 1, 1 | 120, 120, 120 | Stat buff
57 | Remove Fear | none | 2, 2, 2 | 2, 2, 2 | 120, 120, 120 | Fear removal
58 | Mind Blast | Magic | 3, 3, 3 | 3, 3, 3 | 110, 100, 90 | Mind damage
59 | Precision | none | 4, 4, 4 | 4, 4, 4 | 120, 120, 120 | Accuracy
60 | Cure Paralysis | none | 5, 5, 5 | 5, 5, 5 | 120, 120, 120 | Paralysis window
61 | Charm | Magic | 8, 8, 8 | 8, 8, 8 | 100, 100, 100 | Hostility change
62 | Mass Fear | Magic | 10, 10, 10 | 10, 10, 10 | 100, 90, 80 | Group flee
63 | Feeblemind | Magic | 15, 15, 15 | 15, 15, 15 | 110, 100, 90 | Casting suppression
64 | Cure Insanity | none | 20, 20, 20 | 20, 20, 20 | 120, 120, 120 | Insanity window
65 | Psychic Shock | Magic | 25, 25, 25 | 25, 25, 25 | 130, 120, 110 | Direct damage
66 | Telekinesis | none | 30, 30, 30 | 30, 30, 30 | 250, 250, 250 | Remote interaction

## Body

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
67 | Cure Weakness | none | 1, 1, 1 | 1, 1, 1 | 120, 120, 120 | Weakness
68 | First Aid | none | 2, 2, 2 | 2, 2, 2 | 80, 80, 80 | Single heal
69 | Protection from Poison | none | 3, 3, 3 | 3, 3, 3 | 120, 120, 120 | Poison resistance
70 | Harm | Magic | 4, 4, 4 | 4, 4, 4 | 110, 100, 90 | Harm hit
71 | Cure Wounds | none | 5, 5, 5 | 5, 5, 5 | 100, 90, 80 | Heal scale
72 | Cure Poison | none | 8, 8, 8 | 8, 8, 8 | 120, 120, 120 | Poison severity
73 | Speed | none | 10, 10, 10 | 10, 10, 10 | 120, 120, 120 | Speed
74 | Cure Disease | none | 15, 15, 15 | 15, 15, 15 | 120, 120, 120 | Disease severity
75 | Power | none | 20, 20, 20 | 20, 20, 20 | 120, 120, 120 | Might
76 | Flying Fist | Magic | 25, 25, 25 | 25, 25, 25 | 130, 120, 110 | Physical strike
77 | Power Cure | none | 30, 30, 30 | 30, 30, 30 | 150, 125, 100 | Party healing

## Light

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
78 | Create Food | none | 20, 20, 20 | 20, 20, 20 | 100, 100, 100 | Food capacity
79 | Golden Touch | none | 25, 25, 25 | 25, 25, 25 | 100, 100, 100 | Item conversion
80 | Dispel Magic | none | 30, 30, 30 | 30, 30, 30 | 120, 110, 100 | Remove effects
81 | Slow | Magic | 35, 35, 35 | 35, 35, 35 | 120, 100, 80 | Recovery change
82 | Destroy Undead | Magic | 40, 40, 40 | 40, 40, 40 | 120, 110, 100 | Undead restriction
83 | Day of the Gods | none | 45, 45, 45 | 45, 45, 45 | 500, 500, 500 | Combined stats
84 | Prismatic Light | Magic | 50, 50, 50 | 50, 50, 50 | 150, 135, 120 | Indoor targets
85 | Hour of Power | none | 55, 55, 55 | 55, 55, 55 | 250, 250, 250 | Combined buffs
86 | Paralyze | Magic | 60, 60, 60 | 60, 60, 60 | 160, 140, 120 | Disable actor
87 | Sun Ray | Fire | 65, 65, 65 | 65, 65, 65 | 180, 165, 150 | Daylight gate
88 | Divine Intervention | none | 70, 70, 70 | 70, 70, 70 | 300, 300, 300 | Daily limits and aging

## Dark

Reanimate uses the nearest visible monster corpse within 4096 units. The executable selects a corpse at 0x429148, then tests its maximum HP at 0x429249 against 10, 20 or 30 times Dark Magic skill. Eligible corpses stand up at full HP (0x40353d). As stated in the installed MM6 Spells.txt, this does not pacify a hostile monster. Targeting uses visible entities and indoor occlusion. The rise animation and spell effects still need visual comparison with MM6.

ID | Spell | Res field | SP text | SP exe | Delay | Test
--- | --- | --- | --- | --- | --- | ---
89 | Reanimate | none | 20, 20, 20 | 20, 20, 20 | 100, 100, 100 | Corpse eligibility
90 | Toxic Cloud | Pois | 30, 30, 30 | 30, 30, 30 | 120, 110, 100 | Cloud movement
91 | Mass Curse | Magic | 40, 40, 40 | 40, 40, 40 | 120, 120, 120 | Area curse
92 | Shrapmetal | Phys | 50, 50, 50 | 50, 50, 50 | 100, 90, 80 | Pellet collisions
93 | Shrinking Ray | Magic | 60, 60, 60 | 60, 60, 60 | 120, 120, 120 | Attack reduction
94 | Day of Protection | none | 70, 70, 70 | 70, 70, 70 | 500, 500, 500 | Combined defenses
95 | Finger of Death | Magic | 80, 80, 80 | 80, 80, 80 | 130, 130, 130 | Death resistance
96 | Moon Ray | Magic | 90, 90, 90 | 90, 90, 90 | 150, 140, 130 | Night damage and healing
97 | Dragon Breath | Pois | 100, 100, 100 | 100, 100, 100 | 160, 140, 120 | Splash
98 | Armageddon | Magic | 150, 150, 150 | 150, 150, 150 | 250, 250, 250 | Map-wide consequences
99 | Dark Containment | Magic | 200, 200, 200 | 200, 200, 200 | 300, 300, 300 | Special availability

**Regression case** · Static Charge (13) has Expert SP 1 in the text and 2 in the executable. The [installed Windows build](checks.md#spell-costs-and-beacon-expiry) spent two SP at Expert. Verify other patches separately. The mere presence of a row, especially 99, does not establish player availability.

Enchant Item and Golden Touch use a backpack picker and validate the item again on cast. The native handlers at 0x4254c3 and 0x4286bc constrain IDs, existing bonuses, value, mastery, failure and breakage. STDITEMS and SPCITEMS supply slot weights and values. The native valuation function at 0x448610 adds 100 per ordinary bonus point or applies a special multiplier/addition. Special enchantment combat effects and the exact bonus distribution still need verification.
