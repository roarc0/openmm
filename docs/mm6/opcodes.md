# MM6 event instruction inventory

[MM6 guide](README.md) · [Evidence and method](evidence.md)

All 43 distinct opcodes found in the 67 matching map EVTs and GLOBAL.EVT. Counts cover 14,477 records, including metadata. IDs after the example file name are decimal event numbers. The byte count excludes the five-byte record header. The operand interpretations come from the MM6 branch of MMExtension Core/evt.lua, cross-checked against raw lengths. Each last column is a requirement to verify, including gaps in OpenMM. See [execution model](events.md).

Hex | Instruction | Records | Bytes | Example | Parameters | Acceptance or gap
--- | --- | --- | --- | --- | --- | ---
01 | Exit | 1609 | 1 | CD1 8 | pad | Stop only this invocation and preserve queued scripts
02 | EnterHouse | 674 | 4 | HIVE 60 | house32 | Open correct service or residence and resume safely
03 | PlaySound | 8 | 12 | D17 29 | sound32, x32, y32 | Spatial one-shot for OUTE3 220, seven centered cues
04 | Hint | 2134 | 1 | CD1 1 | string8 | Hover metadata, preserve empty string slots
05 | MazeInfo | 56 | 1 | CD1 1 | string8 | Resolve map information independently of hover
06 | MoveToMap | 211 | 28, 33, 34, 35, 36, 37, 38 | CD1 13 | xyz, facing32, pitch32, vertical speed32, two UI bytes, name | Restore all transition parameters and same-map movement
07 | OpenChest | 361 | 1 | CD1 30 | index8 | Bind the exact chest instance and trap
08 | FaceExpression | 47 | 2 | D05 25 | player8, frame8 | Two-byte records retained, verify selected member
09 | DamagePlayer | 123 | 6 | D04 27 | player8, type8, amount32 | Decode six-byte records. Check target and resistance against D04
0A | SetSnow | 2 | 2 | OUTC1 211 | effect8, on8 | Selector zero uses second byte [C13](checks.md#c13)
0B | SetTexture | 215 | 10, 11, 12, 13, 14 | CD2 45 | face32, name | Update all matching faces and persist
0C | SetTextureOutdoors | 12 | 15 | OUTB2 211 | model32, face32, name | Use MM6 outdoor texture handler
0D | SetSprite | 97 | 7, 11, 12, 13, 14 | CD1 59 | id32, visibility8, name | Apply visibility and replacement name
0E | Cmp | 1943 | 6 | CD1 8 | var8, value32, jump8 | Use variable-specific predicate and target
0F | SetDoorState | 1112 | 2 | CD1 1 | id8, state8 | Drive animation, collision and reversible state
10 | Add | 1076 | 5 | CD1 18 | var8, value32 | Apply correct numeric or membership operation
11 | Subtract | 326 | 5 | CD1 8 | var8, value32 | Consume exact item or clear bit where applicable
12 | Set | 940 | 5 | CD1 59 | var8, value32 | Set value or insert membership
13 | SummonMonsters | 272 | 15 | CD1 18 | pool8, tier8, count8, xyz | Map pools and tier [C10](checks.md#c10)
14 | Cmd14 | 7 | 5 | ZNWC 71 | unknown32, unknown8 | [Dispatcher advances without reading operands](checks.md#c05)
15 | CastSpell | 129 | 27 | CD1 70 | spell8, mastery8, skill8, from xyz, to xyz | Decode 27-byte records. Compare flight and area damage against CD1
16 | SpeakNPC | 15 | 4 | D02 14 | npc32 | Resolve fixed or runtime actor and dialogue context
17 | SetFacetBit | 32 | 9 | CD2 33 | id32, mask32, on8 | Update render, collision and interaction together
18 | SetFacetBitOutdoors | 6 | 13 | OUTC3 220 | model32, face32, mask32, on8 | Apply decoded mask to outdoor geometry
19 | RandomGoTo | 88 | 6 | D05 10 | six jump bytes | Roll valid branches, verify zero and duplicate handling
1A | Question | 19 | 13 | CD1 69 | question32, answerA32, answerB32, jump8 | Compare both STR answers and resume at success label. Check Escape in MM6
1B | Cmd1B | 1 | 2 | D09 21 | two unknown bytes | [Dispatcher advances without reading operands](checks.md#c05)
1C | Cmd1C | 1 | 1 | D09 39 | one unknown byte | [Dispatcher advances without reading operands](checks.md#c05)
1D | StatusText | 723 | 4 | CD1 8 | string32 | Use appropriate map or global string context
1E | SetMessage | 676 | 4 | CD1 64 | string32 | Select conversation text and retain pending message
1F | OnTimer | 42 | 10 | CD1 70 | 10-byte timer | Map clock dispatches continuations. Verify T4 hours, save phase and catch-up
20 | SetLight | 312 | 5 | ORACLE 2 | light32, on8 | Switch native BLV slots and persist per-map overrides
21 | SimpleMessage | 77 | 1 | CD1 64 | pad | Resume after the wait. Verify mouse dismissal and pagination
22 | SummonObject | 45 | 22 | CD2 35 | type32, xyz, speed32, count8, random angle8 | 44 resolved, ZNWC type 36 absent [C14](checks.md#c14)
23 | ForPlayer | 359 | 1 | CD2 57 | target8 | Scope selection to invocation
24 | GoTo | 362 | 1 | CD1 69 | step8 | Resolve by label within event
25 | OnLoadMap | 59 | 1 | CD1 60 | pad | Run load handler at correct phase
26 | OnRefillTimer | 23 | 10 | D04 57 | 10-byte timer | Last visit and recurring deadlines [C12](checks.md#c12)
27 | SetNPCTopic | 132 | 9 | G1 | npc32, slot8, event32 | Persist topic replacement or removal
28 | MoveNPC | 29 | 8 | G4 | npc32, house32 | Update residence, remove old link, handle zero
29 | GiveItem | 80 | 6 | CD2 61 | strength8, type8, item32 | Generate or grant item with legal placement
2A | ChangeEvent | 41 | 4 | G411 | new event32 | Source slot and global redirect [C11](checks.md#c11)
2B | CheckSkill | 1 | 7 | T7 1 | skill8, mastery8, level32, jump8 | Read full threshold and final jump byte

## Variable operands

Counts for every observed selector in the four variable operations. Names come from the current EvtVariable constants. Verify against the MM6 branch in Core/evt.lua before treating them as engine semantics. Map variables are indexed within the current map. Missing rows indicate zero occurrences in this corpus.

Hex | Selector | Cmp | Add | Subtract | Set | Example
--- | --- | --- | --- | --- | --- | ---
02 | CLASS_IS | 58 | 0 | 0 | 48 | D13 24
03 | HP | 0 | 13 | 7 | 0 | D09 61
04 | HAS_FULL_HP | 0 | 1 | 0 | 0 | CD3 27
05 | SP | 0 | 7 | 0 | 0 | D09 62
06 | HAS_FULL_SP | 1 | 1 | 0 | 0 | CD3 27
08 | AC_BONUS | 2 | 0 | 0 | 2 | OUTB1 104
09 | BASE_LEVEL | 1 | 0 | 0 | 0 | G46
0A | LEVEL_BONUS | 2 | 0 | 0 | 2 | OUTB1 102
0B | AGE_BONUS | 0 | 9 | 0 | 1 | OUTA3 100
0C | AWARDS | 63 | 125 | 0 | 5 | G4
0D | EXPERIENCE | 0 | 64 | 0 | 0 | G4
10 | QBITS | 276 | 59 | 92 | 184 | CD1 47
11 | INVENTORY | 195 | 290 | 156 | 0 | CD1 8
12 | HOUR_IS | 6 | 1 | 0 | 0 | D17 56
13 | DAY_OF_YEAR_IS | 592 | 0 | 0 | 0 | OUTB2 30
15 | GOLD | 14 | 111 | 22 | 0 | CD3 13
16 | GOLD_ADD_RANDOM | 0 | 62 | 0 | 0 | D05 10
17 | FOOD | 0 | 27 | 3 | 0 | D08 65
18 | FOOD_ADD_RANDOM | 0 | 8 | 0 | 0 | D08 70
19 | MIGHT_BONUS | 4 | 0 | 1 | 4 | OUTA1 102
1A | INTELLECT_BONUS | 2 | 0 | 0 | 3 | OUTA1 102
1B | PERSONALITY_BONUS | 0 | 0 | 0 | 3 | OUTA1 102
1C | ENDURANCE_BONUS | 0 | 0 | 0 | 1 | OUTA1 102
1D | SPEED_BONUS | 4 | 0 | 0 | 3 | OUTA1 102
1E | ACCURACY_BONUS | 2 | 0 | 0 | 3 | OUTA1 102
1F | LUCK_BONUS | 2 | 0 | 0 | 3 | OUTA1 102
20 | BASE_MIGHT | 3 | 12 | 0 | 0 | D05 25
21 | BASE_INTELLECT | 1 | 8 | 0 | 0 | D19 35
22 | BASE_PERSONALITY | 1 | 19 | 0 | 0 | D13 24
23 | BASE_ENDURANCE | 1 | 11 | 0 | 0 | G415
24 | BASE_SPEED | 1 | 10 | 0 | 0 | G416
25 | BASE_ACCURACY | 1 | 10 | 0 | 0 | G412
26 | BASE_LUCK | 1 | 11 | 0 | 0 | D06 51
27 | CUR_MIGHT | 15 | 0 | 0 | 0 | G107
28 | CUR_INTELLECT | 6 | 0 | 0 | 0 | D09 9
2A | CUR_ENDURANCE | 5 | 0 | 0 | 0 | G108
2B | CUR_SPEED | 5 | 0 | 0 | 0 | G109
2C | CUR_ACCURACY | 5 | 0 | 0 | 0 | G110
2D | CUR_LUCK | 5 | 0 | 0 | 0 | G111
2E | FIRE_RESISTANCE | 0 | 8 | 0 | 0 | D18 91
2F | ELEC_RESISTANCE | 0 | 7 | 0 | 0 | G421
30 | COLD_RESISTANCE | 0 | 7 | 0 | 0 | G420
31 | POISON_RESISTANCE | 0 | 7 | 0 | 0 | D05 32
32 | MAGIC_RESISTANCE | 0 | 8 | 0 | 0 | D05 33
33 | FIRE_RESISTANCE_BONUS | 2 | 1 | 0 | 2 | OUTE1 100
34 | ELEC_RESISTANCE_BONUS | 0 | 0 | 0 | 2 | OUTE1 100
35 | COLD_RESISTANCE_BONUS | 0 | 0 | 0 | 2 | OUTE1 100
36 | POISON_RESISTANCE_BONUS | 0 | 0 | 0 | 2 | OUTE1 100
37 | MAGIC_RESISTANCE_BONUS | 2 | 0 | 0 | 3 | D08 24
3F | SKILL_BLASTER | 0 | 0 | 0 | 1 | SCI-FI 61
52 | SKILL_PERCEPTION | 39 | 0 | 0 | 0 | G436
57 | COND_CURSED | 2 | 1 | 0 | 2 | D19 35
58 | COND_WEAK | 0 | 0 | 0 | 1 | G439
5A | COND_AFRAID | 1 | 5 | 1 | 0 | ZDDB10 9
5B | COND_DRUNK | 0 | 2 | 0 | 2 | OUTC2 164
5C | COND_INSANE | 0 | 0 | 0 | 2 | G441
5D | COND_POISONED1 | 0 | 0 | 0 | 3 | OUTD2 101
5E | COND_DISEASED1 | 0 | 0 | 0 | 2 | G436
5F | COND_POISONED2 | 0 | 1 | 0 | 0 | D05 23
60 | COND_DISEASED2 | 0 | 0 | 0 | 1 | G437
61 | COND_POISONED3 | 0 | 2 | 0 | 2 | D05 21
62 | COND_DISEASED3 | 0 | 1 | 0 | 5 | D14 21
65 | COND_DEAD | 0 | 0 | 0 | 8 | D19 35
66 | COND_PETRIFIED | 0 | 0 | 0 | 2 | OUTB2 103
67 | COND_ERADICATED | 0 | 0 | 0 | 6 | OUTB1 103
68 | COND_MAIN | 0 | 0 | 0 | 2 | CD3 27
69 | MapVar 0 | 69 | 21 | 6 | 76 | CD1 18
6A | MapVar 1 | 58 | 15 | 4 | 41 | CD1 64
6B | MapVar 2 | 46 | 8 | 3 | 38 | CD1 65
6C | MapVar 3 | 38 | 8 | 0 | 33 | CD1 66
6D | MapVar 4 | 35 | 8 | 1 | 30 | CD1 67
6E | MapVar 5 | 26 | 8 | 0 | 18 | CD1 68
6F | MapVar 6 | 36 | 17 | 0 | 17 | CD1 69
70 | MapVar 7 | 29 | 5 | 0 | 14 | CD3 59
71 | MapVar 8 | 11 | 3 | 0 | 13 | CD3 26
72 | MapVar 9 | 27 | 3 | 1 | 23 | CD2 61
73 | MapVar 10 | 20 | 2 | 0 | 15 | CD2 62
74 | MapVar 11 | 18 | 1 | 0 | 16 | CD2 63
75 | MapVar 12 | 19 | 1 | 0 | 17 | CD2 64
76 | MapVar 13 | 13 | 1 | 0 | 13 | D01 64
77 | MapVar 14 | 14 | 1 | 1 | 14 | D05 13
78 | MapVar 15 | 11 | 1 | 0 | 12 | D05 14
79 | MapVar 16 | 9 | 2 | 0 | 11 | D05 28
7A | MapVar 17 | 6 | 1 | 0 | 7 | D05 29
7B | MapVar 18 | 5 | 2 | 0 | 8 | D05 30
7C | MapVar 19 | 19 | 4 | 0 | 20 | D01 47
7D | MapVar 20 | 4 | 1 | 0 | 4 | D13 51
7E | MapVar 21 | 4 | 1 | 0 | 2 | HIVE 17
7F | MapVar 22 | 3 | 2 | 0 | 1 | T5 54
80 | MapVar 23 | 3 | 2 | 0 | 1 | T5 55
81 | MapVar 24 | 7 | 1 | 1 | 18 | D01 55
82 | MapVar 25 | 3 | 2 | 0 | 1 | PYRAMID 26
83 | MapVar 26 | 2 | 1 | 0 | 1 | PYRAMID 27
84 | MapVar 27 | 2 | 1 | 0 | 5 | PYRAMID 1
85 | MapVar 28 | 2 | 1 | 0 | 1 | PYRAMID 41
86 | MapVar 29 | 5 | 1 | 0 | 4 | D02 35
87 | MapVar 30 | 3 | 1 | 0 | 2 | D14 52
88 | MapVar 31 | 3 | 1 | 0 | 2 | D14 53
89 | MapVar 32 | 2 | 0 | 0 | 2 | D14 54
8A | MapVar 33 | 2 | 0 | 0 | 2 | D14 55
8B | MapVar 34 | 1 | 0 | 0 | 1 | PYRAMID 65
8C | MapVar 35 | 1 | 0 | 0 | 1 | PYRAMID 66
8D | MapVar 36 | 1 | 0 | 0 | 1 | PYRAMID 67
8E | MapVar 37 | 1 | 0 | 0 | 1 | PYRAMID 68
8F | MapVar 38 | 1 | 0 | 0 | 1 | PYRAMID 69
90 | MapVar 39 | 2 | 1 | 0 | 1 | PYRAMID 70
91 | MapVar 40 | 2 | 1 | 0 | 1 | PYRAMID 71
92 | MapVar 41 | 1 | 1 | 0 | 0 | ZDDB10 41
95 | MapVar 44 | 1 | 0 | 0 | 1 | D18 91
9A | MapVar 49 | 5 | 0 | 2 | 5 | D09 60
9B | MapVar 50 | 3 | 0 | 2 | 3 | D08 70
9C | MapVar 51 | 2 | 0 | 0 | 2 | D08 71
9D | MapVar 52 | 2 | 0 | 0 | 2 | D08 72
9E | MapVar 53 | 1 | 0 | 0 | 1 | D08 73
A4 | MapVar 59 | 1 | 0 | 0 | 1 | OUTE3 225
AE | MapVar 69 | 1 | 1 | 0 | 1 | OUTE3 109
AF | MapVar 70 | 1 | 0 | 1 | 1 | OUTE3 110
CD | AUTONOTES_BITS | 0 | 4 | 0 | 97 | D09 61
D5 | PLAYER_BITS | 11 | 0 | 0 | 12 | D18 91
D6 | NPCS | 8 | 1 | 8 | 12 | D02 14
D7 | REPUTATION_IS | 0 | 30 | 12 | 0 | CD2 61
D8 | DAYS_COUNTER1 | 1 | 0 | 0 | 1 | G79
DE | FLYING | 6 | 0 | 0 | 0 | OUTB2 210
DF | HAS_NPC_PROFESSION | 2 | 0 | 2 | 0 | OUTC2 19
E0 | TOTAL_CIRCUS_PRIZE | 2 | 0 | 0 | 0 | G105
E1 | SKILL_POINTS | 0 | 1 | 0 | 0 | CD2 64
E2 | MONTH_IS | 12 | 0 | 0 | 0 | OUTB1 261
