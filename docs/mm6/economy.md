# Items, containers, towns and NPCs

[MM6 guide](README.md) · [House and profession index](services.md) · [Travel](travel.md) · [Global events](global-events.md)

## One item, one owner

An item definition describes a type. A generated item is a particular instance with its own charges, condition and enchantment. A chest, corpse, inventory, hand cursor, shop, equipped slot and ground object must agree on who owns it. A quest check should query that ownership directly. A parallel count in an event dictionary is insufficient for consuming a particular quest item.

### Identify and repair

Right-click a backpack or worn item to use the active character's skills. Green marks unidentified items. Red takes priority for broken items. The masks retain the green or red channel in inventory and shop views.

MM6.exe checks identification at 0x41C59B and independently attempts repair at 0x41C664. Compare the item difficulty with rank multiplied by 1, 2 or 3 for novice, expert or master, including specialist hireling overrides. Successful repair at 0x41C71C also identifies. OpenMM preserves unrelated flag bits.

Weapon, armor and magic shops offer separate paid services for eligible items. Shop repair clears only the damage flag. The D7 weapon shop test checks the quote, debit, condition and repeated clicks on a covered cell. Other vendor classes and live comparison remain open.

### Data and operations

- [ ] Join Items.txt, RndItems.txt, StdItems.txt, SpcItems.txt, UseItems.txt, Scroll.txt and art by original IDs. Keep unnamed and reserved IDs. Resolve equipment kind, required skill, dice, price, material, rarity, icon, paper-doll offsets and unidentified descriptions.
- [ ] Use **28-byte MM6 item records**. Reference Item lists six 32-bit fields at +0, +4, +8, +12, +16, +20 for number, standard bonus, strength, special bonus or gold value, charges and condition. At +24 are body location, maximum charges, an uncertain owner byte and padding. Preserve unknown bits. Identified and broken use masks 1 and 2. Verify edition-specific flags before adopting them.
- [ ] Rebuild the 14 × 9 pack grid with 138 item records. Positive cells refer to one-based records. A secondary cell refers to the anchor as −(1 + anchor cell). Zero is empty. A 2 × 2 object anchored at zero-based cell 13 must not wrap to the next row. Test moves from every covered cell, no free record, no contiguous space and interrupted dragging.
- [ ] Equip by reference, enforcing class, skill, mastery, handedness, shield, bow, armor, helm, cloak, jewelry and ring constraints. Test equipment swaps with a full pack, cursed or broken equipment, moving between characters, stat invalidation and restoration after load.
- [ ] Use consumables on the selected legal target. Include food, herbs, bottles, potions, scrolls, wands, books, keys, messages, maps, gold piles and quest objects. Confirm whether each use consumes, transforms, equips or returns the item.
- [ ] Implement potion mixing from the actual combination data. The reference places a runtime byte matrix for IDs 160–188 at VA 0x56A780. Discover the source and verify each direction, empty bottle, failed mixture, damage, side effects, notes and permanent-use checks for IDs 181–187.
- [ ] Random generation needs requested type, strength, map treasure tier, standard and special probabilities, charges, unknown/identified state and artifact uniqueness. Test item 400 and 429 boundaries. Reopening or reloading a generated container must not reroll it.
- [ ] Identify, repair, enchant, recharge, break, sell, drop, pick up, inspect and compare using the same record. Check power thresholds against skill rank and mastery. Require exact transaction results for failed attempts and cancellation.

### Chests, ground objects and corpses

DChest.bin describes pictures. Actual contents belong to map state. MMExtension MapChest gives a signed picture index and flag word, then 140 × 28-byte items and 140 signed 16-bit cells. This implies **4,204 bytes**. Verify the count prefix and individual picture dimensions with fixtures before writing.

1. Resolve the map chest ID from OpenChest. Determine whether loot is already generated, locked, trapped, previously disarmed, opened or empty. Determine trap strength from the map and party check from the active character.
2. Run disarm and trap resolution once. Trace direct interaction and Telekinesis separately. Include elemental spray, damage, sound, condition application and whether ordinary opening can continue.
3. Populate the picture-specific grid, take one item or gold, return an item, try a full pack and close with the cursor occupied. Preserve leftovers, trap flags and empty slots.
4. Distinguish dropped items and moving projectiles in the shared map-object format. Track owner, sprite, position, velocity, expiry, collision and pickability. Check object index stability after removals.
5. On a corpse, resolve quest-specific drops and ordinary gold and loot. Test full inventory, repeat click, disappearing bodies, summons, reanimation and respawn. Never award kill XP a second time for looting.

## Town service loop

A world event opens a house by ID. Resolve 2DEvents type, location, proprietor, artwork, service multiplier, hours, restrictions and current residents. Present selectable residents and services. Split entry checks, quote, confirmation and commit. Re-evaluate the selected member and inventory before charging. Resolve back, escape and exit without accidentally choosing an option. The [house index](services.md) lists the original numeric rows and map references.

**New Sorpigal test circuit.** Weapon shop 1, armor 15, magic 29, general 42, stables 48, boat 57, temple 69, training 79, town hall 89, tavern 92, bank 113, guilds 137/139/141/147. Tavern hours 5–2 cross midnight. Thieves Guild hours 18–6 do too. Test one minute before, exactly at and immediately after boundaries. Confirm special cases with empty hours and restricted membership.

Service | Required behavior and edge cases
--- | ---
Weapon, armor, magic, general | Standard and special stock, compare, inspect, buy, sell, identify, repair, learn skills, price rounding, unsuitable goods, stock refill, sold slots and reputation
Guilds | Membership cost and award, class eligibility, skill training, book tier, school inventory, duplicate membership, refill and denied service
Bank | Positive numeric entry, deposit, withdraw, cancel, insufficient funds, overflow and separate bank balance on death
Training | Individual XP gate, ceiling, price, advancement, time once per visit, restored HP/SP, multiple members and [skill spending](party.md)
Temple | Quote by condition, cures and limits, donations, reputation, blessings, last temple and resurrection destination
Inn and tavern | Room, rest, food purchase ceiling, insufficient money, news, hirelings and midnight hours
Town hall | Regional bounty generation, kill flags, expiry, claim once, rewards and reputation. Compare three bounty slots on monster death at dump lines 3008–3016.
Stables and boats | Timetable, repeated destinations, gates, fares, travel time, arrival, escorts and role discounts. Test house 59 separately for free travel and 68 for its own selector.
Homes, thrones, council, seer, Oracle | Residents, changing topics, conditional branches, absent residents, quest recovery and special progress
Circus, jail, arena, shrines and entrances | Calendar availability, games, prizes, penalties, wait time, challenges, entry messages, return map, quest state and special handling

### Shop and guild stock

Browsing a shop checks the saved deadline against party ticks. Equality keeps the old stock. A later visit replaces the rows together and sets the next deadline using column C of 2DEvents in days. Failed generation leaves the rows and deadline unchanged. Weapon, armor and magic shops have 6, 8 and 12 slots per row. General stores expose a single six-slot row. The original addresses put store 47's next refill on guild 119's timestamp and its unused special row on the first guild inventory. OpenMM keeps store 47's deadline in openmm.ron and leaves the overlapping fields to the guild.

The stock reader follows MM6.exe 0x49FB40 and 0x49FD40. Weapon rows begin at 0x4C43DC and 0x4C45F8. Armor uses 0x4C4468 and 0x4C4684 with a second selector from slot four. Magic uses 0x4C4580 and 0x4C479C. General stores use 0x4C459C. Guilds 119–140 draw twelve books from their schools and the limits at 0x4C48B0. The installed test `refill_is_atomic_persistent_and_independent` exercises all shops and guilds, including sold slots and reload. Exact random sequences still need a paired run.

### Pricing and training

The item record supplies ordinary bonus strength and the special modifier for buying, selling, repair and Golden Touch (0x448610). Merchant at 0x485340 adds 4, 6, 3, 4 and 8 ranks for professions 20, 21, 48, 49 and 50 respectively, once per profession. A nonzero total gets 7 plus the rank times 3, 4 or 5 by mastery. The inspected price routines do not read reputation. Purchases floor at item value, sales cap at item value and discounted services floor at a third.

Training uses the ten limits at 0x4C3E80, current level, class ID modulo three plus one, and the house multiplier. The first successful training per visit waits for the next 05:00 and adds 172 hours (0x49A013 and 0x488BD0). A start exactly at 05:00 waits until the following morning. `training_charges_once_per_level_and_travel_rechecks_departure` exercises the New Sorpigal cap and elapsed time.

## NPCs, dialogue and hirelings

### Choosing a speaker

Windows VI (b804fda03f56) places up to six 63×73 portraits in three rows
(0x4BE7F8, 0x419AC7). At New Sorpigal Town Hall the two residents occupy
(525, 34) and (525, 129). The house record also names the clerk. She appears
once in the picker, with her profession added only after selection. The
building title stays above the chosen portrait. Back restores the picker,
while a sole resident without a proprietor opens directly.

VI reference screens show blue Create captions indoors and an Arrus
caption outdoors. Hovering a portrait uses GLOBAL 435. Hovering a topic
shows its label. The weekday topic precedes the scripted topics
(0x419774–0x41988F). A street refusal can offer Beg, Threat and Bribe
in place of normal conversation.

The N3 and O6 companion test
`town_hall_portrait_opens_topics_and_returns_to_the_picker` drives
the installed screens with simulated input. It checks the selected
portrait, topic order, hover text and return path, then opens tavern
services through the proprietor. Live comparison of other buildings,
controller focus and localized long names remains open.

### Street bribes

In Windows VI (b804fda03f56, 0x43BF51–0x43BFF4), generated residents
offer no choices below 1,000 combined party experience. From that point
a neutral resident talks freely. For other residents the party needs a
reputation of the same sign and greater magnitude after hireling adjustments.
A refusal offers Beg, Threat and Bribe. The [personality flags](services.md)
decide the result when clicked. There is no success roll.

The price is half of (100 minus [Diplomacy](skills.md)) times (paid bribes
plus one), rounded down with a minimum of 10 gold. An accepted payment
subtracts `max(0, 20 − Diplomacy)` from reputation and unlocks the
current conversation. Returning to the same bribed resident requires persuasion
again. A successful threat lasts for the rest of the map visit. VI builds
fresh residents at 0x4567D8 and clears their mood at 0x46927E. The party
keeps its paid count in party.bin at 0xDC across map changes and saves.

MM6R b7ff495b agrees on the price, personality check and return visit.
For insufficient funds follow VI 0x4A41A7–0x4A41D0, which sends GLOBAL
155 to the footer for two seconds. A refusal or shortfall costs nothing.
Only payment calls 0x487680 and requests the gold sound (200).
The N3 companion checks `street_dialogue_requotes_bribes_and_remembers_threats`
and `street_reactions_follow_the_speakers_actual_outcome` use installed data
and scripted inputs. Live timing remains open.

### Remaining checks

- [ ] Resolve fixed identity from NPCData and apply npcdata.bin changes. Do not dereference saved name pointers. The local reader uses +4 picture, +8 flags, bit 0x80 hired, +0x14 house and +0x24 three event IDs. A zero slot is a real deletion. Preserve moved, absent, hired and returned NPCs.
- [ ] Resolve speaking peasants from DMonList, NPCNames and the two executable portrait pools. Check [actor identity](../actors-and-sprites.md). The reference uses random selection. OpenMM uses stable map-and-slot draws. Decide how to identify hired street NPCs through map changes and refills. Keep a missing portrait from substituting a stranger.
- [ ] Join profession, personality, greeting and weekday data using NPCProf, NPCBTB, ProfText, NPCNews, NPCTopic and NPCText. Resolve first encounter, return visits, fame, reputation, party leader versus active speaker, gendered address and localized substitutions. Check text containing literal percent signs. Test paging, cancellation and topic replacement.
- [ ] Compare [persuasion](#street-bribes) across repeat visits in live play, including the greeting and status duration after an unsuccessful attempt.
- [ ] Model two regular hire slots and separate quest followers. Test one-time hire cost, share of found gold, hire eligibility, dismissal, duplicate professions, stacked effects, dead or absent NPCs, availability on return and special quest exemptions. Verify percentage rounding against the gold-acquisition path before implementing payroll.
- [ ] Implement each profession's passive effect in the consuming system. Verify repair, identification, skill bonuses, XP, prices, reputation, travel days, food and increased treasure. Test each of the ten action-bearing rows separately, including three healers, Cook, Chef, Wind Master, Water Master, Gate Master, Acolyte and Piper. Track charges, cooldown and daily reset.
- [ ] Verify profession generation. The original Random Chance field gives 10 each for IDs 1–76 and an unknown marker for Child 77. The total row is 760. Fixed NPC Join is a flag. Their fee and benefits come from the profession. Avoid deriving gender from a name or profession.

## Portrait items

Windows VI b804fda03f56 routes consumables through 0x459b3a. The potion code at
0x459a20–0x459a51 uses a real-time scale (213 ticks at normal speed) or 100
turn ticks. Drinking preserves a longer delay. Dropping the deck on a portrait
gives the recipient a permanent monthly stat or resistance increase by week,
including on dates that also inflict a condition. Musical instruments play
the installed effect and stay in the pack. Synthetic tests cover consumption,
date hazards and recovery. Live audio and portrait feedback still need comparison.
