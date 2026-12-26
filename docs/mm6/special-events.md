# Castles, endgame and special maps

[MM6 guide](README.md) · [Evidence and method](evidence.md)

[Area totals](maps.md) · [Opcode reference](opcodes.md) · [Interpreter requirements](events.md)

Every event ID in these files is listed once. Use the record count to catch decoder losses. The operation column counts source opcodes, including non-executable metadata. Operands identify fixtures to inspect. Branches may be mutually exclusive and the operation counts do not give execution order. Q = quest bit, I = inventory ID, A = award, M = map variable. Compare ?, add +, subtract −, set =. Text IDs are local to the file. Coordinates and full instruction sequences remain in the installation.

[CD1](#cd1) · [CD2](#cd2) · [CD3](#cd3) · [SEWER](#sewer) · [PYRAMID](#pyramid) · [ORACLE](#oracle) · [SCI-FI](#sci-fi) · [HIVE](#hive) · [ZARENA](#zarena) · [ZDDB01](#zddb01) · [ZDDB02](#zddb02) · [ZDDB03](#zddb03) · [ZDDB04](#zddb04) · [ZDDB05](#zddb05) · [ZDDB06](#zddb06) · [ZDDB07](#zddb07) · [ZDDB08](#zddb08) · [ZDDB09](#zddb09) · [ZDDB10](#zddb10) · [ZDTL01](#zdtl01) · [ZDTL02](#zdtl02) · [ZDWJ01](#zdwj01) · [ZDWJ02](#zdwj02) · [ZNWC](#znwc)

## CD1

Castle Alamos · MapStats 44

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 6 | Hint, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 1, I?569, status 5, I−569, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 6 | Hint, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 1, I?568, status 5, I−568, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 1 | MoveToMap | map 0
14 | 1 | MoveToMap | map 0
18 | 4 | Cmp, SummonMonsters, Add, Exit | M0?5, pool 3 tier 3 ×5, M0+1
30 | 2 | Hint, OpenChest | hint 3, chest 0
31 | 3 | Hint, SetDoorState ×2 | hint 2, door 31, door 32
33 | 2 | Hint, StatusText | hint 1, status 6
35 | 1 | SetDoorState | door 35
41 | 2 | Hint, OpenChest | hint 3, chest 1
42 | 2 | Hint, OpenChest | hint 3, chest 2
43 | 2 | Hint, OpenChest | hint 3, chest 3
44 | 2 | Hint, OpenChest | hint 3, chest 4
45 | 2 | Hint, OpenChest | hint 3, chest 5
47 | 4 | Hint, Cmp, Exit, MoveToMap | hint 20, Q?54, map OutD1.Odm
51 | 2 | Hint, OpenChest | hint 3, chest 6
52 | 2 | Hint, OpenChest | hint 3, chest 7
53 | 2 | Hint, OpenChest | hint 3, chest 8
54 | 2 | Hint, OpenChest | hint 3, chest 9
55 | 2 | Hint, OpenChest | hint 3, chest 10
56 | 2 | Hint, OpenChest | hint 3, chest 11
57 | 2 | Hint, OpenChest | hint 3, chest 12
58 | 2 | Hint, OpenChest | hint 3, chest 13
59 | 7 | Hint, Cmp, Set ×2, SetSprite, Add, Exit | hint 4, Q?54, Q=54, I+551, Q=192
60 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?54
61 | 2 | Hint, MoveToMap | hint 4, map OutE1.odm
62 | 2 | Hint, SetDoorState | hint 1, door 2
63 | 2 | Hint, SetDoorState | hint 1, door 3
64 | 4 | Hint, Set, SetMessage, SimpleMessage | hint 8, M1=1, msg 9
65 | 4 | Hint, Set, SetMessage, SimpleMessage | hint 8, M2=1, msg 10
66 | 4 | Hint, Set, SetMessage, SimpleMessage | hint 8, M3=1, msg 11
67 | 4 | Hint, Set, SetMessage, SimpleMessage | hint 8, M4=1, msg 12
68 | 4 | Hint, Set, SetMessage, SimpleMessage | hint 8, M5=1, msg 13
69 | 25 | Cmp ×6, SetMessage ×2, Question ×2, StatusText ×4, MoveToMap ×2, Exit ×3, GoTo ×4, Set ×2 | M6?1, M1?1, msg 21, status 17, map 0, M2?1, M3?1, M4?1, M5?1, status 18, M6=1, status 19
70 | 2 | OnTimer, CastSpell | spell 6

## CD2

Castle Darkmoor · MapStats 45

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 1 | CastSpell | spell 90
3 | 1 | CastSpell | spell 32
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, OpenChest | hint 3, chest 0
19 | 4 | CastSpell ×4 | spell 6
20 | 2 | Hint, CastSpell | hint 5, spell 90
21 | 4 | CastSpell ×3, Exit | spell 28
22 | 3 | CastSpell ×3 | spell 28
23 | 1 | CastSpell | spell 6
24 | 1 | CastSpell | spell 6
25 | 6 | CastSpell ×6 | spell 6
26 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
27 | 12 | CastSpell ×12 | spell 6
28 | 5 | Cmp, MoveToMap, Exit, SetDoorState, StatusText | M0?1, map 0, door 10, status 9
29 | 5 | Cmp, MoveToMap, Exit, SetDoorState, StatusText | M0?1, map 0, door 10, status 9
30 | 5 | Cmp, MoveToMap, Exit, SetDoorState, StatusText | M0?1, map 0, door 10, status 9
31 | 5 | Cmp, MoveToMap, Exit, SetDoorState, StatusText | M0?1, map 0, door 10, status 9
32 | 5 | Cmp, MoveToMap, Exit, SetDoorState, StatusText | M0?1, map 0, door 10, status 9
33 | 9 | Cmp ×2, MoveToMap, Exit ×2, Add, SetFacetBit ×2, StatusText | M1?1, map 0, M1?2, M1+1, status 9
34 | 8 | Hint, Cmp, StatusText ×2, Add, SetTexture, Exit ×2 | hint 11, Q?9, status 13, Q+9, status 12
35 | 10 | Cmp ×2, SummonObject ×2, Exit ×2, Add, SetFacetBit ×2, StatusText | M1?1, M1?2, M1+1, status 9
36 | 10 | Cmp ×2, SummonObject ×2, Exit ×2, Add, SetFacetBit ×2, StatusText | M1?1, M1?2, M1+1, status 9
37 | 9 | Cmp ×2, MoveToMap, Exit ×2, Add, SetFacetBit ×2, StatusText | M1?1, map 0, M1?2, M1+1, status 9
38 | 4 | Cmp, MoveToMap ×2, Exit | M2?1, map 0
39 | 4 | Cmp, MoveToMap ×2, Exit | M2?1, map 0
40 | 4 | Cmp, MoveToMap ×2, Exit | M2?1, map 0
41 | 4 | Cmp, MoveToMap ×2, Exit | M2?1, map 0
42 | 4 | Cmp, MoveToMap ×2, Exit | M2?1, map 0
43 | 1 | MoveToMap | map 0
44 | 1 | MoveToMap | map 0
45 | 22 | Hint, Cmp, Set ×2, SetMessage, SimpleMessage, SetTexture ×10, SetFacetBit ×5, Exit | hint 4, M2?1, M2=1, msg 10, M2=0
46 | 12 | CastSpell ×12 | spell 6
47 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
48 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
49 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
50 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
51 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
52 | 3 | Cmp, SummonMonsters, Exit | Q?9, pool 1 tier 2 ×3
53 | 4 | Hint, SetMessage, SimpleMessage, SetDoorState | hint 4, msg 7, door 13
54 | 22 | Hint, Cmp, Set ×2, SetDoorState ×2, SetTexture ×10, SetFacetBit ×5, Exit | hint 8, M0?1, M0=1, door 14, M0=0
55 | 4 | Hint, SetMessage, SimpleMessage, SetDoorState | hint 4, msg 7, door 11
56 | 22 | Hint, Cmp, SetDoorState ×2, Set ×2, SetTexture ×10, SetFacetBit ×5, Exit | hint 4, M1?1, door 12, M1=1, door 14, M1=0
57 | 9 | Hint, ForPlayer ×2, Cmp ×2, SetSprite, Add, Set, Exit | hint 14, Q?102, I?552, I+552, Q=193
58 | 34 | OnLoadMap, ForPlayer, Cmp ×7, GoTo ×5, SetSprite, SetTexture ×16, Exit, SetFacetBit ×2 | Q?102, I?552, M2?1, M0?1, M1?1, Q?9
59 | 2 | Hint, StatusText | hint 15, status 16
60 | 1 | MoveToMap | map OutC3.Odm
61 | 8 | Hint, Cmp, SetMessage, Question, Exit, Set, GiveItem, Subtract | hint 18, M9?1, msg 20, M9=1, give 0, Rep−200
62 | 8 | Hint, Cmp, SetMessage, Question, Exit, Set, GiveItem, Subtract | hint 18, M10?1, msg 20, M10=1, give 0, Rep−200
63 | 8 | Hint, Cmp, SetMessage, Question, Exit, Set, GiveItem, Subtract | hint 18, M11?1, msg 20, M11=1, give 0, Rep−200
64 | 6 | Cmp, ForPlayer, Set, Add, StatusText, Exit | M12?1, M12=1, SPts+20, status 19

## CD3

Castle Kriegspire · MapStats 46

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 11 | Hint, Cmp ×2, SetMessage, Question, StatusText ×2, Exit ×2, Subtract, MoveToMap | hint 8, Q?340, msg 9, status 13, Gold?50000, Gold−50000, map 0
15 | 1 | MoveToMap | map 0
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 1 | SetDoorState | door 18
19 | 2 | Hint, MoveToMap | hint 35, map OutB1.Odm
20 | 15 | Cmp, SummonMonsters ×12, Set, Exit | M1?1, pool 1 tier 1 ×1, pool 1 tier 2 ×1, pool 1 tier 3 ×1, M1=1
21 | 15 | Cmp, SummonMonsters ×12, Set, Exit | M2?1, pool 2 tier 1 ×1, pool 2 tier 2 ×1, pool 2 tier 3 ×1, M2=1
22 | 15 | Cmp, SummonMonsters ×12, Set, Exit | M3?1, pool 1 tier 1 ×1, pool 1 tier 2 ×1, pool 1 tier 3 ×1, pool 2 tier 1 ×1, pool 2 tier 2 ×1, pool 2 tier 3 ×1, M3=1
23 | 7 | Cmp, SummonMonsters ×4, Set, Exit | M4?1, pool 3 tier 1 ×1, pool 3 tier 2 ×1, pool 3 tier 3 ×1, M4=1
24 | 4 | Cmp, Set, Add, Exit | M5?1, M5=1, Gold+15000
25 | 4 | Cmp, Set, Add, Exit | M6?1, M6=1, Gold+15000
26 | 5 | Hint, Cmp, Add, Set, Exit | hint 16, M8?1, I+545, M8=1
27 | 14 | Hint, SetMessage, Question, StatusText ×2, Exit ×2, Cmp, Subtract ×2, ForPlayer, Set, Add ×2 | hint 14, msg 15, status 13, Gold?10000, Gold−10000, COND_MAIN=0, HAS_FULL_HP+0, HAS_FULL_SP+0, Rep−500
31 | 3 | Hint, SetDoorState ×2 | hint 1, door 31, door 32
41 | 2 | Hint, OpenChest | hint 2, chest 1
42 | 8 | Hint, Cmp ×2, OpenChest ×2, Set ×2, Exit | hint 2, M0?1, Q?299, chest 2, Q=299, M0=1, chest 9
43 | 2 | Hint, OpenChest | hint 2, chest 3
44 | 2 | Hint, OpenChest | hint 2, chest 4
45 | 2 | Hint, OpenChest | hint 2, chest 5
46 | 1 | MoveToMap | map 0
49 | 2 | Hint, OpenChest | hint 2, chest 6
50 | 2 | Hint, OpenChest | hint 2, chest 7
58 | 2 | Hint, StatusText | hint 1, status 3
59 | 3 | Hint, Set, SetDoorState | hint 37, M7=1, door 19
60 | 4 | Cmp, Exit, SetDoorState ×2 | M7?1, door 33, door 34
61 | 1 | MoveToMap | map 0
62 | 10 | Hint, ForPlayer ×2, Cmp ×2, SetSprite, Add, Set ×2, Exit | hint 38, Q?104, I?553, I+553, Q=104, Q=194
63 | 6 | OnLoadMap, ForPlayer, Cmp ×2, Exit, SetSprite | Q?104, I?553

## SEWER

Free Haven Sewer · MapStats 47

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 1 | SetDoorState | door 6
7 | 1 | SetDoorState | door 7
8 | 7 | Cmp ×2, GoTo, SpeakNPC, Set ×2, Exit | Q?170, Q?98, npc 17, NPC=17, Q=170
9 | 3 | Hint, SetSprite, SetLight | hint 7
10 | 2 | Hint, OpenChest | hint 3, chest 0
11 | 2 | Hint, OpenChest | hint 4, chest 1
12 | 26 | Hint, Cmp ×2, Add ×8, StatusText ×4, Set, Exit ×7, RandomGoTo ×2, DamagePlayer | hint 5, M3?1, I+578, status 9, M3=1, M0?12, M0+1, M0+2, GOLD_ADD_RANDOM+2000, GOLD_ADD_RANDOM+1000, damage 30, status 10
13 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 1, I?578, status 11, door 8, I−578
14 | 2 | Hint, OpenChest | hint 3, chest 2
15 | 2 | Hint, OpenChest | hint 3, chest 3
16 | 2 | Hint, OpenChest | hint 3, chest 4
17 | 2 | Hint, OpenChest | hint 3, chest 5
18 | 2 | Hint, OpenChest | hint 3, chest 6
19 | 10 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set ×2, OnRefillTimer | hint 16, M2?1, status 15, M2−1, HP+10, status 14, AUTONOTES_BITS=96, M2=20
20 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
21 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
22 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
23 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
24 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
25 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
26 | 2 | Hint, SetDoorState | hint 1, door 9
27 | 4 | Hint, Cmp, Exit, SetDoorState | hint 13, Q?176, door 21
28 | 3 | Cmp, Exit, MoveToMap | Q?176, map t6.blv
30 | 5 | Hint, Cmp, Add ×2, Exit | hint 5, M5?4, M5+1, I+163
31 | 5 | Hint, Cmp, Add ×2, Exit | hint 5, M6?4, M6+1, I+164
32 | 5 | Hint, Cmp, Add ×2, Exit | hint 5, M7?4, M7+1, I+165
33 | 5 | Hint, Cmp, Add ×2, Exit | hint 5, M8?4, M8+1, I+166
34 | 7 | OnTimer, CastSpell ×6 | spell 90

## PYRAMID

Tomb of VARN · MapStats 48

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 21 | Hint, MazeInfo, Set ×2, Cmp ×2, Exit ×3, StatusText ×3, Subtract ×4, FaceExpression ×2, SetMessage, Question, SetDoorState | hint 21, M0=0, I?537, M27?1, status 46, HP−25, msg 42, status 45, HP−5, M15=1, I−537, Q−231, door 1, status 15
2 | 2 | Hint, SetDoorState | hint 22, door 2
3 | 9 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, SetDoorState | hint 23, I?575, status 7, CUR_MIGHT?35, status 12, I−575, door 3
4 | 2 | Hint, SetDoorState | hint 22, door 4
5 | 2 | Hint, SetDoorState | hint 19, door 5
6 | 2 | Hint, SetDoorState | hint 22, door 6
7 | 2 | Hint, SetDoorState | hint 22, door 7
8 | 4 | Hint, SetDoorState, StatusText, DamagePlayer | hint 24, door 8, status 3, damage 200
9 | 4 | Hint, SetDoorState, StatusText, DamagePlayer | hint 24, door 9, status 3, damage 200
10 | 2 | Hint, SetDoorState | hint 22, door 10
11 | 6 | Hint, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 25, I?573, status 7, I−573, door 11
12 | 26 | OnTimer, Cmp ×2, Exit ×8, ForPlayer, RandomGoTo, DamagePlayer ×6, StatusText ×7 | M0?1, I?466, damage 5, status 4, status 10, status 13, status 14, status 18
13 | 2 | Hint, Set | hint 26, M0=0
14 | 37 | OnTimer, Cmp ×4, Set ×3, GoTo ×2, StatusText ×2, SetLight ×22, Exit ×2, Add | M2?1, M2=1, M3?1, status 47, M2=0, M3+1, status 48, M3?3, M3=0
15 | 1 | SetDoorState | door 15
16 | 5 | Hint, Cmp, StatusText, Exit, SetDoorState | hint 22, CUR_MIGHT?25, status 12, door 16
17 | 2 | Hint, MoveToMap | hint 31, map OutB3.Odm
18 | 2 | Hint, MoveToMap | hint 31, map OutB3.Odm
19 | 2 | Hint, Exit | hint 30
20 | 1 | SetDoorState | door 16
21 | 23 | Hint, Set ×3, Cmp ×5, Exit ×2, SetMessage, Question, StatusText, FaceExpression, Subtract ×3, GoTo ×4, ForPlayer | hint 26, M0=0, I?538, msg 32, status 45, HP−5, M11?1, M12?1, M13?1, M14?1, M27=1, M10=1, I−538, Q−229
22 | 23 | Hint, Set ×3, Cmp ×5, Exit ×2, SetMessage, Question, StatusText, FaceExpression, Subtract ×3, GoTo ×4, ForPlayer | hint 26, M0=0, I?539, msg 34, status 45, HP−5, M10?1, M12?1, M13?1, M14?1, M27=1, M11=1, I−539, Q−232
23 | 23 | Hint, Set ×3, Cmp ×5, Exit ×2, SetMessage, Question, StatusText, FaceExpression, Subtract ×3, GoTo ×4, ForPlayer | hint 26, M0=0, I?540, msg 36, status 45, HP−5, M11?1, M10?1, M13?1, M14?1, M27=1, M12=1, I−540, Q−234
24 | 23 | Hint, Set ×3, Cmp ×5, Exit ×2, SetMessage, Question, StatusText, FaceExpression, Subtract ×3, GoTo ×4, ForPlayer | hint 26, M0=0, I?541, msg 38, status 45, HP−5, M11?1, M12?1, M10?1, M14?1, M27=1, M13=1, I−541, Q−233
25 | 23 | Hint, Set ×3, Cmp ×5, Exit ×2, SetMessage, Question, StatusText, FaceExpression, Subtract ×3, GoTo ×4, ForPlayer | hint 26, M0=0, I?542, msg 40, status 45, HP−5, M11?1, M12?1, M13?1, M10?1, M27=1, M14=1, I−542, Q−230
26 | 6 | Hint, Cmp, Set ×2, Add, Exit | hint 49, M25?1, Q=234, I+540, M25=1
27 | 6 | Hint, Cmp, Set ×2, Add, Exit | hint 49, M26?1, Q=233, I+541, M26=1
28 | 1 | Set | M3=1
29 | 3 | Hint, SetDoorState ×2 | hint 24, door 38, door 37
30 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState ×2 | hint 22, CUR_MIGHT?20, status 12, door 35, door 36
31 | 10 | Hint, Cmp ×2, StatusText ×2, Exit ×2, Subtract, SetDoorState ×2 | hint 9, I?574, status 7, CUR_MIGHT?25, status 12, I−574, door 32, door 31
32 | 3 | Hint, SetDoorState ×2 | hint 24, door 33, door 34
33 | 2 | MoveToMap, SetDoorState | map 0, door 33
35 | 5 | Hint, Cmp, Exit, SetDoorState ×2 | hint 28, M15?1, door 39, door 40
41 | 13 | Hint, Cmp ×3, StatusText, Exit ×2, Subtract, Set ×3, OpenChest ×2 | hint 29, M28?1, Q?42, I?577, status 11, I−577, M28=1, chest 1, Q=42, Q=195, chest 6
42 | 3 | Hint, OpenChest, Set | hint 29, chest 2, Q=229
43 | 9 | Hint, Cmp ×2, StatusText, Exit, Subtract, Set ×2, OpenChest | hint 29, M49?1, I?576, status 11, I−576, M49=1, chest 3, Q=230
44 | 3 | Hint, OpenChest, Set | hint 29, chest 4, Q=231
45 | 3 | Hint, OpenChest, Set | hint 29, chest 5, Q=232
46 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 1
47 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 2
48 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 6
49 | 2 | Hint, OpenChest | hint 29, chest 6
51 | 1 | Set | M0=1
52 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 20
53 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 27
54 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 16
55 | 3 | Hint, SetMessage, SimpleMessage | hint 5, msg 17
56 | 2 | OnRefillTimer, Set | M0=0
57 | 1 | Set | M3=0
60 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M29?1, M29=1, I+308
61 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M30?1, M30=1, I+309
62 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M31?1, M31=1, I+310
63 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M32?1, M32=1, I+319
64 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M33?1, M33=1, I+320
65 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M34?1, M34=1, I+321
66 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M35?1, M35=1, I+330
67 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M36?1, M36=1, I+331
68 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M37?1, M37=1, I+332
69 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M38?1, M38=1, I+341
70 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M39?1, M39=1, I+342
71 | 5 | Hint, Cmp, Set, Add, Exit | hint 51, M40?1, M40=1, I+343
72 | 3 | Hint, SetMessage, SimpleMessage | hint 52, msg 53
73 | 3 | Hint, SetMessage, SimpleMessage | hint 52, msg 54

## ORACLE

Oracle of Enroth · MapStats 49

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 8 | Hint, MazeInfo, Cmp ×2, Exit ×2, SetDoorState, StatusText | hint 5, M6?1, M0?1, door 1, status 12
2 | 14 | Cmp, SetDoorState ×2, SetLight ×8, Set ×2, Exit | M5?1, door 2, M5=1, M5=0
3 | 2 | Hint, EnterHouse | hint 6, house 170
4 | 1 | SetDoorState | door 2
5 | 50 | Cmp ×14, Exit ×7, ForPlayer, StatusText ×3, Subtract ×8, Set ×8, GoTo ×4, SetSprite, SetLight, Add, SetNPCTopic ×2 | M6?1, Q?280, I?550, I?551, I?552, I?553, status 9, status 10, Q?100, I−550, Q=100, Q−191, Q=280, Q?101, I−551, Q=101, Q−192, Q?102, I−552, Q=102, Q−193, Q?103, I−553, Q=103, Q−194, XP+100000, status 11
6 | 4 | Cmp, Exit, SetTexture, Set | M6?1, M0=1
7 | 6 | Cmp ×2, Exit ×2, SetTexture, Set | M6?1, M0?1, M0=0
8 | 17 | Cmp, Exit, SetLight ×15 | M6?1
9 | 17 | Cmp, Exit, SetLight ×15 | M6?1
10 | 22 | Cmp ×2, Exit ×2, SetLight ×16, Set ×2 | M6?1, M1?1, M1=1, M1=0
11 | 22 | Cmp ×2, Exit ×2, SetLight ×16, Set ×2 | M6?1, M2?1, M2=1, M2=0
12 | 22 | Cmp ×2, Exit ×2, SetLight ×16, Set ×2 | M6?1, M3?1, M3=1, M3=0
13 | 18 | Cmp ×2, Exit ×2, SetLight ×12, Set ×2 | M6?1, M4?1, M4=1, M4=0
14 | 29 | Hint, Cmp, SetLight ×22, Set ×2, StatusText ×2, Exit | hint 5, M6?1, M6=1, status 7, status 8, M6=0
15 | 50 | Cmp ×14, Exit ×7, ForPlayer, StatusText ×3, Subtract ×8, Set ×8, GoTo ×4, SetSprite, SetLight, Add, SetNPCTopic ×2 | M6?1, Q?281, I?550, I?551, I?552, I?553, status 9, status 10, Q?100, I−550, Q=100, Q−191, Q=281, Q?101, I−551, Q=101, Q−192, Q?102, I−552, Q=102, Q−193, Q?103, I−553, Q=103, Q−194, XP+100000, status 11
16 | 50 | Cmp ×14, Exit ×7, ForPlayer, StatusText ×3, Subtract ×8, Set ×8, GoTo ×4, SetSprite, SetLight, Add, SetNPCTopic ×2 | M6?1, Q?282, I?550, I?551, I?552, I?553, status 9, status 10, Q?100, I−550, Q=100, Q−191, Q=282, Q?101, I−551, Q=101, Q−192, Q?102, I−552, Q=102, Q−193, Q?103, I−553, Q=103, Q−194, XP+100000, status 11
17 | 50 | Cmp ×14, Exit ×7, ForPlayer, StatusText ×3, Subtract ×8, Set ×8, GoTo ×4, SetSprite, SetLight, Add, SetNPCTopic ×2 | M6?1, Q?283, I?550, I?551, I?552, I?553, status 9, status 10, Q?100, I−550, Q=100, Q−191, Q=283, Q?101, I−551, Q=101, Q−192, Q?102, I−552, Q=102, Q−193, Q?103, I−553, Q=103, Q−194, XP+100000, status 11
50 | 2 | Hint, MoveToMap | hint 2, map OutC2.Odm
51 | 13 | OnLoadMap, Cmp ×4, Exit, SetSprite ×4, GoTo ×3 | Q?280, Q?281, Q?282, Q?283

## SCI-FI

Control Center · MapStats 50

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, StatusText | hint 1, status 5
2 | 5 | Hint, SetDoorState ×4 | hint 1, door 2, door 3, door 15, door 16
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 4 | Hint, SetDoorState ×3 | hint 1, door 7, door 8, door 9
8 | 4 | Hint, SetDoorState ×3 | hint 1, door 8, door 7, door 9
9 | 4 | Hint, SetDoorState ×3 | hint 1, door 9, door 8, door 7
10 | 3 | Hint, SetDoorState ×2 | hint 1, door 10, door 11
11 | 3 | Hint, SetDoorState ×2 | hint 1, door 10, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 5 | Hint, SetDoorState ×4 | hint 1, door 15, door 16, door 2, door 3
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 2 | Hint, SetDoorState | hint 1, door 20
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 2 | Hint, SetDoorState | hint 1, door 23
24 | 3 | Hint, SetDoorState ×2 | hint 1, door 24, door 25
25 | 2 | Hint, SetDoorState | hint 1, door 25
26 | 3 | Hint, SetDoorState ×2 | hint 1, door 26, door 1
27 | 3 | Hint, SetDoorState ×2 | hint 1, door 27, door 28
28 | 3 | Hint, SetDoorState ×2 | hint 1, door 28, door 27
29 | 2 | Hint, OpenChest | hint 2, chest 0
30 | 2 | Hint, OpenChest | hint 2, chest 1
31 | 2 | Hint, OpenChest | hint 2, chest 2
32 | 2 | Hint, OpenChest | hint 2, chest 3
33 | 2 | Hint, OpenChest | hint 2, chest 4
34 | 4 | Hint, OpenChest, ForPlayer, Set | hint 2, chest 5, A=61
35 | 2 | Hint, OpenChest | hint 2, chest 6
36 | 2 | Hint, OpenChest | hint 2, chest 7
37 | 2 | Hint, OpenChest | hint 2, chest 8
38 | 5 | SetLight ×5 | —
39 | 15 | SetLight ×15 | —
40 | 10 | SetLight ×10 | —
41 | 8 | SetLight ×8 | —
42 | 8 | SetLight ×8 | —
43 | 3 | SetLight ×3 | —
44 | 2 | SetLight ×2 | —
45 | 5 | SetLight ×5 | —
46 | 20 | SetLight ×20 | —
47 | 26 | SetLight ×25, CastSpell | spell 15
48 | 18 | SetLight ×18 | —
49 | 16 | SetLight ×16 | —
50 | 11 | SetLight ×11 | —
51 | 5 | SetLight ×5 | —
52 | 2 | SetLight ×2 | —
53 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 11
54 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 12
55 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 13
56 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 14
57 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 15
58 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 16
59 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 17
60 | 4 | Hint, SetTexture, SetMessage, SimpleMessage | hint 3, msg 18
61 | 8 | Hint, SetTexture, Cmp, ForPlayer, Set ×2, SetMessage, SimpleMessage | hint 3, Q?276, SKILL_BLASTER=1, Q=276, msg 19
62 | 2 | StatusText, DamagePlayer | status 4, damage 200
63 | 2 | StatusText, DamagePlayer | status 4, damage 200
64 | 2 | StatusText, DamagePlayer | status 4, damage 200
65 | 2 | Hint, OpenChest | hint 2, chest 9
66 | 2 | Hint, OpenChest | hint 2, chest 10
67 | 2 | Hint, OpenChest | hint 2, chest 11
68 | 2 | Hint, OpenChest | hint 2, chest 12
69 | 2 | Hint, OpenChest | hint 2, chest 13
70 | 2 | Hint, MoveToMap | hint 7, map Oracle.Blv
71 | 2 | OnTimer, CastSpell | spell 15

## HIVE

The Hive · MapStats 51

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 1, I?570, status 25, door 6, I−570
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
16 | 5 | Hint, MoveToMap, SetDoorState, Set, StatusText | hint 9, map 0, door 16, M0=0, status 8
17 | 5 | Cmp ×2, StatusText, Set, Exit | M21?1, M0?1, status 6, M0=0
19 | 4 | Cmp ×2, Set, Exit | M21?1, M0?1, M0=1
21 | 2 | Hint, StatusText | hint 1, status 3
22 | 1 | Set | M3=0
23 | 3 | Hint, StatusText, Add | hint 17, status 18, HP+20
27 | 1 | SetDoorState | door 43
28 | 2 | Hint, SetDoorState | hint 1, door 28
29 | 1 | Set | M0=0
31 | 3 | Hint, SetDoorState ×2 | hint 9, door 31, door 32
33 | 2 | SetDoorState ×2 | door 35, door 36
34 | 3 | Hint, SetDoorState ×2 | hint 9, door 37, door 38
36 | 3 | Hint, SetDoorState ×2 | hint 9, door 41, door 43
38 | 1 | SetDoorState | door 42
39 | 2 | SetDoorState ×2 | door 45, door 46
41 | 2 | Hint, OpenChest | hint 2, chest 1
42 | 3 | Hint, OpenChest, Set | hint 2, chest 2, M10=1
43 | 2 | Hint, OpenChest | hint 2, chest 3
44 | 2 | Hint, OpenChest | hint 2, chest 4
45 | 2 | Hint, OpenChest | hint 2, chest 5
48 | 2 | Hint, MoveToMap | hint 27, map OutA1.Odm
50 | 3 | Hint, SetDoorState, Set | hint 9, door 50, M21=1
51 | 5 | OnTimer, Cmp, Exit, StatusText, Set | M20?1, status 7, M20=0
54 | 9 | OnTimer, Cmp ×2, Exit ×2, StatusText, DamagePlayer, Set ×2 | M19?1, status 5, M1?1, damage 20, M20=1, M19=0
56 | 2 | Hint, Set | hint 15, M1=1
57 | 5 | OnTimer, Cmp, Exit, StatusText, Set | M0?1, status 4, M19=1
58 | 1 | Set | M1=0
60 | 13 | Hint, Cmp ×2, StatusText, Exit ×2, ForPlayer, EnterHouse ×2, Set ×2, Subtract ×2 | hint 27, Q?202, status 25, I?544, house 601, Q=237, Q−198, I−544, A=36, house 600
100 | 8 | OnLoadMap, Cmp, Exit, SetDoorState ×5 | Q?180, door 28, door 30, door 51, door 52, door 53

## ZARENA

The Arena · MapStats 52

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, MoveToMap | hint 1, map OutD3.Odm
5 | 1 | SpeakNPC | npc 307

## ZDDB01

Dragon's Lair · MapStats 53

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, MoveToMap | hint 1, map OutC3.Odm

## ZDDB02

pending · MapStats 54

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 1, M0?1, status 2, FOOD+10, M0+1, status 8
2 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M1?2, status 6, HP+5, M1+1, status 9
3 | 2 | Hint, StatusText | hint 7, status 10
4 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M2?4, status 4, COND_DRUNK+5, M2+1, status 11

## ZDDB03

pending · MapStats 55

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 1, M0?1, status 2, FOOD+10, M0+1, status 8
2 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M1?2, status 6, HP+5, M1+1, status 9
3 | 2 | Hint, StatusText | hint 7, status 10
4 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M2?4, status 4, COND_DRUNK+5, M2+1, status 11

## ZDDB04

pending · MapStats 56

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 5 | Hint, Cmp, Add, StatusText, Exit | hint 1, M0?1, M0+1, status 2
2 | 2 | Hint, OpenChest | hint 3, chest 1
3 | 2 | Hint, OpenChest | hint 3, chest 0

## ZDDB05

pending · MapStats 57

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 4 | Cmp, StatusText, Add, Exit | M0?1, status 5, M0+1
2 | 6 | Cmp, StatusText, DamagePlayer, MoveToMap, Set, Exit | M1?1, status 3, damage 8, map 0, M2=1
3 | 7 | Hint, Cmp, Exit, StatusText, SetSprite ×2, Set | hint 1, M2?1, status 2, M1=1
4 | 3 | Hint, SetTexture, SetDoorState | hint 7, door 1
5 | 2 | Hint, OpenChest | hint 9, chest 0
6 | 8 | Cmp ×2, Exit, SetMessage, SimpleMessage, ForPlayer, Add ×2 | M3?1, M1?1, msg 6, XP+500, M3+1

## ZDDB06

pending · MapStats 58

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | OnLoadMap, StatusText | status 2
2 | 3 | OnTimer, StatusText, FaceExpression | status 1
3 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M0?6, status 13, HP+2, M0+1, status 14
4 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M1?6, status 13, HP+2, M1+1, status 14
5 | 2 | Hint, StatusText | hint 2, status 15
6 | 13 | Hint, Cmp ×2, StatusText ×3, SetDoorState ×2, DamagePlayer, Set, Exit ×2, FaceExpression | hint 7, M2?1, status 8, door 2, door 1, SPEED_BONUS?25, damage 15, M2=1, status 16, status 12
7 | 12 | Hint, Cmp, RandomGoTo, StatusText ×3, Add ×2, GoTo, DamagePlayer, Exit, SetTexture | hint 5, M3?4, status 9, GOLD_ADD_RANDOM+350, status 10, damage 18, M3+1, status 11
8 | 12 | Hint, Cmp, RandomGoTo, StatusText ×3, Add ×2, GoTo, DamagePlayer, Exit, SetTexture | hint 5, M4?4, status 9, GOLD_ADD_RANDOM+350, status 10, damage 18, M4+1, status 11
9 | 12 | Hint, Cmp, RandomGoTo, StatusText ×3, Add ×2, GoTo, DamagePlayer, Exit, SetTexture | hint 5, M5?4, status 9, GOLD_ADD_RANDOM+350, status 10, damage 18, M5+1, status 11
10 | 2 | Hint, StatusText | hint 17, status 18
11 | 9 | Cmp ×2, StatusText ×2, FaceExpression ×2, Add, DamagePlayer, Exit | M6?1, status 19, M6+1, SPEED_BONUS?25, damage 8, status 12
12 | 9 | Cmp ×2, StatusText ×2, FaceExpression ×2, Add, DamagePlayer, Exit | M7?1, status 19, M7+1, SPEED_BONUS?25, damage 8, status 12

## ZDDB07

pending · MapStats 59

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 4 | Cmp, StatusText, Add, Exit | M0?1, status 1, M0+1
2 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 2, M1?4, status 3, FIRE_RESISTANCE_BONUS+40, M1+1, status 8
3 | 35 | Hint, Cmp, StatusText ×2, GoTo, Exit, SetTexture, CastSpell, DamagePlayer, SetSprite ×24, Set ×2 | hint 4, M2?1, status 5, status 9, spell 6, damage 20, M2=1, M3=1
5 | 5 | Cmp, StatusText, DamagePlayer, MoveToMap, Exit | M3?1, status 7, damage 8, map 0
6 | 5 | Cmp, StatusText, DamagePlayer, MoveToMap, Exit | M3?1, status 7, damage 8, map 0
7 | 5 | Cmp, StatusText, DamagePlayer, MoveToMap, Exit | M3?1, status 7, damage 8, map 0
8 | 2 | StatusText, DamagePlayer | status 6, damage 15
9 | 4 | Cmp, StatusText, Add, Exit | M4?1, status 11, M4+1
10 | 7 | Cmp, SetMessage, SimpleMessage, ForPlayer, Add ×2, Exit | M5?1, msg 12, XP+750, M5+1

## ZDDB08

pending · MapStats 60

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | Hint, StatusText | hint 1, status 2
2 | 2 | Hint, StatusText | hint 5, status 6
3 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M0?1, status 8, Gold+300, M0=1
4 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M1?1, status 8, Gold+300, M1=1
5 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M2?1, status 8, Gold+300, M2=1
6 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M3?1, status 8, Gold+300, M3=1
7 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M4?1, status 8, Gold+300, M4=1
8 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M5?1, status 8, Gold+300, M5=1
9 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M6?1, status 8, Gold+300, M6=1
10 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M7?1, status 8, Gold+300, M7=1
11 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M8?1, status 8, Gold+300, M8=1
12 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M9?1, status 8, Gold+300, M9=1
13 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M10?1, status 8, Gold+300, M10=1
14 | 101 | Hint, Set ×13, Cmp ×25, GoTo ×12, SetMessage ×12, Add ×24, SimpleMessage ×12, StatusText, Exit | hint 3, M24=0, M0?1, M12?1, msg 9, Gold+200, M12+1, M24=1, M1?1, M13?1, M13+1, M2?1, M14?1, M14+1, M3?1, M15?1, M15+1, M4?1, M16?1, M16+1, M5?1, M17?1, M17+1, M6?1, M18?1, M18+1, M7?1, M19?1, M19+1, M8?1, M20?1, M20+1, M9?1, M21?1, M21+1, M10?1, M22?1, Gold+100, M22+1, M11?1, M23?1, M23+1, M24?1, status 4
15 | 3 | Hint, StatusText, DamagePlayer | hint 7, status 11, damage 2
16 | 4 | Cmp, StatusText, Add, Exit | M25?1, status 10, M25+1
17 | 3 | Hint, StatusText, CastSpell | hint 13, status 12, spell 46
18 | 2 | Hint, StatusText | hint 14, status 15
19 | 7 | Hint, Cmp, StatusText, Add, Set, SetSprite, Exit | hint 7, M11?1, status 8, Gold+300, M11=1

## ZDDB09

pending · MapStats 61

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | Hint, MoveToMap | hint 1, map OutD3.Odm
5 | 1 | SpeakNPC | npc 307

## ZDDB10

pending · MapStats 62

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 4 | Hint, StatusText, SetDoorState ×2 | hint 1, status 2, door 1, door 3
2 | 4 | Hint, StatusText, SetDoorState ×2 | hint 1, status 2, door 2, door 4
3 | 2 | Hint, StatusText | hint 4, status 5
4 | 2 | Hint, SetDoorState | hint 6, door 5
6 | 7 | Hint, Cmp, StatusText, SetTexture, SetDoorState, Add, Exit | hint 1, M5?1, status 12, door 6, M5+1
8 | 2 | Hint, DamagePlayer | hint 14, damage 10
9 | 4 | Hint, SetMessage, SimpleMessage, Add | hint 19, msg 18, COND_AFRAID+1
10 | 3 | Hint, StatusText, Add | hint 19, status 18, COND_AFRAID+2
11 | 3 | Hint, StatusText, Add | hint 19, status 18, COND_AFRAID+2
12 | 2 | Hint, OpenChest | hint 22, chest 0
13 | 2 | Hint, OpenChest | hint 22, chest 1
14 | 2 | SetDoorState ×2 | door 7, door 8
19 | 4 | Hint, StatusText, ForPlayer, Add | hint 14, status 27, COND_CURSED+1
20 | 2 | Hint, StatusText | hint 28, status 29
21 | 11 | Hint, Cmp, SetDoorState ×5, Set ×2, Add, Exit | hint 36, M19?2, door 10, door 11, door 9, M19=0, M18=0, M16+1, door 12
22 | 11 | Hint, Cmp ×2, Add, SetDoorState ×4, Exit, Set ×2 | hint 36, M16?1, M18?1, M19+1, door 10, door 9, door 11, M16=0, M18=0
23 | 11 | Hint, Cmp, SetDoorState ×4, Add ×2, Set ×2, Exit | hint 36, M19?1, door 9, door 10, door 11, M18+1, M19=0, M16=0, M19+1
25 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M22?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M22+1
26 | 17 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, SimpleMessage, Exit | hint 39, M23?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M23+1
27 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M24?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M24+1
28 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M25?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+800, M25+1
29 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M26?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M26+1
30 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M27?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M27+1
31 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M28?1, status 30, GOLD_ADD_RANDOM+300, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M28+1
32 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M29?1, status 30, GOLD_ADD_RANDOM+500, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+900, M29+1
33 | 16 | Hint, Cmp, RandomGoTo, StatusText ×4, Add ×4, GoTo ×3, DamagePlayer, Exit | hint 39, M30?1, status 30, GOLD_ADD_RANDOM+400, status 31, damage 10, status 32, AGE_BONUS+5, status 33, XP+400, M30+1
34 | 6 | Hint, Cmp, StatusText, Add ×2, Exit | hint 34, M31?1, status 35, GOLD_ADD_RANDOM+300, M31+1
35 | 3 | Hint, StatusText, Add | hint 40, status 41, COND_AFRAID+1
37 | 2 | StatusText, MoveToMap | status 42, map 0
38 | 3 | Hint, StatusText, SimpleMessage | hint 6, status 43
39 | 6 | Hint, Cmp, StatusText, Add ×2, Exit | hint 44, M39?1, status 45, FOOD+5, M39+1
40 | 6 | Hint, Cmp, StatusText, Add ×2, Exit | hint 44, M40?1, status 45, FOOD+5, M40+1
41 | 6 | Hint, Cmp, StatusText, Add ×2, Exit | hint 44, M41?1, status 45, FOOD+5, M41+1
42 | 2 | Hint, StatusText | hint 6, status 43
43 | 3 | Hint, SetMessage, SimpleMessage | hint 6, msg 46

## ZDTL01

pending · MapStats 63

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | Hint, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 3, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, OpenChest | hint 2, chest 1
6 | 2 | Hint, OpenChest | hint 4, chest 0

## ZDTL02

pending · MapStats 64

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | Hint, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, Exit | hint 2

## ZDWJ01

pending · MapStats 65

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | SetDoorState ×2 | door 1, door 3
2 | 2 | SetDoorState ×2 | door 2, door 4
3 | 2 | SetDoorState ×2 | door 1, door 3
5 | 2 | Hint, OpenChest | hint 1, chest 2
6 | 2 | Hint, OpenChest | hint 1, chest 3

## ZDWJ02

Devil Outpost · MapStats 66

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, MoveToMap | hint 2, map OutB1.Odm

## ZNWC

New World Computing · MapStats 67

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 4 | Hint, SetDoorState ×3 | hint 1, door 7, door 8, door 41
8 | 4 | Hint, SetDoorState ×3 | hint 1, door 8, door 7, door 9
9 | 4 | Hint, SetDoorState ×3 | hint 1, door 9, door 8, door 11
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 5 | Hint, SetDoorState ×4 | hint 1, door 11, door 12, door 9, door 17
12 | 5 | Hint, SetDoorState ×4 | hint 1, door 12, door 17, door 11
13 | 3 | Hint, SetDoorState ×2 | hint 1, door 13, door 17
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
17 | 4 | Hint, SetDoorState ×3 | hint 1, door 17, door 12, door 18
18 | 4 | Hint, SetDoorState ×3 | hint 1, door 18, door 17, door 19
19 | 5 | Hint, SetDoorState ×4 | hint 1, door 19, door 18, door 20, door 17
20 | 5 | Hint, SetDoorState ×4 | hint 1, door 20, door 19, door 21, door 17
21 | 5 | Hint, SetDoorState ×4 | hint 1, door 21, door 20, door 22, door 17
22 | 5 | Hint, SetDoorState ×4 | hint 1, door 22, door 21, door 23, door 17
23 | 4 | Hint, SetDoorState ×3 | hint 1, door 23, door 22, door 24
24 | 4 | Hint, SetDoorState ×3 | hint 1, door 24, door 23, door 25
25 | 4 | Hint, SetDoorState ×3 | hint 1, door 25, door 24, door 26
26 | 4 | Hint, SetDoorState ×3 | hint 1, door 26, door 25, door 27
27 | 4 | Hint, SetDoorState ×3 | hint 1, door 27, door 28, door 26
28 | 4 | Hint, SetDoorState ×3 | hint 1, door 28, door 27, door 29
29 | 4 | Hint, SetDoorState ×3 | hint 1, door 29, door 28, door 30
30 | 4 | Hint, SetDoorState ×3 | hint 1, door 30, door 31, door 29
31 | 4 | Hint, SetDoorState ×3 | hint 1, door 31, door 30, door 32
32 | 4 | Hint, SetDoorState ×3 | hint 1, door 32, door 31, door 33
33 | 4 | Hint, SetDoorState ×3 | hint 1, door 33, door 34, door 32
34 | 4 | Hint, SetDoorState ×3 | hint 1, door 34, door 38, door 33
35 | 2 | Hint, SetDoorState | hint 1, door 35
36 | 2 | Hint, SetDoorState | hint 1, door 36
37 | 2 | Hint, SetDoorState | hint 1, door 37
38 | 4 | Hint, SetDoorState ×3 | hint 1, door 38, door 39, door 34
39 | 2 | Hint, SetDoorState | hint 1, door 39
40 | 4 | Hint, SetDoorState ×3 | hint 1, door 40, door 39, door 41
41 | 4 | Hint, SetDoorState ×3 | hint 1, door 41, door 7, door 40
42 | 3 | Hint, SetDoorState ×2 | hint 2, door 42, door 16
44 | 3 | Hint, SetDoorState ×2 | hint 1, door 44, door 43
45 | 2 | Hint, SetDoorState | hint 1, door 45
46 | 2 | Hint, SetDoorState | hint 1, door 46
47 | 2 | Hint, SetDoorState | hint 1, door 47
48 | 2 | Hint, SetDoorState | hint 1, door 48
49 | 2 | Hint, SetDoorState | hint 1, door 49
50 | 2 | Hint, SetDoorState | hint 1, door 50
51 | 2 | Hint, SetDoorState | hint 1, door 51
52 | 2 | Hint, SetDoorState | hint 1, door 52
53 | 2 | Hint, SetDoorState | hint 1, door 53
54 | 2 | Hint, SetDoorState | hint 1, door 54
55 | 2 | Hint, SetDoorState | hint 1, door 55
56 | 2 | Hint, SetDoorState | hint 1, door 56
57 | 2 | Hint, SetDoorState | hint 1, door 57
58 | 2 | Hint, SetDoorState | hint 1, door 58
59 | 2 | Hint, SetDoorState | hint 1, door 59
60 | 18 | Hint, Cmp, Add ×7, StatusText ×2, RandomGoTo, Exit ×6 | hint 3, M0?4, M0+1, status 4, I+1, I+15, I+58, I+161, I+309, I+94, status 5
61 | 24 | Hint, Cmp, StatusText ×2, Exit ×7, RandomGoTo, Add ×6, Subtract ×6 | hint 7, Gold?100, status 6, status 4, I+163, Gold−50, I+164, Gold−20, Gold−100, I+165, I+166
62 | 15 | Hint, RandomGoTo, Add ×4, Exit ×5, StatusText ×2, Set ×2 | hint 10, FOOD+1, FOOD+2, status 8, COND_POISONED1=1, status 9, COND_DRUNK=1, I+163
63 | 2 | Hint, Add | hint 11, I+163
64 | 10 | Cmp, Add ×4, StatusText, RandomGoTo, Exit ×3 | M1?16, M1+1, status 4, I+160, I+161, I+162
65 | 2 | OnLoadMap, SummonObject | —
66 | 14 | Hint, Cmp, Add ×6, StatusText, RandomGoTo, Exit ×4 | hint 12, M3?1, M3+1, status 4, I+71, I+72, I+73, I+74, I+75
67 | 2 | ForPlayer, Add | COND_AFRAID+10
68 | 4 | ForPlayer, Cmp, Exit, Subtract | COND_AFRAID?10, COND_AFRAID−10
69 | 6 | Hint, Cmp, Set, StatusText, Add, Exit | hint 12, M2?1, M2=1, status 4, I+117
70 | 6 | Hint, Cmp, Set, StatusText, Add, Exit | hint 12, M4?1, M4=1, status 4, I+58
71 | 8 | Hint, Cmd14 ×7 | hint 12
72 | 6 | Hint, Cmp, StatusText, Add ×2, Exit | hint 12, M5?4, status 4, I+106, M5+1
73 | 2 | Hint, CastSpell | hint 12, spell 83
74 | 5 | Hint, Cmp, Add, StatusText, Exit | hint 12, Gold?10000, Gold+500, status 4
75 | 2 | Hint, MoveToMap | hint 14, map OutB3.Odm
