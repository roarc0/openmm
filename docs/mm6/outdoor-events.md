# Outdoor events

[MM6 guide](README.md) · [Evidence and method](evidence.md)

[Area totals](maps.md) · [Opcode reference](opcodes.md) · [Interpreter requirements](events.md)

Every event ID in these files is listed once. Use the record count to catch decoder losses. The operation column counts source opcodes, including non-executable metadata. Operands identify fixtures to inspect. Branches may be mutually exclusive and the operation counts do not give execution order. Q = quest bit, I = inventory ID, A = award, M = map variable. Compare ?, add +, subtract −, set =. Text IDs are local to the file. Coordinates and full instruction sequences remain in the installation.

[OUTA1](#outa1) · [OUTA2](#outa2) · [OUTA3](#outa3) · [OUTB1](#outb1) · [OUTB2](#outb2) · [OUTB3](#outb3) · [OUTC1](#outc1) · [OUTC2](#outc2) · [OUTC3](#outc3) · [OUTD1](#outd1) · [OUTD2](#outd2) · [OUTD3](#outd3) · [OUTE1](#oute1) · [OUTE2](#oute2) · [OUTE3](#oute3)

## OUTA1

Sweet Water · MapStats 1

Event | Records | Operations | Selected operands
--- | --- | --- | ---
75 | 2 | Hint, OpenChest | hint 6, chest 1
90 | 4 | Cmp, MoveToMap, Exit, EnterHouse | Q?237, map Hive.Blv, house 203
100 | 4 | Hint, DamagePlayer, Set, StatusText | hint 1, damage 200, COND_POISONED3=0, status 2
101 | 4 | Hint, DamagePlayer, Set, StatusText | hint 3, damage 200, COND_POISONED3=0, status 2
102 | 14 | Hint, Cmp, Set ×8, StatusText ×2, Exit ×2 | hint 3, MIGHT_BONUS?50, MIGHT_BONUS=50, INTELLECT_BONUS=50, PERSONALITY_BONUS=50, ENDURANCE_BONUS=50, SPEED_BONUS=50, ACCURACY_BONUS=50, LUCK_BONUS=50, status 4, AUTONOTES_BITS=53, status 5
103 | 16 | Hint, Cmp ×5, Exit ×5, Subtract, SetSprite, Set, MoveNPC ×2 | hint 8, I?450, I−450, Q=222, Q?223, Q?224, Q?225, Q?226
104 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?222
204 | 3 | Hint, MazeInfo, EnterHouse | hint 10, house 204
205 | 1 | EnterHouse | house 205
210 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 10, msg 9, Q=360, AUTONOTES_BITS=79

## OUTA2

Paradise Valley · MapStats 2

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 11, house 11
3 | 3 | Hint, Exit, EnterHouse | hint 11, house 11
4 | 2 | Hint, EnterHouse | hint 28, house 28
5 | 3 | Hint, Exit, EnterHouse | hint 28, house 28
6 | 2 | Hint, EnterHouse | hint 41, house 41
7 | 3 | Hint, Exit, EnterHouse | hint 41, house 41
8 | 2 | Hint, EnterHouse | hint 82, house 82
9 | 3 | Hint, Exit, EnterHouse | hint 82, house 82
10 | 2 | Hint, EnterHouse | hint 112, house 112
11 | 3 | Hint, Exit, EnterHouse | hint 112, house 112
50 | 2 | Hint, EnterHouse | hint 211, house 211
51 | 2 | Hint, EnterHouse | hint 212, house 212
52 | 2 | Hint, EnterHouse | hint 213, house 213
53 | 2 | Hint, EnterHouse | hint 214, house 214
54 | 2 | Hint, EnterHouse | hint 215, house 215
55 | 2 | Hint, EnterHouse | hint 216, house 216
56 | 2 | Hint, EnterHouse | hint 217, house 217
57 | 2 | Hint, EnterHouse | hint 218, house 218
58 | 2 | Hint, EnterHouse | hint 219, house 219
59 | 2 | Hint, EnterHouse | hint 220, house 220
60 | 2 | Hint, EnterHouse | hint 221, house 221
61 | 2 | Hint, EnterHouse | hint 222, house 222
62 | 2 | Hint, EnterHouse | hint 223, house 223
63 | 2 | Hint, EnterHouse | hint 224, house 224
64 | 2 | Hint, EnterHouse | hint 225, house 225
65 | 4 | Hint ×2, EnterHouse ×2 | hint 226, house 226, hint 227, house 227
75 | 2 | Hint, OpenChest | hint 4, chest 1
76 | 2 | Hint, OpenChest | hint 4, chest 2
77 | 2 | Hint, OpenChest | hint 4, chest 3
90 | 2 | Hint, EnterHouse | hint 78, house 78
100 | 12 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add ×2, Set ×2, Exit, OnRefillTimer | hint 1, M0?1, status 3, M0−1, SP+100, HP+100, status 2, AUTONOTES_BITS=52, M0=10
200 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 7, msg 6, Q=361, AUTONOTES_BITS=80

## OUTA3

Hermit's Isle · MapStats 3

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, Exit | hint 7
75 | 2 | Hint, OpenChest | hint 4, chest 1
76 | 2 | Hint, OpenChest | hint 4, chest 2
90 | 3 | MoveToMap, Exit, EnterHouse | map T6.Blv, house 196
100 | 4 | Hint, Set ×2, StatusText | hint 1, AGE_BONUS=0, status 2, AUTONOTES_BITS=51
210 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 7, msg 6, Q=362, AUTONOTES_BITS=81

## OUTB1

Kriegspire · MapStats 4

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 14, house 14
3 | 3 | Hint, Exit, EnterHouse | hint 14, house 14
4 | 2 | Hint, EnterHouse | hint 26, house 26
5 | 3 | Hint, Exit, EnterHouse | hint 26, house 26
6 | 2 | Hint, EnterHouse | hint 36, house 36
7 | 3 | Hint, Exit, EnterHouse | hint 36, house 36
8 | 2 | Hint, EnterHouse | hint 55, house 55
9 | 3 | Hint, Exit, EnterHouse | hint 55, house 55
10 | 2 | Hint, EnterHouse | hint 87, house 87
11 | 3 | Hint, Exit, EnterHouse | hint 87, house 87
12 | 2 | Hint, EnterHouse | hint 111, house 111
13 | 3 | Hint, Exit, EnterHouse | hint 111, house 111
14 | 2 | Hint, EnterHouse | hint 40, house 552
40 | 2 | Hint, EnterHouse | hint 235, house 235
41 | 2 | Hint, EnterHouse | hint 236, house 236
42 | 2 | Hint, EnterHouse | hint 237, house 237
43 | 2 | Hint, EnterHouse | hint 238, house 238
50 | 2 | Hint, EnterHouse | hint 239, house 239
51 | 2 | Hint, EnterHouse | hint 240, house 240
52 | 2 | Hint, EnterHouse | hint 241, house 241
53 | 2 | Hint, EnterHouse | hint 242, house 242
54 | 2 | Hint, EnterHouse | hint 243, house 243
55 | 2 | Hint, EnterHouse | hint 244, house 244
56 | 2 | Hint, EnterHouse | hint 245, house 245
57 | 2 | Hint, EnterHouse | hint 246, house 246
58 | 2 | Hint, EnterHouse | hint 29, house 541
59 | 2 | Hint, EnterHouse | hint 30, house 542
60 | 2 | Hint, EnterHouse | hint 31, house 543
61 | 2 | Hint, EnterHouse | hint 32, house 544
62 | 2 | Hint, EnterHouse | hint 33, house 545
63 | 2 | Hint, EnterHouse | hint 34, house 546
64 | 2 | Hint, EnterHouse | hint 35, house 547
65 | 2 | Hint, EnterHouse | hint 36, house 548
75 | 2 | Hint, OpenChest | hint 11, chest 1
76 | 2 | Hint, OpenChest | hint 11, chest 2
90 | 7 | ForPlayer, Cmp, StatusText, Exit ×2, MoveToMap, EnterHouse | I?485, status 12, map T7.Blv, house 197
91 | 3 | MoveToMap, Exit, EnterHouse | map D19.Blv, house 189
92 | 3 | MoveToMap, Exit, EnterHouse | map D20.Blv, house 190
93 | 3 | MoveToMap, Exit, EnterHouse | map CD3.Blv, house 201
94 | 2 | Hint, MoveToMap | hint 1, map ZDwj02.Blv
100 | 3 | Hint, StatusText, MoveToMap | hint 2, status 3, map CD3.Blv
101 | 14 | Hint, Cmp ×2, StatusText ×2, Exit ×2, GoTo, Subtract ×2, Add, Set ×2, OnRefillTimer | hint 2, M0?1, status 10, Gold?5000, Gold−5000, XP+5000, M0−1, status 4, AUTONOTES_BITS=46, M0=10
102 | 12 | Hint, Cmp, Set ×2, StatusText ×2, SummonMonsters ×4, Exit ×2 | hint 2, LEVEL_BONUS?30, LEVEL_BONUS=30, status 5, AUTONOTES_BITS=47, pool 3 tier 3 ×2, status 10
103 | 9 | Hint, Cmp, Set ×4, Add, StatusText, Exit | hint 6, PlayerBit?6, PlayerBit=6, MAGIC_RESISTANCE+10, COND_ERADICATED=0, status 7, AUTONOTES_BITS=48
104 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 6, AC_BONUS?40, AC_BONUS=40, status 8, AUTONOTES_BITS=49, status 10
105 | 12 | Hint, Cmp, Set ×4, Add ×4, StatusText, Exit | hint 6, PlayerBit?7, PlayerBit=7, FIRE_RESISTANCE+5, ELEC_RESISTANCE+5, COLD_RESISTANCE+5, POISON_RESISTANCE+5, COND_DEAD=0, status 9, AUTONOTES_BITS=50
150 | 16 | Hint, Cmp ×5, Exit ×5, Subtract, SetSprite, Set, MoveNPC ×2 | hint 18, I?451, I−451, Q=223, Q?222, Q?224, Q?225, Q?226
151 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?223
152 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 20, msg 19, Q=363, AUTONOTES_BITS=82
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 14, MONTH_IS?9, status 15, Q?206, Q=206, Q?216, Q=216, COLD_RESISTANCE+10, status 16, COLD_RESISTANCE+3, status 17
262 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 21, MONTH_IS?7, status 22, Q?206, Q=206, Q?214, Q=214, FIRE_RESISTANCE+10, status 23, FIRE_RESISTANCE+3, status 24

## OUTB2

Blackshire · MapStats 5

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 13, house 13
3 | 3 | Hint, Exit, EnterHouse | hint 13, house 13
4 | 2 | Hint, EnterHouse | hint 24, house 24
5 | 3 | Hint, Exit, EnterHouse | hint 24, house 24
6 | 2 | Hint, EnterHouse | hint 38, house 38
7 | 3 | Hint, Exit, EnterHouse | hint 38, house 38
8 | 2 | Hint, EnterHouse | hint 47, house 47
9 | 3 | Hint, Exit, EnterHouse | hint 47, house 47
10 | 2 | Hint, EnterHouse | hint 56, house 56
11 | 3 | Hint, Exit, EnterHouse | hint 56, house 56
12 | 2 | Hint, EnterHouse | hint 71, house 71
13 | 2 | Hint, EnterHouse | hint 84, house 84
14 | 3 | Hint, Exit, EnterHouse | hint 84, house 84
15 | 2 | Hint, EnterHouse | hint 109, house 109
16 | 3 | Hint, Exit, EnterHouse | hint 109, house 109
17 | 2 | Hint, EnterHouse | hint 110, house 110
18 | 3 | Hint, Exit, EnterHouse | hint 110, house 110
19 | 2 | Hint, EnterHouse | hint 118, house 118
20 | 3 | Hint, Exit, EnterHouse | hint 118, house 118
21 | 2 | Hint, EnterHouse | hint 134, house 134
22 | 3 | Hint, Exit, EnterHouse | hint 134, house 134
23 | 2 | Hint, EnterHouse | hint 136, house 136
24 | 3 | Hint, Exit, EnterHouse | hint 136, house 136
25 | 2 | Hint, EnterHouse | hint 146, house 146
26 | 3 | Hint, Exit, EnterHouse | hint 146, house 146
27 | 2 | Hint, EnterHouse | hint 152, house 152
28 | 3 | Hint, Exit, EnterHouse | hint 152, house 152
30 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 166, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 166
31 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 20, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 532
32 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 22, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 534
33 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 25, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 537
34 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 21, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 533
35 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 23, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 535
36 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 24, DAY_OF_YEAR_IS?84, DAY_OF_YEAR_IS?85, DAY_OF_YEAR_IS?86, DAY_OF_YEAR_IS?87, DAY_OF_YEAR_IS?88, DAY_OF_YEAR_IS?89, DAY_OF_YEAR_IS?90, DAY_OF_YEAR_IS?91, DAY_OF_YEAR_IS?92, DAY_OF_YEAR_IS?93, DAY_OF_YEAR_IS?94, DAY_OF_YEAR_IS?95, DAY_OF_YEAR_IS?96, DAY_OF_YEAR_IS?97, DAY_OF_YEAR_IS?98, DAY_OF_YEAR_IS?99, DAY_OF_YEAR_IS?100, DAY_OF_YEAR_IS?101, DAY_OF_YEAR_IS?102, DAY_OF_YEAR_IS?103, DAY_OF_YEAR_IS?104, DAY_OF_YEAR_IS?105, DAY_OF_YEAR_IS?106, DAY_OF_YEAR_IS?107, DAY_OF_YEAR_IS?108, DAY_OF_YEAR_IS?109, DAY_OF_YEAR_IS?110, DAY_OF_YEAR_IS?111, status 9, house 536
50 | 2 | Hint, EnterHouse | hint 247, house 247
51 | 2 | Hint, EnterHouse | hint 248, house 248
52 | 2 | Hint, EnterHouse | hint 249, house 249
53 | 2 | Hint, EnterHouse | hint 250, house 250
54 | 2 | Hint, EnterHouse | hint 251, house 251
55 | 2 | Hint, EnterHouse | hint 252, house 252
56 | 2 | Hint, EnterHouse | hint 253, house 253
57 | 2 | Hint, EnterHouse | hint 254, house 254
58 | 2 | Hint, EnterHouse | hint 255, house 255
59 | 1 | EnterHouse | house 256
60 | 2 | Hint, EnterHouse | hint 1, house 257
61 | 2 | Hint, EnterHouse | hint 2, house 258
62 | 2 | Hint, EnterHouse | hint 3, house 259
63 | 2 | Hint, EnterHouse | hint 238, house 494
64 | 2 | Hint, EnterHouse | hint 239, house 495
65 | 2 | Hint, EnterHouse | hint 240, house 496
66 | 2 | Hint, EnterHouse | hint 241, house 497
67 | 2 | Hint, EnterHouse | hint 242, house 498
68 | 9 | Hint, Cmp ×2, Set ×3, OpenChest ×2, Exit | hint 10, M1?1, Q?304, M1=1, chest 1, Q=304, Q=182, chest 2
69 | 2 | Hint, OpenChest | hint 10, chest 3
70 | 2 | Hint, OpenChest | hint 10, chest 4
71 | 2 | Hint, OpenChest | hint 10, chest 5
72 | 2 | Hint, OpenChest | hint 10, chest 6
73 | 12 | Hint, Cmp ×4, OpenChest ×3, Exit ×2, Set ×2 | hint 10, Q?221, Q?220, chest 8, M2?1, Q?227, M2=1, chest 7, Q=227, chest 9
90 | 3 | MoveToMap, Exit, EnterHouse | map T8.Blv, house 198
91 | 3 | MoveToMap, Exit, EnterHouse | map D17.Blv, house 187
92 | 2 | Hint, EnterHouse | hint 78, house 78
100 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 1, LUCK_BONUS?50, LUCK_BONUS=50, status 2, AUTONOTES_BITS=41, status 8
101 | 9 | Hint, Cmp, Set ×4, Add, StatusText, Exit | hint 1, PlayerBit?5, PlayerBit=5, MAGIC_RESISTANCE+5, COND_DISEASED3=0, status 3, AUTONOTES_BITS=42
102 | 10 | Hint, Cmp, Set ×4, Add ×2, StatusText, Exit | hint 4, PlayerBit?6, PlayerBit=6, BASE_INTELLECT+5, BASE_PERSONALITY+5, COND_DISEASED3=0, status 5, AUTONOTES_BITS=43
103 | 8 | Hint, Cmp, Set ×4, StatusText, Exit | hint 4, MAGIC_RESISTANCE_BONUS?30, MAGIC_RESISTANCE_BONUS=30, COND_PETRIFIED=0, status 6, AUTONOTES_BITS=44
104 | 11 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, Exit, OnRefillTimer | hint 4, M0?1, status 8, M0−1, SP+50, status 7, AUTONOTES_BITS=45, M0=20
210 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?160, FLYING?0, spell 6
211 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?160, I?486, Q=160
212 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 17, msg 16, Q=364, AUTONOTES_BITS=83
213 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?160
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 18, MONTH_IS?11, status 19, Q?206, Q=206, Q?218, Q=218, MAGIC_RESISTANCE+10, status 20, MAGIC_RESISTANCE+3, status 21

## OUTB3

Dragonsand · MapStats 6

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, Exit | hint 17
50 | 2 | Hint, EnterHouse | hint 4, house 260
51 | 2 | Hint, EnterHouse | hint 5, house 261
52 | 2 | Hint, EnterHouse | hint 6, house 262
53 | 2 | Hint, EnterHouse | hint 7, house 263
54 | 2 | Hint, EnterHouse | hint 8, house 264
55 | 2 | Hint, EnterHouse | hint 9, house 265
56 | 2 | Hint, EnterHouse | hint 10, house 266
57 | 2 | Hint, EnterHouse | hint 11, house 267
58 | 2 | Hint, EnterHouse | hint 43, house 555
59 | 2 | Hint, EnterHouse | hint 44, house 556
60 | 2 | Hint, EnterHouse | hint 45, house 557
75 | 2 | Hint, OpenChest | hint 6, chest 1
76 | 2 | Hint, OpenChest | hint 6, chest 2
77 | 2 | Hint, OpenChest | hint 6, chest 3
78 | 2 | Hint, OpenChest | hint 6, chest 4
79 | 2 | Hint, OpenChest | hint 6, chest 5
90 | 3 | MoveToMap, Exit, EnterHouse | map Pyramid.Blv, house 202
91 | 1 | MoveToMap | map OutE3.Odm
92 | 1 | MoveToMap | map zNWC.Blv
100 | 12 | Hint, Cmp, Add ×4, Set ×4, StatusText, Exit | hint 1, PlayerBit?3, FIRE_RESISTANCE+10, ELEC_RESISTANCE+10, COLD_RESISTANCE+10, POISON_RESISTANCE+10, PlayerBit=3, COND_ERADICATED=0, status 2, AUTONOTES_BITS=38
101 | 15 | Hint, Cmp, Add ×7, Set ×4, StatusText, Exit | hint 1, PlayerBit?4, BASE_MIGHT+10, BASE_INTELLECT+10, BASE_PERSONALITY+10, BASE_ENDURANCE+10, BASE_SPEED+10, BASE_ACCURACY+10, BASE_LUCK+10, PlayerBit=4, COND_ERADICATED=0, status 3, AUTONOTES_BITS=39
102 | 11 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, Exit, OnRefillTimer | hint 1, M0?1, status 5, M0−1, HP+50, status 4, AUTONOTES_BITS=40, M0=20
103 | 19 | Hint, Cmp, Add ×12, Set ×2, PlaySound, StatusText, Exit | hint 16, PlayerBit?10, FIRE_RESISTANCE+20, ELEC_RESISTANCE+20, COLD_RESISTANCE+20, POISON_RESISTANCE+20, MAGIC_RESISTANCE+20, BASE_MIGHT+20, BASE_INTELLECT+20, BASE_PERSONALITY+20, BASE_ENDURANCE+20, BASE_SPEED+20, BASE_ACCURACY+20, BASE_LUCK+20, PlayerBit=10, COND_MAIN=0, status 7
105 | 22 | Hint, Cmp ×7, Exit ×7, Subtract ×2, SetSprite, Set, MoveNPC ×2, GoTo | hint 13, I?453, I?452, I−453, Q=224, Q?223, Q?222, Q?225, Q?226, I−452
106 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?224
107 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 15, msg 14, Q=365, AUTONOTES_BITS=84
108 | 38 | Hint, Cmp ×17, Exit ×15, OpenChest ×2, Add, Set ×2 | hint 17, M1?1, Q?375, Q?361, Q?362, Q?363, Q?364, Q?365, Q?366, Q?367, Q?368, Q?369, Q?370, Q?371, Q?372, Q?373, Q?374, chest 6, Gold+250000, M1=1, Q=375, chest 7

## OUTC1

Frozen Highlands · MapStats 7

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 12, house 12
3 | 3 | Hint, Exit, EnterHouse | hint 12, house 12
4 | 2 | Hint, EnterHouse | hint 27, house 27
5 | 3 | Hint, Exit, EnterHouse | hint 27, house 27
6 | 2 | Hint, EnterHouse | hint 35, house 35
7 | 3 | Hint, Exit, EnterHouse | hint 35, house 35
8 | 2 | Hint, EnterHouse | hint 46, house 46
9 | 3 | Hint, Exit, EnterHouse | hint 46, house 46
10 | 2 | Hint, EnterHouse | hint 73, house 73
11 | 2 | Hint, EnterHouse | hint 88, house 88
12 | 3 | Hint, Exit, EnterHouse | hint 88, house 88
13 | 2 | Hint, EnterHouse | hint 108, house 108
14 | 3 | Hint, Exit, EnterHouse | hint 108, house 108
15 | 2 | Hint, EnterHouse | hint 107, house 107
16 | 3 | Hint, Exit, EnterHouse | hint 107, house 107
17 | 2 | Hint, EnterHouse | hint 117, house 117
18 | 3 | Hint, Exit, EnterHouse | hint 117, house 117
19 | 2 | Hint, EnterHouse | hint 135, house 135
20 | 3 | Hint, Exit, EnterHouse | hint 135, house 135
21 | 2 | Hint, EnterHouse | hint 138, house 138
22 | 3 | Hint, Exit, EnterHouse | hint 138, house 138
23 | 2 | Hint, EnterHouse | hint 145, house 145
24 | 3 | Hint, Exit, EnterHouse | hint 145, house 145
25 | 2 | Hint, EnterHouse | hint 149, house 149
26 | 3 | Hint, Exit, EnterHouse | hint 149, house 149
27 | 2 | Hint, EnterHouse | hint 9, house 9
28 | 3 | Hint, Exit, EnterHouse | hint 9, house 9
29 | 2 | Hint, EnterHouse | hint 23, house 23
30 | 3 | Hint, Exit, EnterHouse | hint 23, house 23
31 | 2 | Hint, EnterHouse | hint 54, house 54
32 | 3 | Hint, Exit, EnterHouse | hint 54, house 54
33 | 3 | Hint, MoveToMap, EnterHouse | hint 159, map 0, house 160
34 | 3 | Hint, MoveToMap, EnterHouse | hint 163, map 0, house 164
35 | 2 | Hint, StatusText | hint 18, status 18
36 | 2 | Hint, StatusText | hint 19, status 19
37 | 2 | Hint, StatusText | hint 20, status 20
50 | 2 | Hint, EnterHouse | hint 12, house 268
51 | 2 | Hint, EnterHouse | hint 13, house 269
52 | 2 | Hint, EnterHouse | hint 14, house 270
53 | 2 | Hint, EnterHouse | hint 15, house 271
54 | 2 | Hint, EnterHouse | hint 16, house 272
55 | 2 | Hint, EnterHouse | hint 17, house 273
56 | 2 | Hint, EnterHouse | hint 18, house 274
57 | 2 | Hint, EnterHouse | hint 19, house 275
58 | 2 | Hint, EnterHouse | hint 20, house 276
59 | 2 | Hint, EnterHouse | hint 21, house 277
60 | 2 | Hint, EnterHouse | hint 22, house 278
61 | 2 | Hint, EnterHouse | hint 23, house 279
62 | 2 | Hint, EnterHouse | hint 24, house 280
63 | 2 | Hint, EnterHouse | hint 25, house 281
64 | 2 | Hint, EnterHouse | hint 26, house 282
65 | 2 | Hint, EnterHouse | hint 243, house 499
66 | 2 | Hint, EnterHouse | hint 244, house 500
67 | 2 | Hint, EnterHouse | hint 245, house 501
68 | 2 | Hint, EnterHouse | hint 246, house 502
69 | 2 | Hint, EnterHouse | hint 247, house 503
70 | 2 | Hint, EnterHouse | hint 248, house 504
71 | 2 | Hint, EnterHouse | hint 249, house 505
72 | 2 | Hint, EnterHouse | hint 250, house 506
73 | 2 | Hint, EnterHouse | hint 251, house 507
74 | 2 | Hint, EnterHouse | hint 252, house 508
75 | 2 | Hint, EnterHouse | hint 253, house 509
76 | 2 | Hint, EnterHouse | hint 254, house 510
77 | 2 | Hint, EnterHouse | hint 255, house 511
78 | 1 | EnterHouse | house 512
79 | 2 | Hint, EnterHouse | hint 1, house 513
80 | 2 | Hint, EnterHouse | hint 2, house 514
81 | 2 | Hint, EnterHouse | hint 3, house 515
82 | 2 | Hint, EnterHouse | hint 4, house 516
83 | 2 | Hint, EnterHouse | hint 5, house 517
84 | 2 | Hint, EnterHouse | hint 6, house 518
85 | 1 | OpenChest | chest 1
86 | 1 | OpenChest | chest 2
90 | 3 | MoveToMap, Exit, EnterHouse | map D08.Blv, house 178
91 | 3 | MoveToMap, Exit, EnterHouse | map D15.Blv, house 185
100 | 12 | Hint, Cmp, SummonMonsters ×3, Set ×2, StatusText ×2, Exit ×2, OnRefillTimer | hint 1, M0?1, pool 3 tier 3 ×2, M0=1, status 2, status 10, M0=0
101 | 12 | Hint, Cmp, SummonMonsters ×3, Set ×2, StatusText ×2, Exit ×2, OnRefillTimer | hint 1, M1?1, pool 2 tier 3 ×2, M1=1, status 2, status 10, M1=0
102 | 9 | Hint, Cmp, Set ×3, StatusText ×2, Exit ×2 | hint 3, ACCURACY_BONUS?20, ACCURACY_BONUS=20, SPEED_BONUS=20, status 4, AUTONOTES_BITS=32, status 10
103 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 3, AC_BONUS?20, AC_BONUS=20, status 5, AUTONOTES_BITS=33, status 10
104 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 3, LEVEL_BONUS?10, LEVEL_BONUS=10, status 6, AUTONOTES_BITS=34, status 10
105 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 3, MIGHT_BONUS?30, MIGHT_BONUS=30, status 7, AUTONOTES_BITS=35, status 10
106 | 9 | Hint, Cmp, Set ×4, Add, StatusText, Exit | hint 3, PlayerBit?1, PlayerBit=1, BASE_MIGHT+5, COND_DEAD=0, status 8, AUTONOTES_BITS=36
107 | 9 | Hint, Cmp, Set ×4, Add, StatusText, Exit | hint 3, PlayerBit?2, PlayerBit=2, BASE_ENDURANCE+5, COND_DEAD=0, status 9, AUTONOTES_BITS=37
209 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?161, FLYING?0, spell 6
210 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?161, I?486, Q=161
211 | 4 | OnLoadMap, Cmp, SetSnow, Exit | Q?228
213 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 17, msg 16, Q=366, AUTONOTES_BITS=85
214 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?161
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 12, MONTH_IS?3, status 13, Q?206, Q=206, Q?210, Q=210, BASE_ENDURANCE+10, status 14, BASE_ENDURANCE+3, status 15

## OUTC2

Free Haven · MapStats 8

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 7, house 7
3 | 3 | Hint, Exit, EnterHouse | hint 7, house 7
4 | 2 | Hint, EnterHouse | hint 8, house 8
5 | 3 | Hint, Exit, EnterHouse | hint 8, house 8
6 | 2 | Hint, EnterHouse | hint 20, house 20
7 | 3 | Hint, Exit, EnterHouse | hint 20, house 20
8 | 2 | Hint, EnterHouse | hint 25, house 25
9 | 3 | Hint, Exit, EnterHouse | hint 25, house 25
10 | 2 | Hint, EnterHouse | hint 39, house 39
11 | 3 | Hint, Exit, EnterHouse | hint 39, house 39
12 | 2 | Hint, EnterHouse | hint 45, house 45
13 | 3 | Hint, Exit, EnterHouse | hint 45, house 45
14 | 2 | Hint, EnterHouse | hint 50, house 50
15 | 3 | Hint, Exit, EnterHouse | hint 50, house 50
16 | 2 | Hint, EnterHouse | hint 51, house 51
17 | 3 | Hint, Exit, EnterHouse | hint 51, house 51
18 | 2 | Hint, EnterHouse | hint 62, house 62
19 | 24 | Hint, Cmp ×6, GoTo ×3, Set ×2, Subtract ×4, SetMessage ×2, EnterHouse ×3, Exit ×2, ForPlayer | hint 70, Q?107, Q?106, HAS_NPC_PROFESSION?64, HAS_NPC_PROFESSION?63, Q=106, HAS_NPC_PROFESSION−63, HAS_NPC_PROFESSION−64, msg 29, house 551, Q?105, msg 30, house 70, I?434, I−434, Q−188, Q=108
20 | 2 | Hint, EnterHouse | hint 80, house 80
21 | 3 | Hint, Exit, EnterHouse | hint 80, house 80
22 | 2 | Hint, EnterHouse | hint 105, house 105
23 | 3 | Hint, Exit, EnterHouse | hint 105, house 105
24 | 2 | Hint, EnterHouse | hint 104, house 104
25 | 3 | Hint, Exit, EnterHouse | hint 104, house 104
26 | 2 | Hint, EnterHouse | hint 106, house 106
27 | 3 | Hint, Exit, EnterHouse | hint 106, house 106
28 | 2 | Hint, EnterHouse | hint 116, house 116
29 | 3 | Hint, Exit, EnterHouse | hint 116, house 116
30 | 2 | Hint, EnterHouse | hint 120, house 120
31 | 3 | Hint, Exit, EnterHouse | hint 120, house 120
32 | 2 | Hint, EnterHouse | hint 122, house 122
33 | 3 | Hint, Exit, EnterHouse | hint 122, house 122
34 | 2 | Hint, EnterHouse | hint 124, house 124
35 | 3 | Hint, Exit, EnterHouse | hint 124, house 124
36 | 2 | Hint, EnterHouse | hint 126, house 126
37 | 3 | Hint, Exit, EnterHouse | hint 126, house 126
38 | 2 | Hint, EnterHouse | hint 128, house 128
39 | 3 | Hint, Exit, EnterHouse | hint 128, house 128
40 | 2 | Hint, EnterHouse | hint 130, house 130
41 | 3 | Hint, Exit, EnterHouse | hint 130, house 130
42 | 2 | Hint, EnterHouse | hint 132, house 132
43 | 3 | Hint, Exit, EnterHouse | hint 132, house 132
44 | 2 | Hint, EnterHouse | hint 144, house 144
45 | 3 | Hint, Exit, EnterHouse | hint 144, house 144
46 | 2 | Hint, EnterHouse | hint 151, house 151
47 | 3 | Hint, Exit, EnterHouse | hint 151, house 151
48 | 2 | Hint, EnterHouse | hint 157, house 157
49 | 2 | Hint, EnterHouse | hint 165, house 165
50 | 3 | Hint, Exit, EnterHouse | hint 165, house 165
52 | 2 | Hint, EnterHouse | hint 68, house 68
53 | 2 | Hint, EnterHouse | hint 78, house 78
54 | 2 | Hint, EnterHouse | hint 37, house 37
55 | 3 | Hint, Exit, EnterHouse | hint 37, house 37
56 | 2 | Hint, EnterHouse | hint 27, house 283
57 | 2 | Hint, EnterHouse | hint 28, house 284
58 | 2 | Hint, EnterHouse | hint 29, house 285
59 | 2 | Hint, EnterHouse | hint 30, house 286
60 | 2 | Hint, EnterHouse | hint 31, house 287
61 | 2 | Hint, EnterHouse | hint 32, house 288
62 | 2 | Hint, EnterHouse | hint 33, house 289
63 | 2 | Hint, EnterHouse | hint 34, house 290
64 | 2 | Hint, EnterHouse | hint 35, house 291
65 | 2 | Hint, EnterHouse | hint 36, house 292
66 | 2 | Hint, EnterHouse | hint 37, house 293
67 | 2 | Hint, EnterHouse | hint 38, house 294
68 | 2 | Hint, EnterHouse | hint 39, house 295
69 | 2 | Hint, EnterHouse | hint 40, house 296
70 | 2 | Hint, EnterHouse | hint 41, house 297
71 | 2 | Hint, EnterHouse | hint 42, house 298
72 | 2 | Hint, EnterHouse | hint 43, house 299
73 | 2 | Hint, EnterHouse | hint 44, house 300
74 | 2 | Hint, EnterHouse | hint 45, house 301
75 | 2 | Hint, EnterHouse | hint 46, house 302
76 | 2 | Hint, EnterHouse | hint 47, house 303
77 | 2 | Hint, EnterHouse | hint 48, house 304
78 | 2 | Hint, EnterHouse | hint 49, house 305
79 | 2 | Hint, EnterHouse | hint 50, house 306
80 | 2 | Hint, EnterHouse | hint 51, house 307
81 | 2 | Hint, EnterHouse | hint 52, house 308
82 | 2 | Hint, EnterHouse | hint 53, house 309
83 | 2 | Hint, EnterHouse | hint 54, house 310
84 | 2 | Hint, EnterHouse | hint 55, house 311
85 | 2 | Hint, EnterHouse | hint 56, house 312
86 | 2 | Hint, EnterHouse | hint 57, house 313
87 | 2 | Hint, EnterHouse | hint 58, house 314
88 | 2 | Hint, EnterHouse | hint 59, house 315
89 | 2 | Hint, EnterHouse | hint 60, house 316
90 | 2 | Hint, EnterHouse | hint 61, house 317
91 | 2 | Hint, EnterHouse | hint 62, house 318
92 | 2 | Hint, EnterHouse | hint 63, house 319
93 | 2 | Hint, EnterHouse | hint 64, house 320
94 | 2 | Hint, EnterHouse | hint 65, house 321
95 | 2 | Hint, EnterHouse | hint 66, house 322
96 | 2 | Hint, EnterHouse | hint 67, house 323
97 | 2 | Hint, EnterHouse | hint 68, house 324
98 | 2 | Hint, EnterHouse | hint 69, house 325
99 | 2 | Hint, EnterHouse | hint 70, house 326
100 | 2 | Hint, EnterHouse | hint 71, house 327
101 | 2 | Hint, EnterHouse | hint 72, house 328
102 | 2 | Hint, EnterHouse | hint 73, house 329
103 | 2 | Hint, EnterHouse | hint 74, house 330
104 | 2 | Hint, EnterHouse | hint 75, house 331
105 | 2 | Hint, EnterHouse | hint 76, house 332
106 | 2 | Hint, EnterHouse | hint 77, house 333
107 | 2 | Hint, EnterHouse | hint 7, house 519
108 | 2 | Hint, EnterHouse | hint 8, house 520
109 | 2 | Hint, EnterHouse | hint 9, house 521
110 | 2 | Hint, EnterHouse | hint 10, house 522
111 | 2 | Hint, EnterHouse | hint 11, house 523
112 | 2 | Hint, EnterHouse | hint 12, house 524
113 | 2 | Hint, EnterHouse | hint 13, house 525
114 | 2 | Hint, EnterHouse | hint 14, house 526
115 | 2 | Hint, EnterHouse | hint 15, house 527
116 | 2 | Hint, EnterHouse | hint 16, house 528
117 | 2 | Hint, EnterHouse | hint 17, house 529
118 | 2 | Hint, EnterHouse | hint 18, house 530
119 | 2 | Hint, EnterHouse | hint 19, house 531
120 | 2 | Hint, OpenChest | hint 1, chest 1
121 | 2 | Hint, OpenChest | hint 1, chest 2
122 | 2 | Hint, StatusText | hint 17, status 17
123 | 2 | Hint, StatusText | hint 18, status 18
124 | 2 | Hint, StatusText | hint 19, status 19
125 | 2 | Hint, StatusText | hint 17, status 17
126 | 2 | Hint, StatusText | hint 20, status 20
127 | 2 | Hint, StatusText | hint 18, status 18
128 | 2 | Hint, StatusText | hint 21, status 21
129 | 2 | Hint, StatusText | hint 22, status 22
130 | 2 | Hint, StatusText | hint 23, status 23
131 | 2 | Hint, StatusText | hint 17, status 17
132 | 2 | Hint, StatusText | hint 24, status 24
133 | 2 | Hint, StatusText | hint 27, status 27
134 | 2 | Hint, StatusText | hint 24, status 24
135 | 2 | Hint, StatusText | hint 28, status 28
136 | 1 | StatusText | status 0
137 | 2 | Hint, StatusText | hint 17, status 17
138 | 2 | Hint, StatusText | hint 25, status 25
139 | 2 | Hint, StatusText | hint 26, status 26
150 | 3 | MoveToMap, Exit, EnterHouse | map D10.Blv, house 180
151 | 3 | MoveToMap, Exit, EnterHouse | map D14.Blv, house 184
152 | 3 | MoveToMap, Exit, EnterHouse | map T5.Blv, house 195
153 | 3 | MoveToMap, Exit, EnterHouse | map Oracle.Blv, house 170
161 | 12 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set ×2, OnRefillTimer | hint 2, BASE_MIGHT?15, M0?1, status 9, M0−1, BASE_MIGHT+2, status 3, AUTONOTES_BITS=30, M0=8
162 | 13 | Hint, Cmp, SummonMonsters ×4, Set ×2, StatusText ×2, Exit ×2, OnRefillTimer | hint 2, M4?1, pool 1 tier 3 ×2, M4=1, status 4, status 9, M4=0
163 | 11 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, Exit, OnRefillTimer | hint 5, M1?1, status 9, M1−1, HP+25, status 6, AUTONOTES_BITS=31, M1=30
164 | 3 | Hint, Set, StatusText | hint 7, COND_DRUNK=0, status 8
209 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?159, FLYING?0, spell 6
210 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?159, I?486, Q=159
211 | 3 | Hint, MoveToMap, EnterHouse | hint 157, map 0, house 158
212 | 4 | OnLoadMap, Cmp, Set, Exit | Q?178, Q=178
213 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 16, msg 15, Q=367, AUTONOTES_BITS=86
214 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?159
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 11, MONTH_IS?4, status 12, Q?206, Q=206, Q?211, Q=211, BASE_ACCURACY+10, status 13, BASE_ACCURACY+3, status 14

## OUTC3

Mire of the Damned · MapStats 9

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 6, house 6
3 | 3 | Hint, Exit, EnterHouse | hint 6, house 6
4 | 2 | Hint, EnterHouse | hint 19, house 19
5 | 3 | Hint, Exit, EnterHouse | hint 19, house 19
6 | 2 | Hint, EnterHouse | hint 34, house 34
7 | 3 | Hint, Exit, EnterHouse | hint 34, house 34
8 | 2 | Hint, EnterHouse | hint 52, house 52
9 | 3 | Hint, Exit, EnterHouse | hint 52, house 52
10 | 2 | Hint, EnterHouse | hint 102, house 102
11 | 3 | Hint, Exit, EnterHouse | hint 102, house 102
12 | 2 | Hint, EnterHouse | hint 103, house 103
13 | 3 | Hint, Exit, EnterHouse | hint 103, house 103
14 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 166, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 166
15 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 20, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 532
16 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 22, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 534
17 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 25, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 537
18 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 21, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 533
19 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 23, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 535
20 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 24, DAY_OF_YEAR_IS?196, DAY_OF_YEAR_IS?197, DAY_OF_YEAR_IS?198, DAY_OF_YEAR_IS?199, DAY_OF_YEAR_IS?200, DAY_OF_YEAR_IS?201, DAY_OF_YEAR_IS?202, DAY_OF_YEAR_IS?203, DAY_OF_YEAR_IS?204, DAY_OF_YEAR_IS?205, DAY_OF_YEAR_IS?206, DAY_OF_YEAR_IS?207, DAY_OF_YEAR_IS?208, DAY_OF_YEAR_IS?209, DAY_OF_YEAR_IS?210, DAY_OF_YEAR_IS?211, DAY_OF_YEAR_IS?212, DAY_OF_YEAR_IS?213, DAY_OF_YEAR_IS?214, DAY_OF_YEAR_IS?215, DAY_OF_YEAR_IS?216, DAY_OF_YEAR_IS?217, DAY_OF_YEAR_IS?218, DAY_OF_YEAR_IS?219, DAY_OF_YEAR_IS?220, DAY_OF_YEAR_IS?221, DAY_OF_YEAR_IS?222, DAY_OF_YEAR_IS?223, status 6, house 536
50 | 2 | Hint, EnterHouse | hint 78, house 334
51 | 2 | Hint, EnterHouse | hint 79, house 335
52 | 2 | Hint, EnterHouse | hint 80, house 336
53 | 2 | Hint, EnterHouse | hint 81, house 337
54 | 2 | Hint, EnterHouse | hint 82, house 338
55 | 2 | Hint, EnterHouse | hint 83, house 339
56 | 2 | Hint, EnterHouse | hint 84, house 340
57 | 2 | Hint, EnterHouse | hint 85, house 341
58 | 2 | Hint, EnterHouse | hint 86, house 342
59 | 2 | Hint, EnterHouse | hint 87, house 343
60 | 2 | Hint, EnterHouse | hint 88, house 344
61 | 2 | Hint, EnterHouse | hint 89, house 345
62 | 2 | Hint, EnterHouse | hint 90, house 346
63 | 2 | Hint, EnterHouse | hint 91, house 347
64 | 2 | Hint, EnterHouse | hint 92, house 348
65 | 2 | Hint, EnterHouse | hint 93, house 349
66 | 2 | Hint, EnterHouse | hint 94, house 350
67 | 2 | Hint, EnterHouse | hint 95, house 351
68 | 4 | Hint ×2, EnterHouse ×2 | hint 96, house 352, hint 97, house 353
70 | 2 | Hint, EnterHouse | hint 98, house 354
71 | 2 | Hint, EnterHouse | hint 99, house 355
72 | 2 | Hint, EnterHouse | hint 100, house 356
73 | 2 | Hint, EnterHouse | hint 101, house 357
74 | 2 | Hint, EnterHouse | hint 102, house 358
75 | 2 | Hint, EnterHouse | hint 103, house 359
76 | 2 | Hint, EnterHouse | hint 104, house 360
77 | 2 | Hint, OpenChest | hint 1, chest 1
78 | 2 | Hint, OpenChest | hint 1, chest 2
79 | 2 | Hint, OpenChest | hint 1, chest 3
90 | 3 | MoveToMap, Exit, EnterHouse | map D09.Blv, house 179
91 | 3 | MoveToMap, Exit, EnterHouse | map CD2.Blv, house 200
92 | 2 | Hint, EnterHouse | hint 78, house 78
93 | 2 | Hint, MoveToMap | hint 2, map ZDDB01.Blv
100 | 12 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set ×2, OnRefillTimer | hint 3, BASE_ENDURANCE?15, M4?1, status 5, M4−1, BASE_ENDURANCE+2, status 4, AUTONOTES_BITS=29, M4=8
210 | 8 | Cmp, Set, SummonMonsters ×5, Exit | M0?1, M0=1, pool 2 tier 3 ×4
220 | 6 | Cmp, Set ×2, SetFacetBitOutdoors ×2, Exit | M9?1, M9=1, M9=0
221 | 22 | Hint, Cmp ×7, Exit ×7, Subtract ×2, SetSprite, Set, MoveNPC ×2, GoTo | hint 12, I?452, I?453, I−452, Q=225, Q?223, Q?224, Q?222, Q?226, I−453
222 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?225
223 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 14, msg 13, Q=368, AUTONOTES_BITS=87
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 8, MONTH_IS?5, status 9, Q?206, Q=206, Q?212, Q=212, BASE_SPEED+10, status 10, BASE_SPEED+3, status 11

## OUTD1

Silver Cove · MapStats 10

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 10, house 10
3 | 3 | Hint, Exit, EnterHouse | hint 10, house 10
4 | 2 | Hint, EnterHouse | hint 22, house 22
5 | 3 | Hint, Exit, EnterHouse | hint 22, house 22
6 | 2 | Hint, EnterHouse | hint 32, house 32
7 | 3 | Hint, Exit, EnterHouse | hint 32, house 32
8 | 2 | Hint, EnterHouse | hint 44, house 44
9 | 3 | Hint, Exit, EnterHouse | hint 44, house 44
10 | 2 | Hint, EnterHouse | hint 53, house 53
11 | 3 | Hint, Exit, EnterHouse | hint 53, house 53
12 | 2 | Hint, EnterHouse | hint 61, house 61
13 | 2 | Hint, EnterHouse | hint 75, house 75
14 | 2 | Hint, EnterHouse | hint 81, house 81
15 | 3 | Hint, Exit, EnterHouse | hint 81, house 81
16 | 2 | Hint, EnterHouse | hint 91, house 91
17 | 2 | Hint, EnterHouse | hint 100, house 100
18 | 3 | Hint, Exit, EnterHouse | hint 100, house 100
19 | 2 | Hint, EnterHouse | hint 101, house 101
20 | 3 | Hint, Exit, EnterHouse | hint 101, house 101
21 | 2 | Hint, EnterHouse | hint 115, house 115
22 | 3 | Hint, Exit, EnterHouse | hint 115, house 115
23 | 2 | Hint, EnterHouse | hint 125, house 125
24 | 3 | Hint, Exit, EnterHouse | hint 125, house 125
25 | 2 | Hint, EnterHouse | hint 133, house 133
26 | 3 | Hint, Exit, EnterHouse | hint 133, house 133
27 | 2 | Hint, EnterHouse | hint 140, house 140
28 | 2 | Hint, Exit | hint 140
29 | 2 | Hint, EnterHouse | hint 143, house 143
30 | 3 | Hint, Exit, EnterHouse | hint 143, house 143
31 | 2 | Hint, EnterHouse | hint 150, house 150
32 | 2 | Hint, EnterHouse | hint 63, house 63
33 | 2 | Hint, EnterHouse | hint 166, house 166
34 | 3 | Hint, MoveToMap, EnterHouse | hint 161, map 0, house 162
35 | 2 | Hint, StatusText | hint 19, status 19
36 | 2 | Hint, StatusText | hint 20, status 20
50 | 2 | Hint, EnterHouse | hint 110, house 366
51 | 2 | Hint, EnterHouse | hint 111, house 367
52 | 2 | Hint, EnterHouse | hint 112, house 368
53 | 2 | Hint, EnterHouse | hint 113, house 369
54 | 2 | Hint, EnterHouse | hint 114, house 370
55 | 2 | Hint, EnterHouse | hint 115, house 371
56 | 2 | Hint, EnterHouse | hint 116, house 372
57 | 2 | Hint, EnterHouse | hint 117, house 373
58 | 2 | Hint, EnterHouse | hint 118, house 374
59 | 2 | Hint, EnterHouse | hint 119, house 375
60 | 2 | Hint, EnterHouse | hint 120, house 376
61 | 2 | Hint, EnterHouse | hint 121, house 377
62 | 2 | Hint, EnterHouse | hint 122, house 378
63 | 2 | Hint, EnterHouse | hint 123, house 379
64 | 2 | Hint, EnterHouse | hint 124, house 380
65 | 2 | Hint, EnterHouse | hint 125, house 381
66 | 2 | Hint, EnterHouse | hint 126, house 382
67 | 2 | Hint, EnterHouse | hint 127, house 383
68 | 2 | Hint, EnterHouse | hint 128, house 384
69 | 2 | Hint, EnterHouse | hint 129, house 385
70 | 2 | Hint, EnterHouse | hint 130, house 386
71 | 2 | Hint, EnterHouse | hint 131, house 387
72 | 2 | Hint, EnterHouse | hint 132, house 388
73 | 2 | Hint, EnterHouse | hint 133, house 389
74 | 2 | Hint, EnterHouse | hint 134, house 390
75 | 2 | Hint, EnterHouse | hint 135, house 391
76 | 2 | Hint, EnterHouse | hint 136, house 392
77 | 2 | Hint, EnterHouse | hint 137, house 393
78 | 2 | Hint, EnterHouse | hint 138, house 394
79 | 2 | Hint, EnterHouse | hint 139, house 395
80 | 2 | Hint, EnterHouse | hint 140, house 396
81 | 2 | Hint, EnterHouse | hint 141, house 397
82 | 2 | Hint, EnterHouse | hint 142, house 398
83 | 2 | Hint, EnterHouse | hint 143, house 399
84 | 2 | Hint, EnterHouse | hint 144, house 400
85 | 2 | Hint, EnterHouse | hint 145, house 401
86 | 2 | Hint, EnterHouse | hint 146, house 402
87 | 2 | Hint, EnterHouse | hint 147, house 403
88 | 2 | Hint, EnterHouse | hint 148, house 404
89 | 2 | Hint, EnterHouse | hint 149, house 405
90 | 2 | Hint, EnterHouse | hint 150, house 406
91 | 2 | Hint, EnterHouse | hint 151, house 407
92 | 2 | Hint, EnterHouse | hint 152, house 408
93 | 2 | Hint, EnterHouse | hint 153, house 409
94 | 2 | Hint, EnterHouse | hint 154, house 410
95 | 2 | Hint, EnterHouse | hint 155, house 411
100 | 2 | Hint, OpenChest | hint 2, chest 1
101 | 2 | Hint, OpenChest | hint 2, chest 2
102 | 2 | Hint, OpenChest | hint 2, chest 3
150 | 3 | MoveToMap, Exit, EnterHouse | map D12.Blv, house 182
151 | 3 | MoveToMap, Exit, EnterHouse | map D13.Blv, house 183
152 | 3 | MoveToMap, Exit, EnterHouse | map D16.Blv, house 186
161 | 9 | Hint, Cmp, Set ×3, StatusText ×2, Exit ×2 | hint 4, INTELLECT_BONUS?20, INTELLECT_BONUS=20, PERSONALITY_BONUS=20, status 5, AUTONOTES_BITS=25, status 11
162 | 11 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, Exit, OnRefillTimer | hint 6, M0?1, status 11, M0−1, SP+25, status 7, AUTONOTES_BITS=26, M0=20
163 | 3 | Hint, Set, StatusText | hint 6, COND_INSANE=0, status 8
164 | 12 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set ×2, OnRefillTimer | hint 6, BASE_ACCURACY?15, M1?1, status 11, M1−1, BASE_ACCURACY+2, status 9, AUTONOTES_BITS=27, M1=8
165 | 12 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set ×2, OnRefillTimer | hint 6, BASE_SPEED?15, M2?1, status 11, M2−1, BASE_SPEED+2, status 10, AUTONOTES_BITS=28, M2=8
209 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?158, FLYING?0, spell 6
210 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?158, I?486, Q=158
211 | 10 | Hint, Cmp ×6, Exit ×2, SpeakNPC | hint 1, Q?173, DAY_OF_YEAR_IS?76, DAY_OF_YEAR_IS?161, DAY_OF_YEAR_IS?247, DAY_OF_YEAR_IS?329, npc 305, Q?118
212 | 1 | MoveToMap | map 0
213 | 1 | MoveToMap | map 0
214 | 1 | MoveToMap | map 0
215 | 1 | MoveToMap | map 0
220 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, GiveItem, SetSprite, Exit, OnLoadMap | Q?310, CUR_MIGHT?60, status 3, Q=310, give 4
221 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, GiveItem, SetSprite, Exit, OnLoadMap | Q?311, CUR_MIGHT?60, status 3, Q=311, give 5
222 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, GiveItem, SetSprite, Exit, OnLoadMap | Q?312, CUR_MIGHT?100, status 3, Q=312, give 8
223 | 4 | OnLoadMap, Cmp, Set, Exit | Q?179, Q=179
224 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 18, msg 17, Q=369, AUTONOTES_BITS=88
226 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?158
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 13, MONTH_IS?2, status 14, Q?206, Q=206, Q?209, Q=209, BASE_PERSONALITY+10, status 15, BASE_PERSONALITY+3, status 16

## OUTD2

Bootleg Bay · MapStats 11

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 2, house 2
3 | 3 | Hint, Exit, EnterHouse | hint 2, house 2
4 | 2 | Hint, EnterHouse | hint 18, house 18
5 | 3 | Hint, Exit, EnterHouse | hint 18, house 18
6 | 2 | Hint, EnterHouse | hint 31, house 31
7 | 3 | Hint, Exit, EnterHouse | hint 31, house 31
8 | 2 | Hint, EnterHouse | hint 83, house 83
9 | 3 | Hint, Exit, EnterHouse | hint 83, house 83
10 | 2 | Hint, EnterHouse | hint 98, house 98
11 | 3 | Hint, Exit, EnterHouse | hint 98, house 98
12 | 2 | Hint, EnterHouse | hint 99, house 99
13 | 3 | Hint, Exit, EnterHouse | hint 99, house 99
14 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 166, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 166
15 | 2 | Hint, EnterHouse | hint 77, house 77
16 | 2 | Hint, EnterHouse | hint 67, house 67
17 | 2 | Hint, EnterHouse | hint 66, house 66
18 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 20, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 532
19 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 22, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 534
20 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 25, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 537
21 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 21, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 533
22 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 23, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 535
23 | 32 | Hint, Cmp ×28, StatusText, Exit, EnterHouse | hint 24, DAY_OF_YEAR_IS?308, DAY_OF_YEAR_IS?309, DAY_OF_YEAR_IS?310, DAY_OF_YEAR_IS?311, DAY_OF_YEAR_IS?312, DAY_OF_YEAR_IS?313, DAY_OF_YEAR_IS?314, DAY_OF_YEAR_IS?315, DAY_OF_YEAR_IS?316, DAY_OF_YEAR_IS?317, DAY_OF_YEAR_IS?318, DAY_OF_YEAR_IS?319, DAY_OF_YEAR_IS?320, DAY_OF_YEAR_IS?321, DAY_OF_YEAR_IS?322, DAY_OF_YEAR_IS?323, DAY_OF_YEAR_IS?324, DAY_OF_YEAR_IS?325, DAY_OF_YEAR_IS?326, DAY_OF_YEAR_IS?327, DAY_OF_YEAR_IS?328, DAY_OF_YEAR_IS?329, DAY_OF_YEAR_IS?330, DAY_OF_YEAR_IS?331, DAY_OF_YEAR_IS?332, DAY_OF_YEAR_IS?333, DAY_OF_YEAR_IS?334, DAY_OF_YEAR_IS?335, status 12, house 536
24 | 2 | Hint, StatusText | hint 21, status 21
25 | 2 | Hint, StatusText | hint 22, status 22
26 | 2 | Hint, StatusText | hint 23, status 23
50 | 2 | Hint, EnterHouse | hint 158, house 414
51 | 2 | Hint, EnterHouse | hint 159, house 415
52 | 2 | Hint, EnterHouse | hint 160, house 416
53 | 2 | Hint, EnterHouse | hint 161, house 417
54 | 2 | Hint, EnterHouse | hint 162, house 418
55 | 2 | Hint, EnterHouse | hint 163, house 419
56 | 2 | Hint, EnterHouse | hint 164, house 420
57 | 2 | Hint, EnterHouse | hint 165, house 421
58 | 2 | Hint, EnterHouse | hint 166, house 422
59 | 2 | Hint, EnterHouse | hint 167, house 423
60 | 2 | Hint, OpenChest | hint 4, chest 1
61 | 2 | Hint, OpenChest | hint 4, chest 2
62 | 2 | Hint, OpenChest | hint 4, chest 3
63 | 2 | Hint, OpenChest | hint 4, chest 4
64 | 2 | Hint, OpenChest | hint 4, chest 5
90 | 3 | MoveToMap, Exit, EnterHouse | map D04.Blv, house 174
91 | 4 | Hint, MoveToMap, Exit, EnterHouse | hint 5, map T2.Blv, house 192
92 | 4 | Hint, MoveToMap, Exit, EnterHouse | hint 5, map T4.Blv, house 194
93 | 4 | Hint, MoveToMap, Exit, EnterHouse | hint 5, map T3.Blv, house 193
94 | 2 | Hint, EnterHouse | hint 78, house 78
100 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 5, MIGHT_BONUS?20, MIGHT_BONUS=20, status 6, AUTONOTES_BITS=22, status 2
101 | 4 | Hint, DamagePlayer, Set, StatusText | hint 5, damage 40, COND_POISONED1=1, status 7
102 | 10 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set | hint 24, BASE_INTELLECT?15, M1?1, status 2, M1−1, BASE_INTELLECT+2, status 9, AUTONOTES_BITS=23
103 | 10 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, Set | hint 24, BASE_PERSONALITY?15, M2?1, status 2, M2−1, BASE_PERSONALITY+2, status 10, AUTONOTES_BITS=24
104 | 3 | OnRefillTimer, Set ×2 | M1=8, M2=8
122 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?226
219 | 2 | OnTimer, Set | M9=0
220 | 13 | Hint, Cmp ×2, GoTo ×2, SetNPCTopic, Set, Add ×3, StatusText ×2, Exit | hint 8, Q?111, Q=236, HAS_FULL_SP?0, SP+20, status 11, AUTONOTES_BITS+10, status 2
221 | 16 | Hint, Cmp ×5, Exit ×5, Subtract, SetSprite, Set, MoveNPC ×2 | hint 18, I?454, I−454, Q=226, Q?223, Q?224, Q?225, Q?222
223 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 20, msg 19, Q=370, AUTONOTES_BITS=89
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 14, MONTH_IS?0, status 15, Q?206, Q=206, Q?207, Q=207, BASE_MIGHT+10, status 16, BASE_MIGHT+3, status 17

## OUTD3

Castle Ironfist · MapStats 12

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 3, house 3
3 | 3 | Hint, Exit, EnterHouse | hint 3, house 3
4 | 2 | Hint, EnterHouse | hint 17, house 17
5 | 3 | Hint, Exit, EnterHouse | hint 17, house 17
6 | 2 | Hint, EnterHouse | hint 33, house 33
7 | 3 | Hint, Exit, EnterHouse | hint 33, house 33
8 | 2 | Hint, EnterHouse | hint 49, house 49
9 | 3 | Hint, Exit, EnterHouse | hint 49, house 49
10 | 2 | Hint, EnterHouse | hint 85, house 85
11 | 3 | Hint, Exit, EnterHouse | hint 85, house 85
12 | 2 | Hint, EnterHouse | hint 96, house 96
13 | 3 | Hint, Exit, EnterHouse | hint 96, house 96
14 | 2 | Hint, EnterHouse | hint 119, house 119
15 | 3 | Hint, Exit, EnterHouse | hint 119, house 119
16 | 2 | Hint, EnterHouse | hint 155, house 155
17 | 3 | Hint, Exit, EnterHouse | hint 155, house 155
18 | 2 | Hint, EnterHouse | hint 169, house 169
19 | 2 | Hint, EnterHouse | hint 76, house 76
40 | 3 | Hint, StatusText, Exit | hint 5, status 5
41 | 3 | Hint, StatusText, Exit | hint 4, status 4
42 | 5 | Hint, Cmp, EnterHouse ×2, Exit | hint 168, Q?177, house 168, house 554
43 | 20 | Hint, Cmp ×4, GoTo ×2, MoveNPC, Subtract ×2, SetMessage ×2, ForPlayer, Add, SetNPCTopic, SimpleMessage ×2, MoveToMap, EnterHouse, Exit | hint 153, Q?90, Q?95, NPC?13, NPC−13, Q−95, msg 13, XP+7500, map 0, house 154, msg 9
44 | 2 | Hint, EnterHouse | hint 58, house 58
45 | 2 | Hint, EnterHouse | hint 59, house 59
46 | 2 | Hint, EnterHouse | hint 4, house 4
47 | 3 | Hint, Exit, EnterHouse | hint 4, house 4
48 | 2 | Hint, EnterHouse | hint 21, house 21
49 | 3 | Hint, Exit, EnterHouse | hint 21, house 21
50 | 2 | Hint, EnterHouse | hint 97, house 97
51 | 3 | Hint, Exit, EnterHouse | hint 97, house 97
52 | 2 | Hint, EnterHouse | hint 127, house 127
53 | 3 | Hint, Exit, EnterHouse | hint 127, house 127
54 | 2 | Hint, EnterHouse | hint 129, house 129
55 | 3 | Hint, Exit, EnterHouse | hint 129, house 129
56 | 2 | Hint, EnterHouse | hint 131, house 131
57 | 3 | Hint, Exit, EnterHouse | hint 131, house 131
58 | 2 | Hint, EnterHouse | hint 168, house 424
59 | 2 | Hint, EnterHouse | hint 169, house 425
60 | 2 | Hint, EnterHouse | hint 170, house 426
61 | 2 | Hint, EnterHouse | hint 172, house 428
62 | 2 | Hint, EnterHouse | hint 173, house 429
63 | 2 | Hint, EnterHouse | hint 174, house 430
64 | 2 | Hint, EnterHouse | hint 175, house 431
65 | 2 | Hint, EnterHouse | hint 178, house 434
66 | 2 | Hint, EnterHouse | hint 179, house 435
67 | 2 | Hint, EnterHouse | hint 180, house 436
68 | 2 | Hint, EnterHouse | hint 181, house 437
69 | 2 | Hint, EnterHouse | hint 183, house 439
70 | 2 | Hint, EnterHouse | hint 184, house 440
71 | 4 | Hint ×2, EnterHouse ×2 | hint 171, house 427, hint 176, house 432
72 | 2 | Hint, EnterHouse | hint 177, house 433
73 | 2 | Hint, EnterHouse | hint 182, house 438
74 | 2 | Hint, EnterHouse | hint 185, house 441
75 | 2 | Hint, EnterHouse | hint 186, house 442
76 | 2 | Hint, OpenChest | hint 10, chest 2
77 | 2 | Hint, OpenChest | hint 10, chest 3
78 | 2 | Hint, OpenChest | hint 10, chest 4
79 | 2 | Hint, OpenChest | hint 10, chest 5
80 | 2 | Hint, OpenChest | hint 10, chest 6
81 | 2 | Hint, OpenChest | hint 10, chest 1
82 | 2 | Hint, EnterHouse | hint 146, house 146
83 | 2 | Hint, EnterHouse | hint 1, house 257
90 | 3 | MoveToMap, Exit, EnterHouse | map D03.Blv, house 173
91 | 3 | MoveToMap, Exit, EnterHouse | map D05.Blv, house 175
92 | 3 | MoveToMap, Exit, EnterHouse | map D06.Blv, house 176
93 | 3 | MoveToMap, Exit, EnterHouse | map D11.Blv, house 181
94 | 3 | MoveToMap, Exit, EnterHouse | map T1.Blv, house 191
97 | 2 | Hint, EnterHouse | hint 78, house 78
100 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 15, SPEED_BONUS?10, SPEED_BONUS=10, status 6, AUTONOTES_BITS=20, status 8
101 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 15, ACCURACY_BONUS?10, ACCURACY_BONUS=10, status 16, AUTONOTES_BITS=19, status 8
102 | 11 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, Exit, OnRefillTimer | hint 15, M24?1, status 8, M24−1, HP+10, status 17, AUTONOTES_BITS=21, M24=30
200 | 12 | OnTimer, Cmp ×2, Exit, SummonObject ×3, SummonMonsters ×4, Add | M1?8, M0?1, pool 1 tier 1 ×2, pool 1 tier 2 ×2, pool 3 tier 1 ×2, pool 3 tier 2 ×2, M1+1
201 | 3 | Hint, Set, MoveToMap | hint 3, M0=1, map 0
202 | 2 | Hint, Set | hint 3, M0=0
203 | 3 | Hint, SetSnow, MoveToMap | hint 3, map 0
210 | 19 | Cmp ×2, CastSpell ×2, SetMessage ×3, SimpleMessage ×3, Question ×2, MoveToMap, Exit ×2, SummonMonsters, GoTo, Subtract, Set | M4?0, spell 98, msg 7, msg 12, Gold?100, msg 11, map 0, pool 1 tier 2 ×5, Gold−100, M4=0
220 | 6 | Cmp, Set ×2, SetFacetBitOutdoors ×2, Exit | M9?1, M9=1, M9=0
221 | 6 | Cmp, Set ×2, SetFacetBitOutdoors ×2, Exit | M14?1, M14=1, M14=0
225 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, GiveItem, SetSprite, Exit, OnLoadMap | Q?303, CUR_MIGHT?40, status 14, Q=303, give 7
230 | 4 | Cmp, Add, Set, Exit | M19?1, I+208, M19=1
231 | 7 | Hint, Cmp ×2, Exit, Add, Set ×2 | hint 11, Q?305, Q?96, I+446, Q=305, Q=196
232 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 23, msg 22, Q=371, AUTONOTES_BITS=90
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 18, MONTH_IS?8, status 19, Q?206, Q=206, Q?215, Q=215, ELEC_RESISTANCE+10, status 20, ELEC_RESISTANCE+3, status 21

## OUTE1

Eel Infested Waters · MapStats 13

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, EnterHouse | hint 40, house 40
3 | 3 | Hint, Exit, EnterHouse | hint 40, house 40
4 | 2 | Hint, EnterHouse | hint 72, house 72
5 | 2 | Hint, EnterHouse | hint 94, house 94
6 | 3 | Hint, Exit, EnterHouse | hint 94, house 94
7 | 2 | Hint, EnterHouse | hint 95, house 95
8 | 3 | Hint, Exit, EnterHouse | hint 95, house 95
9 | 2 | Hint, EnterHouse | hint 65, house 65
10 | 2 | Hint, EnterHouse | hint 64, house 64
50 | 2 | Hint, EnterHouse | hint 188, house 444
51 | 2 | Hint, EnterHouse | hint 189, house 445
52 | 2 | Hint, EnterHouse | hint 190, house 446
53 | 2 | Hint, EnterHouse | hint 191, house 447
54 | 2 | Hint, EnterHouse | hint 192, house 448
55 | 2 | Hint, EnterHouse | hint 193, house 449
56 | 2 | Hint, EnterHouse | hint 194, house 450
57 | 2 | Hint, EnterHouse | hint 195, house 451
58 | 1 | OpenChest | chest 1
59 | 1 | OpenChest | chest 2
90 | 3 | MoveToMap, Exit, EnterHouse | map CD1.Blv, house 199
100 | 11 | Hint, Cmp, Set ×5, StatusText ×2, Exit ×2 | hint 5, FIRE_RESISTANCE_BONUS?20, FIRE_RESISTANCE_BONUS=20, ELEC_RESISTANCE_BONUS=20, COLD_RESISTANCE_BONUS=20, POISON_RESISTANCE_BONUS=20, status 3, AUTONOTES_BITS=17, status 2
101 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 5, MAGIC_RESISTANCE_BONUS?20, MAGIC_RESISTANCE_BONUS=20, status 4, AUTONOTES_BITS=18, status 2
226 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, Add, SetSprite, Exit, OnLoadMap | Q?313, CUR_MIGHT?200, status 1, Q=313, I+403
227 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 12, msg 11, Q=372, AUTONOTES_BITS=91
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 7, MONTH_IS?10, status 8, Q?206, Q=206, Q?217, Q=217, POISON_RESISTANCE+10, status 9, POISON_RESISTANCE+3, status 10

## OUTE2

Misty Islands · MapStats 14

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, Exit | hint 1
2 | 3 | Hint, MazeInfo, EnterHouse | hint 5, house 5
3 | 3 | Hint, Exit, EnterHouse | hint 5, house 5
4 | 2 | Hint, EnterHouse | hint 16, house 16
5 | 3 | Hint, Exit, EnterHouse | hint 16, house 16
6 | 2 | Hint, EnterHouse | hint 30, house 30
7 | 2 | Hint, Exit | hint 30
8 | 2 | Hint, EnterHouse | hint 43, house 43
9 | 3 | Hint, Exit, EnterHouse | hint 43, house 43
10 | 2 | Hint, EnterHouse | hint 60, house 60
11 | 2 | Hint, EnterHouse | hint 86, house 86
12 | 3 | Hint, Exit, EnterHouse | hint 86, house 86
13 | 2 | Hint, EnterHouse | hint 90, house 90
14 | 2 | Hint, EnterHouse | hint 74, house 74
15 | 2 | Hint, EnterHouse | hint 93, house 93
16 | 3 | Hint, Exit, EnterHouse | hint 93, house 93
17 | 2 | Hint, EnterHouse | hint 114, house 114
18 | 3 | Hint, Exit, EnterHouse | hint 114, house 114
19 | 2 | Hint, EnterHouse | hint 119, house 119
20 | 3 | Hint, Exit, EnterHouse | hint 119, house 119
21 | 2 | Hint, EnterHouse | hint 121, house 121
22 | 3 | Hint, Exit, EnterHouse | hint 121, house 121
23 | 2 | Hint, EnterHouse | hint 123, house 123
24 | 3 | Hint, Exit, EnterHouse | hint 123, house 123
25 | 2 | Hint, EnterHouse | hint 142, house 142
26 | 3 | Hint, Exit, EnterHouse | hint 142, house 142
27 | 2 | Hint, EnterHouse | hint 148, house 148
28 | 3 | Hint, Exit, EnterHouse | hint 148, house 148
29 | 3 | Hint, Exit, EnterHouse | hint 90, house 90
30 | 3 | Hint, MoveToMap, EnterHouse | hint 110, map 0, house 156
31 | 2 | Hint, Exit | hint 13
50 | 2 | Hint, EnterHouse | hint 199, house 455
51 | 2 | Hint, EnterHouse | hint 200, house 456
52 | 2 | Hint, EnterHouse | hint 201, house 457
53 | 2 | Hint, EnterHouse | hint 202, house 458
54 | 2 | Hint, EnterHouse | hint 203, house 459
55 | 2 | Hint, EnterHouse | hint 204, house 460
56 | 2 | Hint, EnterHouse | hint 205, house 461
57 | 2 | Hint, EnterHouse | hint 206, house 462
58 | 2 | Hint, EnterHouse | hint 207, house 463
59 | 2 | Hint, EnterHouse | hint 208, house 464
60 | 2 | Hint, EnterHouse | hint 26, house 538
61 | 5 | Hint, EnterHouse, Cmp, Set, Exit | hint 27, house 539, Q?301, Q=301
62 | 2 | Hint, EnterHouse | hint 28, house 540
75 | 2 | Hint, OpenChest | hint 3, chest 1
76 | 2 | Hint, OpenChest | hint 3, chest 2
77 | 2 | Hint, OpenChest | hint 3, chest 3
78 | 2 | Hint, OpenChest | hint 3, chest 4
79 | 2 | Hint, OpenChest | hint 3, chest 5
90 | 3 | MoveToMap, Exit, EnterHouse | map D07.Blv, house 177
91 | 3 | Cmp, Exit, MoveToMap | Q?301, map 0
92 | 1 | MoveToMap | map 0
101 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M0?1, M0=1, FOOD+1, status 1, status 2
102 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M1?1, M1=1, FOOD+1, status 1, status 2
103 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M2?1, M2=1, FOOD+1, status 1, status 2
104 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M3?1, M3=1, FOOD+1, status 1, status 2
105 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M4?1, M4=1, FOOD+1, status 1, status 2
106 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M5?1, M5=1, FOOD+1, status 1, status 2
107 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M6?1, M6=1, FOOD+1, status 1, status 2
108 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 1, M7?1, M7=1, FOOD+1, status 1, status 2
109 | 11 | Hint, Cmp, StatusText ×2, Exit ×2, Subtract, Add, Set ×2, OnRefillTimer | hint 5, M9?1, status 7, M9−1, SP+10, status 8, AUTONOTES_BITS=11, M9=20
110 | 9 | Hint, Cmp, Set ×3, StatusText ×2, Exit ×2 | hint 5, INTELLECT_BONUS?10, INTELLECT_BONUS=10, PERSONALITY_BONUS=10, status 9, AUTONOTES_BITS=13, status 7
111 | 11 | Hint, Cmp, Set ×5, StatusText ×2, Exit ×2 | hint 5, FIRE_RESISTANCE_BONUS?5, FIRE_RESISTANCE_BONUS=5, ELEC_RESISTANCE_BONUS=5, COLD_RESISTANCE_BONUS=5, POISON_RESISTANCE_BONUS=5, status 10, AUTONOTES_BITS=14, status 7
112 | 8 | Hint, Cmp, Set ×2, StatusText ×2, Exit ×2 | hint 4, LUCK_BONUS?20, LUCK_BONUS=20, status 11, AUTONOTES_BITS=12, status 7
113 | 4 | Hint, DamagePlayer, Set, StatusText | hint 6, damage 20, COND_POISONED1=1, status 12
114 | 2 | Hint, StatusText | hint 6, status 7
210 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?157, FLYING?0, spell 6
211 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?157, I?486, Q=157
212 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 20, msg 19, Q=373, AUTONOTES_BITS=92
213 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?157
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 15, MONTH_IS?1, status 16, Q?206, Q=206, Q?208, Q=208, BASE_INTELLECT+10, status 17, BASE_INTELLECT+3, status 18

## OUTE3

New Sorpigal · MapStats 15

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, Exit | hint 2
3 | 2 | Hint, EnterHouse | hint 69, house 69
4 | 3 | Hint, Exit, EnterHouse | hint 69, house 69
5 | 2 | Hint, EnterHouse | hint 15, house 15
6 | 3 | Hint, Exit, EnterHouse | hint 15, house 15
7 | 2 | Hint, EnterHouse | hint 113, house 113
8 | 3 | Hint, Exit, EnterHouse | hint 113, house 113
9 | 2 | Hint, EnterHouse | hint 42, house 42
10 | 3 | Hint, Exit, EnterHouse | hint 42, house 42
11 | 2 | Hint, EnterHouse | hint 92, house 92
12 | 3 | Hint, Exit, EnterHouse | hint 92, house 92
13 | 2 | Hint, EnterHouse | hint 29, house 29
14 | 3 | Hint, Exit, EnterHouse | hint 29, house 29
15 | 2 | Hint, EnterHouse | hint 48, house 48
16 | 3 | Hint, Exit, EnterHouse | hint 48, house 48
17 | 2 | Hint, EnterHouse | hint 1, house 1
18 | 3 | Hint, Exit, EnterHouse | hint 1, house 1
19 | 2 | Hint, EnterHouse | hint 141, house 141
20 | 3 | Hint, Exit, EnterHouse | hint 141, house 141
21 | 2 | Hint, EnterHouse | hint 137, house 137
22 | 3 | Hint, Exit, EnterHouse | hint 137, house 137
23 | 2 | Hint, EnterHouse | hint 79, house 79
24 | 3 | Hint, Exit, EnterHouse | hint 79, house 79
25 | 2 | Hint, EnterHouse | hint 139, house 139
26 | 3 | Hint, Exit, EnterHouse | hint 139, house 139
27 | 2 | Hint, EnterHouse | hint 147, house 147
28 | 2 | Hint, EnterHouse | hint 89, house 89
29 | 2 | Hint, EnterHouse | hint 57, house 57
50 | 2 | Hint, EnterHouse | hint 209, house 465
51 | 2 | Hint, EnterHouse | hint 210, house 466
52 | 2 | Hint, EnterHouse | hint 211, house 467
53 | 2 | Hint, EnterHouse | hint 212, house 468
54 | 2 | Hint, EnterHouse | hint 213, house 469
55 | 2 | Hint, EnterHouse | hint 221, house 477
56 | 2 | Hint, EnterHouse | hint 222, house 478
57 | 2 | Hint, EnterHouse | hint 224, house 480
58 | 2 | Hint, EnterHouse | hint 225, house 481
59 | 2 | Hint, EnterHouse | hint 226, house 482
60 | 2 | Hint, EnterHouse | hint 227, house 483
61 | 2 | Hint, EnterHouse | hint 228, house 484
62 | 2 | Hint, EnterHouse | hint 229, house 485
63 | 2 | Hint, EnterHouse | hint 230, house 486
64 | 2 | Hint, EnterHouse | hint 231, house 487
65 | 2 | Hint, EnterHouse | hint 214, house 470
66 | 2 | Hint, EnterHouse | hint 215, house 471
67 | 2 | Hint, EnterHouse | hint 216, house 472
68 | 2 | Hint, EnterHouse | hint 217, house 473
69 | 2 | Hint, EnterHouse | hint 218, house 474
70 | 2 | Hint, EnterHouse | hint 219, house 475
71 | 2 | Hint, EnterHouse | hint 220, house 476
75 | 2 | Hint, OpenChest | hint 6, chest 1
76 | 2 | Hint, OpenChest | hint 6, chest 2
77 | 2 | Hint, OpenChest | hint 6, chest 3
78 | 2 | Hint, OpenChest | hint 6, chest 4
79 | 2 | Hint, OpenChest | hint 6, chest 5
80 | 2 | Hint, OpenChest | hint 6, chest 6
81 | 2 | Hint, OpenChest | hint 6, chest 7
82 | 2 | Hint, OpenChest | hint 6, chest 8
83 | 2 | Hint, OpenChest | hint 6, chest 9
84 | 2 | Hint, OpenChest | hint 6, chest 10
85 | 2 | Hint, OpenChest | hint 6, chest 11
86 | 2 | Hint, OpenChest | hint 6, chest 12
87 | 2 | Hint, OpenChest | hint 6, chest 13
88 | 2 | Hint, OpenChest | hint 6, chest 14
89 | 2 | Hint, OpenChest | hint 6, chest 15
90 | 2 | Hint, OpenChest | hint 6, chest 16
91 | 2 | Hint, OpenChest | hint 17, chest 17
92 | 2 | Hint, OpenChest | hint 6, chest 18
101 | 10 | Cmp ×2, ForPlayer, StatusText, Exit ×2, Subtract, Set, MoveToMap, EnterHouse | Q?300, I?489, status 18, I−489, Q=300, map D01.blv, house 171
102 | 3 | MoveToMap, Exit, EnterHouse | map D02.blv, house 172
103 | 3 | MoveToMap, Exit, EnterHouse | map D18.Blv, house 188
104 | 1 | MoveToMap | map OutB3.Odm
109 | 10 | Hint, Cmp ×2, Add ×2, GoTo, StatusText, Exit, OnRefillTimer, Set | hint 10, M69?1, Gold?1, M69+1, Gold+100, status 8, M69=0
110 | 11 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, Add, OnRefillTimer, Set | hint 10, BASE_LUCK?15, M70?1, status 8, M70−1, BASE_LUCK+2, status 20, M70=8
111 | 11 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit ×2, OnLoadMap | hint 13, M9?1, M9=1, FOOD+1, status 12, status 13
112 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M10?1, M10=1, FOOD+1, status 12, status 13
113 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M11?1, M11=1, FOOD+1, status 12, status 13
114 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M12?1, M12=1, FOOD+1, status 12, status 13
115 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M13?1, M13=1, FOOD+1, status 12, status 13
116 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M14?1, M14=1, FOOD+1, status 12, status 13
117 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M15?1, M15=1, FOOD+1, status 12, status 13
118 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M16?1, M16=1, FOOD+1, status 12, status 13
119 | 10 | Hint, Cmp ×2, Set, Add, StatusText ×2, SetSprite, Exit, OnLoadMap | hint 13, M17?1, M17=1, FOOD+1, status 12, status 13
130 | 3 | OnRefillTimer, Set ×2 | M49=30, M50=30
131 | 8 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set | hint 7, M49?1, status 8, M49−1, HP+5, status 14, AUTONOTES_BITS=1
140 | 8 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set | hint 7, M50?1, status 8, M50−1, SP+5, status 15, AUTONOTES_BITS=2
150 | 9 | Hint, Cmp, Set, StatusText ×2, Add ×2, GoTo, Exit | hint 7, MIGHT_BONUS?10, MIGHT_BONUS=10, status 16, AUTONOTES_BITS+3, status 8
210 | 33 | Hint, Cmp ×7, Exit ×7, Subtract ×6, SetMessage ×6, SimpleMessage ×6 | hint 10, Gold?10000, Gold?5000, Gold?1000, Gold?500, Gold?100, Gold?50, Gold?40, Gold−1000, msg 9, Gold−500, Gold−100, Gold−50, Gold−10, Gold−5
220 | 7 | PlaySound, SummonObject ×6 | —
221 | 4 | Cmp, Set, SummonMonsters, Exit | M51?1, M51=1, pool 1 tier 1 ×4
222 | 11 | Cmp, Set, SummonMonsters ×8, Exit | M52?1, M52=1, pool 2 tier 3 ×5, pool 1 tier 3 ×5
225 | 4 | Cmp, Add, Set, Exit | M59?1, I+220, M59=1
226 | 11 | Cmp ×3, FaceExpression, StatusText, GoTo, Set, Add, SetSprite, Exit, OnLoadMap | Q?302, CUR_MIGHT?25, status 19, Q=302, I+6
230 | 5 | OnTimer, Cmp ×2, Exit, CastSpell | Q?156, FLYING?0, spell 6
231 | 6 | ForPlayer, Cmp ×2, Exit, Set, SetTextureOutdoors | Q?156, I?486, Q=156
232 | 4 | OnLoadMap, Cmp, Exit, SetTextureOutdoors | Q?156
240 | 5 | Hint, SetMessage, SimpleMessage, Set ×2 | hint 28, msg 27, AUTONOTES_BITS=93, Q=374
261 | 15 | Hint, Cmp ×3, StatusText ×3, Exit ×2, Set ×2, ForPlayer ×2, Add ×2 | hint 23, MONTH_IS?6, status 24, Q?206, Q=206, Q?213, Q=213, BASE_LUCK+10, status 25, BASE_LUCK+3, status 26
