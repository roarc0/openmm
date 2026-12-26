# Monster behavior test matrix

[MM6 guide](README.md) · [Evidence and method](evidence.md)

All 173 numbered Monsters.txt records, including civilians. Exercise each profile through the [combat pipeline](combat.md). ID is one-based. AI includes movement, temperament and raw hostility. Speed and recovery are source units. Attack fields give type, damage and missile. Secondary attacks and spells include the raw percentage. Resistance order is fire, electricity, cold, poison, physical, magic. Preserve literal immunity markers and verify how the loader converts them. Use the original data for names, loot and assets.

ID | Sprite | Level/HP/AC/XP | AI | Speed/Rec | Attack | Second | Spell | Bonus | Resistances
--- | --- | --- | --- | --- | --- | --- | --- | --- | ---
1 | ArcherA | 9/35/14/171 | Short, Normal, 4 | 140/90 | Phys, 1D6+1, Arrow | — | — | — | 10, 10, 10, 10, 0, 0
2 | ArcherB | 19/93/16/551 | Short, Aggress, 4 | 150/90 | Phys, 2D6+2, Arrow | 20, Fire, 3D6, FireAr | — | — | 20, 20, 20, 20, 0, 0
3 | ArcherC | 29/171/22/1,131 | Short, Aggress, 4 | 160/80 | Phys, 3D6+3, Arrow | 30, Fire, 4D6, FireAr | 40, Fireball,N,5 | — | 30, 30, 30, 30, 0, 10
4 | BarbarianA | 14/61/16/336 | Long, Aggress, 4 | 260/80 | Phys, 3D7+3, 0 | — | — | — | 20, 20, 20, 20, 10, 0
5 | BarbarianB | 25/137/22/875 | Med, Aggress, 4 | 280/70 | Phys, 3D7+6, 0 | 10, Phys, 3D7+18, 0 | — | — | 30, 30, 30, 30, 20, 0
6 | BarbarianC | 37/247/28/1,739 | Med, Suicidal, 4 | 300/60 | Phys, 3D7+12, 0 | 20, Elec, 7D8, Elec | — | — | 50, 50, 50, 50, 30, 0
7 | BatA | 3/9/5/39 | Free, Normal, 4 | 280/50 | Phys, 1D3, 0 | — | — | Disease1 | 0, 0, 0, 0, 0, 0
8 | BatB | 6/21/8/96 | Free, Normal, 4 | 300/50 | Phys, 1D3+2, 0 | — | — | Disease1 | 0, 0, 0, 0, 0, 0
9 | BatC | 9/35/10/171 | Free, Aggress, 4 | 320/50 | Phys, 2D3+2, 0 | — | — | Disease2 | 0, 0, 0, 0, 0, 0
10 | BeholderA | 30/180/25/1,200 | Med, Aggress, 4 | 140/70 | Cold, 5D6, Cold | — | — | Asleep | 20, 20, Imm, 0, 30, Imm
11 | BeholderB | 40/280/30/2,000 | Med, Aggress, 4 | 160/60 | Fire, 6D6, Fire | — | 20, Fireball,N,8 | Affraid | Imm, 30, 30, 0, 40, Imm
12 | BeholderC | 50/400/35/3,000 | Short, Suicidal, 4 | 180/50 | Elec, 7D6, Elec | — | 20, Dispell Magic,N,10 | Insane | 50, Imm, 50, 0, 50, Imm
13 | BloodsuckerA | 2/6/6/24 | Free, Normal, 4 | 300/50 | Phys, 1D2, 0 | — | — | Disease1x2 | 0, 0, 0, 0, 0, 0
14 | BloodsuckerB | 4/13/8/56 | Free, Aggress, 4 | 350/50 | Phys, 1D2+2, 0 | — | — | Disease1x5 | 0, 0, 0, 0, 0, 0
15 | BloodsuckerC | 8/30/10/144 | Free, Suicidal, 4 | 400/50 | Phys, 2D2+2, 0 | — | — | Disease2x2 | 0, 0, 0, 0, 0, 0
16 | ClericA | 8/30/14/144 | Med, Wimp, 4 | 160/90 | Elec, 2D4, Elec | — | — | — | 0, 0, 0, 0, 0, 0
17 | ClericB | 15/67/18/375 | Med, Normal, 4 | 180/90 | Elec, 2D4+4, Elec | — | 20, Harm,N,3 | — | 0, 0, 0, 0, 0, 0
18 | ClericC | 25/137/22/875 | Med, Aggress, 4 | 200/80 | Elec, 2D4+8, Elec | — | 30, Flying Fist,N,5 | — | 0, 0, 0, 0, 0, 0
19 | CobraA | 5/17/10/75 | Free, Normal, 4 | 300/70 | Phys, 1D3+6, 0 | 20, Pois, 2D6, 0 | — | Poison1x5 | 0, 0, 0, Imm, 0, 0
20 | CobraB | 10/40/12/200 | Free, Aggress, 4 | 270/70 | Phys, 2D3+6, 0 | 20, Pois, 3D6, 0 | — | Poison1x5 | 0, 0, 0, Imm, 0, 0
21 | CobraC | 14/61/16/336 | Free, Suicidal, 4 | 240/50 | Phys, 3D3+6, 0 | 20, Pois, 4D6, 0 | — | Poison2x2 | 0, 0, 0, Imm, 0, 0
22 | CockatriceA | 13/55/13/299 | Free, Normal, 4 | 240/80 | Phys, 1D12, 0 | — | 30, Mind Blast,N,10 | Paralyze | 10, 10, 10, 10, 0, Imm
23 | CockatriceB | 15/67/15/375 | Free, Aggress, 4 | 260/80 | Phys, 1D12+6, 0 | — | 30, Mind Blast,N,15 | Paralyze | 20, 20, 20, 20, 0, Imm
24 | CockatriceC | 17/79/17/459 | Free, Suicidal, 4 | 280/80 | Phys, 2D12+6, 0 | — | 30, Mind Blast,N,20 | Stonex2 | 30, 30, 30, 30, 0, Imm
25 | DemonFlyA | 30/180/25/1,200 | Long, Aggress, 4 | 250/60 | Phys, 2D8+10, 0 | 20, Fire, 3D8, Fire | 20, Fireball,N,6 | Disease2 | Imm, 30, 30, 30, 50, 30
26 | DemonFlyB | 50/400/35/3,000 | Long, Aggress, 4 | 300/50 | Phys, 2D8+15, 0 | 20, Fire, 4D8, Fire | 20, Meteor Shower,M,10 | Disease3 | Imm, 40, 40, 40, 50, 40
27 | DemonFlyC | 70/700/45/5,600 | Med, Suicidal, 4 | 350/40 | Phys, 2D8+20, 0 | 20, Fire, 5D8, Fire | 20, Incinerate,M,14 | DrainSP | Imm, 50, 50, 50, 50, Imm
28 | DemonA | 20/100/20/600 | Med, Aggress, 4 | 200/70 | Phys, 2D6+8, 0 | 20, Fire, 3D6, Fire | 20, Fire Bolt,N,4 | Disease2 | Imm, 20, 20, 20, 50, 20
29 | DemonB | 40/280/30/2,000 | Med, Aggress, 4 | 250/60 | Phys, 2D6+14, 0 | 20, Fire, 4D6, Fire | 20, Fire Bolt,N,8 | Disease3 | Imm, 30, 30, 30, 50, 30
30 | DemonC | 60/540/40/4,200 | Short, Suicidal, 4 | 300/50 | Phys, 2D6+20, 0 | 20, Fire, 5D6, Fire | 20, Fireball,N,12 | DrainSP | Imm, 50, 50, 50, 50, Imm
31 | DragonCave A | 40/280/40/2,000 | Med, Aggress, 4 | 200/70 | Fire, 10D6, Fire | — | — | — | Imm, 30, 30, 30, 20, 30
32 | DragonCave B | 50/400/50/3,000 | Short, Aggress, 4 | 220/65 | Elec, 12D6, Elec | — | — | BrkItem | 40, Imm, 40, 40, 30, 40
33 | DragonCave C | 60/540/60/4,200 | Short, Aggress, 4 | 240/60 | Cold, 14D6, Cold | — | — | BrkItem | 50, 50, Imm, 50, 40, 50
34 | DragonFlyA | 24/129/20/816 | Free, Aggress, 4 | 240/70 | Fire, 10D4, Fire | — | — | — | Imm, 10, 10, 30, 20, 10
35 | DragonFlyB | 28/162/25/1,064 | Long, Aggress, 4 | 260/60 | Cold, 12D4, Cold | — | — | — | 10, 10, Imm, 10, 30, 10
36 | DragonFlyC | 32/198/30/1,344 | Med, Suicidal, 4 | 280/50 | Ener, 15D4, Ener | — | — | BrkItem | 20, 20, 20, 10, 40, 10
37 | DragonLandA | 50/400/40/3,000 | Med, Aggress, 4 | 180/70 | Pois, 10D10, Pois | — | — | Pois2 | 30, 30, 30, Imm, 30, 30
38 | DragonLandB | 60/540/50/4,200 | Med, Aggress, 4 | 160/70 | Pois, 10D10, Pois | — | — | Pois3 | 40, 40, 40, Imm, 40, 40
39 | DragonLandC | 70/700/60/5,600 | Short, Aggress, 4 | 140/70 | Pois, 10D10, Pois | — | — | Pois3 | 50, 50, 50, Imm, 50, 50
40 | DragonCoverA | 80/880/60/7,200 | Long, Aggress, 4 | 240/70 | Fire, 12D8, Fire | — | — | — | Imm, 50, 30, 50, 50, 50
41 | DragonCoverB | 90/1,080/80/9,000 | Med, Aggress, 4 | 260/65 | Cold, 14D8, Cold | — | — | BrkItem | 30, 70, Imm, 70, 70, 70
42 | DragonCoverC | 100/1,300/100/11,000 | Short, Aggress, 4 | 300/60 | Ener, 16D8, Ener | — | — | BrkItem | 90, 90, 90, 90, 90, Imm
43 | DruidessA | 10/40/12/200 | Med, Normal, 4 | 160/90 | Fire, 2D4+3, Fire | — | 40, Harm,N,2 | — | 10, 10, 10, 10, 0, 10
44 | DruidessB | 16/73/16/416 | Med, Aggress, 4 | 180/90 | Cold, 2D4+6, Cold | — | 40, Deadly Swarm,N,3 | — | 20, 20, 20, 20, 0, 20
45 | DruidessC | 28/162/22/1,064 | Short, Aggress, 4 | 200/80 | Magic, 2D4+12, Magic | — | 30, Fireball,M,6 | DrainSP | 30, 30, 30, 30, 0, 30
46 | DwarfA | 10/40/6/200 | Med, Normal, 4 | 160/70 | Phys, 4D2+4, 0 | 20, Phys, 8D2+8, 0 | — | — | 20, 20, 20, Imm, 0, 30
47 | DwarfB | 20/100/12/600 | Med, Aggress, 4 | 180/80 | Phys, 4D2+8, 0 | 20, Phys, 8D2+16, 0 | — | — | 30, 30, 30, Imm, 0, 40
48 | DwarfC | 30/180/20/1,200 | Short, Suicidal, 4 | 200/80 | Phys, 4D2+16, 0 | 20, Phys, 8D2+32, 0 | — | BrkArmor x2 | 40, 40, 40, Imm, 0, 50
49 | ElemAirA | 16/73/10/416 | Free, Suicidal, 4 | 220/90 | Elec, 3D6, Elec | — | — | — | 10, Imm, 10, Imm, 10, Imm
50 | ElemAirB | 22/114/12/704 | Free, Suicidal, 4 | 240/90 | Elec, 5D6, Elec | — | — | — | 10, Imm, 10, Imm, 10, Imm
51 | ElemAirC | 33/207/14/1,419 | Free, Suicidal, 4 | 260/80 | Elec, 8D6, Elec | — | — | BrkItem | 10, Imm, 10, Imm, 10, Imm
52 | ElemEarthA | 25/137/20/875 | Free, Suicidal, 4 | 220/90 | Phys, 10D3, 0 | 40, Phys, 8D3, Rock | — | — | 10, 10, 10, Imm, 10, Imm
53 | ElemEarthB | 30/180/25/1,200 | Free, Suicidal, 4 | 240/90 | Phys, 15D3, 0 | 40, Phys, 12D3, Rock | — | BrkArmor | 10, 10, 10, Imm, 10, Imm
54 | ElemEarthC | 40/280/30/2,000 | Free, Suicidal, 4 | 260/80 | Phys, 25D3, 0 | 40, Phys, 20D3, Rock | — | Uncon | 10, 10, 10, Imm, 10, Imm
55 | ElemFireA | 13/55/12/299 | Free, Suicidal, 4 | 200/90 | Fire, 2D8, Fire | — | — | — | Imm, 10, 10, Imm, 10, Imm
56 | ElemFireB | 26/145/15/936 | Free, Suicidal, 4 | 220/90 | Fire, 5D8, Fire | — | — | — | Imm, 10, 10, Imm, 10, Imm
57 | ElemFireC | 39/269/18/1,911 | Free, Suicidal, 4 | 240/80 | Fire, 8D8, Fire | — | — | BrkItem | Imm, 10, 10, Imm, 10, Imm
58 | ElemWaterA | 14/61/10/336 | Free, Suicidal, 4 | 240/80 | Phys, 3D12, 0 | — | 30, Ice Bolt,N,3 | — | 10, 10, Imm, Imm, 10, Imm
59 | ElemWaterB | 24/129/13/816 | Free, Suicidal, 4 | 260/80 | Phys, 4D12, 0 | — | 30, Ice Bolt,N,5 | — | 10, 10, Imm, Imm, 10, Imm
60 | ElemWaterC | 36/237/16/1,656 | Free, Suicidal, 4 | 280/70 | Phys, 6D12, 0 | — | 30, Ice Bolt,N,7 | BrkItem | 10, 10, Imm, Imm, 10, Imm
61 | FighterChainA | 14/61/18/336 | Long, Normal, 4 | 220/90 | Phys, 3D3+6, 0 | — | — | — | 10, 10, 10, 10, 10, 10
62 | FighterChainB | 24/129/24/816 | Long, Aggress, 4 | 240/80 | Phys, 3D3+10, 0 | — | — | — | 20, 20, 20, 20, 20, 10
63 | FighterChainC | 35/227/30/1,575 | Med, Aggress, 4 | 260/70 | Phys, 3D3+14, 0 | 20, Phys, 3D3+45, 0 | — | Brkweapon | 30, 30, 30, 30, 30, 10
64 | FighterLeathA | 8/30/12/144 | Long, Normal, 4 | 200/100 | Phys, 2D4+1, 0 | — | — | — | 0, 0, 0, 0, 0, 0
65 | FighterLeathB | 14/61/14/336 | Long, Aggress, 4 | 220/90 | Phys, 2D4+5, 0 | — | — | — | 0, 0, 0, 0, 0, 0
66 | FighterLeathC | 22/114/16/704 | Med, Aggress, 4 | 240/80 | Phys, 2D4+10, 0 | 10, Phys, 2D4+20, 0 | — | — | 5, 5, 5, 5, 5, 5
67 | GargoyleA | 16/73/18/416 | Long, Aggress, 4 | 300/80 | Phys, 2D12, 0 | — | — | Weak | 10, 10, 10, Imm, 20, 10
68 | GargoyleB | 22/114/22/704 | Long, Aggress, 4 | 320/80 | Phys, 2D12+4, 0 | — | — | Paralyze | 10, 10, 10, Imm, 30, 15
69 | GargoyleC | 33/207/26/1,419 | Med, Suicidal, 4 | 350/70 | Phys, 2D12+8, 0 | — | — | Paralyze | 10, 10, 10, Imm, Imm, 20
70 | GenieA | 33/207/35/1,419 | Free, Aggress, 4 | 200/60 | Cold, 8D4+8, Cold | — | 20, Ice Bolt,M,10 | — | 0, 30, Imm, 30, 30, Imm
71 | GenieB | 44/325/45/2,376 | Free, Aggress, 4 | 220/50 | Elec, 10D4+10, Elec | — | 20, Lightning Bolt,M,12 | Asleep | 30, Imm, 30, 0, 30, Imm
72 | GenieC | 55/467/55/3,575 | Free, Aggress, 4 | 250/40 | Fire, 12D4+12, Fire | — | 20, Fireball,M,15 | Affraid | Imm, 30, 0, 30, 30, Imm
73 | GhostA | 9/35/25/171 | Free, Wimp, 4 | 240/100 | Magic, 1D6+6, 0 | — | — | Affraid | 10, 10, 10, Imm, 10, Imm
74 | GhostB | 13/55/30/299 | Long, Normal, 4 | 260/90 | Magic, 2D6+6, 0 | — | — | Agex2 | 15, 15, 15, Imm, 15, Imm
75 | GhostC | 19/93/35/551 | Med, Suicidal, 4 | 300/90 | Magic, 3D6+6, 0 | — | — | Uncon | 20, 20, 20, Imm, 20, Imm
76 | GoblinA | 4/13/6/56 | Med, Wimp, 4 | 160/100 | Phys, 1D9, 0 | — | — | — | 0, 0, 0, 0, 0, 0
77 | GoblinB | 6/21/10/96 | Med, Normal, 4 | 170/100 | Phys, 1D9+2, 0 | — | 10, Fire Bolt,N,1 | — | 0, 0, 0, 0, 0, 0
78 | GoblinC | 10/40/14/200 | Short, Aggress, 4 | 180/90 | Phys, 1D9+4, 0 | — | 30, Fire Bolt,N,2 | BrkItem | 10, 10, 10, 10, 10, 10
79 | GuardA | 11/45/16/231 | Short, Normal, 4 | 200/90 | Phys, 3D3+5, 0 | — | — | — | 5, 5, 5, 5, 5, 5
80 | GuardB | 19/93/24/551 | Short, Normal, 4 | 220/90 | Phys, 3D3+10, 0 | 10, Phys, 3D3+20, 0 | — | — | 10, 10, 10, 10, 10, 10
81 | GuardC | 33/207/32/1,419 | Short, Aggress, 4 | 240/80 | Phys, 3D3+20, 0 | 10, Phys, 3D3+40, 0 | — | BrkArmor | 20, 20, 20, 20, 20, 20
82 | HarpyA | 14/61/12/336 | Long, Aggress, 4 | 250/90 | Phys, 2D7+2, 0 | — | — | Drunk | 0, 0, 0, 0, 0, 10
83 | HarpyB | 17/79/14/459 | Long, Aggress, 4 | 300/90 | Phys, 2D7+5, 0 | — | — | Cursex3 | 0, 0, 0, 0, 0, 20
84 | HarpyC | 19/93/16/551 | Long, Suicidal, 4 | 350/80 | Phys, 2D7+10, 0 | — | 10, Mass Curse,N,3 | Agex3 | 0, 0, 0, 0, 0, 30
85 | HydraA | 45/337/22/2,475 | Med, Aggress, 4 | 220/80 | Phys, 15D5, 0 | 30, Fire, 8D5, Fire | — | — | Imm, 10, 10, 10, 10, 10
86 | HydraB | 55/467/44/3,575 | Med, Aggress, 4 | 240/80 | Phys, 20D5, 0 | 30, Pois, 10D5, Pois | — | Poison3 | 20, 20, 20, Imm, 20, 20
87 | HydraC | 65/617/66/4,875 | Short, Aggress, 4 | 260/80 | Phys, 20D5, 0 | 40, Ener, 10D5, Ener | — | BrkItem | 30, 30, 30, 30, 30, 30
88 | JackalmanA | 35/227/40/1,575 | Med, Normal, 4 | 220/60 | Phys, 3D6+20, 0 | 20, Ener, 5D6, Ener | 20, Psychic Shock,M,7 | — | 20, 20, 20, 20, 10, Imm
89 | JackalmanB | 55/467/50/3,575 | Med, Aggress, 4 | 240/60 | Phys, 3D6+35, 0 | 20, Ener, 6D6, Ener | 20, Psychic Shock,M,11 | — | 30, 30, 30, 30, 20, Imm
90 | JackalmanC | 65/617/60/4,875 | Short, Aggress, 4 | 280/60 | Phys, 3D6+50, 0 | 20, Ener, 8D6, Ener | 20, Psychic Shock,M,13 | Brkweapon | Imm, Imm, Imm, Imm, 30, Imm
91 | KnightPlateA | 40/280/45/2,000 | Long, Normal, 4 | 250/80 | Phys, 4D5+20, 0 | 20, Magic, 4D6, Magic | — | Affraid | 20, 20, 20, 20, 10, 20
92 | KnightPlateB | 60/540/65/4,200 | Med, Aggress, 4 | 300/70 | Phys, 4D5+30, 0 | 20, Magic, 6D6, Magic | — | Affraid | 30, 30, 30, 30, 20, 30
93 | KnightPlateC | 80/880/85/7,200 | Short, Aggress, 4 | 350/50 | Phys, 4D5+40, 0 | 20, Magic, 8D6, Magic | — | Affraid | 50, 50, 50, 50, 30, 50
94 | LichA | 20/100/15/600 | Med, Aggress, 4 | 180/90 | Elec, 3D8+6, Elec | — | 10, Dispell Magic,N,10 | — | 10, 10, 10, Imm, 0, Imm
95 | LichB | 30/180/20/1,200 | Med, Aggress, 4 | 200/80 | Fire, 4D8+12, Fire | — | 10, Dispell Magic,N,10 | — | 15, 15, 15, Imm, 5, Imm
96 | LichC | 40/280/25/2,000 | Short, Suicidal, 4 | 220/70 | Ener, 5D8+20, Ener | — | — | — | 20, 20, 20, Imm, 10, Imm
97 | LizardArchA | 4/13/10/56 | Med, Wimp, 4 | 140/100 | Phys, 1D6, Arrow | — | — | — | 0, 0, 0, 0, 0, 0
98 | LizardArchB | 7/25/15/119 | Short, Normal, 4 | 150/100 | Phys, 1D6+2, Arrow | 20, Fire, 2D6, FireAr | — | — | 0, 0, 0, 0, 0, 0
99 | LizardArchC | 11/45/20/231 | Short, Aggress, 4 | 160/90 | Phys, 1D6+5, Arrow | — | 50, Lightning Bolt,N,2 | — | 10, 10, 10, 10, 0, 0
100 | MedusaA | 35/227/20/1,575 | Med, Normal, 4 | 200/80 | Magic, 4D4+8, 0 | — | 30, Harm,M,12 | Stone | 0, 0, 0, 0, 0, Imm
101 | MedusaB | 40/280/25/2,000 | Med, Aggress, 4 | 220/80 | Magic, 5D4+10, 0 | — | 30, Paralyze,M,8 | Stone | 0, 0, 0, 0, 0, Imm
102 | MedusaC | 45/337/30/2,475 | Short, Suicidal, 4 | 240/70 | Magic, 6D4+12, 0 | — | 30, Psychic Shock,M,9 | Stone | 0, 0, 0, 0, 0, Imm
103 | MerchantA | 4/13/4/56 | Med, Wimp, 4 | 140/50 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
104 | MerchantB | 5/17/6/75 | Med, Normal, 4 | 140/50 | Phys, 2D2+2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
105 | MerchantC | 6/21/8/96 | Med, Normal, 4 | 140/50 | Phys, 2D2+4, 0 | — | — | — | 0, 0, 0, 0, 0, 0
106 | MinotaurA | 39/269/30/1,911 | Long, Normal, 4 | 250/80 | Phys, 3D7+25, 0 | — | — | — | 10, 10, 10, 10, 10, Imm
107 | MinotaurB | 59/525/35/4,071 | Med, Aggress, 4 | 260/70 | Phys, 3D7+40, 0 | — | 20, Lightning Bolt,M,12 | — | 20, 20, 20, 20, 20, Imm
108 | MinotaurC | 79/861/40/7,031 | Short, Suicidal, 4 | 300/60 | Phys, 3D7+60, 0 | — | 20, Finger of Death,N,14 | — | 30, 30, 30, 30, 30, Imm
109 | MonkA | 8/30/16/144 | Long, Normal, 4 | 200/100 | Fire, 2D4+2, Fire | — | 20, Fire Bolt,N,2 | — | 10, 0, 0, 0, 0, 0
110 | MonkB | 16/73/19/416 | Long, Aggress, 4 | 220/90 | Elec, 2D4+8, Elec | — | 20, Lightning Bolt,N,3 | — | 0, 10, 0, 0, 0, 0
111 | MonkC | 27/153/28/999 | Long, Suicidal, 4 | 240/80 | Cold, 2D4+16, Cold | — | 20, Ice Bolt,M,6 | Weak | 5, 5, 20, 5, 0, Imm
112 | NoblemanA | 10/40/10/200 | Long, Aggress, 4 | 220/90 | Phys, 3D7+4, 0 | — | — | — | 5, 5, 5, 5, 5, 5
113 | NoblemanB | 17/79/15/459 | Med, Aggress, 4 | 250/80 | Phys, 3D7+6, 0 | — | — | — | 10, 5, 5, 5, 5, 5
114 | NoblemanC | 24/129/20/816 | Short, Aggress, 4 | 280/70 | Phys, 3D7+8, 0 | 20, Phys, 3D7+20, 0 | — | Brkweapon | 15, 10, 10, 10, 10, 10
115 | OozeA | 12/50/8/264 | Free, Normal, 4 | 120/100 | Pois, 1D6, 0 | — | — | Poison1x2 | 0, 0, 0, Imm, Imm, Imm
116 | OozeB | 18/86/10/504 | Free, Suicidal, 4 | 140/100 | Pois, 3D6, 0 | — | 20, Poison Spray,N,4 | BrkItemx2 | 0, 0, 0, Imm, Imm, Imm
117 | OozeC | 25/137/12/875 | Free, Suicidal, 4 | 160/100 | Pois, 5D6, 0 | — | 20, Toxic Cloud,M,5 | BrkItemx2 | 0, 0, 0, Imm, Imm, Imm
118 | OgreA | 15/67/12/375 | Med, Aggress, 4 | 240/90 | Phys, 2D5+10, 0 | — | — | — | 0, 0, 0, 0, 0, 0
119 | OgreB | 20/100/14/600 | Med, Aggress, 4 | 260/80 | Phys, 2D5+15, 0 | — | — | — | 10, 10, 10, 10, 10, 10
120 | OgreC | 28/162/16/1,064 | Med, Aggress, 4 | 280/70 | Phys, 2D5+25, 0 | — | — | Poison2 | 20, 20, 20, 20, 20, 20
121 | PeasantF1A | 1/3/3/11 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
122 | PeasantF1B | 2/6/5/24 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
123 | PeasantF1C | 3/9/6/39 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
124 | PeasantF2A | 1/3/3/11 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
125 | PeasantF2B | 2/6/5/24 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
126 | PeasantF2C | 3/9/6/39 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
127 | PeasantF3A | 3/9/3/39 | Med, Normal, 4 | 200/100 | Phys, 2D2+3, 0 | — | — | Stealx2 | 0, 0, 0, 0, 0, 0
128 | PeasantF3B | 5/17/5/75 | Med, Aggress, 4 | 220/100 | Phys, 2D2+5, 0 | — | — | Stealx2 | 0, 0, 0, 0, 0, 0
129 | PeasantF3C | 7/25/10/119 | Med, Aggress, 4 | 240/90 | Phys, 2D2+10, 0 | — | — | Dead | 0, 0, 0, 0, 0, 0
130 | PeasantF4A | 6/21/5/96 | Med, Suicidal, 4 | 220/90 | Phys, 3D3+2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
131 | PeasantF4B | 8/30/7/144 | Med, Suicidal, 4 | 250/90 | Phys, 3D3+4, 0 | — | — | Weak | 0, 0, 0, 0, 0, 0
132 | PeasantF4C | 10/40/9/200 | Med, Suicidal, 4 | 280/80 | Phys, 3D3+6, 0 | — | 30, Deadly Swarm,N,2 | — | 5, 5, 5, 5, 0, 5
133 | PeasantM1A | 1/3/3/11 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
134 | PeasantM1B | 2/6/5/24 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
135 | PeasantM1C | 3/9/6/39 | Long, Wimp, 0 | 140/100 | Phys, 2D2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
136 | PeasantM2A | 2/6/3/24 | Med, Wimp, 4 | 140/100 | Phys, 2D4, 0 | — | 20, Flame Arrow,N,1 | — | 0, 0, 0, 0, 0, 0
137 | PeasantM2B | 6/21/5/96 | Med, Normal, 4 | 140/100 | Phys, 2D4+2, 0 | — | 30, Cold Beam,N,1 | — | 0, 0, 0, 0, 0, 0
138 | PeasantM2C | 10/40/7/200 | Med, Aggress, 4 | 140/100 | Phys, 2D4+6, 0 | — | 50, Lightning Bolt,N,2 | — | 0, 0, 0, 0, 0, 0
139 | PeasantM3A | 3/9/3/39 | Med, Normal, 4 | 140/100 | Phys, 2D4, 0 | — | — | — | 0, 0, 0, 0, 0, 0
140 | PeasantM3B | 5/17/5/75 | Med, Aggress, 4 | 160/90 | Phys, 2D4+2, 0 | — | 30, Mind Blast,N,1 | — | 0, 0, 0, 0, 0, 0
141 | PeasantM3C | 7/25/6/119 | Med, Suicidal, 4 | 200/70 | Phys, 2D4+4, 0 | — | — | — | 0, 0, 0, 0, 0, 0
142 | PeasantM4A | 6/21/5/96 | Med, Suicidal, 4 | 220/90 | Phys, 1D9+2, 0 | — | — | — | 0, 0, 0, 0, 0, 0
143 | PeasantM4B | 8/30/7/144 | Med, Suicidal, 4 | 250/90 | Phys, 1D9+4, 0 | — | — | Poison1 | 0, 0, 0, 0, 0, 0
144 | PeasantM4C | 10/40/9/200 | Long, Suicidal, 4 | 280/80 | Phys, 1D9+6, 0 | — | 30, Fire Bolt,N,2 | — | 5, 5, 5, 5, 0, 5
145 | RatA | 2/6/4/24 | Free, Wimp, 4 | 250/75 | Phys, 1D8, 0 | — | — | Disease1x2 | 0, 0, 0, 0, 0, 0
146 | RatB | 4/13/5/56 | Free, Normal, 4 | 250/75 | Phys, 1D8+2, 0 | — | — | Disease1x2 | 0, 0, 0, 0, 0, 0
147 | RatC | 6/21/8/96 | Free, Aggress, 4 | 250/75 | Phys, 1D8+6, 0 | — | — | Disease2x2 | 0, 0, 0, 0, 0, 0
148 | RobotA | 50/400/60/3,000 | Med, Aggress, 4 | 200/50 | Ener, 10D5+10, Ener | — | — | BrkItem | 30, 10, 30, Imm, 20, Imm
149 | RobotB | 70/700/80/5,600 | Short, Suicidal, 4 | 200/50 | Ener, 12D5+15, Ener | — | — | BrkItem | 40, 20, 40, Imm, 30, Imm
150 | RobotC | 90/1,080/100/9,000 | Short, Suicidal, 4 | 200/50 | Ener, 20D5+20, Ener | — | — | Errad | 60, 30, 60, Imm, 50, Imm
151 | SeaSerpentA | 28/162/30/1,064 | Free, Aggress, 4 | 200/90 | Cold, 1D20+25, Cold | — | — | — | 5, 0, Imm, 0, 0, 5
152 | SeaSerpentB | 36/237/35/1,656 | Free, Aggress, 4 | 200/90 | Cold, 1D20+35, Cold | — | — | — | 10, 0, Imm, 0, 0, 10
153 | SeaSerpentC | 48/374/40/2,784 | Free, Aggress, 4 | 200/80 | Cold, 1D20+45, Cold | — | — | Affraid | 20, 0, Imm, 0, 0, 10
154 | SkeletonA | 6/21/8/96 | Med, Aggress, 4 | 220/100 | Phys, 3D4, 0 | — | — | — | 0, 0, 0, Imm, 0, Imm
155 | SkeletonB | 10/40/10/200 | Med, Aggress, 4 | 250/90 | Phys, 3D4+2, 0 | — | — | Affraid | 0, 0, 0, Imm, 0, Imm
156 | SkeletonC | 14/61/14/336 | Short, Suicidal, 4 | 280/80 | Phys, 3D4+6, 0 | — | — | Cursex2 | 0, 0, 0, Imm, 0, Imm
157 | SorcererA | 25/137/14/875 | Med, Aggress, 4 | 200/90 | Elec, 9D4, Elec | — | 20, Lightning Bolt,M,8 | — | 10, Imm, 10, 10, 0, 10
158 | SorcererB | 35/227/18/1,575 | Med, Aggress, 4 | 220/80 | Elec, 12D4, Elec | — | 20, Lightning Bolt,M,12 | — | 20, Imm, 20, 20, 0, 20
159 | SorcererC | 50/400/30/3,000 | Short, Aggress, 4 | 240/70 | Ener, 16D4, Ener | — | 20, Lightning Bolt,M,16 | Insane | 30, Imm, 30, 30, 0, 30
160 | SpiderA | 5/17/10/75 | Med, Normal, 4 | 300/90 | Phys, 3D2, 0 | — | — | Poison1x5 | 0, 0, 0, Imm, 0, 0
161 | SpiderB | 8/30/12/144 | Med, Aggress, 4 | 280/90 | Phys, 3D2+3, 0 | 10, Pois, 3D2, Pois | — | Poison2x3 | 0, 0, 0, Imm, 0, 0
162 | SpiderC | 12/50/16/264 | Short, Aggress, 4 | 260/90 | Phys, 3D2+6, 0 | 20, Pois, 4D2, Pois | — | Poison3x2 | 0, 5, 5, Imm, 0, 5
163 | ThiefA | 8/30/10/144 | Med, Wimp, 4 | 250/60 | Phys, 3D4+3, 0 | 20, Phys, 3D4+1, Dagger | — | Stealx2 | 0, 0, 0, 0, 0, 0
164 | ThiefB | 12/50/14/264 | Med, Normal, 4 | 260/60 | Phys, 3D4+6, 0 | 20, Phys, 3D4+3, Dagger | — | Stealx2 | 0, 0, 0, 0, 0, 0
165 | ThiefC | 18/86/20/504 | Med, Aggress, 4 | 270/60 | Phys, 3D4+12, 0 | 20, Phys, 3D4+6, Dagger | — | Stealx2 | 0, 0, 0, 0, 0, 0
166 | TitanA | 65/617/60/4,875 | Short, Aggress, 4 | 200/70 | Elec, 2D20+60, Elec | — | 30, Psychic Shock,M,15 | BrkItem | 30, Imm, 30, 30, 30, Imm
167 | TitanB | 75/787/70/6,375 | Short, Aggress, 4 | 200/70 | Elec, 2D20+80, Elec | — | 40, Psychic Shockt,M,18 | BrkItem | 50, Imm, 50, 50, 50, Imm
168 | TitanC | 95/1,187/80/9,975 | Short, Aggress, 4 | 200/70 | Elec, 2D20+120, Elec | — | 50, Psychic Shock,M,25 | Dead | 80, Imm, 80, 80, 80, Imm
169 | WerewolfA | 20/100/20/600 | Med, Aggress, 4 | 300/90 | Phys, 2D12+12, 0 | — | — | Disease2x2 | 5, 5, 5, 5, 5, 5
170 | WerewolfB | 30/180/25/1,200 | Med, Aggress, 4 | 320/80 | Phys, 2D12+16, 0 | — | — | Disease3x2 | 10, 10, 10, 10, 10, 10
171 | WerewolfC | 40/280/30/2,000 | Short, Suicidal, 4 | 350/70 | Phys, 2D12+20, 0 | — | — | Uncon | 15, 15, 15, 15, 15, 15
172 | zDemonqueen | 100/1,300/40/11,000 | Med, Suicidal, 4 | 0/70 | Phys, 2D8+20, 0 | — | 40, Incinerate,M,14 | DrainSP | Imm, 50, 50, 50, 50, Imm
173 | zReactor | 100/1,300/40/11,000 | Short, Suicidal, 4 | 0/60 | Ener, 20D5+20, Ener | — | — | — | Imm, Imm, Imm, Imm, Imm, Imm
