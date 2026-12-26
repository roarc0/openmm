# House and profession coverage

[MM6 guide](README.md) · [Evidence and method](evidence.md)

Use this index with [town and inventory rules](economy.md). House records are joined to the original NPCData location and EnterHouse operands. Some entrances resolve through other commands. A dash in a cross-reference is a prompt to investigate, not proof the player cannot visit.

## All numbered NPC professions

Chance is a weight. Cost is the raw numeric field. Active indicates that the table supplies an action label. Check passive effects and payment separately for every row. The three flags come from the matching personality column in NPCBTB. B = beg, R = bribe, T = threaten. A dash means no flag was set, ? means no matching column.

ID | Role | Chance | Cost | Personality | Active | Social flags
--- | --- | --- | --- | --- | --- | ---
1 | Smith | 10 | 200 | Merchant | — | RT
2 | Armorer | 10 | 200 | Merchant | — | RT
3 | Alchemist | 10 | 400 | Sorcerer | — | BT
4 | Scholar | 10 | 500 | Scholar | — | BT
5 | Guide | 10 | 100 | Adventurer | — | BR
6 | Tracker | 10 | 200 | Adventurer | — | BR
7 | Pathfinder | 10 | 300 | Adventurer | — | BR
8 | Sailor | 10 | 100 | Peasant | — | BRT
9 | Navigator | 10 | 200 | Scholar | — | BT
10 | Healer | 10 | 500 | Priest | yes | BR
11 | Expert Healer | 10 | 2000 | Priest | yes | BR
12 | Master Healer | 10 | 5000 | Priest | yes | BR
13 | Teacher | 10 | 300 | Scholar | — | BT
14 | Instructor | 10 | 700 | Scholar | — | BT
15 | Arms Master | 10 | 300 | Paladin | — | B
16 | Weapons Master | 10 | 400 | Paladin | — | B
17 | Apprentice | 10 | 500 | Sorcerer | — | BT
18 | Mystic | 10 | 1000 | Sorcerer | — | BT
19 | Spell Master | 10 | 2000 | Sorcerer | — | BT
20 | Trader | 10 | 100 | Merchant | — | RT
21 | Merchant | 10 | 200 | Merchant | — | RT
22 | Scout | 10 | 300 | Thief | — | RT
23 | Counselor | 10 | 200 | Official | — | R
24 | Barrister | 10 | 300 | Noble | — | B
25 | Tinker | 10 | 200 | Peasant | — | BRT
26 | Locksmith | 10 | 300 | Merchant | — | RT
27 | Fool | 10 | 100 | Fanatic | — | T
28 | Chimney Sweep | 10 | 200 | Peasant | — | BRT
29 | Porter | 10 | 100 | Peasant | — | BRT
30 | Quarter Master | 10 | 200 | Adventurer | — | BR
31 | Factor | 10 | 500 | Official | — | R
32 | Banker | 10 | 1000 | Noble | — | B
33 | Cook | 10 | 300 | Peasant | yes | BRT
34 | Chef | 10 | 400 | Noble | yes | B
35 | Horseman | 10 | 100 | Adventurer | — | BR
36 | Bard | 10 | 1000 | Paladin | — | B
37 | Enchanter | 10 | 1000 | Sorcerer | — | BT
38 | Cartographer | 10 | 200 | Sorcerer | — | BT
39 | Wind Master | 10 | 2000 | Sorcerer | yes | BT
40 | Water Master | 10 | 1000 | Sorcerer | yes | BT
41 | Gate Master | 10 | 2000 | Sorcerer | yes | BT
42 | Acolyte | 10 | 200 | Priest | yes | BR
43 | Piper | 10 | 300 | Paladin | yes | B
44 | Explorer | 10 | 100 | Adventurer | — | BR
45 | Pirate | 10 | 500 | Thief | — | RT
46 | Squire | 10 | 600 | Paladin | — | B
47 | Psychic | 10 | 400 | Scholar | — | BT
48 | Gypsy | 10 | 100 | Thief | — | RT
49 | Negotiator | 10 | 500 | Official | — | R
50 | Duper | 10 | 200 | Thief | — | RT
51 | Burglar | 10 | 2000 | Thief | — | RT
52 | Peasant | 10 | 1 | Peasant | — | BRT
53 | Serf | 10 | 1 | Peasant | — | BRT
54 | Tailor | 10 | 5 | Merchant | — | RT
55 | Laborer | 10 | 1 | Peasant | — | BRT
56 | Farmer | 10 | 1 | Peasant | — | BRT
57 | Cooper | 10 | 5 | Merchant | — | RT
58 | Potter | 10 | 2 | Merchant | — | RT
59 | Weaver | 10 | 2 | Merchant | — | RT
60 | Cobbler | 10 | 3 | Merchant | — | RT
61 | Ditch Digger | 10 | 1 | Peasant | — | BRT
62 | Miller | 10 | 2 | Peasant | — | BRT
63 | Carpenter | 10 | 5 | Merchant | — | RT
64 | Stone Cutter | 10 | 4 | Fanatic | — | T
65 | Jester | 10 | 10 | Fanatic | — | T
66 | Trapper | 10 | 5 | Adventurer | — | BR
67 | Beggar | 10 | 1 | Fanatic | — | T
68 | Rustler | 10 | 3 | Thief | — | RT
69 | Hunter | 10 | 5 | Adventurer | — | BR
70 | Scribe | 10 | 10 | Scholar | — | BT
71 | Missionary | 10 | 10 | Priest | — | BR
72 | Clerk | 10 | 8 | Official | — | R
73 | Guard | 10 | 10 | Guard | — | R
74 | Follower of Baa | 10 | 1 | Fanatic | — | T
75 | Noble | 10 | 100 | Noble | — | B
76 | Gambler | 10 | 10 | Thief | — | RT
77 | Child | ?? | 1 | Peasant | — | BRT

## Numbered house records

Hours and multiplier are raw fields from 2DEvents. The location column uses the original region codes. Empty values, placeholder types, alternate spellings and unused rows remain visible. NPC IDs indicate initial assignments, not current occupancy. G indicates GLOBAL.EVT. Reference by first numeric column.

ID | Type | Location | Open–close | Val | Initial NPCs | EnterHouse events
--- | --- | --- | --- | --- | --- | ---
1 | Weapon Shop | E3 | 6–18 | 1.5 | — | OUTE3 17, OUTE3 18
2 | Weapon Shop | D2 | 6–18 | 1.5 | — | OUTD2 2, OUTD2 3
3 | Weapon Shop | D3 | 6–18 | 2 | — | OUTD3 2, OUTD3 3
4 | Weapon Shop | D3 | 6–18 | 2 | — | OUTD3 46, OUTD3 47
5 | Weapon Shop | E2 | 6–18 | 2 | — | OUTE2 2, OUTE2 3
6 | Weapon Shop | C3 | 6–18 | 2 | — | OUTC3 2, OUTC3 3
7 | Weapon Shop | C2 | 6–18 | 2.5 | — | OUTC2 2, OUTC2 3
8 | Weapon Shop | C2 | 6–18 | 2.5 | — | OUTC2 4, OUTC2 5
9 | Weapon Shop | C1,R | 6–18 | 2.5 | — | OUTC1 27, OUTC1 28
10 | Weapon Shop | D1 | 6–18 | 2.5 | — | OUTD1 2, OUTD1 3
11 | Weapon Shop | A2 | 6–18 | 3 | — | OUTA2 2, OUTA2 3
12 | Weapon Shop | C1 | 6–18 | 3 | — | OUTC1 2, OUTC1 3
13 | Weapon Shop | B2 | 6–18 | 3 | — | OUTB2 2, OUTB2 3
14 | Weapon Shop | B1 | 6–18 | 3 | — | OUTB1 2, OUTB1 3
15 | Armor Shop | E3 | 6–18 | 1.5 | — | OUTE3 5, OUTE3 6
16 | Armor Shop | E2 | 6–18 | 1.5 | — | OUTE2 4, OUTE2 5
17 | Armor Shop | D3 | 6–18 | 2 | — | OUTD3 4, OUTD3 5
18 | Armor Shop | D2 | 6–18 | 2 | — | OUTD2 4, OUTD2 5
19 | Armor Shop | C3 | 6–18 | 2 | — | OUTC3 4, OUTC3 5
20 | Armor Shop | C2 | 6–18 | 2 | — | OUTC2 6, OUTC2 7
21 | Armor Shop | D3 | 6–18 | 2.5 | — | OUTD3 48, OUTD3 49
22 | Armor Shop | D1 | 6–18 | 2.5 | — | OUTD1 4, OUTD1 5
23 | Armor Shop | C1,R | 6–18 | 2.5 | — | OUTC1 29, OUTC1 30
24 | Armor Shop | B2 | 6–18 | 2.5 | — | OUTB2 4, OUTB2 5
25 | Armor Shop | C2 | 6–18 | 3 | — | OUTC2 8, OUTC2 9
26 | Armor Shop | B1 | 6–18 | 3 | — | OUTB1 4, OUTB1 5
27 | Armor Shop | C1 | 6–18 | 3 | — | OUTC1 4, OUTC1 5
28 | Armor Shop | A2 | 6–18 | 3 | — | OUTA2 4, OUTA2 5
29 | Magic Shop | E3 | 8–16 | 1.5 | — | OUTE3 13, OUTE3 14
30 | Magic Shop | E2 | 8–16 | 1.5 | — | OUTE2 6
31 | Magic Shop | D2 | 8–16 | 1.5 | — | OUTD2 6, OUTD2 7
32 | Magic Shop | D1 | 8–16 | 1.5 | — | OUTD1 6, OUTD1 7
33 | Magic Shop | D3 | 8–16 | 2 | — | OUTD3 6, OUTD3 7
34 | Magic Shop | C3 | 8–16 | 2 | — | OUTC3 6, OUTC3 7
35 | Magic Shop | C1 | 8–16 | 2 | — | OUTC1 6, OUTC1 7
36 | Magic Shop | B1 | 8–16 | 3 | — | OUTB1 6, OUTB1 7
37 | Magic Shop | C2 | 8–16 | 3 | — | OUTC2 54, OUTC2 55
38 | Magic Shop | B2 | 8–16 | 3 | — | OUTB2 6, OUTB2 7
39 | Magic Shop | C2 | 8–16 | 4 | — | OUTC2 10, OUTC2 11
40 | Magic Shop | E1 | 8–16 | 4 | — | OUTE1 2, OUTE1 3
41 | Magic Shop | A2 | 8–16 | 4 | — | OUTA2 6, OUTA2 7
42 | General Store | E3 | 5–22 | 2 | — | OUTE3 9, OUTE3 10
43 | General Store | E2 | 5–22 | 2 | — | OUTE2 8, OUTE2 9
44 | General Store | D1 | 5–22 | 2 | — | OUTD1 8, OUTD1 9
45 | General Store | C2 | 5–22 | 2 | — | OUTC2 12, OUTC2 13
46 | General Store | C1 | 5–22 | 2 | — | OUTC1 8, OUTC1 9
47 | General Store | B2 | 5–22 | 2 | — | OUTB2 8, OUTB2 9
48 | Stables | E3 | 5–18 | 1 | — | OUTE3 15, OUTE3 16
49 | Stables | D3 | 5–18 | 2 | — | OUTD3 8, OUTD3 9
50 | Stables | C2 | 5–18 | 6 | — | OUTC2 14, OUTC2 15
51 | Stables | C2 | 5–18 | 4 | — | OUTC2 16, OUTC2 17
52 | Stables | C3 | 5–18 | 10 | — | OUTC3 8, OUTC3 9
53 | Stables | D1 | 5–18 | 8 | — | OUTD1 10, OUTD1 11
54 | Stables | C1 | 5–18 | 8 | — | OUTC1 31, OUTC1 32
55 | Stables | B1 | 5–18 | 10 | — | OUTB1 8, OUTB1 9
56 | Stables | B2 | 5–18 | 10 | — | OUTB2 10, OUTB2 11
57 | Boats | E3 | 5–18 | 2 | — | OUTE3 29
58 | Boats | D3 | 5–18 | 2 | — | OUTD3 44
59 | Boats | D3 | 5–18 | 10 | — | OUTD3 45
60 | Boats | E2 | 5–18 | 5 | — | OUTE2 10
61 | Boats | D1 | 5–18 | 6 | — | OUTD1 12
62 | Boats | C2 | 5–18 | 6 | — | OUTC2 18
63 | Boats | D1,N isle | 5–18 | 4 | — | OUTD1 32
64 | Boats | E1,S isle | 5–18 | 4 | — | OUTE1 10
65 | Boats | E1,N isle | 5–18 | 8 | — | OUTE1 9
66 | Boats | D2,R isle | 5–18 | 3 | — | OUTD2 17
67 | Boats | D2,L isle | 5–18 | 3 | — | OUTD2 16
68 | Boats | C2, Lake | 5–18 | 20 | — | OUTC2 52
69 | Temple | E3 | 5–1 | 10 | — | OUTE3 3, OUTE3 4
70 | Temple | C2 | 5–1 | 40 | — | OUTC2 19
71 | Temple | B2 | 5–1 | 100 | — | OUTB2 12
72 | Temple | E1 | 5–1 | 50 | — | OUTE1 4
73 | Temple | C1 | 5–1 | 30 | — | OUTC1 10
74 | Temple | E2 | 5–1 | 20 | — | OUTE2 14
75 | Temple | D1 | 5–1 | 30 | — | OUTD1 13
76 | Temple | D3 | 5–1 | 30 | — | OUTD3 19
77 | Temple | D2,C3,B1 | 5–1 | 40 | — | OUTD2 15
78 | Temple | D2,D3,C2,C3,A2,B2 | 5–1 | 2 | — | OUTA2 90, OUTB2 92, OUTC2 53, OUTC3 92, OUTD2 94, OUTD3 97
79 | Training | E3 | 6–18 | 10 | — | OUTE3 23, OUTE3 24
80 | Training | C2 | 6–18 | 30 | — | OUTC2 20, OUTC2 21
81 | Training | D1 | 6–18 | 25 | — | OUTD1 14, OUTD1 15
82 | Training | A2 | 6–18 | 50 | — | OUTA2 8, OUTA2 9
83 | Training | D2 | 6–18 | 20 | — | OUTD2 8, OUTD2 9
84 | Training | B2 | 6–18 | 40 | — | OUTB2 13, OUTB2 14
85 | Training | D3 | 6–18 | 30 | — | OUTD3 10, OUTD3 11
86 | Training | E2 | 6–18 | 15 | — | OUTE2 11, OUTE2 12
87 | Training | B1 | 6–18 | 30 | — | OUTB1 10, OUTB1 11
88 | Training | C1 | 6–18 | 25 | — | OUTC1 11, OUTC1 12
89 | Town Hall | E3 | 10–14 | 1 | 3, 291 | OUTE3 28
90 | Town Hall | E2 | 10–14 | 2 | 37, 46, 292 | OUTE2 13, OUTE2 29
91 | Town Hall | D1 | 10–14 | 3 | 293 | OUTD1 16
92 | Tavern | E3 | 5–2 | 6 | 1, 2 | OUTE3 11, OUTE3 12
93 | Tavern | E2 | 5–2 | 12 | — | OUTE2 15, OUTE2 16
94 | Tavern | E1 | 5–2 | 14 | — | OUTE1 5, OUTE1 6
95 | Tavern | E1 | 5–2 | 14 | — | OUTE1 7, OUTE1 8
96 | Tavern | D3 | 5–2 | 20 | — | OUTD3 12, OUTD3 13
97 | Tavern | D3 | 5–2 | 10 | — | OUTD3 50, OUTD3 51
98 | Tavern | D2 | 5–2 | 10 | — | OUTD2 10, OUTD2 11
99 | Tavern | D2 | 5–2 | 14 | — | OUTD2 12, OUTD2 13
100 | Tavern | D1 | 5–2 | 20 | — | OUTD1 17, OUTD1 18
101 | Tavern | D1 | 5–2 | 12 | — | OUTD1 19, OUTD1 20
102 | Tavern | C3 | 5–2 | 14 | 32 | OUTC3 10, OUTC3 11
103 | Tavern | C3 | 5–2 | 10 | — | OUTC3 12, OUTC3 13
104 | Tavern | C2 | 5–2 | 30 | — | OUTC2 24, OUTC2 25
105 | Tavern | C2 | 5–2 | 20 | — | OUTC2 22, OUTC2 23
106 | Tavern | C2 | 5–2 | 20 | 7 | OUTC2 26, OUTC2 27
107 | Tavern | C1 | 5–2 | 14 | — | OUTC1 15, OUTC1 16
108 | Tavern | C1 | 5–2 | 30 | — | OUTC1 13, OUTC1 14
109 | Tavern | B2 | 5–2 | 60 | — | OUTB2 15, OUTB2 16
110 | Tavern | B2 | 5–2 | 30 | — | OUTB2 17, OUTB2 18
111 | Tavern | B1 | 5–2 | 20 | — | OUTB1 12, OUTB1 13
112 | Tavern | A2 | 5–2 | 40 | — | OUTA2 10, OUTA2 11
113 | Bank | E3 | 9–17 | 1 | — | OUTE3 7, OUTE3 8
114 | Bank | E2 | 9–17 | 1 | — | OUTE2 17, OUTE2 18
115 | Bank | D1 | 9–17 | 1 | — | OUTD1 21, OUTD1 22
116 | Bank | C2 | 9–17 | 1 | — | OUTC2 28, OUTC2 29
117 | Bank | C1 | 9–17 | 1 | — | OUTC1 17, OUTC1 18
118 | Bank | B2 | 9–17 | 1 | — | OUTB2 19, OUTB2 20
119 | Fire Guild | E2 | 6–18 | 2 | — | OUTD3 14, OUTD3 15, OUTE2 19, OUTE2 20
120 | Fire Guild | C2 | 6–18 | 3 | — | OUTC2 30, OUTC2 31
121 | Air Guild | E2 | 6–18 | 2 | — | OUTE2 21, OUTE2 22
122 | Air Guild | C2 | 6–18 | 3 | — | OUTC2 32, OUTC2 33
123 | Water Guild | E2 | 6–18 | 2 | — | OUTE2 23, OUTE2 24
124 | Water Guild | C2 | 6–18 | 3 | — | OUTC2 34, OUTC2 35
125 | Earth Guild | D1 | 6–18 | 2 | — | OUTD1 23, OUTD1 24
126 | Earth Guild | C2 | 6–18 | 3 | — | OUTC2 36, OUTC2 37
127 | Spirit Guild | D3 | 6–18 | 2 | — | OUTD3 52, OUTD3 53
128 | Spirit Guild | C2 | 6–18 | 3 | — | OUTC2 38, OUTC2 39
129 | Mind Guild | D3 | 6–18 | 2 | — | OUTD3 54, OUTD3 55
130 | Mind Guild | C2 | 6–18 | 3 | — | OUTC2 40, OUTC2 41
131 | Body Guild | D3 | 6–18 | 2 | — | OUTD3 56, OUTD3 57
132 | Body Guild | C2 | 6–18 | 3 | — | OUTC2 42, OUTC2 43
133 | Light Guild | D1 | 10–14 | 3 | — | OUTD1 25, OUTD1 26
134 | Light Guild | B2 | 10–14 | 4 | — | OUTB2 21, OUTB2 22
135 | Dark Guild | C1 | 22–2 | 3 | — | OUTC1 19, OUTC1 20
136 | Dark Guild | B2 | 22–2 | 4 | — | OUTB2 23, OUTB2 24
137 | Element Guild | E3 | 6–18 | 1.5 | — | OUTE3 21, OUTE3 22
138 | Element Guild | C1 | 6–18 | 2.5 | — | OUTC1 21, OUTC1 22
139 | Self Guild | E3 | 6–18 | 1.5 | — | OUTE3 25, OUTE3 26
140 | Self Guild | D1 | 6–18 | 2.5 | — | OUTD1 27
141 | Merc Guild | E3 | 9–21 | 1.5 | — | OUTE3 19, OUTE3 20
142 | Merc Guild | E2 | 9–21 | 2 | — | OUTE2 25, OUTE2 26
143 | Merc Guild | D1 | 9–21 | 2.5 | — | OUTD1 29, OUTD1 30
144 | Merc Guild | C2 | 9–21 | 2.5 | — | OUTC2 44, OUTC2 45
145 | Merc Guild | C1 | 9–21 | 3 | — | OUTC1 23, OUTC1 24
146 | Merc Guild | D3 | 9–21 | 2 | — | OUTB2 25, OUTB2 26, OUTD3 82
147 | Thieves Guild | E3 | 18–6 | 1.5 | — | OUTE3 27
148 | Thieves Guild | E2 | 18–6 | 2 | — | OUTE2 27, OUTE2 28
149 | Thieves Guild | C1 | 18–6 | 2.5 | — | OUTC1 25, OUTC1 26
150 | Thieves Guild | D1 | 18–6 | 3 | — | OUTD1 31
151 | Thieves Guild | C2 | 18–6 | 2 | — | OUTC2 46, OUTC2 47
152 | Thieves Guild | B2 | 18–6 | 2.5 | — | OUTB2 27, OUTB2 28
153 | Castle Entrance | D3 | — | — | — | —
154 | Throne | From 153 (D3) | — | — | 4, 13 | OUTD3 43
155 | Castle Entrance | E2 | — | — | — | OUTD3 16, OUTD3 17
156 | Throne | From 155 (E2) | — | — | 5 | OUTE2 30
157 | Castle Entrance | C2 | — | — | — | OUTC2 48
158 | Throne | From 157 (C2) | — | — | 6 | OUTC2 211
159 | Castle Entrance | C1, R | — | — | — | —
160 | Throne | From 159 (C1,R) | — | — | 16 | OUTC1 33
161 | Castle Entrance | D1 | — | — | — | —
162 | Throne | From 161 (D1) | — | — | 14 | OUTD1 34
163 | Castle Entrance | C1 | — | — | — | —
164 | Throne | From 163 (C1) | — | — | 15 | OUTC1 34
165 | City Council | C2 | — | — | 299, 300, 301, 302, 303, 304 | OUTC2 49, OUTC2 50
166 | Circus | D2,C2,B2,D1 | — | — | 392 | OUTB2 30, OUTC3 14, OUTD1 33, OUTD2 14
167 | Jail | na | — | — | — | —
168 | Library | D3 | — | — | — | OUTD3 42
169 | The Seer | D3 | — | — | 9 | OUTD3 18
170 | The Oracle | Oracle1 (C2) | — | — | 8 | ORACLE 3, OUTC2 153
171 | Dungeon Ent | E3 | — | — | — | OUTE3 101
172 | Dungeon Ent | E3 | — | — | — | OUTE3 102
173 | Dungeon Ent | D3 | — | — | — | OUTD3 90
174 | Dungeon Ent | D2 | — | — | — | OUTD2 90
175 | Dungeon Ent | D3 | — | — | — | OUTD3 91
176 | Dungeon Ent | D3 | — | — | — | OUTD3 92
177 | Dungeon Ent | E2 | — | — | — | OUTE2 90
178 | Dungeon Ent | C1 | — | — | — | OUTC1 90
179 | Dungeon Ent | C3 | — | — | — | OUTC3 90
180 | Dungeon Ent | C2 | — | — | — | OUTC2 150
181 | Dungeon Ent | D3 | — | — | — | OUTD3 93
182 | Dungeon Ent | D1 | — | — | — | OUTD1 150
183 | Dungeon Ent | D1 | — | — | — | OUTD1 151
184 | Dungeon Ent | C2 | — | — | — | OUTC2 151
185 | Dungeon Ent | C1 | — | — | — | OUTC1 91
186 | Dungeon Ent | D1 | — | — | — | OUTD1 152
187 | Dungeon Ent | B2 | — | — | — | OUTB2 91
188 | Dungeon Ent | E3 | — | — | — | OUTE3 103
189 | Dungeon Ent | B1 | — | — | — | OUTB1 91
190 | Dungeon Ent | B1 | — | — | — | OUTB1 92
191 | Temple Ent | D3 | — | — | — | OUTD3 94
192 | Temple Ent | D2 | — | — | — | OUTD2 91
193 | Temple Ent | D2 | — | — | — | OUTD2 93
194 | Temple Ent | D2 | — | — | — | OUTD2 92
195 | Temple Ent | C2 | — | — | — | OUTC2 152
196 | Temple Ent | A3 | — | — | — | OUTA3 90
197 | Temple Ent | B1 | — | — | — | OUTB1 90
198 | Temple Ent | B2 | — | — | — | OUTB2 90
199 | Castle Dun Ent | E1 | — | — | — | OUTE1 90
200 | Castle Dun Ent | C3 | — | — | — | OUTC3 91
201 | Castle Dun Ent | B1 | — | — | — | OUTB1 93
202 | Pyramid Ent | B3 | — | — | — | OUTB3 90
203 | Hive Ent | A1 | — | — | — | OUTA1 90
204 | House P1 | A1 | — | — | 308 | OUTA1 204
205 | House P2 | A1 | — | — | 309 | OUTA1 205
206 | Not Used | A1 | — | — | — | —
207 | Not Used | A1 | — | — | — | —
208 | Not Used | A1 | — | — | — | —
209 | Not Used | A1 | — | — | — | —
210 | Not Used | A1 | — | — | — | —
211 | House P1 | A2 | — | — | 310 | OUTA2 50
212 | House P2 | A2 | — | — | 311 | OUTA2 51
213 | House P3 | A2 | — | — | 312 | OUTA2 52
214 | House P4 | A2 | — | — | — | OUTA2 53
215 | House P5 | A2 | — | — | 313 | OUTA2 54
216 | House M1 | A2 | — | — | 255 | OUTA2 55
217 | House P6 | A2 | — | — | 314 | OUTA2 56
218 | House P7 | A2 | — | — | 157 | OUTA2 57
219 | House P8 | A2 | — | — | 315 | OUTA2 58
220 | House P9 | A2 | — | — | 158 | OUTA2 59
221 | House P10 | A2 | — | — | 316 | OUTA2 60
222 | House P11 | A2 | — | — | 317 | OUTA2 61
223 | House M2 | A2 | — | — | 130 | OUTA2 62
224 | House P12 | A2 | — | — | — | OUTA2 63
225 | House M3 | A2 | — | — | 234 | OUTA2 64
226 | House P13 | A2 | — | — | 104 | OUTA2 65
227 | House P14 | A2 | — | — | 131 | OUTA2 65
228 | Not Used | A2 | — | — | — | —
229 | Not Used | A2 | — | — | — | —
230 | Not Used | A2 | — | — | — | —
231 | Not Used | A2 | — | — | — | —
232 | Not Used | A2 | — | — | — | —
233 | Not Used | A3 | — | — | — | —
234 | Not Used | A3 | — | — | — | —
235 | House R1 | B1 | — | — | 224 | OUTB1 40
236 | House M1 | B1 | — | — | 222 | OUTB1 41
237 | House M2 | B1 | — | — | 318 | OUTB1 42
238 | House M3 | B1 | — | — | 63 | OUTB1 43
239 | House M4 | B1 | — | — | 178 | OUTB1 50
240 | House P1 | B1 | — | — | 260 | OUTB1 51
241 | House R2 | B1 | — | — | 188 | OUTB1 52
242 | House M5 | B1 | — | — | 319 | OUTB1 53
243 | House P2 | B1 | — | — | 215 | OUTB1 54
244 | House P3 | B1 | — | — | 232 | OUTB1 55
245 | House P4 | B1 | — | — | 201 | OUTB1 56
246 | House P5 | B1 | — | — | 320 | OUTB1 57
247 | House R1 | B2 | — | — | — | OUTB2 50
248 | House R2 | B2 | — | — | 181 | OUTB2 51
249 | House R3 | B2 | — | — | 10 | OUTB2 52
250 | House M1 | B2 | — | — | 52 | OUTB2 53
251 | House P1 | B2 | — | — | 212 | OUTB2 54
252 | House M2 | B2 | — | — | 89 | OUTB2 55
253 | House R4 | B2 | — | — | 87 | OUTB2 56
254 | House P2 | B2 | — | — | 118 | OUTB2 57
255 | House R5 | B2 | — | — | 245, 286 | OUTB2 58
256 | House P3 | B2 | — | — | 197 | OUTB2 59
257 | House P4 | B2 | — | — | — | OUTB2 60, OUTD3 83
258 | House P5 | B2 | — | — | 50, 280 | OUTB2 61
259 | House P6 | B2 | — | — | 322 | OUTB2 62
260 | House M1 | B3 | — | — | 30, 102 | OUTB3 50
261 | House P1 | B3 | — | — | 194, 266 | OUTB3 51
262 | House P2 | B3 | — | — | 268, 271 | OUTB3 52
263 | House M2 | B3 | — | — | 289, 321 | OUTB3 53
264 | House P3 | B3 | — | — | 376, 377 | OUTB3 54
265 | House P4 | B3 | — | — | 378, 379 | OUTB3 55
266 | Tent | B3 | — | — | 323 | OUTB3 56
267 | Tent | B3 | — | — | 324 | OUTB3 57
268 | House P1 | C1 | — | — | 25, 61 | OUTC1 50
269 | House M1 | C1 | — | — | 93 | OUTC1 51
270 | House M2 | C1 | — | — | 91 | OUTC1 52
271 | House R1 | C1 | — | — | 210 | OUTC1 53
272 | House R2 | C1 | — | — | 45 | OUTC1 54
273 | House P1 | C1 | — | — | 96 | OUTC1 55
274 | House P2 | C1 | — | — | 36 | OUTC1 56
275 | House R3 | C1 | — | — | 90 | OUTC1 57
276 | House R4 | C1 | — | — | 34 | OUTC1 58
277 | House P3 | C1 | — | — | 211 | OUTC1 59
278 | House P4 | C1 | — | — | 69, 278 | OUTC1 60
279 | House P5 | C1 | — | — | 263, 282 | OUTC1 61
280 | House M3 | C1 | — | — | 269 | OUTC1 62
281 | House R5 | C1 | — | — | 273 | OUTC1 63
282 | House R6 | C1 | — | — | 270 | OUTC1 64
283 | House M1 | C2 | — | — | 177 | OUTC2 56
284 | House P1 | C2 | — | — | 129, 187 | OUTC2 57
285 | House P2 | C2 | — | — | 85 | OUTC2 58
286 | House P3 | C2 | — | — | 64 | OUTC2 59
287 | House P4 | C2 | — | — | 75 | OUTC2 60
288 | House P1 | C2 | — | — | 121 | OUTC2 61
289 | House P2 | C2 | — | — | 101 | OUTC2 62
290 | House P3 | C2 | — | — | 132 | OUTC2 63
291 | House P4 | C2 | — | — | 120 | OUTC2 64
292 | House P1 | C2 | — | — | 176 | OUTC2 65
293 | House P2 | C2 | — | — | 156 | OUTC2 66
294 | House P3 | C2 | — | — | 144 | OUTC2 67
295 | House P4 | C2 | — | — | 171 | OUTC2 68
296 | House P1 | C2 | — | — | 76 | OUTC2 69
297 | House P2 | C2 | — | — | 200 | OUTC2 70
298 | House M1 | C2 | — | — | 214 | OUTC2 71
299 | House M2 | C2 | — | — | 23 | OUTC2 72
300 | House M3 | C2 | — | — | 208, 209 | OUTC2 73
301 | House M4 | C2 | — | — | 38 | OUTC2 74
302 | House M1 | C2 | — | — | 265 | OUTC2 75
303 | House M2 | C2 | — | — | 82, 277 | OUTC2 76
304 | House M3 | C2 | — | — | 71 | OUTC2 77
305 | House M4 | C2 | — | — | 284 | OUTC2 78
306 | House M1 | C2 | — | — | 264 | OUTC2 79
307 | House M2 | C2 | — | — | 250 | OUTC2 80
308 | House M3 | C2 | — | — | 325 | OUTC2 81
309 | House M4 | C2 | — | — | 274 | OUTC2 82
310 | House M1 | C2 | — | — | 275 | OUTC2 83
311 | House M2 | C2 | — | — | 276 | OUTC2 84
312 | House M3 | C2 | — | — | 239 | OUTC2 85
313 | House M4 | C2 | — | — | 218 | OUTC2 86
314 | House M1 | C2 | — | — | 326 | OUTC2 87
315 | House M2 | C2 | — | — | 226, 240 | OUTC2 88
316 | House M3 | C2 | — | — | 327 | OUTC2 89
317 | House M4 | C2 | — | — | 328 | OUTC2 90
318 | House R1 | C2 | — | — | 169 | OUTC2 91
319 | House R2 | C2 | — | — | 35 | OUTC2 92
320 | House R3 | C2 | — | — | 166 | OUTC2 93
321 | House R4 | C2 | — | — | 48 | OUTC2 94
322 | House R1 | C2 | — | — | 203 | OUTC2 95
323 | House R2 | C2 | — | — | 92 | OUTC2 96
324 | House R3 | C2 | — | — | 220, 223 | OUTC2 97
325 | House R4 | C2 | — | — | 236, 259 | OUTC2 98
326 | House R1 | C2 | — | — | 238 | OUTC2 99
327 | House R2 | C2 | — | — | 329 | OUTC2 100
328 | House R3 | C2 | — | — | 186 | OUTC2 101
329 | House R4 | C2 | — | — | 184 | OUTC2 102
330 | House R1 | C2 | — | — | 170, 179 | OUTC2 103
331 | House R2 | C2 | — | — | 167 | OUTC2 104
332 | House R3 | C2 | — | — | 107 | OUTC2 105
333 | House R4 | C2 | — | — | 153 | OUTC2 106
334 | House M1 | C3 | — | — | — | OUTC3 50
335 | House P1 | C3 | — | — | 26 | OUTC3 51
336 | House P2 | C3 | — | — | 57 | OUTC3 52
337 | House P3 | C3 | — | — | 189 | OUTC3 53
338 | House P4 | C3 | — | — | 172 | OUTC3 54
339 | House P5 | C3 | — | — | 206 | OUTC3 55
340 | House M2 | C3 | — | — | 161 | OUTC3 56
341 | House P6 | C3 | — | — | 204 | OUTC3 57
342 | House R1 | C3 | — | — | 202, 285 | OUTC3 58
343 | House P7 | C3 | — | — | 191 | OUTC3 59
344 | House M3 | C3 | — | — | 141 | OUTC3 60
345 | House R2 | C3 | — | — | 143 | OUTC3 61
346 | House M4 | C3 | — | — | 162 | OUTC3 62
347 | House P8 | C3 | — | — | 160 | OUTC3 63
348 | House P9 | C3 | — | — | 159 | OUTC3 64
349 | House P10 | C3 | — | — | 136 | OUTC3 65
350 | House P11 | C3 | — | — | 139 | OUTC3 66
351 | House P12 | C3 | — | — | 111 | OUTC3 67
352 | House M5 | C3 | — | — | 330 | OUTC3 68
353 | House M6 | C3 | — | — | 331 | OUTC3 68
354 | House M7 | C3 | — | — | 116 | OUTC3 70
355 | House M8 | C3 | — | — | 117 | OUTC3 71
356 | House R3 | C3 | — | — | 233 | OUTC3 72
357 | Hosue M9 | C3 | — | — | 235 | OUTC3 73
358 | House P13 | C3 | — | — | 254 | OUTC3 74
359 | House M10 | C3 | — | — | 242 | OUTC3 75
360 | House M11 | C3 | — | — | 249 | OUTC3 76
361 | Not Used | C3 | — | — | — | —
362 | Not Used | C3 | — | — | — | —
363 | Not Used | C3 | — | — | — | —
364 | Not Used | C3 | — | — | — | —
365 | Not Used | C3 | — | — | — | —
366 | House P1 | D1 | — | — | 258 | OUTD1 50
367 | House P2 | D1 | — | — | 246 | OUTD1 51
368 | House P3 | D1 | — | — | 119 | OUTD1 52
369 | House P4 | D1 | — | — | 86 | OUTD1 53
370 | House P1 | D1 | — | — | 53 | OUTD1 54
371 | House P2 | D1 | — | — | 59 | OUTD1 55
372 | House P3 | D1 | — | — | 244 | OUTD1 56
373 | House P4 | D1 | — | — | 256 | OUTD1 57
374 | House P1 | D1 | — | — | 253 | OUTD1 58
375 | House P2 | D1 | — | — | 332 | OUTD1 59
376 | House P3 | D1 | — | — | 217 | OUTD1 60
377 | House P4 | D1 | — | — | 221 | OUTD1 61
378 | House P1 | D1 | — | — | 205 | OUTD1 62
379 | House P2 | D1 | — | — | 190 | OUTD1 63
380 | House P3 | D1 | — | — | 174 | OUTD1 64
381 | House P4 | D1 | — | — | 168 | OUTD1 65
382 | House P1 | D1 | — | — | 333 | OUTD1 66
383 | House P2 | D1 | — | — | 334 | OUTD1 67
384 | House P3 | D1 | — | — | 133 | OUTD1 68
385 | House P4 | D1 | — | — | 267 | OUTD1 69
386 | House P1 | D1 | — | — | 128 | OUTD1 70
387 | House P2 | D1 | — | — | 127 | OUTD1 71
388 | House P3 | D1 | — | — | 126 | OUTD1 72
389 | House M1 | D1 | — | — | 123, 124 | OUTD1 73
390 | House M2 | D1 | — | — | 227 | OUTD1 74
391 | House M3 | D1 | — | — | 147 | OUTD1 75
392 | House M4 | D1 | — | — | 146 | OUTD1 76
393 | House M1 | D1 | — | — | 114 | OUTD1 77
394 | House M2 | D1 | — | — | 151 | OUTD1 78
395 | House M3 | D1 | — | — | 135 | OUTD1 79
396 | House M4 | D1 | — | — | 78, 109 | OUTD1 80
397 | House M1 | D1 | — | — | 29 | OUTD1 81
398 | House M2 | D1 | — | — | 103 | OUTD1 82
399 | House M3 | D1 | — | — | 252 | OUTD1 83
400 | House M4 | D1 | — | — | 98 | OUTD1 84
401 | House R1 | D1 | — | — | 73 | OUTD1 85
402 | House R2 | D1 | — | — | 55 | OUTD1 86
403 | House R3 | D1 | — | — | 335 | OUTD1 87
404 | House R4 | D1 | — | — | 336 | OUTD1 88
405 | House R1 | D1 | — | — | 49 | OUTD1 89
406 | House R2 | D1 | — | — | 112 | OUTD1 90
407 | House R3 | D1 | — | — | 24 | OUTD1 91
408 | House R4 | D1 | — | — | 164 | OUTD1 92
409 | House R1 | D1 | — | — | 115 | OUTD1 93
410 | House M1 | D1 | — | — | 337 | OUTD1 94
411 | House P4 | D1 | — | — | 231, 237 | OUTD1 95
412 | Not Used | D1 | — | — | — | —
413 | Not Used | D1 | — | — | — | —
414 | House M1 | D2 | — | — | 122 | OUTD2 50
415 | House M2 | D2 | — | — | 230 | OUTD2 51
416 | House P1 | D2 | — | — | 290 | OUTD2 52
417 | House P2 | D2 | — | — | 152 | OUTD2 53
418 | House P3 | D2 | — | — | 163 | OUTD2 54
419 | House P4 | D2 | — | — | 149 | OUTD2 55
420 | House M4 | D2 | — | — | 257 | OUTD2 56
421 | House M5 | D2 | — | — | 261 | OUTD2 57
422 | House P5 | D2 | — | — | 262 | OUTD2 58
423 | Not Used | D2 | — | — | — | OUTD2 59
424 | House R1 | D3 | — | — | 95, 279 | OUTD3 58
425 | House R2 | D3 | — | — | 67 | OUTD3 59
426 | House M1 | D3 | — | — | 138 | OUTD3 60
427 | House R3 | D3 | — | — | 248 | OUTD3 71
428 | House M2 | D3 | — | — | 20 | OUTD3 61
429 | House P1 | D3 | — | — | 56 | OUTD3 62
430 | House P2 | D3 | — | — | 70 | OUTD3 63
431 | House P3 | D3 | — | — | 42, 283 | OUTD3 64
432 | House P4 | D3 | — | — | 47 | OUTD3 71
433 | House M3 | D3 | — | — | 77 | OUTD3 72
434 | House P5 | D3 | — | — | 84 | OUTD3 65
435 | House P6 | D3 | — | — | 97 | OUTD3 66
436 | House P7 | D3 | — | — | 27 | OUTD3 67
437 | House P8 | D3 | — | — | 22 | OUTD3 68
438 | House P9 | D3 | — | — | 99, 150 | OUTD3 73
439 | House M4 | D3 | — | — | 142 | OUTD3 69
440 | House P10 | D3 | — | — | 79 | OUTD3 70
441 | House P11 | D3 | — | — | 39 | OUTD3 74
442 | House R4 | D3 | — | — | 137 | OUTD3 75
443 | Not Used | D3 | — | — | — | —
444 | House P1 | E1 | — | — | 272 | OUTE1 50
445 | House P2 | E1 | — | — | — | OUTE1 51
446 | House P3 | E1 | — | — | 134 | OUTE1 52
447 | House P4 | E1 | — | — | 140 | OUTE1 53
448 | House M1 | E1 | — | — | 106, 199 | OUTE1 54
449 | House M2 | E1 | — | — | 182 | OUTE1 55
450 | House P1 | E1 | — | — | 243 | OUTE1 56
451 | House M3 | E1 | — | — | — | OUTE1 57
452 | Not Used | E1 | — | — | — | —
453 | Not Used | E1 | — | — | — | —
454 | Not Used | E1 | — | — | — | —
455 | House M1 | E2 | — | — | 105 | OUTE2 50
456 | House R1 | E2 | — | — | 229 | OUTE2 51
457 | House P1 | E2 | — | — | 196 | OUTE2 52
458 | House M2 | E2 | — | — | 180 | OUTE2 53
459 | House M3 | E2 | — | — | 44 | OUTE2 54
460 | House P2 | E2 | — | — | 31 | OUTE2 55
461 | House P3 | E2 | — | — | 60 | OUTE2 56
462 | House P4 | E2 | — | — | 21 | OUTE2 57
463 | House P1 | E2 | — | — | 113 | OUTE2 58
464 | House P2 | E2 | — | — | 228 | OUTE2 59
465 | House P1 | E3 | — | — | 81 | OUTE3 50
466 | House P2 | E3 | — | — | 216 | OUTE3 51
467 | House P3 | E3 | — | — | 83 | OUTE3 52
468 | House P4 | E3 | — | — | 68 | OUTE3 53
469 | House P1 | E3 | — | — | 225, 287 | OUTE3 54
470 | House P2 | E3 | — | — | 207 | OUTE3 65
471 | House P3 | E3 | — | — | 154 | OUTE3 66
472 | House P4 | E3 | — | — | 288 | OUTE3 67
473 | House P1 | E3 | — | — | 33 | OUTE3 68
474 | House P2 | E3 | — | — | 54 | OUTE3 69
475 | House P3 | E3 | — | — | 88 | OUTE3 70
476 | House P4 | E3 | — | — | 58 | OUTE3 71
477 | House P1 | E3 | — | — | 94 | OUTE3 55
478 | House P2 | E3 | — | — | 185 | OUTE3 56
479 | — | E3 | — | — | — | —
480 | House P3 | E3 | — | — | 40 | OUTE3 57
481 | Hosue M1 | E3 | — | — | 72 | OUTE3 58
482 | House M2 | E3 | — | — | 62 | OUTE3 59
483 | House M3 | E3 | — | — | 173 | OUTE3 60
484 | House M4 | E3 | — | — | 125 | OUTE3 61
485 | House M1 | E3 | — | — | 213 | OUTE3 62
486 | House R1 | E3 | — | — | 296 | OUTE3 63
487 | House R2 | E3 | — | — | 148 | OUTE3 64
488 | Not Used | E3 | — | — | — | —
489 | Not Used | E3 | — | — | — | —
490 | Not Used | E3 | — | — | — | —
491 | Not Used | E3 | — | — | — | —
492 | Not Used | E3 | — | — | — | —
493 | Not Used | E3 | — | — | — | —
494 | House P7 | B2 | — | — | 338 | OUTB2 63
495 | House R6 | B2 | — | — | 339 | OUTB2 64
496 | House R7 | B2 | — | — | 340 | OUTB2 65
497 | House R8 | B2 | — | — | 341 | OUTB2 66
498 | House M3 | B2 | — | — | 342 | OUTB2 67
499 | House M4 | C1 | — | — | 343 | OUTC1 65
500 | House M5 | C1 | — | — | 344 | OUTC1 66
501 | House M6 | C1 | — | — | 345 | OUTC1 67
502 | House M7 | C1 | — | — | 346 | OUTC1 68
503 | House M8 | C1 | — | — | 347 | OUTC1 69
504 | House R7 | C1 | — | — | 348 | OUTC1 70
505 | House M9 | C1 | — | — | 349 | OUTC1 71
506 | House M10 | C1 | — | — | 350 | OUTC1 72
507 | House P6 | C1 | — | — | 351 | OUTC1 73
508 | House P7 | C1 | — | — | 352 | OUTC1 74
509 | House P8 | C1 | — | — | 353 | OUTC1 75
510 | House P9 | C1 | — | — | 354 | OUTC1 76
511 | House P10 | C1 | — | — | 355 | OUTC1 77
512 | House P11 | C1 | — | — | 356 | OUTC1 78
513 | House P12 | C1 | — | — | 357 | OUTC1 79
514 | House P13 | C1 | — | — | 358 | OUTC1 80
515 | House P14 | C1 | — | — | 359 | OUTC1 81
516 | House P15 | C1 | — | — | 360 | OUTC1 82
517 | House R8 | C1 | — | — | 361 | OUTC1 83
518 | House R9 | C1 | — | — | 362 | OUTC1 84
519 | House M1 | C2 | — | — | 363 | OUTC2 107
520 | House M2 | C2 | — | — | 364 | OUTC2 108
521 | House P1 | C2 | — | — | 365 | OUTC2 109
522 | House M3 | C2 | — | — | 366 | OUTC2 110
523 | Hosue M4 | C2 | — | — | 367 | OUTC2 111
524 | House P2 | C2 | — | — | 368 | OUTC2 112
525 | House P3 | C2 | — | — | 369 | OUTC2 113
526 | House P4 | C2 | — | — | 370 | OUTC2 114
527 | House P5 | C2 | — | — | 371 | OUTC2 115
528 | House P6 | C2 | — | — | 372 | OUTC2 116
529 | House P7 | C2 | — | — | 373 | OUTC2 117
530 | House P8 | C2 | — | — | 374 | OUTC2 118
531 | House M5 | C2 | — | — | 375 | OUTC2 119
532 | Tent | D2 | — | — | 393 | OUTB2 31, OUTC3 15, OUTD2 18
533 | Wagon | D2 | — | — | 394 | OUTB2 34, OUTC3 18, OUTD2 21
534 | Tent | D2 | — | — | 395 | OUTB2 32, OUTC3 16, OUTD2 19
535 | Wagon | D2 | — | — | 396 | OUTB2 35, OUTC3 19, OUTD2 22
536 | Wagon | D2 | — | — | 397 | OUTB2 36, OUTC3 20, OUTD2 23
537 | Tent | D2 | — | — | 398 | OUTB2 33, OUTC3 17, OUTD2 20
538 | House P1 | E2 | — | — | 175 | OUTE2 60
539 | House P2 | E2 | — | — | 165 | OUTE2 61
540 | House P3 | E2 | — | — | 251 | OUTE2 62
541 | House R1 | B1 | — | — | 382 | OUTB1 58
542 | House R2 | B1 | — | — | 383 | OUTB1 59
543 | House R3 | B1 | — | — | 384 | OUTB1 60
544 | House R4 | B1 | — | — | 385 | OUTB1 61
545 | House R5 | B1 | — | — | 386 | OUTB1 62
546 | House R6 | B1 | — | — | 387 | OUTB1 63
547 | House R7 | B1 | — | — | 388 | OUTB1 64
548 | House R8 | B1 | — | — | 389 | OUTB1 65
549 | House R9 | B1 | — | — | 390 | —
550 | House R10 | B1 | — | — | 391 | —
551 | Temple | C2 | 5–1 | 40 | — | OUTC2 19
552 | Hermit | B1 | — | — | 19 | OUTB1 14
553 | Library | D3 | — | — | 12 | —
554 | Library | D3 | — | — | — | OUTD3 42
555 | Tent | B3 | — | — | 380 | OUTB3 58
556 | Tent | B3 | — | — | 381 | OUTB3 59
557 | Tent | B3 | — | — | 219 | OUTB3 60

## Engine or unmatched destinations

These IDs appeared in EnterHouse instructions but have no matching numbered row above. Resolve special engine handlers and missing data separately.

Destination | Events
--- | ---
600 | HIVE 60
601 | HIVE 60
