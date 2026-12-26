# Creation, class growth and training data

[MM6 guide](README.md) · [Evidence and method](evidence.md)

These numbers were read directly from the installed executable. Keep this as a test oracle for data readers. Load the tables for the installed edition in openmm-data. See [party](party.md) for mechanics and unresolved questions.

## Class families

File offsets 0xC2630 and 0xC2638 contain six base values each. Offsets 0xC2640 and 0xC2654 contain 18 class factors each. Starting stats begin at 0xC2668. Each progression is in base, first promotion, second promotion order. Global IDs are scripts with a matching Set Class operand.

ID | Class path | Base HP/SP | HP factors | SP factors | Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck | Promotion events
--- | --- | --- | --- | --- | --- | ---
0 | Knight → Cavalier → Champion | 30/0 | 4, 6, 8 | 0, 0, 0 | 14, 7, 7, 14, 11, 11, 9 | G69, G71
3 | Cleric → Priest → High Priest | 20/10 | 2, 3, 4 | 3, 4, 5 | 7, 9, 14, 11, 11, 7, 14 | G36, G38
6 | Sorcerer → Wizard → Arch Mage | 20/10 | 2, 3, 4 | 3, 4, 5 | 7, 14, 9, 11, 7, 14, 11 | G58, G60
9 | Paladin → Crusader → Hero | 25/5 | 3, 4, 5 | 1, 2, 3 | 14, 7, 14, 11, 11, 9, 7 | G14, G16
12 | Archer → Battle Mage → Warrior Mage | 25/5 | 3, 4, 5 | 1, 2, 3 | 9, 14, 7, 11, 14, 11, 7 | G92, G100
15 | Druid → Great Druid → Arch Druid | 20/10 | 2, 3, 4 | 3, 4, 5 | 7, 14, 14, 11, 7, 11, 9 | G365, G366

## Class skill permissions

0xC2694 contains six rows of 31 bytes. Key from MMExtension ClassKinds.StartingSkills. **Start** is granted, **Pick** is available during creation, **Learn** is available later, and a dash is unavailable. Distinguish permissions from implemented effects, particularly Thievery.

ID | Skill | Knight | Cleric | Sorcerer | Paladin | Archer | Druid
--- | --- | --- | --- | --- | --- | --- | ---
0 | Staff | Learn | Pick | Pick | Learn | Learn | Start
1 | Sword | Start | — | — | Start | Pick | —
2 | Dagger | Pick | — | Start | Pick | Pick | Learn
3 | Axe | Pick | — | — | Learn | Pick | —
4 | Spear | Pick | — | — | Pick | Learn | —
5 | Bow | Pick | Learn | Learn | Learn | Start | Learn
6 | Mace | Learn | Start | — | Pick | Learn | Pick
7 | Blaster | Learn | Learn | Learn | Learn | Learn | Learn
8 | Shield | Pick | Pick | — | Pick | — | Learn
9 | Leather | Start | Pick | Pick | Pick | Pick | Pick
10 | Chain | Pick | Learn | — | Pick | Learn | —
11 | Plate | Learn | — | — | Learn | — | —
12 | Fire | — | — | Start | — | Pick | Learn
13 | Air | — | — | Pick | — | Start | Learn
14 | Water | — | — | Pick | — | Learn | Pick
15 | Earth | — | — | Pick | — | Learn | Start
16 | Spirit | — | Pick | — | Start | — | Pick
17 | Mind | — | Pick | — | Learn | — | Learn
18 | Body | — | Start | — | Learn | — | Pick
19 | Light | — | Learn | Learn | — | — | —
20 | Dark | — | Learn | Learn | — | — | —
21 | Identify | Learn | Pick | Pick | Learn | Pick | Pick
22 | Merchant | Learn | Learn | Learn | Learn | Learn | Learn
23 | Repair | Learn | Pick | Pick | Learn | Learn | Pick
24 | Bodybuilding | Pick | Learn | Learn | Learn | Learn | Learn
25 | Meditation | — | Pick | Pick | Learn | Learn | Pick
26 | Perception | Pick | Learn | Learn | Pick | Pick | Learn
27 | Diplomacy | Learn | Pick | Pick | Pick | Pick | Learn
28 | Thievery | — | — | — | — | — | —
29 | Disarm Traps | Pick | Learn | Learn | Pick | Pick | Learn
30 | Learning | Learn | Learn | Learn | Learn | Learn | Pick

## Training facilities

Signed 16-bit ceilings at 0xC3E80 indexed by house ID minus 79. The working house reader interprets the same 0xFFFF word as 65,535. Test the −1 entry as a sentinel. Preserve its raw value until its boundary behavior is observed.

House | Region | Training hall | Raw limit
--- | --- | --- | ---
79 | E3 | New Sorpigal Training Grounds | 15
80 | C2 | Free Haven Academy | 60
81 | D1 | Abdul's Discount Training Center | 40
82 | A2 | The Sparring Ground | -1
83 | D2 | Training-by-the-Sea | 20
84 | B2 | Wolf's Den | 100
85 | D3 | Royal Gymnasium | 200
86 | E2 | Island Testing Center | 30
87 | B1 | Lone Tree Training | 80
88 | C1 | Riverside Academy | 50
