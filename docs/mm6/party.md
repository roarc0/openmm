# Party, character development and training

[MM6 guide](README.md) · [Raw class and skill matrices](progression-tables.md) · [Combat](combat.md) · [Character records](persistence.md)

## A party has four independent characters

The party moves together and shares the world position, gold, bank balance, food, calendar, reputation, quest state, hirelings and party effects. Each character has a name, face, sex, class, birthday, level, experience, skills, awards, equipment, pack, HP, SP, learned spells, conditions and recovery. The selected character, the next ready attacker and the event target are three different concepts. Selecting an unconscious portrait to inspect inventory should not grant a combat action.

Current code has character and party structs, creation presets and save hydration in `openmm/src/mm6/game/player/party/` and `mm6/game/save/load.rs`. Compare the hardcoded creation lists in `creation.rs` with the executable matrices. Ensure edits reach the active party **and** the initial save before loading a map.

### Character creation

Select a character by clicking their column or pressing **1–4**. Click the label or number to select a stat. Left and Right keep the row, while Up and Down move through the four columns in order. Tap **+** or **−** to spend or return one point. OpenMM also accepts the unshifted equals key and repeats after a 350 ms hold, then every 75 ms. The keypad works too.

Click an available skill to learn it or a chosen elective to remove it. Each member has two fixed skills and two elective slots. The 50 shared points apply to attributes. Selecting a class again resets that member’s attributes and elective choices. Spend the pool exactly and fill all eight elective slots before confirming. See [New Game comparisons](checks.md#new-game-and-party-controls).

`SaveParty::give_starting_equipment` follows the quick group at 0x485540 and the custom loadout at 0x4528D3. Quick start equips the trained weapons and armor. Custom characters equip a club and carry their trained gear. Both get a level-two ring from RNDITEMS.TXT, first spells in trained schools, and item 505 in the leader’s pack. Ring enchantments remain unverified.

- [ ] Support the default group and custom creation. Edit each face/name and class, enforce valid face and voice pairings, handle keyboard editing, reset, randomize, cancel and confirm. Verify duplicate portrait policy with the reference.
- [ ] Load seven starting stats and the permission row for each of the six base classes. Each initial stat vector in the [table](progression-tables.md) is in **Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck** order. Verify distribution pool, per-stat floors, ceilings, refund and cost transitions against the original screen.
- [ ] Grant the two starting skills, choose two allowed electives, reject duplicates, and recalculate after class changes. Distinguish learnable later from available at creation. Verify default and custom starting loadouts, spells, equipment, consumables, gold, food, letter and ready state.
[The town restart](checks.md#custom-party-restart) checks the four custom characters and letter owner. The [opening route](checks.md#custom-party-through-both-dungeons) follows them through both dungeon rewards.

### Derived characteristics

Input | Required consumers
--- | ---
Might | Melee damage, including weapon-independent bonuses
Intellect and Personality | Class-specific maximum SP and relevant magical checks. Test hybrid and dual-stat casters separately.
Endurance | Maximum HP, incapacitation and death boundary
Speed | Armor and recovery. Verify floors after armor, buffs and weapons.
Accuracy | Melee and ranged hit bonuses. Test spells that use physical aim.
Luck | Saving throws and adverse checks. Trace each caller before applying globally.
Age and conditions | Effective-stat changes, portrait reactions and action eligibility
Skills, equipment and spells | Contributions to stats, attack, damage, defenses and service checks, including invalid or broken equipment

Compute effective stats from base, persistent changes, temporary bonuses, conditions, age, equipped items, skills and spell effects. Preserve display-vs-effective distinctions. Trace parameter breakpoints through the dump near 0x4C289C. Do not assume one stat point always changes the bonus. Test each side of a breakpoint. Equipment changes, expiry and promotions must invalidate the same derived values shown by character sheets and used in combat.

Dump 0x481EA0 combines a family base, a class factor multiplying level-related and endurance terms, skill/item contributions and a personal HP bonus, then clamps to at least one. 0x482090 is the separate SP path. Trace rounding and exceptions before encoding a final formula. Test all 18 classes with identical stats and no gear, then change one input. A knight with no normal mana growth and a druid with two casting attributes expose different errors.

## XP and level training

**Read from 0x47F010 and the training path around dump lines 182557–182730.** To advance from base level L, the cumulative experience requirement is `1000 × L × (L + 1) / 2`. The loop sums 1 through L and multiplies that sum by 1000. Use a wide intermediate. Preserve the running 64-bit total. Training is a transaction at a facility. Merely earning enough XP does not complete it.

Current → next | Total XP required | Skill points gained
--- | ---: | ---:
1 → 2 | 1,000 | 5
2 → 3 | 3,000 | 5
3 → 4 | 6,000 | 5
9 → 10 | 45,000 | 6
10 → 11 | 55,000 | 6
19 → 20 | 190,000 | 7
49 → 50 | 1,225,000 | 10

- [ ] Select the individual trainee. Check action eligibility, XP threshold, trainer ceiling and price. Read the actual facility record. The New Sorpigal limit is 15. Test 14→15 and refusal at 15. At house 82 the signed value −1 needs explicit confirmation of the original comparison.
- [ ] Quote the same price used for payment. Test a poor party, exact funds, Merchant effects, reputation and facility multiplier. Failure must not consume time or change a character.
- [ ] On success debit once, increment base level by one, add **5 + floor(new level / 10)** skill points, recalculate and restore HP and SP. The dump increments before calculating points and calls both maximum-stat routines immediately afterward.
- [ ] Verify the time charge across multiple trainees. The dump guards time advancement with a shared flag at 0x9DDE0C. Compare training one member, four members in sequence, two levels on one member and leaving then returning. Test expiration, schedules, hunger and map refill during the advance.
- [ ] Distinguish monster XP from event XP. 0x421520 inspects four condition timestamps per character, counts eligible recipients, divides the reward and applies individual bonuses. Trace unconscious, dead, stoned and eradicated exclusions, Learning, hireling professions 13/14, remainders and zero eligible characters. A scripted XP operation has its own selector.

### Kill XP fixture

Dump lines 3129–3234 suggest first dividing by eligible count, then adding a percentage of the individual share. The candidate percentage is 10 if profession 13 is present, plus 15 if profession 14 is present, plus 9 + rank × mastery when Learning is learned. Mastery here is 1, 2 or 3. For a 1,000 XP kill split four ways, a member with Learning rank 4 Expert and no follower bonus would receive 250 + floor(250 × 17 / 100) = 292. Compare a character without Learning (250), a non-divisible award, hired specialists and a character with zero eligibility. Confirm the share register and exact rounding before relying on this formula.

## Purchasing and mastering skills

A saved MM6 skill is a byte. Use the low six bits for rank, 0x40 for Expert and 0x80 for Master. Test unlearned zero, ranks 1, 4, 7 and 60, and malformed combinations without inventing a fourth mastery. Dump lines 64883–64897 show that increasing rank costs the **new** rank, increments the byte and refuses when the old low six bits reach 60. For example, 4→5 costs five points and preserves mastery.

- [ ] Separate buying a skill, increasing rank and visiting a mastery teacher. Check class permission, existing rank, prerequisites, fee, promotion, alignment or reputation gates where applicable. Verify each teacher's actual thresholds and exceptions. Store teacher services separately from ordinary quest topics.
- [ ] Exercise Staff, Sword, Dagger, Axe, Spear, Bow, Mace and Blaster individually. Test two-handed handling, offhand permissions, shield conflicts, speed, critical/special effects and bow projectiles.
- [ ] Exercise Shield, Leather, Chain and Plate at every mastery. Armor contribution and delay reduction require separate checks.
- [ ] Test all nine school skills against learnable books, spell mastery, SP, duration, damage and access to Light/Dark teaching.
- [ ] Replay the [skill audit](skills.md) checks through a live save and reload, including street persuasion, chest blasts and shop quotes. Thievery has no class or teacher.

## Promotions, aging and conditions

Each family occupies three adjacent class IDs. Advancement in class comes from quest scripts. G14 for example tests base Paladin class 9, sets class 10 on qualifying members and also operates on awards, a rescued NPC, gold, reputation, XP and the owner's next topic. See [the full promotion list](progression-tables.md). Test mixed classes, multiple eligible members, no eligible character, honorary awards, double turn-in and a later second promotion. Keep XP, known spells, gear and points unless the original command explicitly changes them.

- [ ] Track the 17 saved condition timestamps and the main-condition priority. Include curse, weakness, sleep, fear, drunkenness, insanity, three poison and three disease severities, paralysis, unconsciousness, death, stone and eradication. Compare simultaneous conditions against 0x482D30.
- [ ] Distinguish elapsed time from severity. Test partial cures, cure windows, temple services, natural recovery, magical aging, permanent changes, birthday transitions, rejuvenation and revived characters.
- [ ] Gate action, spellcasting, training, resting and XP separately. Test whether HP healing wakes a character, when negative HP kills, and when party defeat takes control. Persist delayed recovery and spell effects.

## Inspecting loot

Click a portrait in the chest screen to select the character. Hold the right
mouse button over an item to inspect it in place. Each press gives the selected
character one attempt and one reaction. Unidentified items keep their generic
name until identified. Picking up an item preserves the updated flags.

MM6.exe (0x41C556–0x41C764) checks identification before repair. Repair also
identifies the item. MM6R in_game.cpp corroborates inspecting chest items and
limiting feedback to one reaction per press. For combined failures we follow
the executable's repair feedback.

## Worn effects and Wizard Eye

Windows VI b804fda03f56 runs a five-minute pass at 0x4879f0. Intact gear
can restore one HP and one SP per pass. Duplicate sources do not multiply
the effect. Relic 415 drains HP after healing. Loading a saved clock skips
historical passes. At 0x482bcf the Recovery enchantment adds 50% to elapsed
recovery. This follows the executable for Pellinore, which differs from
MM6R 590da7fb I17.

The spell resistance check includes follower Luck and profession 37 for
the four elements (0x47f68a and 0x482a45). Expert Wizard Eye marks settled
objects. Master adds projected clickable polygons to the indoor HUD
(0x4373c1 and 0x4379ad). Check moving doors and the exact colors in live play.
