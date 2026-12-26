# Dungeons and temples

[MM6 guide](README.md) · [Evidence and method](evidence.md)

[Area totals](maps.md) · [Opcode reference](opcodes.md) · [Interpreter requirements](events.md)

Every event ID in these files is listed once. Use the record count to catch decoder losses. The operation column counts source opcodes, including non-executable metadata. Operands identify fixtures to inspect. Branches may be mutually exclusive and the operation counts do not give execution order. Q = quest bit, I = inventory ID, A = award, M = map variable. Compare ?, add +, subtract −, set =. Text IDs are local to the file. Coordinates and full instruction sequences remain in the installation.

[D01](#d01) · [D02](#d02) · [D03](#d03) · [D04](#d04) · [D05](#d05) · [D06](#d06) · [D07](#d07) · [D08](#d08) · [D09](#d09) · [D10](#d10) · [D11](#d11) · [D12](#d12) · [D13](#d13) · [D14](#d14) · [D15](#d15) · [D16](#d16) · [D17](#d17) · [D18](#d18) · [D19](#d19) · [D20](#d20) · [T1](#t1) · [T2](#t2) · [T3](#t3) · [T4](#t4) · [T5](#t5) · [T6](#t6) · [T7](#t7) · [T8](#t8)

## D01

Goblinwatch · MapStats 16

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 7, door 1
2 | 2 | Hint, SetDoorState | hint 7, door 2
3 | 2 | Hint, SetDoorState | hint 7, door 3
4 | 2 | Hint, SetDoorState | hint 7, door 4
5 | 2 | Hint, SetDoorState | hint 7, door 5
6 | 2 | Hint, SetDoorState | hint 7, door 6
7 | 2 | Hint, SetDoorState | hint 7, door 7
8 | 2 | Hint, SetDoorState | hint 7, door 8
9 | 2 | Hint, SetDoorState | hint 7, door 9
10 | 2 | Hint, SetDoorState | hint 7, door 10
11 | 2 | Hint, SetDoorState | hint 7, door 11
12 | 2 | Hint, SetDoorState | hint 7, door 12
13 | 2 | Hint, SetDoorState | hint 7, door 13
14 | 2 | Hint, SetDoorState | hint 7, door 14
15 | 2 | Hint, SetDoorState | hint 7, door 15
16 | 2 | Hint, SetDoorState | hint 7, door 16
17 | 2 | Hint, SetDoorState | hint 7, door 17
18 | 2 | Hint, SetDoorState | hint 7, door 18
19 | 2 | Hint, CastSpell | hint 8, spell 6
20 | 9 | Hint, Cmp, Set, SetDoorState ×4, SetTexture, Exit | hint 9, M0?1, M0=1, door 55, door 56, door 57, door 58
21 | 9 | Hint, Cmp, Set, SetDoorState ×4, SetTexture, Exit | hint 10, M1?1, M1=1, door 57, door 58, door 55, door 56
22 | 10 | Hint, Cmp, Set, SetDoorState ×5, SetTexture, Exit | hint 11, M2?1, M2=1, door 40, door 52, door 51, door 57, door 58
23 | 10 | Hint, Cmp, Set, SetDoorState ×5, SetTexture, Exit | hint 12, M3?1, M3=1, door 57, door 58, door 40, door 52, door 51
24 | 10 | Hint, Cmp, Set, SetDoorState ×5, SetTexture, Exit | hint 13, M4?1, M4=1, door 36, door 47, door 48, door 55, door 56
25 | 7 | Hint, Cmp, Set, SetDoorState ×2, SetTexture, Exit | hint 14, M5?1, M5=1, door 59, door 60
26 | 10 | Hint, Cmp, Set, SetDoorState ×5, SetTexture, Exit | hint 15, M6?1, M6=1, door 38, door 44, door 36, door 47, door 48
27 | 10 | Hint, Cmp, Set, SetDoorState ×5, SetTexture, Exit | hint 16, M7?1, M7=1, door 36, door 47, door 48, door 38, door 44
28 | 11 | Hint, Cmp, Set, SetDoorState ×6, SetTexture, Exit | hint 17, M8?1, M8=1, door 36, door 47, door 48, door 40, door 52, door 51
29 | 9 | Hint, Cmp, Set, SetDoorState ×4, SetTexture, Exit | hint 18, M9?1, M9=1, door 59, door 60, door 57, door 58
30 | 9 | Hint, Cmp, Set, SetDoorState ×4, SetTexture, Exit | hint 19, M10?1, M10=1, door 38, door 44, door 55, door 56
31 | 2 | Hint, MoveToMap | hint 20, map 0
32 | 11 | Hint, Cmp, Set, SetDoorState ×6, SetTexture, Exit | hint 21, M11?1, M11=1, door 40, door 51, door 52, door 36, door 47, door 48
33 | 9 | Hint, Cmp, Set, SetDoorState ×4, SetTexture, Exit | hint 22, M12?1, M12=1, door 57, door 58, door 59, door 60
34 | 41 | Hint, Set ×13, SetTexture ×13, SetDoorState ×14 | hint 23, M0=0, M1=0, M2=0, M3=0, M4=0, M5=0, M6=0, M7=0, M8=0, M9=0, M10=0, M11=0, M12=0, door 40, door 51, door 52, door 36, door 47, door 48, door 38, door 44, door 55, door 56, door 57, door 58, door 59, door 60
41 | 2 | Hint, OpenChest | hint 2, chest 1
42 | 2 | Hint, OpenChest | hint 2, chest 2
43 | 2 | Hint, OpenChest | hint 2, chest 3
44 | 2 | Hint, OpenChest | hint 2, chest 4
45 | 2 | Hint, OpenChest | hint 2, chest 5
46 | 2 | Hint, OpenChest | hint 2, chest 6
47 | 7 | Hint, OpenChest, Cmp, Set, SummonObject, SummonMonsters, Exit | hint 2, chest 7, M19?1, M19=1, pool 2 tier 2 ×3
48 | 2 | Hint, OpenChest | hint 2, chest 8
49 | 2 | Hint, OpenChest | hint 2, chest 9
50 | 2 | Hint, OpenChest | hint 2, chest 10
51 | 2 | Hint, MoveToMap | hint 1, map OutE3.Odm
55 | 4 | Cmp, Set, GiveItem, Exit | M24?1, M24=1, give 0
60 | 3 | Hint, SetDoorState ×2 | hint 7, door 45, door 46
61 | 2 | Hint, SetDoorState | hint 7, door 23
62 | 3 | Hint, SetDoorState ×2 | hint 3, door 31, door 32
63 | 1 | SetDoorState | door 30
64 | 4 | Cmp, CastSpell, Set, Exit | M13?1, spell 12, M13=1
65 | 2 | OnTimer, Set | M13=0
66 | 40 | OnLoadMap, Cmp ×13, GoTo ×12, SetTexture ×13, Exit | M0?1, M1?1, M2?1, M4?1, M5?1, M6?1, M7?1, M8?1, M9?1, M10?1, M11?1, M12?1

## D02

Abandoned Temple · MapStats 17

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 3 | Hint, SetDoorState ×2 | hint 1, door 4, door 5
5 | 3 | Hint, SetDoorState ×2 | hint 1, door 5, door 4
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
11 | 2 | Hint, MoveToMap | hint 11, map 0
12 | 1 | OpenChest | chest 1
14 | 5 | Cmp, SpeakNPC, Set ×2, Exit | Q?32, npc 195, NPC=195, Q=32
16 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M0?1, M0=1, give 0
17 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M1?1, M1=1, give 0
18 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M2?1, M2=1, give 0
19 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M3?1, M3=1, give 0
20 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M4?1, M4=1, give 0
21 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 9, M5?1, M5=1, give 0
22 | 6 | Hint, Cmp, Set, GiveItem, CastSpell, Exit | hint 9, M6?1, M6=1, give 0, spell 6
23 | 6 | Hint, Cmp, Set, GiveItem, CastSpell, Exit | hint 9, M7?1, M7=1, give 0, spell 6
25 | 2 | Hint, StatusText | hint 1, status 5
26 | 8 | Hint, Cmp ×2, Set ×2, OpenChest ×2, Exit | hint 3, M1?1, Q?34, M1=1, chest 2, Q=34, chest 4
27 | 2 | Hint, OpenChest | hint 3, chest 3
28 | 2 | Hint, OpenChest | hint 3, chest 5
29 | 2 | Hint, OpenChest | hint 3, chest 6
30 | 5 | OnTimer, CastSpell ×4 | spell 15
31 | 2 | Hint, MoveToMap | hint 11, map 0
35 | 4 | Cmp, Set, GiveItem, Exit | M29?1, M29=1, give 0
50 | 2 | Hint, MoveToMap | hint 2, map OutE3.odm

## D03

Shadow Guild Hideout · MapStats 18

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 2
3 | 4 | Hint, SetDoorState ×3 | hint 3, door 3, door 1, door 8
4 | 6 | Hint, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 15, I?560, status 9, I−560, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 4 | Hint, SetDoorState ×3 | hint 3, door 3, door 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
12 | 4 | Hint, SetDoorState ×3 | hint 3, door 12, door 13, door 11
13 | 4 | Hint, SetDoorState ×3 | hint 3, door 12, door 13, door 11
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 1 | SetDoorState | door 15
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, OpenChest | hint 2, chest 1
18 | 2 | Hint, OpenChest | hint 2, chest 2
19 | 2 | Hint, OpenChest | hint 2, chest 3
20 | 2 | Hint, MoveToMap | hint 4, map OutD3.Odm
21 | 7 | Cmp ×2, ForPlayer, CastSpell, Exit ×2, Set | M0?1, I?560, spell 6, M0=1
22 | 5 | Cmp, SpeakNPC, Set ×2, Exit | Q?12, npc 193, NPC=193, Q=12
25 | 9 | OnLoadMap, Cmp, Exit, SetSprite ×6 | Q?12
26 | 4 | Cmp, Set, GiveItem, Exit | M1?1, M1=1, give 0

## D04

Hall of the Fire Lord · MapStats 19

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 17 | Hint, Cmp ×5, StatusText ×3, Exit ×3, Subtract, Set ×2, SetDoorState ×2 | hint 1, Q?71, M9?1, Q?41, status 13, I?482, I−482, M9=1, M19?1, status 14, Q=71, door 10, door 20
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 4 | Hint, SetDoorState ×3 | hint 1, door 18, door 45, door 46
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 16 | Hint, Cmp ×5, StatusText ×3, Exit ×3, Subtract, Set ×2, SetDoorState | hint 1, Q?71, M19?1, Q?41, status 13, I?482, I−482, M19=1, M9?1, status 14, Q=71, door 20
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 2 | Hint, SetDoorState | hint 1, door 23
25 | 1 | SetDoorState | door 25
27 | 25 | Hint, ForPlayer ×4, Cmp ×5, DamagePlayer ×4, Set ×5, StatusText ×2, MoveToMap ×2, Exit ×2 | hint 10, I?482, damage 50, M0=1, M0?1, status 9, map 0, status 3, M0=0
28 | 1 | MoveToMap | map 0
29 | 1 | MoveToMap | map 0
30 | 2 | Hint, SetDoorState | hint 1, door 30
31 | 1 | SetDoorState | door 30
32 | 2 | SetDoorState ×2 | door 45, door 46
33 | 1 | SetDoorState | door 18
41 | 2 | Hint, OpenChest | hint 2, chest 1
42 | 11 | Hint, Cmp ×3, StatusText, Exit ×2, Subtract, OpenChest ×2, Set | hint 2, M10?1, Q?75, I?559, status 4, I−559, chest 2, Q=75, chest 12
43 | 2 | Hint, OpenChest | hint 2, chest 3
44 | 2 | Hint, OpenChest | hint 2, chest 4
45 | 2 | Hint, OpenChest | hint 2, chest 5
46 | 2 | Hint, OpenChest | hint 2, chest 6
47 | 2 | Hint, OpenChest | hint 2, chest 7
48 | 2 | Hint, OpenChest | hint 2, chest 8
49 | 2 | Hint, OpenChest | hint 2, chest 9
50 | 5 | Cmp, CastSpell, Set, StatusText, Exit | M1?1, spell 83, M1=1, status 5
51 | 2 | Hint, MoveToMap | hint 6, map OutD2.Odm
52 | 5 | Hint, SetDoorState ×2, SpeakNPC, Set | hint 16, door 51, door 52, npc 298, Q=41
53 | 2 | Hint, OpenChest | hint 2, chest 10
54 | 25 | Hint, ForPlayer ×4, Cmp ×5, DamagePlayer ×4, Set ×5, StatusText ×2, MoveToMap ×2, Exit ×2 | hint 10, I?482, damage 50, M0=1, M0?1, status 9, map 0, status 3, M0=0
55 | 2 | Hint, SetDoorState | hint 1, door 55
56 | 2 | OnTimer, Set | M1=0
57 | 2 | OnRefillTimer, Set | M1=0
58 | 25 | Hint, ForPlayer ×4, Cmp ×5, DamagePlayer ×4, Set ×5, StatusText ×2, MoveToMap ×2, Exit ×2 | hint 10, I?482, damage 50, M0=1, M0?1, status 9, map 0, status 3, M0=0
59 | 2 | Hint, OpenChest | hint 12, chest 11
60 | 2 | Hint, SetDoorState | hint 1, door 58
61 | 6 | OnLoadMap, Cmp ×2, GoTo, Exit, Set | Q?71, Q?75, M10=1

## D05

Snergle's Caverns · MapStats 20

Event | Records | Operations | Selected operands
--- | --- | --- | ---
3 | 4 | Hint, MazeInfo, SetDoorState ×2 | hint 1, door 3, door 2
4 | 2 | Hint, MoveToMap | hint 10, map 0
6 | 3 | Hint, SetDoorState ×2 | hint 3, door 6, door 5
7 | 1 | SetDoorState | door 7
8 | 2 | Hint, OpenChest | hint 15, chest 0
9 | 15 | Hint, Cmp ×2, StatusText ×2, Exit ×2, SetDoorState, Subtract, SummonMonsters ×6 | hint 2, Q?27, I?488, status 28, door 9, I−488, pool 1 tier 2 ×3, pool 1 tier 3 ×3
10 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M11?1, GOLD_ADD_RANDOM+400, M11=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
11 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M12?1, GOLD_ADD_RANDOM+400, M12=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
12 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M13?1, GOLD_ADD_RANDOM+400, M13=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
13 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M14?1, GOLD_ADD_RANDOM+400, M14=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
14 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M15?1, GOLD_ADD_RANDOM+400, M15=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
21 | 3 | Hint, Add, StatusText | hint 8, COND_POISONED3+3, status 14
22 | 3 | Hint, Add, StatusText | hint 8, COND_POISONED3+3, status 14
23 | 3 | Hint, Add, StatusText | hint 8, COND_POISONED2+3, status 14
25 | 9 | Hint, Cmp ×2, Add ×2, StatusText ×2, FaceExpression, Exit | hint 10, M7?1, BASE_MIGHT?40, M7+1, BASE_MIGHT+5, status 31, status 27
26 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 4, M19?1, GOLD_ADD_RANDOM+400, M19=1, GOLD_ADD_RANDOM+600, GOLD_ADD_RANDOM+800, damage 20, status 6, Gold+1000
28 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 5, M16?1, GOLD_ADD_RANDOM+600, M16=1, GOLD_ADD_RANDOM+800, GOLD_ADD_RANDOM+1200, damage 20, status 6, Gold+2000
29 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 5, M17?1, GOLD_ADD_RANDOM+600, M17=1, GOLD_ADD_RANDOM+800, GOLD_ADD_RANDOM+1200, damage 20, status 6, Gold+2000
30 | 27 | Hint, Cmp, RandomGoTo, Exit ×6, Add ×4, SetTexture ×5, Set ×5, DamagePlayer ×2, StatusText ×2 | hint 5, M18?1, GOLD_ADD_RANDOM+600, M18=1, GOLD_ADD_RANDOM+800, GOLD_ADD_RANDOM+1200, damage 20, status 6, Gold+2000
31 | 2 | Hint, StatusText | hint 18, status 18
32 | 8 | Hint, Cmp, Add ×2, StatusText ×2, Exit ×2 | hint 24, M9?1, M9+1, POISON_RESISTANCE+5, status 25, status 27
33 | 8 | Hint, Cmp, Add ×2, StatusText ×2, Exit ×2 | hint 24, M10?1, M10+1, MAGIC_RESISTANCE+5, status 26, status 27
35 | 28 | OnLoadMap, Cmp ×9, GoTo ×8, SetTexture ×9, Exit | M11?1, M12?1, M13?1, M14?1, M15?1, M19?1, M16?1, M17?1, M18?1
50 | 2 | Hint, MoveToMap | hint 30, map OutD3.Odm
51 | 9 | Cmp, Set, RandomGoTo, GiveItem ×3, Exit ×3 | M24?1, M24=1, give 0

## D06

Dragoons' Caverns · MapStats 21

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 3 | Hint, SetDoorState ×2 | hint 2, door 8, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 11 | Hint, Cmp, SetDoorState ×4, SetFacetBit ×2, Set ×2, Exit | hint 6, M0?1, door 12, door 13, M0=1, M0=0
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 3 | Hint, SetDoorState ×2 | hint 2, door 15, door 19
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
20 | 2 | Hint, SetDoorState | hint 1, door 20
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 3 | Hint, SetDoorState ×2 | hint 2, door 23, door 24
25 | 11 | Hint, Cmp, SetDoorState ×4, SetFacetBit ×2, Set ×2, Exit | hint 6, M0?1, door 25, door 26, M0=1, M0=0
27 | 2 | Hint, SetDoorState | hint 1, door 27
28 | 2 | Hint, SetDoorState | hint 1, door 28
29 | 2 | Hint, SetDoorState | hint 1, door 29
30 | 2 | Hint, SetDoorState | hint 1, door 30
31 | 2 | Hint, SetDoorState | hint 1, door 31
32 | 2 | Hint, SetDoorState | hint 1, door 32
33 | 2 | Hint, SetDoorState | hint 1, door 33
34 | 3 | Hint, SetDoorState ×2 | hint 4, door 34, door 35
36 | 2 | Hint, SetDoorState | hint 36, door 36
37 | 2 | Hint, OpenChest | hint 3, chest 1
38 | 6 | Hint, Cmp, Set, OpenChest ×2, Exit | hint 3, Q?14, Q=14, chest 0, chest 2
39 | 2 | Hint, OpenChest | hint 3, chest 3
40 | 2 | Hint, OpenChest | hint 3, chest 4
41 | 2 | Hint, OpenChest | hint 3, chest 5
42 | 2 | Hint, OpenChest | hint 3, chest 6
43 | 8 | Hint, Cmp ×2, Set ×2, OpenChest ×2, Exit | hint 3, M1?1, Q?3, Q=3, M1=1, chest 7, chest 2
44 | 2 | Hint, OpenChest | hint 3, chest 8
45 | 22 | Hint, RandomGoTo ×2, MoveToMap ×9, Exit ×10 | hint 3, map 0
46 | 2 | Hint, StatusText | hint 1, status 5
50 | 2 | Hint, MoveToMap | hint 7, map OutD3.Odm
51 | 4 | Cmp, Set, Add, Exit | Q?306, Q=306, BASE_LUCK+10

## D07

Silver Helm Outpost · MapStats 22

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 1 | SetDoorState | door 6
7 | 3 | Hint, SetDoorState ×2 | hint 3, door 7, door 16
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
16 | 9 | Hint, Cmp ×2, OpenChest ×2, Set ×3, Exit | hint 2, M4?1, Q?11, chest 1, M4=1, Q=11, Q=199, chest 6
17 | 2 | Hint, OpenChest | hint 2, chest 2
18 | 2 | Hint, OpenChest | hint 2, chest 3
19 | 3 | SetDoorState ×3 | door 6, door 7, door 16
20 | 2 | Hint, MoveToMap | hint 4, map OutE2.Odm
21 | 21 | Hint, SetDoorState ×20 | hint 3, door 21, door 22, door 23, door 24, door 25, door 26, door 27, door 29, door 30, door 31, door 32, door 33, door 34, door 36, door 37, door 38, door 39, door 40, door 41, door 43
22 | 1 | SetDoorState | door 24
23 | 1 | SetDoorState | door 25
24 | 4 | SetDoorState ×4 | door 23, door 26, door 21, door 22
25 | 2 | SetDoorState ×2 | door 24, door 27
26 | 1 | SetDoorState | door 25
27 | 1 | SetDoorState | door 26
28 | 3 | SetDoorState ×3 | door 29, door 30, door 27
29 | 2 | SetDoorState ×2 | door 31, door 27
30 | 1 | SetDoorState | door 32
31 | 3 | SetDoorState ×3 | door 29, door 30, door 33
32 | 2 | SetDoorState ×2 | door 31, door 34
33 | 1 | SetDoorState | door 32
34 | 1 | SetDoorState | door 33
35 | 3 | SetDoorState ×3 | door 34, door 36, door 37
36 | 2 | SetDoorState ×2 | door 38, door 34
37 | 1 | SetDoorState | door 39
38 | 3 | SetDoorState ×3 | door 36, door 37, door 40
39 | 2 | SetDoorState ×2 | door 38, door 41
40 | 1 | SetDoorState | door 39
41 | 1 | SetDoorState | door 40
42 | 2 | SetDoorState ×2 | door 41, door 42
43 | 1 | SetDoorState | door 43
44 | 1 | SetDoorState | door 44
45 | 1 | SetDoorState | door 45
46 | 20 | SetDoorState ×20 | door 21, door 22, door 23, door 24, door 25, door 26, door 27, door 29, door 30, door 31, door 32, door 33, door 34, door 36, door 37, door 38, door 39, door 40, door 41, door 42
47 | 8 | Hint, Cmp, MoveToMap ×2, SummonMonsters ×2, Add, Exit | hint 5, M1?3, map 0, pool 1 tier 2 ×2, pool 3 tier 1 ×3, M1+1
48 | 2 | Hint, OpenChest | hint 2, chest 4
49 | 2 | Hint, OpenChest | hint 2, chest 5
50 | 9 | Hint, Cmp, MoveToMap, SummonMonsters ×2, SetDoorState ×2, Add, Exit | hint 5, M2?3, map 0, pool 3 tier 1 ×2, pool 3 tier 2 ×1, door 44, door 45, M2+1
51 | 3 | SetDoorState, SummonMonsters ×2 | door 43, pool 1 tier 1 ×4, pool 3 tier 2 ×2
55 | 4 | Cmp, SpeakNPC, Set, Exit | Q?172, npc 74, Q=172
56 | 5 | Cmp, SpeakNPC, Set ×2, Exit | Q?171, npc 11, NPC=11, Q=171
57 | 4 | Cmp, Set, Add, Exit | M9?1, M9=1, I+327

## D08

Shadow Guild · MapStats 23

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 4 | Hint, MazeInfo, SetDoorState ×2 | hint 1, door 1, door 2
2 | 36 | OnLoadMap, Set ×17, SetDoorState ×12, Cmp ×2, GoTo, SetTexture ×2, Exit | M0=0, M1=0, M2=0, M3=0, M4=0, M5=0, M6=0, M7=0, M8=0, M9=0, M10=0, M11=0, M12=0, M13=0, M14=0, M15=0, M16=0, door 3, door 4, door 8, door 1, door 2, door 11, door 9, door 5, door 61, door 62, door 63, door 64, M0?1, M15?1
3 | 3 | Hint, SetDoorState ×2 | hint 9, door 3, door 4
5 | 1 | SetDoorState | door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 4 | Hint, Cmp, DamagePlayer, SetDoorState | hint 1, M0?1, damage 15, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 1 | SetDoorState | door 12
13 | 7 | Hint, Cmp, Set ×2, SetTexture ×2, Exit | hint 5, M0?1, M0=1, M0=0
14 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M3?1, M1=1, M2?1, M3=1, status 7
15 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M3?1, M2=1, M1?1, M3=1, status 7
16 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M6?1, M4=1, M5?1, M6=1, status 11
17 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M6?1, M5=1, M4?1, M6=1, status 11
18 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M9?1, M7=1, M8?1, M9=1, status 12
19 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M9?1, M8=1, M7?1, M9=1, status 12
20 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M12?1, M10=1, M11?1, M12=1, status 7
21 | 8 | Hint, Cmp ×2, Set ×2, Exit ×2, StatusText | hint 5, M12?1, M11=1, M10?1, M12=1, status 7
22 | 10 | Hint, Cmp ×2, CastSpell ×2, Set ×2, Exit ×2, StatusText | hint 5, M15?1, spell 2, spell 13, M13=1, M14?1, M15=1, status 11
23 | 10 | Hint, Cmp ×2, CastSpell ×2, Set ×2, Exit ×2, StatusText | hint 5, M15?1, spell 2, spell 13, M14=1, M13?1, M15=1, status 11
24 | 21 | Hint, Cmp ×6, Exit ×6, StatusText ×2, FaceExpression, Set ×2, SetTexture, SummonMonsters, MoveToMap | hint 5, M3?1, M6?1, M9?1, M12?1, M15?1, status 12, MAGIC_RESISTANCE_BONUS=15, M16?1, status 13, M16=1, pool 3 tier 1 ×1, map 0
25 | 15 | Hint, StatusText, CastSpell ×8, Set ×5 | hint 5, status 10, spell 15, M3=0, M6=0, M9=0, M12=0, M15=0
26 | 3 | Cmp, Exit, MoveToMap | M16?1, map 0
31 | 2 | Hint, OpenChest | hint 14, chest 1
32 | 3 | Hint, DamagePlayer ×2 | hint 3, damage 16, damage 11
34 | 3 | Hint, CastSpell, StatusText | hint 5, spell 35, status 10
35 | 3 | Hint, CastSpell, StatusText | hint 5, spell 35, status 10
36 | 3 | Hint, CastSpell, StatusText | hint 4, spell 41, status 10
39 | 3 | Hint, CastSpell, StatusText | hint 5, spell 15, status 10
40 | 3 | Hint, CastSpell, StatusText | hint 5, spell 15, status 10
41 | 3 | Hint, CastSpell, StatusText | hint 5, spell 15, status 10
42 | 3 | Hint, CastSpell, StatusText | hint 5, spell 15, status 10
43 | 5 | OnTimer, Cmp, CastSpell ×2, Exit | M3?1, spell 2
44 | 5 | OnTimer, Cmp, CastSpell ×2, Exit | M6?1, spell 13
45 | 5 | OnTimer, Cmp, CastSpell ×2, Exit | M9?1, spell 24
46 | 5 | OnTimer, Cmp, CastSpell ×2, Exit | M12?1, spell 35
53 | 2 | Hint, MoveToMap | hint 8, map OutC1.odm
54 | 2 | Hint, OpenChest | hint 14, chest 2
55 | 2 | Hint, OpenChest | hint 14, chest 3
56 | 2 | Hint, OpenChest | hint 14, chest 4
57 | 2 | Hint, OpenChest | hint 14, chest 5
58 | 2 | Hint, OpenChest | hint 14, chest 6
61 | 6 | Hint, SetMessage, Question, StatusText, Exit, SetDoorState | hint 16, msg 18, status 22, door 61
62 | 6 | Hint, SetMessage, Question, StatusText, Exit, SetDoorState | hint 16, msg 23, status 22, door 62
63 | 6 | Hint, SetMessage, Question, StatusText, Exit, SetDoorState | hint 16, msg 26, status 22, door 63
64 | 6 | Hint, SetMessage, Question, StatusText, Exit, SetDoorState | hint 16, msg 28, status 22, door 64
65 | 2 | MoveToMap, Subtract | map d03.blv, FOOD−5
66 | 1 | MoveToMap | map 0
67 | 2 | MoveToMap, Subtract | map d06.blv, FOOD−5
68 | 2 | MoveToMap, Subtract | map outc2.odm, FOOD−5
69 | 2 | Hint, Exit | hint 31
70 | 6 | Hint, Cmp, Set, Add, Exit, StatusText | hint 32, M50?1, M50=1, FOOD_ADD_RANDOM+4, status 33
71 | 6 | Hint, Cmp, Set, Add, Exit, StatusText | hint 32, M51?1, M51=1, FOOD_ADD_RANDOM+4, status 33
72 | 6 | Hint, Cmp, Set, Add, Exit, StatusText | hint 32, M52?1, M52=1, FOOD_ADD_RANDOM+4, status 33
73 | 6 | Hint, Cmp, Set, Add, Exit, StatusText | hint 32, M53?1, M53=1, FOOD_ADD_RANDOM+3, status 33
74 | 2 | Hint, OpenChest | hint 17, chest 7
75 | 2 | Hint, OpenChest | hint 17, chest 8
76 | 2 | Hint, OpenChest | hint 17, chest 9
77 | 2 | Hint, OpenChest | hint 17, chest 10
78 | 2 | Hint, OpenChest | hint 17, chest 11
79 | 2 | Hint, OpenChest | hint 17, chest 12
80 | 2 | Hint, StatusText | hint 17, status 33

## D09

Snergle's Iron Mines · MapStats 24

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 1, I?572, status 8, door 2, I−572
3 | 5 | Hint, Cmp, StatusText, Exit, SetDoorState | hint 1, M0?1, status 8, door 3
4 | 5 | Hint, Cmp, StatusText, Exit, SetDoorState | hint 1, M0?1, status 8, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 3 | Hint, SetDoorState ×2 | hint 3, door 6, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 7 | Hint, Cmp, ForPlayer, DamagePlayer, StatusText, Exit, SetDoorState | hint 1, CUR_INTELLECT?40, damage 30, status 14, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 2 | Hint, SetDoorState | hint 1, door 20
21 | 3 | Hint, Cmd1B, SetDoorState | hint 1, door 21
22 | 1 | SetDoorState | door 22
23 | 3 | Hint, SetDoorState ×2 | hint 3, door 23, door 24
25 | 2 | Hint, SetDoorState | hint 1, door 25
26 | 2 | Hint, SetDoorState | hint 1, door 26
27 | 10 | Hint, OpenChest, Set ×2, Cmp, SummonMonsters ×4, Exit | hint 5, chest 1, M0=1, M19?1, pool 1 tier 1 ×2, pool 1 tier 2 ×2, pool 1 tier 3 ×2, pool 3 tier 1 ×1, M19=1
28 | 2 | Hint, OpenChest | hint 5, chest 2
29 | 2 | Hint, OpenChest | hint 5, chest 3
30 | 2 | Hint, OpenChest | hint 5, chest 4
31 | 2 | Hint, OpenChest | hint 5, chest 5
32 | 2 | Hint, OpenChest | hint 4, chest 6
33 | 2 | Hint, OpenChest | hint 4, chest 7
34 | 2 | Hint, OpenChest | hint 4, chest 8
35 | 2 | Hint, OpenChest | hint 4, chest 9
36 | 2 | Hint, OpenChest | hint 5, chest 10
37 | 2 | Hint, OpenChest | hint 5, chest 11
39 | 2 | Hint, Cmd1C | hint 6
40 | 3 | Hint, StatusText, FaceExpression | hint 6, status 7
41 | 5 | Cmp, SpeakNPC, Add, Set, Exit | Q?1, npc 66, I+488, Q=1
50 | 2 | Hint, MoveToMap | hint 9, map OutC3.Odm
60 | 3 | OnRefillTimer, Set ×2 | M49=20, M50=20
61 | 8 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set | hint 10, M49?1, status 13, M49−1, HP+10, status 11, AUTONOTES_BITS=94
62 | 8 | Hint, Cmp, StatusText ×2, GoTo, Subtract, Add, Set | hint 10, M50?1, status 13, M50−1, SP+10, status 12, AUTONOTES_BITS=95
63 | 1 | SetDoorState | door 27
64 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M1?1, I+300, M1=1
65 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M2?1, I+301, M2=1
66 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M3?1, I+302, M3=1
67 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M4?1, I+311, M4=1
68 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M5?1, I+312, M5=1
69 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M6?1, I+313, M6=1
70 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M7?1, I+322, M7=1
71 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M8?1, I+323, M8=1
72 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M9?1, I+324, M9=1
73 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M10?1, I+366, M10=1
74 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M11?1, I+367, M11=1
75 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M12?1, I+368, M12=1
76 | 5 | Hint, Cmp, Add, Set, Exit | hint 6, M13?1, I+348, M13=1
77 | 2 | Hint, OpenChest | hint 5, chest 12

## D10

Dragoons' Keep · MapStats 25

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
9 | 3 | Hint, SetDoorState ×2 | hint 3, door 9, door 28
10 | 3 | Hint, SetDoorState ×2 | hint 3, door 10, door 29
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 1 | SetDoorState | door 13
14 | 3 | Hint, SetDoorState ×2 | hint 5, door 14, door 15
16 | 3 | Hint, SetDoorState ×2 | hint 5, door 16, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 2 | Hint, SetDoorState | hint 1, door 20
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 2 | Hint, SetDoorState | hint 1, door 23
24 | 2 | Hint, SetDoorState | hint 1, door 24
25 | 2 | Hint, SetDoorState | hint 1, door 25
26 | 2 | Hint, OpenChest | hint 2, chest 1
27 | 2 | Hint, OpenChest | hint 2, chest 2
28 | 2 | Hint, OpenChest | hint 2, chest 3
29 | 6 | Hint, Cmp, Set, OpenChest ×2, Exit | hint 2, M3?1, Q=4, chest 10, chest 11
30 | 6 | Hint, SetDoorState, Cmp, SummonMonsters, Add, Exit | hint 3, door 26, M0?5, pool 1 tier 1 ×3, M0+1
31 | 6 | Hint, SetDoorState, Cmp, SummonMonsters, Add, Exit | hint 3, door 27, M0?5, pool 1 tier 1 ×3, M0+1
32 | 2 | Hint, StatusText | hint 1, status 6
33 | 2 | Hint, MoveToMap | hint 10, map outc2.odm
34 | 2 | Hint, OpenChest | hint 4, chest 4
35 | 2 | Hint, OpenChest | hint 4, chest 5
36 | 2 | Hint, OpenChest | hint 4, chest 6
37 | 2 | Hint, OpenChest | hint 4, chest 7
38 | 2 | Hint, OpenChest | hint 4, chest 8
39 | 2 | Hint, OpenChest | hint 4, chest 9
40 | 8 | Cmp, SetDoorState, FaceExpression, SetSprite, StatusText, Set ×2, Exit | M1?1, door 17, status 7, M1=1, M2=1
41 | 13 | OnTimer, Cmp ×3, Exit ×2, StatusText ×2, SummonMonsters ×2, Add, SetDoorState, Set | M4?1, M2?1, M2?3, status 8, pool 2 tier 1 ×2, M2+1, status 9, pool 1 tier 1 ×3, door 17, M4=1
42 | 4 | OnLoadMap, Cmp, Exit, Set | Q?4, M3=1
43 | 4 | Cmp, GiveItem, Set, Exit | M5?1, give 0, M5=1

## D11

Corlagon's Estate · MapStats 26

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 1 | SetDoorState | door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 3 | Hint, SetDoorState, Set | hint 1, door 9, M1=1
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
14 | 3 | Hint, SetDoorState ×2 | hint 2, door 14, door 15
16 | 3 | Hint, SetDoorState ×2 | hint 2, door 16, door 4
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 3 | Hint, SetDoorState ×2 | hint 2, door 20, door 13
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 2 | Hint, SetDoorState | hint 5, door 23
24 | 2 | Hint, SetDoorState | hint 24, door 24
25 | 2 | Hint, SetDoorState | hint 5, door 25
26 | 3 | Hint, SetDoorState ×2 | hint 2, door 26, door 27
28 | 2 | Hint, SetDoorState | hint 1, door 28
29 | 2 | Hint, SetDoorState | hint 1, door 29
30 | 2 | Hint, SetDoorState | hint 1, door 30
31 | 2 | Hint, SetDoorState | hint 1, door 31
32 | 2 | Hint, SetDoorState | hint 1, door 32
33 | 2 | Hint, SetDoorState | hint 1, door 33
34 | 2 | Hint, SetDoorState | hint 1, door 34
35 | 2 | Hint, SetDoorState | hint 1, door 35
42 | 2 | Hint, OpenChest | hint 3, chest 1
43 | 2 | Hint, OpenChest | hint 3, chest 2
44 | 2 | Hint, OpenChest | hint 3, chest 3
45 | 2 | Hint, OpenChest | hint 3, chest 4
46 | 2 | Hint, OpenChest | hint 3, chest 5
47 | 2 | Hint, OpenChest | hint 3, chest 6
48 | 2 | Hint, OpenChest | hint 3, chest 7
49 | 2 | Hint, OpenChest | hint 3, chest 8
50 | 9 | Hint, Cmp ×2, OpenChest ×2, Set ×3, Exit | hint 3, M0?1, Q?2, chest 9, M0=1, Q=2, Q=186, chest 8
51 | 2 | Hint, OpenChest | hint 3, chest 10
52 | 2 | Hint, Exit | hint 1
53 | 2 | Hint, StatusText | hint 1, status 4
60 | 2 | Hint, MoveToMap | hint 6, map OutD3.Odm
65 | 1 | MoveToMap | map 0
66 | 1 | MoveToMap | map 0
69 | 1 | MoveToMap | map 0
70 | 1 | MoveToMap | map 0
71 | 7 | Cmp, Exit, MoveToMap, Subtract, SummonMonsters ×3 | M1?1, map 0, M1−1, pool 1 tier 1 ×1, pool 1 tier 2 ×1, pool 1 tier 3 ×1
75 | 1 | OpenChest | chest 0

## D12

Silver Helm Stronghold · MapStats 27

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 1 | SetDoorState | door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 1 | SetDoorState | door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
16 | 2 | Hint, OpenChest | hint 2, chest 1
17 | 10 | Hint, Cmp, SummonMonsters ×6, Add, OpenChest | hint 2, M0?2, pool 2 tier 1 ×3, pool 2 tier 2 ×1, pool 1 tier 1 ×3, pool 3 tier 2 ×1, pool 1 tier 1 ×1, M0+1, chest 2
18 | 2 | Hint, OpenChest | hint 2, chest 3
19 | 2 | Hint, OpenChest | hint 2, chest 4
20 | 2 | SetDoorState ×2 | door 8, door 10
21 | 2 | Hint, MoveToMap | hint 4, map OutD1.Odm
22 | 4 | Cmp, SetFacetBit, SetTexture, Exit | Q?91
23 | 6 | Cmp, Set, SetFacetBit, SetTexture, SpeakNPC, Exit | Q?91, Q=91, npc 294
24 | 4 | Cmp, Set, GiveItem, Exit | M9?1, M9=1, give 0

## D13

The Monolith · MapStats 28

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 4 | Hint, MazeInfo, StatusText, SetDoorState | hint 20, status 13, door 1
2 | 3 | Hint, StatusText, SetDoorState | hint 20, status 13, door 2
3 | 3 | Hint, StatusText, SetDoorState | hint 4, status 15, door 3
4 | 3 | Hint, StatusText, SetDoorState | hint 3, status 17, door 4
5 | 1 | SetDoorState | door 5
6 | 3 | Hint, StatusText, SetDoorState | hint 20, status 13, door 6
7 | 3 | Hint, StatusText, SetDoorState | hint 4, status 15, door 7
8 | 3 | Hint, StatusText, SetDoorState | hint 8, status 18, door 8
9 | 3 | Hint, StatusText, SetDoorState | hint 2, status 12, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 1 | SetDoorState | door 7
12 | 3 | Hint, StatusText, SetDoorState | hint 5, status 14, door 12
13 | 2 | Hint, OpenChest | hint 7, chest 0
14 | 2 | Hint, OpenChest | hint 7, chest 1
15 | 3 | Hint, StatusText, SetDoorState | hint 3, status 17, door 15
16 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M0?1, status 10, GOLD_ADD_RANDOM+1000, M0+1, status 16
17 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M1?1, status 10, GOLD_ADD_RANDOM+1500, M1+1, status 16
18 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M2?1, status 10, GOLD_ADD_RANDOM+2000, M2+1, status 16
19 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M3?1, status 10, GOLD_ADD_RANDOM+2500, M3+1, status 16
20 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M4?1, status 10, GOLD_ADD_RANDOM+3000, M4+1, status 16
21 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M5?1, status 10, GOLD_ADD_RANDOM+3500, M5+1, status 16
22 | 3 | Hint, StatusText, CastSpell | hint 4, status 15, spell 91
23 | 8 | Hint, Cmp, StatusText ×2, Add ×2, Exit ×2 | hint 3, M6?1, status 10, Gold+5000, M6+1, status 16
24 | 49 | Hint, Cmp ×17, SetTexture ×11, StatusText, ForPlayer ×9, Add ×8, Set, Exit | hint 6, Q?23, status 11, Class?3, M7?0, BASE_PERSONALITY+5, Class?15, Q=23
25 | 2 | Hint, StatusText | hint 1, status 9
26 | 14 | OnLoadMap, Cmp, Exit, SetTexture ×11 | Q?23
50 | 2 | Hint, MoveToMap | hint 19, map OutD1.Odm
51 | 23 | Hint, Cmp ×7, Exit ×6, Set ×6, GiveItem ×2, Add | hint 20, M20?1, M19?1, M17?1, M15?1, M13?1, M11?1, M9?1, M10=1, M12=1, M14=1, M16=1, M18=1, give 0, I+375, M20=1
52 | 18 | Hint, Cmp ×5, Set ×6, Exit ×6 | hint 20, M18?1, M16?1, M14?1, M12?1, M10?1, M9=1, M11=1, M13=1, M15=1, M17=1, M19=1

## D14

Tomb of Ethric the Mad · MapStats 29

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 4, door 1
2 | 2 | Hint, SetDoorState | hint 4, door 2
3 | 2 | Hint, SetDoorState | hint 4, door 3
4 | 2 | Hint, SetDoorState | hint 11, door 4
5 | 3 | Hint, SetDoorState ×2 | hint 1, door 5, door 10
6 | 3 | Hint, SetDoorState ×2 | hint 1, door 6, door 11
7 | 2 | Hint, SetDoorState | hint 11, door 7
8 | 2 | Hint, SetDoorState | hint 11, door 8
9 | 2 | Hint, SetDoorState | hint 11, door 9
10 | 2 | Hint, SetDoorState | hint 11, door 10
11 | 2 | Hint, SetDoorState | hint 11, door 11
13 | 3 | Hint, SetDoorState ×2 | hint 1, door 13, door 12
14 | 2 | Hint, OpenChest | hint 2, chest 0
15 | 2 | Hint, OpenChest | hint 2, chest 1
16 | 2 | Hint, OpenChest | hint 2, chest 2
17 | 2 | Hint, OpenChest | hint 2, chest 3
18 | 2 | Hint, OpenChest | hint 2, chest 4
19 | 2 | Hint, OpenChest | hint 2, chest 5
20 | 2 | Hint, OpenChest | hint 2, chest 6
21 | 4 | Hint, StatusText, ForPlayer, Add | hint 3, status 8, COND_DISEASED3+2
22 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M0?1, status 9, GOLD_ADD_RANDOM+2000, M0+1, status 10
23 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M1?1, status 9, GOLD_ADD_RANDOM+2000, M1+1, status 10
24 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M2?1, status 9, GOLD_ADD_RANDOM+2000, M2+1, status 10
25 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M3?1, status 9, GOLD_ADD_RANDOM+2000, M3+1, status 10
26 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M4?1, status 9, GOLD_ADD_RANDOM+2000, M4+1, status 10
27 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M4?1, status 9, GOLD_ADD_RANDOM+2000, M4+1, status 10
28 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M4?1, status 9, GOLD_ADD_RANDOM+2000, M4+1, status 10
29 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M5?1, status 9, I+164, M5+1, status 10
30 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M6?1, status 9, I+113, M6+1, status 10
31 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M7?1, status 9, I+142, M7+1, status 10
32 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M8?1, status 9, I+158, M8+1, status 10
33 | 2 | Hint, OpenChest | hint 2, chest 7
34 | 2 | Hint, StatusText | hint 6, status 7
35 | 2 | Hint, StatusText | hint 3, status 10
36 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M9?1, status 9, Gold+500, M9+1, status 10
37 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M10?1, status 9, Gold+500, M10+1, status 10
38 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 3, M11?1, status 9, Gold+500, M11+1, status 10
39 | 3 | Hint, StatusText, SetDoorState | hint 11, status 7, door 2
40 | 3 | Hint, StatusText, SetDoorState | hint 11, status 7, door 3
50 | 2 | Hint, MoveToMap | hint 12, map outc2.odm
51 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M29?1, M29=1, give 0
52 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M30?1, M30=1, give 0
53 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M31?1, M31=1, give 0
54 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M32?1, M32=1, give 0
55 | 4 | Cmp, Set, Add, Exit | M33?1, M33=1, I+155
56 | 5 | OnTimer, CastSpell ×4 | spell 6

## D15

Icewind Keep · MapStats 30

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | MazeInfo, SetDoorState | door 1
2 | 5 | Hint, StatusText, FaceExpression, SetDoorState ×2 | hint 9, status 13, door 2, door 16
3 | 4 | Hint, StatusText, SetDoorState ×2 | hint 9, status 13, door 3, door 17
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 3 | Hint, SetDoorState ×2 | hint 9, door 13, door 19
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 2 | Hint, OpenChest | hint 6, chest 0
21 | 2 | Hint, OpenChest | hint 6, chest 1
22 | 2 | Hint, OpenChest | hint 3, chest 2
23 | 2 | Hint, OpenChest | hint 6, chest 3
24 | 2 | Hint, OpenChest | hint 6, chest 4
25 | 9 | Hint, Cmp ×2, OpenChest ×2, Add, Set ×2, Exit | hint 6, M9?1, Q?25, chest 5, M9+1, Q=25, Q=189, chest 7
26 | 2 | Hint, OpenChest | hint 6, chest 6
27 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M0?1, status 12, GOLD_ADD_RANDOM+2000, M0+1, status 14
28 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M1?1, status 12, GOLD_ADD_RANDOM+2000, M1+1, status 14
29 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M2?1, status 12, GOLD_ADD_RANDOM+2000, M2+1, status 14
30 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M3?1, status 12, GOLD_ADD_RANDOM+2000, M3+1, status 14
31 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M4?1, status 12, GOLD_ADD_RANDOM+2000, M4+1, status 14
32 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M5?1, status 12, GOLD_ADD_RANDOM+2000, M5+1, status 14
33 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M6?1, status 12, I+29, M6+1, status 14
34 | 7 | Hint, Cmp, StatusText ×2, Add ×2, Exit | hint 5, M7?1, status 12, I+11, M7+1, status 14
35 | 2 | Hint, StatusText | hint 2, status 11
50 | 2 | Hint, MoveToMap | hint 15, map OutC1.Odm
51 | 4 | Cmp, Set, GiveItem, Exit | M19?1, M19=1, give 0
52 | 4 | Cmp, Set, GiveItem, Exit | M19?1, M19=1, give 0

## D16

Warlord's Fortress · MapStats 31

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | MazeInfo, SetDoorState | door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 1 | SetDoorState | door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 14 | Hint, Cmp ×3, StatusText ×2, Exit ×3, Set, SetDoorState ×2, Subtract ×2 | hint 2, I?565, status 7, I?571, M9?10, M9=10, door 6, I−565, I−571
7 | 14 | Hint, Cmp ×3, StatusText ×2, Exit ×3, Set, SetDoorState ×2, Subtract ×2 | hint 2, I?565, status 7, I?571, M9?10, M9=10, door 7, I−565, I−571
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 2, I?564, status 6, door 9, I−564
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 1 | SetDoorState | door 11
12 | 2 | Hint, SetDoorState | hint 1, door 12
13 | 2 | Hint, SetDoorState | hint 1, door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 1 | SetDoorState | door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 4 | Hint, SetTexture, SetDoorState, Set | hint 12, door 19, M19=1
20 | 13 | Hint, RandomGoTo, MoveToMap ×5, GoTo ×4, StatusText, Exit | hint 1, map 0, status 5
21 | 13 | Hint, RandomGoTo, MoveToMap ×5, GoTo ×4, StatusText, Exit | hint 1, map 0, status 5
22 | 13 | Hint, RandomGoTo, MoveToMap ×5, GoTo ×4, StatusText, Exit | hint 1, map 0, status 5
23 | 13 | Hint, RandomGoTo, MoveToMap ×5, GoTo ×4, StatusText, Exit | hint 1, map 0, status 5
24 | 13 | Hint, RandomGoTo, MoveToMap ×5, GoTo ×4, StatusText, Exit | hint 1, map 0, status 5
25 | 2 | Hint, OpenChest | hint 3, chest 0
26 | 2 | Hint, OpenChest | hint 4, chest 1
27 | 2 | Hint, OpenChest | hint 3, chest 2
28 | 2 | Hint, OpenChest | hint 3, chest 3
29 | 2 | Hint, OpenChest | hint 3, chest 4
30 | 2 | Hint, OpenChest | hint 3, chest 5
31 | 2 | Hint, OpenChest | hint 3, chest 6
32 | 2 | Hint, OpenChest | hint 3, chest 7
33 | 2 | Hint, OpenChest | hint 3, chest 8
34 | 2 | Hint, OpenChest | hint 3, chest 9
35 | 2 | Hint, OpenChest | hint 4, chest 10
36 | 7 | Hint, Cmp, OpenChest ×2, Set ×2, Exit | hint 3, Q?52, chest 11, Q=52, Q=187, chest 0
37 | 2 | Hint, OpenChest | hint 3, chest 12
38 | 2 | Hint, OpenChest | hint 4, chest 13
39 | 2 | Hint, OpenChest | hint 3, chest 14
40 | 2 | Hint, OpenChest | hint 3, chest 15
41 | 2 | Hint, OpenChest | hint 3, chest 16
42 | 2 | Hint, OpenChest | hint 4, chest 17
43 | 2 | Hint, OpenChest | hint 4, chest 18
44 | 2 | Hint, OpenChest | hint 3, chest 19
45 | 7 | Hint, Cmp, StatusText, Add ×2, Set, Exit | hint 9, M0?1, status 10, I+564, I+565, M0=1
46 | 6 | Hint, Cmp, StatusText, Add, Set, Exit | hint 9, M1?1, status 11, I+571, M1=1
47 | 2 | Hint, StatusText | hint 1, status 15
48 | 5 | OnLoadMap, Cmp, GoTo, SetTexture, Exit | M19?1
50 | 2 | Hint, MoveToMap | hint 14, map OutD1.Odm
51 | 4 | Cmp, Set, GiveItem, Exit | M49?1, M49=1, give 0

## D17

Lair of the Wolf · MapStats 32

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 2 | Hint, SetDoorState | hint 1, door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 9, door 8
9 | 1 | SetDoorState | door 9
10 | 1 | SetDoorState | door 10
11 | 2 | Hint, SetDoorState | hint 1, door 11
12 | 1 | SetDoorState | door 12
13 | 1 | SetDoorState | door 13
14 | 2 | Hint, SetDoorState | hint 1, door 14
15 | 2 | Hint, SetDoorState | hint 1, door 15
16 | 2 | Hint, SetDoorState | hint 1, door 16
17 | 2 | Hint, SetDoorState | hint 1, door 17
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 2 | Hint, SetDoorState | hint 1, door 19
20 | 2 | Hint, SetDoorState | hint 1, door 20
21 | 2 | Hint, SetDoorState | hint 1, door 21
22 | 2 | Hint, SetDoorState | hint 1, door 22
23 | 2 | Hint, SetDoorState | hint 1, door 23
24 | 2 | Hint, SetDoorState | hint 1, door 24
25 | 2 | Hint, SetDoorState | hint 1, door 25
26 | 2 | SetDoorState ×2 | door 9, door 34
27 | 1 | SetDoorState | door 12
28 | 1 | SetDoorState | door 10
29 | 15 | SetDoorState ×3, SummonMonsters ×2, PlaySound, RandomGoTo, FaceExpression ×4, Exit ×4 | door 8, pool 1 tier 1 ×2, pool 2 tier 2 ×4, door 2, door 3
30 | 2 | Hint, SetDoorState | hint 1, door 30
31 | 2 | SetDoorState ×2 | door 32, door 33
32 | 1 | SetDoorState | door 32
33 | 1 | SetDoorState | door 33
34 | 3 | Hint, SetDoorState ×2 | hint 3, door 34, door 9
35 | 2 | Hint, SetDoorState | hint 1, door 35
36 | 3 | Hint, SetDoorState ×2 | hint 1, door 36, door 37
37 | 3 | Hint, SetDoorState ×2 | hint 1, door 38, door 39
38 | 3 | Hint, SetDoorState ×2 | hint 1, door 28, door 29
39 | 3 | Hint, SetDoorState ×2 | hint 1, door 26, door 27
40 | 2 | Hint, OpenChest | hint 2, chest 1
41 | 2 | Hint, OpenChest | hint 2, chest 2
42 | 2 | Hint, OpenChest | hint 2, chest 3
43 | 2 | Hint, OpenChest | hint 2, chest 4
44 | 2 | Hint, OpenChest | hint 2, chest 5
45 | 2 | Hint, OpenChest | hint 2, chest 6
46 | 2 | Hint, OpenChest | hint 2, chest 7
47 | 1 | MoveToMap | map 0
48 | 1 | MoveToMap | map 0
49 | 1 | MoveToMap | map 0
50 | 1 | MoveToMap | map 0
51 | 1 | MoveToMap | map 0
52 | 1 | MoveToMap | map 0
54 | 11 | Hint, Cmp ×2, Exit, SetTexture ×5, Set, SetDoorState | hint 6, I?459, Q?20, Q=17, door 53
55 | 4 | Cmp, SetFacetBit, SetTexture, Exit | Q?35
56 | 7 | Cmp ×2, Exit, Add ×2, StatusText, Set | Q?20, Q?142, HOUR_IS+900, status 5, I+459, Q=20
58 | 2 | Hint, MoveToMap | hint 4, map outb2.odm
59 | 12 | SummonMonsters ×2, PlaySound, RandomGoTo, FaceExpression ×4, Exit ×4 | pool 1 tier 1 ×1, pool 1 tier 2 ×2
61 | 14 | SetDoorState ×2, SummonMonsters ×2, PlaySound, RandomGoTo, FaceExpression ×4, Exit ×4 | door 14, door 15, pool 1 tier 1 ×2, pool 1 tier 2 ×1
62 | 2 | Hint, OpenChest | hint 8, chest 8
63 | 2 | Hint, OpenChest | hint 8, chest 9
64 | 2 | Hint, OpenChest | hint 8, chest 10
65 | 2 | Hint, OpenChest | hint 8, chest 11
67 | 13 | SetDoorState, SummonMonsters ×2, PlaySound, RandomGoTo, FaceExpression ×4, Exit ×4 | door 1, pool 1 tier 1 ×1, pool 2 tier 2 ×6
68 | 15 | SetDoorState ×3, SummonMonsters ×2, PlaySound, RandomGoTo, FaceExpression ×4, Exit ×4 | door 1, pool 1 tier 1 ×1, pool 2 tier 2 ×6, door 2, door 3
73 | 2 | Hint, StatusText | hint 8, status 17
74 | 8 | OnLoadMap, Cmp, Exit, SetTexture ×5 | Q?17
90 | 4 | Cmp, Set, SpeakNPC, Exit | Q?35, Q=142, npc 295

## D18

Gharik's Forge · MapStats 33

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 2
2 | 2 | SetDoorState ×2 | door 1, door 2
3 | 3 | Hint, SetDoorState ×2 | hint 2, door 3, door 4
4 | 3 | Hint, SetDoorState ×2 | hint 2, door 5, door 6
5 | 3 | Hint, SetDoorState ×2 | hint 2, door 7, door 8
6 | 3 | Hint, SetDoorState ×2 | hint 2, door 9, door 10
7 | 3 | Hint, SetDoorState ×2 | hint 2, door 11, door 12
8 | 4 | Hint, SetDoorState ×3 | hint 2, door 13, door 14, door 49
9 | 3 | Hint, SetDoorState ×2 | hint 2, door 15, door 16
10 | 3 | Hint, SetDoorState ×2 | hint 2, door 17, door 18
11 | 3 | Hint, SetDoorState ×2 | hint 2, door 19, door 20
12 | 3 | Hint, SetDoorState ×2 | hint 2, door 21, door 22
13 | 3 | Hint, SetDoorState ×2 | hint 2, door 23, door 24
14 | 3 | Hint, SetDoorState ×2 | hint 2, door 25, door 26
15 | 3 | Hint, SetDoorState ×2 | hint 2, door 27, door 28
16 | 15 | Hint, Cmp ×4, GoTo ×2, ForPlayer, StatusText, Exit, SetDoorState ×2, Subtract ×2, Add | hint 2, Q?11, Q?199, I?487, Q?376, status 6, door 29, door 30, I−487, Q+376, Q−199
17 | 3 | Hint, SetDoorState ×2 | hint 2, door 31, door 32
18 | 3 | Hint, SetDoorState ×2 | hint 2, door 33, door 34
19 | 3 | Hint, SetDoorState ×2 | hint 2, door 35, door 36
20 | 3 | Hint, SetDoorState ×2 | hint 2, door 37, door 38
21 | 3 | Hint, SetDoorState ×2 | hint 2, door 39, door 40
22 | 2 | Hint, SetDoorState | hint 2, door 22
23 | 2 | Hint, SetDoorState | hint 2, door 23
24 | 2 | Hint, SetDoorState | hint 2, door 24
25 | 2 | Hint, SetDoorState | hint 2, door 25
26 | 2 | Hint, SetDoorState | hint 2, door 26
29 | 2 | Hint, SetDoorState | hint 2, door 29
30 | 2 | Hint, SetDoorState | hint 2, door 30
31 | 3 | Hint, Set, MoveToMap | hint 4, M0=0, map 0
32 | 3 | Hint, Set, MoveToMap | hint 4, M0=0, map 0
33 | 3 | Hint, SetDoorState ×2 | hint 2, door 48, door 41
34 | 3 | Hint, SetDoorState ×2 | hint 2, door 42, door 50
35 | 3 | Hint, SetDoorState ×2 | hint 2, door 43, door 53
36 | 3 | Hint, SetDoorState ×2 | hint 2, door 44, door 51
38 | 3 | Hint, SetDoorState ×2 | hint 2, door 45, door 48
39 | 4 | Hint, SetDoorState ×3 | hint 2, door 46, door 52, door 49
40 | 3 | Hint, SetDoorState ×2 | hint 2, door 47, door 49
41 | 3 | Hint, Set, MoveToMap | hint 4, M0=0, map 0
42 | 3 | Hint, Set, MoveToMap | hint 4, M0=0, map 0
43 | 3 | Hint, Set, MoveToMap | hint 4, M0=0, map 0
44 | 2 | Hint, OpenChest | hint 5, chest 1
45 | 2 | Hint, OpenChest | hint 5, chest 2
46 | 2 | Hint, OpenChest | hint 5, chest 3
47 | 2 | Hint, OpenChest | hint 5, chest 4
48 | 9 | Hint, Cmp ×2, Set ×3, OpenChest ×2, Exit | hint 5, M49?1, Q?5, M49=1, chest 5, Q=5, Q=183, chest 8
49 | 2 | Hint, OpenChest | hint 5, chest 6
50 | 2 | Hint, OpenChest | hint 5, chest 7
51 | 1 | Set | M0=1
52 | 2 | OnLoadMap, Set | M0=0
53 | 1 | Set | M0=0
54 | 4 | OnTimer, Cmp, Exit, DamagePlayer | M0?1, damage 25
55 | 2 | Hint, StatusText | hint 1, status 3
56 | 13 | OnTimer, RandomGoTo, SummonObject ×6, Exit ×5 | —
57 | 11 | OnTimer, RandomGoTo, SummonObject ×5, Exit ×4 | —
58 | 13 | OnTimer, RandomGoTo, SummonObject ×6, Exit ×5 | —
59 | 9 | OnTimer, RandomGoTo, SummonObject ×4, Exit ×3 | —
60 | 9 | OnTimer, RandomGoTo, SummonObject ×4, Exit ×3 | —
61 | 11 | OnTimer, RandomGoTo, SummonObject ×5, Exit ×4 | —
62 | 17 | Hint, Cmp, Add ×7, StatusText, RandomGoTo, Exit ×6 | hint 8, M1?4, M1+1, status 7, I+349, I+359, I+362, I+372, I+353, I+350
90 | 2 | Hint, MoveToMap | hint 9, map OutE3.Odm
91 | 6 | Cmp ×2, Set ×2, Add, Exit | M44?1, PlayerBit?30, M44=1, PlayerBit=30, FIRE_RESISTANCE+25

## D19

Agar's Laboratory · MapStats 34

Event | Records | Operations | Selected operands
--- | --- | --- | ---
2 | 4 | Hint, MazeInfo, SetDoorState ×2 | hint 1, door 2, door 16
3 | 3 | Hint, SetDoorState ×2 | hint 1, door 3, door 15
4 | 9 | Hint, Set, SetDoorState ×4, FaceExpression, Cmp, Exit | hint 1, M1=1, door 4, door 5, door 6, M0?1, door 18
7 | 9 | Hint, Set, SetDoorState ×4, FaceExpression, Cmp, Exit | hint 1, M0=1, door 7, door 8, door 9, M1?1, door 18
10 | 5 | Hint, SetDoorState ×3, FaceExpression | hint 1, door 10, door 11, door 12
13 | 5 | Cmp, StatusText, SetDoorState, Add, Exit | M19?1, status 6, door 13, M19+1
14 | 2 | Hint, SetDoorState | hint 4, door 14
15 | 3 | Hint, SetDoorState ×2 | hint 1, door 15, door 3
16 | 1 | SetDoorState | door 16
17 | 1 | Exit | —
18 | 2 | Hint, OpenChest | hint 3, chest 0
19 | 2 | Hint, OpenChest | hint 3, chest 1
20 | 2 | Hint, OpenChest | hint 3, chest 0
21 | 2 | OnTimer, CastSpell | spell 32
25 | 5 | Hint, Cmp, Set, Add, Exit | hint 10, M4?1, M4=1, I+436
26 | 5 | Hint, Cmp, Set, Add, Exit | hint 10, M5?1, M5=1, I+436
27 | 5 | Hint, Cmp, Set, Add, Exit | hint 10, M6?1, M6=1, I+436
30 | 2 | SetDoorState ×2 | door 16, door 2
31 | 3 | Hint, SetDoorState ×2 | hint 1, door 15, door 3
35 | 10 | Hint ×2, ForPlayer, Cmp, Set ×3, Exit, Add, StatusText | hint 11, COND_CURSED?0, COND_DEAD=0, BASE_INTELLECT+50, PlayerBit=36, status 12, COND_CURSED=0
50 | 2 | Hint, MoveToMap | hint 9, map OutB1.Odm

## D20

Caves of the Dragon Riders · MapStats 35

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, OpenChest | hint 1, chest 1
2 | 2 | Hint, OpenChest | hint 1, chest 2
3 | 2 | Hint, OpenChest | hint 1, chest 3
4 | 2 | Hint, OpenChest | hint 1, chest 4
5 | 2 | Hint, OpenChest | hint 1, chest 5
6 | 2 | Hint, OpenChest | hint 1, chest 6
7 | 2 | Hint, OpenChest | hint 1, chest 7
9 | 2 | Hint, OpenChest | hint 1, chest 8
10 | 1 | OpenChest | chest 9
11 | 2 | Hint, OpenChest | hint 1, chest 10
12 | 2 | Hint, OpenChest | hint 1, chest 11
13 | 2 | Hint, OpenChest | hint 1, chest 12
14 | 2 | Hint, OpenChest | hint 1, chest 13
15 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M0?1, M0=1, give 5
16 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M1?1, M1=1, give 78
17 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M2?1, M2=1, give 8
18 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M3?1, M3=1, give 78
19 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M4?1, M4=1, give 30
20 | 5 | Hint, Cmp, Set, GiveItem, Exit | hint 3, M5?1, M5=1, give 41
50 | 2 | Hint, MoveToMap | hint 2, map OutB1.Odm

## T1

Temple of Baa · MapStats 36

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 9 | Hint, MazeInfo, ForPlayer ×2, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 1, I?558, status 8, I−558, door 1
2 | 8 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 1, I?557, status 5, door 2, I−557
3 | 8 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract | hint 1, I?563, status 6, door 3, I−563
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 13 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract, SummonMonsters ×5 | hint 1, I?556, status 4, door 5, I−556, pool 3 tier 3 ×2, pool 3 tier 2 ×2, pool 3 tier 1 ×2, pool 1 tier 1 ×1
6 | 13 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract, SummonMonsters ×5 | hint 1, I?562, status 10, door 6, I−562, pool 3 tier 3 ×2, pool 3 tier 2 ×2, pool 3 tier 1 ×2, pool 1 tier 1 ×1
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 13 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract, SummonMonsters ×5 | hint 1, I?555, status 9, door 9, I−555, pool 3 tier 3 ×2, pool 3 tier 2 ×2, pool 3 tier 1 ×2, pool 1 tier 1 ×1
10 | 13 | Hint, ForPlayer ×2, Cmp, StatusText, Exit, SetDoorState, Subtract, SummonMonsters ×5 | hint 1, I?561, status 11, door 10, I−561, pool 3 tier 3 ×2, pool 3 tier 2 ×2, pool 3 tier 1 ×2, pool 1 tier 1 ×1
11 | 3 | Hint, SetDoorState ×2 | hint 1, door 11, door 12
12 | 3 | Hint, SetMessage, SimpleMessage | hint 23, msg 20
14 | 3 | Hint, SetMessage, SimpleMessage | hint 23, msg 21
15 | 3 | Hint, SetDoorState ×2 | hint 1, door 15, door 16
16 | 3 | Hint, SetMessage, SimpleMessage | hint 23, msg 22
17 | 3 | Hint, SetDoorState ×2 | hint 1, door 17, door 18
18 | 2 | Hint, SetDoorState | hint 1, door 18
19 | 14 | Hint, Cmp ×2, GoTo, Add, StatusText ×2, Exit, Set ×5, DamagePlayer | hint 1, M2?1, M3+1, M3?2, status 30, M3=1, damage 10, M2=0, M3=0, M4=0, M8=0, status 7
20 | 23 | Hint, Cmp ×5, GoTo, Add, Exit ×4, Set ×5, DamagePlayer, StatusText, SetDoorState ×4 | hint 1, M4?1, M8+1, M8?2, M2?1, M3?1, M8=1, damage 10, status 7, door 20, door 19, door 21, door 22, M2=0, M3=0, M4=0, M8=0
21 | 15 | Hint, Cmp ×2, GoTo, Add, StatusText ×2, Exit ×2, Set ×5, DamagePlayer | hint 1, M3?1, M4+1, M4?2, status 30, M3=1, damage 10, M2=0, M3=0, M4=0, M8=0, status 7
22 | 9 | Hint, Add, Cmp, StatusText ×2, Exit ×2, Set, DamagePlayer | hint 1, M2+1, M2?2, status 30, M2=1, damage 10, status 7
23 | 26 | Hint, Cmp, OpenChest ×2, Set, SummonMonsters ×20, Exit | hint 3, M19?1, chest 0, M19=1, pool 3 tier 3 ×2, pool 3 tier 2 ×2, pool 3 tier 1 ×2, pool 1 tier 1 ×1
24 | 3 | Hint, SetMessage, SimpleMessage | hint 23, msg 18
26 | 6 | ForPlayer, Cmp ×2, CastSpell, StatusText, Exit | SKILL_PERCEPTION?1, COND_CURSED?1, spell 91, status 19
27 | 2 | Hint, OpenChest | hint 3, chest 1
28 | 2 | Hint, OpenChest | hint 3, chest 2
29 | 2 | Hint, OpenChest | hint 3, chest 3
30 | 2 | Hint, OpenChest | hint 3, chest 4
31 | 2 | Hint, OpenChest | hint 3, chest 5
32 | 6 | Hint, Cmp, Add, StatusText, Set, Exit | hint 29, M10?1, I+556, status 24, M10=1
34 | 8 | Hint, Cmp, StatusText ×2, Exit ×2, Subtract, Add | hint 26, M14?1, status 12, M14−1, HP+20, status 28
50 | 2 | Hint, MoveToMap | hint 2, map OutD3.Odm
51 | 2 | OnTimer, CastSpell | spell 6
52 | 104 | Cmp, PlaySound, SummonMonsters ×100, Set, Exit | M29?1, pool 3 tier 3 ×1, pool 3 tier 2 ×1, pool 3 tier 1 ×1, M29=1
53 | 4 | Cmp, Add, Set, Exit | M24?1, Gold+5000, M24=1
70 | 5 | OnLoadMap, Set ×4 | M2=0, M3=0, M4=0, M8=0

## T2

Temple of the Fist · MapStats 37

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, Exit | hint 1
3 | 3 | Hint, SetDoorState, StatusText | hint 6, door 3, status 10
4 | 3 | Hint, SetDoorState ×2 | hint 5, door 4, door 2
5 | 2 | Hint, OpenChest | hint 2, chest 0
6 | 2 | Hint, OpenChest | hint 2, chest 1
7 | 2 | Hint, OpenChest | hint 4, chest 2
8 | 3 | ForPlayer, Subtract, StatusText | MIGHT_BONUS−10, status 8
9 | 6 | Hint, Cmp, SetSprite, Add, StatusText, Exit | hint 3, Q?21, Q+21, status 9
10 | 2 | Hint, StatusText | hint 1, status 11
11 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?21
50 | 2 | Hint, MoveToMap | hint 13, map OutD2.Odm
55 | 4 | Cmp, Set, Add, Exit | M0?1, M0=1, I+275
56 | 4 | Cmp, Set, Add, Exit | M1?1, M1=1, I+275
57 | 4 | Cmp, Set, Add, Exit | M2?1, M2=1, I+275
58 | 4 | Cmp, Set, Add, Exit | M3?1, M3=1, I+275

## T3

Temple of Tsantsa · MapStats 38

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
12 | 2 | Hint, OpenChest | hint 3, chest 1
13 | 2 | Hint, OpenChest | hint 3, chest 2
14 | 2 | Hint, OpenChest | hint 3, chest 4
15 | 2 | Hint, OpenChest | hint 3, chest 5
16 | 2 | Hint, OpenChest | hint 3, chest 6
17 | 3 | Hint, SetDoorState ×2 | hint 2, door 12, door 13
18 | 1 | Set | M2=1
19 | 6 | Hint, Cmp, StatusText, Exit, Subtract, SetDoorState | hint 4, I?566, status 5, I−566, door 25
20 | 6 | Hint, SetDoorState ×2, Add, Cmp, Exit | hint 2, door 14, M0+1, M0?2, door 16
21 | 6 | Hint, SetDoorState ×2, Add, Cmp, Exit | hint 2, door 15, M0+1, M0?2, door 16
23 | 3 | Hint, SetDoorState ×2 | hint 2, door 18, door 19
24 | 3 | Hint, SetDoorState ×2 | hint 2, door 20, door 21
25 | 1 | SetDoorState | door 17
26 | 3 | Hint, SetDoorState ×2 | hint 2, door 22, door 23
27 | 1 | Set | M2=0
28 | 4 | OnTimer, Cmp, Exit, DamagePlayer | M2?1, damage 5
29 | 2 | Hint, SetDoorState | hint 1, door 24
30 | 5 | Cmp, SpeakNPC, Set ×2, Exit | Q?6, npc 155, NPC=155, Q=6
31 | 2 | Hint, OpenChest | hint 3, chest 3
50 | 1 | MoveToMap | map OutD2.Odm
55 | 4 | Cmp, Set, GiveItem, Exit | M0?1, M0=1, give 0

## T4

Temple of the Sun · MapStats 39

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 2 | MazeInfo, SetDoorState | door 1
2 | 1 | SetDoorState | door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, OpenChest | hint 2, chest 0
5 | 2 | Hint, OpenChest | hint 2, chest 1
6 | 2 | Hint, OpenChest | hint 2, chest 2
7 | 2 | Hint, OpenChest | hint 2, chest 3
8 | 2 | Hint, OpenChest | hint 3, chest 4
9 | 2 | Hint, OpenChest | hint 2, chest 5
10 | 2 | Hint, OpenChest | hint 2, chest 6
11 | 2 | Hint, OpenChest | hint 3, chest 7
12 | 2 | Hint, OpenChest | hint 2, chest 8
13 | 12 | Hint, Cmp ×2, Set ×3, Add, Exit ×2, GiveItem ×3 | hint 4, Q?51, Q=51, I+434, Q=188, M4?1, give 0, M4=1
14 | 2 | Hint, MoveToMap | hint 6, map OutD2.Odm
15 | 4 | OnTimer, SetLight ×2, SetTexture | —
16 | 4 | OnTimer, SetLight ×2, SetTexture | —
17 | 4 | OnTimer, SetLight ×2, SetTexture | —
18 | 4 | OnTimer, SetLight ×2, SetTexture | —
19 | 14 | OnLoadMap, Cmp ×4, SetLight ×4, SetTexture ×2, Exit ×3 | HOUR_IS?2100, HOUR_IS?2000, HOUR_IS?600, HOUR_IS?500
20 | 4 | Cmp, Set, Add, Exit | M0?1, M0=1, I+286
21 | 4 | Cmp, Set, Add, Exit | M1?1, M1=1, I+286
22 | 4 | Cmp, Set, Add, Exit | M2?1, M2=1, I+286
23 | 4 | Cmp, Set, Add, Exit | M3?1, M3=1, I+286

## T5

Temple of the Moon · MapStats 40

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 6 | Hint, Cmp, StatusText, Exit, SetDoorState ×2 | hint 1, M6?21, status 12, door 3, door 4
5 | 3 | Hint, SetDoorState ×2 | hint 1, door 5, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 2 | Hint, SetDoorState | hint 1, door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 4 | Hint, SetDoorState ×3 | hint 2, door 11, door 12, door 16
13 | 2 | Hint, OpenChest | hint 3, chest 1
14 | 2 | Hint, OpenChest | hint 3, chest 2
15 | 2 | Hint, OpenChest | hint 3, chest 3
16 | 23 | Hint, Cmp ×4, DamagePlayer, Set ×3, Add ×6, StatusText ×2, Exit ×2, ForPlayer ×4 | hint 4, M7?1, M3?1, M0?1, damage 10, M7=1, M3=1, M6+3, status 15, BASE_MIGHT+5, BASE_MIGHT?50, status 13
17 | 20 | Hint, Cmp ×2, Set ×2, Add ×6, ForPlayer ×4, StatusText ×2, Exit ×2, DamagePlayer | hint 5, M7?1, M5?1, M5=1, M6+1, BASE_PERSONALITY+5, status 13, damage 10, status 15
18 | 22 | Hint, Cmp ×3, DamagePlayer, Set ×3, Add ×6, StatusText ×2, Exit ×2, ForPlayer ×4 | hint 6, M7?1, M1?1, M3?1, damage 10, M7=1, M1=1, M6+4, status 15, BASE_ENDURANCE+5, status 13
19 | 22 | Hint, Cmp ×3, DamagePlayer, Set ×3, Add ×6, StatusText ×2, Exit ×2, ForPlayer ×4 | hint 7, M7?1, M0?1, M5?1, damage 10, M7=1, M6+2, M0=1, status 15, BASE_ACCURACY+5, status 13
20 | 22 | Hint, Cmp ×3, Set ×3, DamagePlayer, Add ×6, StatusText ×2, Exit ×2, ForPlayer ×4 | hint 8, M7?1, M4?1, M1?1, M4=1, M7=1, damage 10, M6+5, status 15, BASE_SPEED+5, status 13
21 | 22 | Hint, Cmp ×3, DamagePlayer, Set ×3, Add ×6, StatusText ×2, Exit ×2, ForPlayer ×4 | hint 9, M7?1, M2?1, M4?1, damage 10, M7=1, M2=1, M6+6, status 15, BASE_LUCK+2, BASE_LUCK+5, status 13
22 | 3 | Hint, SetMessage, SimpleMessage | hint 11, msg 14
23 | 2 | Hint, SetDoorState | hint 1, door 13
24 | 2 | Hint, SetDoorState | hint 1, door 14
25 | 2 | Hint, SetDoorState | hint 1, door 15
27 | 8 | Hint, Cmp ×4, Exit ×2, SpeakNPC | hint 10, Q?174, Q?119, HOUR_IS?1, HOUR_IS?0, npc 306
50 | 2 | Hint, MoveToMap | hint 16, map outc2.odm
51 | 4 | Cmp, Set, GiveItem, Exit | M19?1, M19=1, give 0
52 | 4 | Cmp, Set, Add, Exit | M20?1, M20=1, I+239
53 | 4 | Cmp, Set, Add, Exit | M21?1, M21=1, I+239
54 | 4 | Cmp, Set, Add, Exit | M22?1, M22=1, I+239
55 | 4 | Cmp, Set, Add, Exit | M23?1, M23=1, I+239
56 | 4 | Cmp, Set, Add, Exit | M24?1, M24=1, I+239

## T6

Supreme Temple of Baa · MapStats 41

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 3 | Hint, MazeInfo, SetDoorState | hint 1, door 1
2 | 2 | Hint, SetDoorState | hint 1, door 2
3 | 2 | Hint, SetDoorState | hint 1, door 3
4 | 2 | Hint, SetDoorState | hint 1, door 4
5 | 1 | SetDoorState | door 5
6 | 2 | Hint, SetDoorState | hint 1, door 6
7 | 2 | Hint, SetDoorState | hint 1, door 7
8 | 2 | Hint, SetDoorState | hint 1, door 8
9 | 1 | SetDoorState | door 9
10 | 2 | Hint, SetDoorState | hint 1, door 10
11 | 1 | SetDoorState | door 11
12 | 4 | Hint, SetDoorState ×3 | hint 3, door 16, door 13, door 15
13 | 4 | Hint, SetDoorState ×3 | hint 3, door 17, door 12, door 14
14 | 4 | Hint, SetDoorState ×3 | hint 3, door 18, door 13, door 15
15 | 4 | Hint, SetDoorState ×3 | hint 3, door 19, door 12, door 14
16 | 1 | SetDoorState | door 20
17 | 2 | Hint, OpenChest | hint 2, chest 1
18 | 2 | Hint, OpenChest | hint 2, chest 2
19 | 2 | Hint, OpenChest | hint 2, chest 3
20 | 2 | Hint, OpenChest | hint 2, chest 4
21 | 2 | Hint, OpenChest | hint 2, chest 5
22 | 2 | Hint, OpenChest | hint 2, chest 6
23 | 3 | Hint, OpenChest, SetDoorState | hint 2, chest 7, door 5
24 | 2 | Hint, OpenChest | hint 2, chest 8
30 | 1 | SetDoorState | door 21
31 | 3 | Hint, Set, MoveToMap | hint 6, Q=176, map sewer.blv
32 | 8 | Hint, Cmp, Set ×2, SetMessage, SetSprite, Add, Exit | hint 4, Q?53, Q=53, msg 5, I+550, Q=191
33 | 4 | OnLoadMap, Cmp, Exit, SetSprite | Q?53
34 | 1 | DamagePlayer | damage 1000
35 | 2 | Hint, MoveToMap | hint 5, map outA3.odm
36 | 4 | Cmp, Set, Add, Exit | M0?1, M0=1, I+54
37 | 11 | Cmp, SummonMonsters ×8, Set, Exit | M1?1, pool 3 tier 1 ×1, pool 3 tier 2 ×1, pool 3 tier 3 ×1, M1=1
40 | 5 | Hint, Cmp, Set, DamagePlayer, StatusText | hint 8, Q?315, Q=315, damage 75, status 9
41 | 5 | Hint, Cmp, Set, DamagePlayer, StatusText | hint 10, Q?316, Q=316, damage 75, status 11
42 | 5 | Hint, Cmp, Set, DamagePlayer, StatusText | hint 12, Q?317, Q=317, damage 75, status 12
43 | 13 | Hint, Cmp ×4, GoTo ×3, StatusText ×2, Add, Set, Exit | hint 14, Q?318, Q?315, Q?316, Q?317, status 15, FIRE_RESISTANCE+10, Q=318, status 22
44 | 13 | Hint, Cmp ×4, GoTo ×3, StatusText ×2, Add, Set, Exit | hint 16, Q?319, Q?315, Q?316, Q?317, status 17, ELEC_RESISTANCE+10, Q=319, status 22
45 | 13 | Hint, Cmp ×4, GoTo ×3, StatusText ×2, Add, Set, Exit | hint 18, Q?320, Q?315, Q?316, Q?317, status 19, COLD_RESISTANCE+10, Q=320, status 22
46 | 13 | Hint, Cmp ×4, GoTo ×3, StatusText ×2, Add, Set, Exit | hint 20, Q?321, Q?315, Q?316, Q?317, status 21, MAGIC_RESISTANCE+10, Q=321, status 22

## T7

Superior Temple of Baa · MapStats 42

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 7 | Hint, MazeInfo, ForPlayer, CheckSkill, DamagePlayer, Exit, SetDoorState | hint 1, skill 26, damage 50, door 1
2 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 2
3 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 3
4 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 4
5 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 5
6 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 6
7 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 7
8 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 8
9 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 9
10 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 10
11 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 11
12 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 12
13 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 13
14 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 14
15 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 15
16 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 16
17 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 17
18 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 18
19 | 6 | Hint, SetDoorState, Cmp, Set ×2, Exit | hint 1, door 19, M12?1, M8=1, M14=1
20 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 20
21 | 6 | Hint, ForPlayer, Cmp, DamagePlayer, Exit, SetDoorState | hint 1, SKILL_PERCEPTION?4, damage 50, door 21
27 | 2 | Hint, OpenChest | hint 3, chest 1
28 | 2 | Hint, OpenChest | hint 3, chest 5
29 | 2 | Hint, OpenChest | hint 3, chest 6
34 | 2 | Hint, Exit | hint 9
36 | 3 | Hint, SetMessage, SimpleMessage | hint 21, msg 6
38 | 2 | Hint, OpenChest | hint 3, chest 2
39 | 5 | Hint, Cmp, DamagePlayer, Exit, OpenChest | hint 3, SKILL_PERCEPTION?2, damage 200, chest 3
40 | 24 | Hint, Cmp ×5, ForPlayer, StatusText ×2, GoTo ×2, Exit ×3, Set ×4, SummonMonsters ×2, OpenChest ×2, Subtract ×2 | hint 3, M19?1, I?567, status 22, I?492, M10?1, M10=1, pool 2 tier 2 ×2, Q?8, M19=1, chest 7, I−567, I−492, Q=8, Q=190, chest 8
42 | 5 | Hint, Cmp, Set, Add, Exit | hint 20, M4?1, M4=1, I+388
45 | 2 | Hint, OpenChest | hint 3, chest 4
60 | 1 | MoveToMap | map OutB1.Odm
61 | 1 | CastSpell | spell 15
62 | 2 | CastSpell ×2 | spell 15
63 | 2 | CastSpell ×2 | spell 15
64 | 1 | CastSpell | spell 6
65 | 2 | CastSpell ×2 | spell 15
66 | 2 | CastSpell ×2 | spell 15
67 | 2 | CastSpell ×2 | spell 15
68 | 2 | CastSpell ×2 | spell 15
69 | 2 | CastSpell ×2 | spell 15
70 | 2 | CastSpell ×2 | spell 15
71 | 5 | Hint, StatusText, Cmp, Set, Exit | hint 7, status 8, M9?1, M9=1
72 | 7 | Hint, Cmp, DamagePlayer, StatusText ×2, Exit, Set | hint 9, M9?1, damage 20, status 15, status 10, M10=1
73 | 7 | Hint, Cmp, DamagePlayer, StatusText ×2, Exit, Set | hint 11, M10?1, damage 20, status 15, status 12, M11=1
74 | 10 | Hint, Cmp ×2, DamagePlayer, StatusText ×2, Exit ×2, Set ×2 | hint 13, M11?1, damage 20, status 15, status 14, M12=1, M8?1, M14=1
75 | 12 | Hint, Cmp ×2, StatusText ×3, DamagePlayer, Exit ×2, Add, Subtract, Set | hint 16, M14?1, status 17, damage 100, PlayerBit?41, status 18, XP+50000, Rep−500, PlayerBit=41, status 19
76 | 2 | Hint, DamagePlayer | hint 23, damage 30

## T8

Temple of the Snake · MapStats 43

Event | Records | Operations | Selected operands
--- | --- | --- | ---
1 | 5 | Hint, MazeInfo, SetDoorState, SetTexture, Set | hint 1, door 1, M2=1
2 | 1 | SetDoorState | door 2
3 | 5 | Hint, SetDoorState, Set, SetTexture ×2 | hint 1, door 3, M1=1
4 | 4 | Hint, SetDoorState, SetTexture, Set | hint 1, door 4, M3=1
5 | 3 | SetDoorState, SetTexture, Set | door 1, M4=1
6 | 2 | Hint, OpenChest | hint 2, chest 1
7 | 2 | Hint, OpenChest | hint 3, chest 2
8 | 2 | Hint, OpenChest | hint 3, chest 3
9 | 2 | Hint, OpenChest | hint 3, chest 4
10 | 2 | Hint, OpenChest | hint 3, chest 5
11 | 5 | Hint, Cmp, DamagePlayer, Set, OpenChest | hint 2, M5?1, damage 200, M5=1, chest 6
12 | 5 | Hint, Cmp, DamagePlayer, Set, OpenChest | hint 2, M6?1, damage 200, M6=1, chest 7
13 | 2 | Hint, OpenChest | hint 3, chest 8
14 | 2 | Hint, OpenChest | hint 3, chest 9
16 | 1 | DamagePlayer | damage 40
17 | 1 | DamagePlayer | damage 40
18 | 1 | DamagePlayer | damage 50
19 | 1 | DamagePlayer | damage 50
20 | 1 | DamagePlayer | damage 50
21 | 2 | StatusText, MoveToMap | status 6, map 0
22 | 5 | OnTimer, Cmp, Exit, SetTexture ×2 | M1?1
23 | 10 | OnLoadMap, Cmp ×3, GoTo ×2, SetTexture ×3, Exit | M2?1, M3?1, M4?1
24 | 4 | OnTimer, Cmp, CastSpell, Exit | M3?1, spell 32
25 | 6 | Hint, Cmp, Set ×2, SpeakNPC, Exit | hint 9, Q?203, Q=203, npc 108, NPC=108
50 | 2 | Hint, MoveToMap | hint 4, map OutB2.Odm
