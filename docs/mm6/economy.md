# Items, containers, towns and NPCs

[MM6 guide](README.md) · [House and profession index](services.md) · [Travel](travel.md) · [Global events](global-events.md)

## One item, one owner

An item definition describes a type. A generated item is a particular instance with its own charges, condition and enchantment. A chest, corpse, inventory, hand cursor, shop, equipped slot and ground object must agree on who owns it. A quest check should query that ownership directly. A parallel count in an event dictionary is insufficient for consuming a particular quest item.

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

**Data to recover.** MMExtension lists standard/special weapon generators at 0x4C43DC/0x4C45F8, armor generators at 0x4C4468/0x4C4684, magic levels at 0x4C4580/0x4C479C, guild join costs at 0x4C3E10, awards at 0x4C3E94 and spell tiers at 0x4C48B0. These are addresses in this build. Resolve rows rather than hand-authoring inventories. Compare standard shop rows 0–47 and special rows 1–46 with the current stock code, particularly general store 47. Validate guild slots 119–140 and their separate refill timestamps.

**Current working-tree behavior to verify.** `openmm-data/src/assets/house_services.rs` and `openmm/src/game/events/houses.rs` contain initial service handling. The current merchant discount uses zero without skill, otherwise 7 + rank × 3/4/5 percent by mastery with a one-third price floor. Test the reference at rank 4 Expert, before modifiers, for a 100-gold service. The working code quotes 77. Verify hiring effects, reputation and rounding per service before generalizing this to shop sales. Training currently waits until the next 05:00 plus 172 hours once per visit. Confirm edge cases around 05:00.

## NPCs, dialogue and hirelings

- [ ] Resolve fixed identity from NPCData and apply npcdata.bin changes. Do not dereference saved name pointers. The local reader uses +4 picture, +8 flags, bit 0x80 hired, +0x14 house and +0x24 three event IDs. A zero slot is a real deletion. Preserve moved, absent, hired and returned NPCs.
- [ ] Resolve speaking peasants from DMonList, NPCNames and the two executable portrait pools. Check [actor identity](../actors-and-sprites.md). The reference uses random selection. OpenMM uses stable map-and-slot draws. Decide how to identify hired street NPCs through map changes and refills. Keep a missing portrait from substituting a stranger.
- [ ] Join profession, personality, greeting and weekday data using NPCProf, NPCBTB, ProfText, NPCNews, NPCTopic and NPCText. Resolve first encounter, return visits, fame, reputation, party leader versus active speaker, gendered address and localized substitutions. Check text containing literal percent signs. Test paging, cancellation and topic replacement.
- [ ] Model beg, bribe and threat availability, attempt flags, costs, refusal, changed greeting, reputation and retry time. Keep personality-specific restrictions. The [profession matrix](services.md) gives raw eligibility flags.
- [ ] Model two regular hire slots and separate quest followers. Test one-time hire cost, share of found gold, hire eligibility, dismissal, duplicate professions, stacked effects, dead or absent NPCs, availability on return and special quest exemptions. Verify percentage rounding against the gold-acquisition path before implementing payroll.
- [ ] Implement each profession's passive effect in the consuming system. Verify repair, identification, skill bonuses, XP, prices, reputation, travel days, food and increased treasure. Test each of the ten action-bearing rows separately, including three healers, Cook, Chef, Wind Master, Water Master, Gate Master, Acolyte and Piper. Track charges, cooldown and daily reset.
- [ ] Verify profession generation. The original Random Chance field gives 10 each for IDs 1–76 and an unknown marker for Child 77. The total row is 760. Fixed NPC Join is a flag. Their fee and benefits come from the profession. Avoid deriving gender from a name or profession.
