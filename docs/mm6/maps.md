# All 67 maps and their script workloads

[MM6 guide](README.md) · [Evidence and method](evidence.md)

MapStats IDs and names are original data. Each row joins a base map to its delta and its own EVT. Placeholder names may be test or unused content. Counts measure records, not reachability. Start with E3 and one interior, then test every row, including empty deltas.

Refill is the raw day count. Events counts distinct event IDs. Steps counts all records, including hints. Doors, chests and summons count operations, not unique objects. Timers includes both timer kinds. Exits lists unique MoveToMap strings, including same-map markers. Walking across borders and paid transit are separate paths.

## Outdoor regions

ID | File | Area | Refill | Events | Steps | Doors | Chests | Summons | Timers | Exits
--- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---
1 | [outa1](outdoor-events.md#outa1) | Sweet Water | 224 | 10 | 57 | 0 | 1 | 0 | 0 | hive.blv
2 | [outa2](outdoor-events.md#outa2) | Paradise Valley | 168 | 32 | 85 | 0 | 3 | 0 | 1 | —
3 | [outa3](outdoor-events.md#outa3) | Hermit's Isle | 168 | 6 | 19 | 0 | 2 | 0 | 0 | t6.blv
4 | [outb1](outdoor-events.md#outb1) | Kriegspire | 224 | 51 | 208 | 0 | 2 | 4 | 1 | cd3.blv, d19.blv, d20.blv, t7.blv, zdwj02.blv
5 | [outb2](outdoor-events.md#outb2) | Blackshire | 672 | 71 | 445 | 0 | 9 | 0 | 2 | d17.blv, t8.blv
6 | [outb3](outdoor-events.md#outb3) | Dragonsand | 168 | 28 | 166 | 0 | 7 | 0 | 1 | oute3.odm, pyramid.blv, znwc.blv
7 | [outc1](outdoor-events.md#outc1) | Frozen Highlands | 672 | 89 | 281 | 0 | 2 | 6 | 3 | 0, d08.blv, d15.blv
8 | [outc2](outdoor-events.md#outc2) | Free Haven | 672 | 152 | 413 | 0 | 2 | 4 | 4 | 0, d10.blv, d14.blv, oracle.blv, t5.blv
9 | [outc3](outdoor-events.md#outc3) | Mire of the Damned | 168 | 59 | 397 | 0 | 3 | 5 | 1 | cd2.blv, d09.blv, zddb01.blv
10 | [outd1](outdoor-events.md#outd1) | Silver Cove | 672 | 106 | 324 | 0 | 3 | 0 | 4 | 0, d12.blv, d13.blv, d16.blv
11 | [outd2](outdoor-events.md#outd2) | Bootleg Bay | 224 | 56 | 404 | 0 | 5 | 0 | 2 | d04.blv, t2.blv, t3.blv, t4.blv
12 | [outd3](outdoor-events.md#outd3) | Castle Ironfist | 672 | 83 | 301 | 0 | 6 | 5 | 2 | 0, d03.blv, d05.blv, d06.blv, d11.blv, t1.blv
13 | [oute1](outdoor-events.md#oute1) | Eel Infested Waters | 224 | 25 | 93 | 0 | 2 | 0 | 0 | cd1.blv
14 | [oute2](outdoor-events.md#oute2) | Misty Islands | 672 | 71 | 283 | 0 | 5 | 0 | 2 | 0, d07.blv
15 | [oute3](outdoor-events.md#oute3) | New Sorpigal | 168 | 98 | 411 | 0 | 18 | 9 | 4 | d01.blv, d02.blv, d18.blv, outb3.odm

## Interiors

ID | File | Area | Refill | Events | Steps | Doors | Chests | Summons | Timers | Exits
--- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---
16 | [d01](dungeon-events.md#d01) | Goblinwatch | 672 | 53 | 292 | 97 | 10 | 1 | 1 | 0, oute3.odm
17 | [d02](dungeon-events.md#d02) | Abandoned Temple | 672 | 29 | 100 | 11 | 6 | 0 | 1 | 0, oute3.odm
18 | [d03](dungeon-events.md#d03) | Shadow Guild Hideout | 672 | 22 | 73 | 22 | 3 | 0 | 0 | outd3.odm
19 | [d04](dungeon-events.md#d04) | Hall of the Fire Lord | 672 | 51 | 217 | 35 | 12 | 0 | 2 | 0, outd2.odm
20 | [d05](dungeon-events.md#d05) | Snergle's Caverns | 672 | 25 | 345 | 6 | 1 | 6 | 0 | 0, outd3.odm
21 | [d06](dungeon-events.md#d06) | Dragoons' Caverns | 672 | 42 | 139 | 40 | 10 | 0 | 0 | 0, outd3.odm
22 | [d07](dungeon-events.md#d07) | Silver Helm Outpost | 672 | 54 | 168 | 103 | 6 | 6 | 0 | 0, oute2.odm
23 | [d08](dungeon-events.md#d08) | Shadow Guild | 672 | 64 | 318 | 28 | 12 | 1 | 4 | 0, d03.blv, d06.blv, outc1.odm, outc2.odm
24 | [d09](dungeon-events.md#d09) | Snergle's Iron Mines | 672 | 57 | 195 | 27 | 12 | 4 | 1 | outc3.odm
25 | [d10](dungeon-events.md#d10) | Dragoons' Keep | 672 | 41 | 119 | 31 | 11 | 4 | 1 | outc2.odm
26 | [d11](dungeon-events.md#d11) | Corlagon's Estate | 672 | 50 | 112 | 35 | 12 | 3 | 0 | 0, outd3.odm
27 | [d12](dungeon-events.md#d12) | Silver Helm Stronghold | 672 | 22 | 59 | 15 | 4 | 6 | 0 | outd1.odm
28 | [d13](dungeon-events.md#d13) | The Monolith | 672 | 29 | 206 | 13 | 2 | 0 | 0 | outd1.odm
29 | [d14](dungeon-events.md#d14) | Tomb of Ethric the Mad | 672 | 46 | 187 | 17 | 8 | 0 | 1 | outc2.odm
30 | [d15](dungeon-events.md#d15) | Icewind Keep | 672 | 36 | 129 | 20 | 8 | 0 | 0 | outc1.odm
31 | [d16](dungeon-events.md#d16) | Warlord's Fortress | 672 | 50 | 201 | 21 | 21 | 0 | 0 | 0, outd1.odm
32 | [d17](dungeon-events.md#d17) | Lair of the Wolf | 672 | 66 | 207 | 54 | 11 | 10 | 0 | 0, outb2.odm
33 | [d18](dungeon-events.md#d18) | Gharik's Forge | 672 | 61 | 248 | 64 | 8 | 0 | 7 | 0, oute3.odm
34 | [d19](dungeon-events.md#d19) | Agar's Laboratory | 672 | 21 | 82 | 24 | 3 | 0 | 1 | outb1.odm
35 | [d20](dungeon-events.md#d20) | Caves of the Dragon Riders | 672 | 20 | 58 | 0 | 13 | 0 | 0 | outb1.odm
36 | [t1](dungeon-events.md#t1) | Temple of Baa | 672 | 36 | 340 | 21 | 7 | 140 | 1 | outd3.odm
37 | [t2](dungeon-events.md#t2) | Temple of the Fist | 672 | 16 | 50 | 4 | 3 | 0 | 0 | outd2.odm
38 | [t3](dungeon-events.md#t3) | Temple of Tsantsa | 672 | 32 | 84 | 26 | 6 | 0 | 1 | outd2.odm
39 | [t4](dungeon-events.md#t4) | Temple of the Sun | 672 | 23 | 83 | 3 | 9 | 0 | 4 | outd2.odm
40 | [t5](dungeon-events.md#t5) | Temple of the Moon | 672 | 30 | 206 | 16 | 3 | 0 | 0 | outc2.odm
41 | [t6](dungeon-events.md#t6) | Supreme Temple of Baa | 672 | 39 | 155 | 26 | 8 | 8 | 0 | outa3.odm, sewer.blv
42 | [t7](dungeon-events.md#t7) | Superior Temple of Baa | 672 | 48 | 238 | 21 | 8 | 2 | 0 | outb1.odm
43 | [t8](dungeon-events.md#t8) | Temple of the Snake | 672 | 25 | 76 | 5 | 9 | 0 | 2 | 0, outb2.odm
44 | [cd1](special-events.md#cd1) | Castle Alamos | 672 | 43 | 137 | 15 | 14 | 1 | 1 | 0, outd1.odm, oute1.odm
45 | [cd2](special-events.md#cd2) | Castle Darkmoor | 672 | 56 | 328 | 18 | 1 | 7 | 0 | 0, outc3.odm
46 | [cd3](special-events.md#cd3) | Castle Kriegspire | 672 | 40 | 171 | 19 | 8 | 40 | 0 | 0, outb1.odm
47 | [sewer](special-events.md#sewer) | Free Haven Sewer | 672 | 33 | 127 | 10 | 7 | 0 | 2 | outc2.odm, t6.blv
48 | [pyramid](special-events.md#pyramid) | Tomb of VARN | 672 | 64 | 415 | 25 | 7 | 0 | 3 | 0, outb3.odm
49 | [oracle](special-events.md#oracle) | Oracle of Enroth | 672 | 19 | 397 | 4 | 0 | 0 | 0 | outc2.odm
50 | [sci-fi](special-events.md#sci-fi) | Control Center | 672 | 71 | 309 | 45 | 14 | 0 | 1 | oracle.blv
51 | [hive](special-events.md#hive) | The Hive | 7 | 43 | 130 | 34 | 5 | 0 | 3 | 0, outa1.odm
52 | [zarena](special-events.md#zarena) | The Arena | 1 | 2 | 4 | 0 | 0 | 0 | 0 | outd3.odm
53 | [zddb01](special-events.md#zddb01) | Dragon's Lair | 672 | 1 | 3 | 0 | 0 | 0 | 0 | outc3.odm
54 | [zddb02](special-events.md#zddb02) | pending | 672 | 4 | 23 | 0 | 0 | 0 | 0 | —
55 | [zddb03](special-events.md#zddb03) | pending | 672 | 4 | 23 | 0 | 0 | 0 | 0 | —
56 | [zddb04](special-events.md#zddb04) | pending | 672 | 3 | 9 | 0 | 2 | 0 | 0 | —
57 | [zddb05](special-events.md#zddb05) | pending | 672 | 6 | 30 | 1 | 1 | 0 | 0 | 0
58 | [zddb06](special-events.md#zddb06) | pending | 672 | 12 | 90 | 2 | 0 | 0 | 1 | —
59 | [zddb07](special-events.md#zddb07) | pending | 672 | 9 | 74 | 0 | 0 | 0 | 0 | 0
60 | [zddb08](special-events.md#zddb08) | pending | 672 | 19 | 201 | 0 | 0 | 0 | 0 | —
61 | [zddb09](special-events.md#zddb09) | pending | 672 | 2 | 3 | 0 | 0 | 0 | 0 | outd3.odm
62 | [zddb10](special-events.md#zddb10) | pending | 672 | 35 | 258 | 21 | 2 | 0 | 0 | 0
63 | [zdtl01](special-events.md#zdtl01) | pending | 672 | 6 | 12 | 4 | 2 | 0 | 0 | —
64 | [zdtl02](special-events.md#zdtl02) | pending | 672 | 6 | 12 | 5 | 0 | 0 | 0 | —
65 | [zdwj01](special-events.md#zdwj01) | pending | 672 | 5 | 10 | 6 | 2 | 0 | 0 | —
66 | [zdwj02](special-events.md#zdwj02) | Devil Outpost | 672 | 1 | 3 | 0 | 0 | 0 | 0 | outb1.odm
67 | [znwc](special-events.md#znwc) | New World Computing | 7 | 73 | 302 | 118 | 0 | 0 | 0 | outb3.odm

## Map acceptance

- [ ] Resolve all geometry, doors, decoration and face event links, strings and destination entries. Flag dangling targets without renumbering IDs.
- [ ] Walk in, return, rest, save, reload, cross a refill boundary, and return again. Record differences in visibility, switches, loot, encounters and quests.
- [ ] Classify each map as campaign, optional, secret, test or unreachable from the verified transition graph. Preserve unresolved entries.
- [ ] Verify encounters from all three MapStats pools, encounter percentages, treasure, locks, trap difficulty and region audio. Compare base spawn markers with saved actor populations.
