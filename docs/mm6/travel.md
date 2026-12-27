# Overland travel, scheduled transport and portals

[MM6 guide](README.md) · [Evidence and method](evidence.md)

## Walking across a border

On a normal crossing, Enter or the check mark confirms the trip. Escape
or the cancel button leaves the party inside the original map without
advancing the calendar or spending food. The panel uses EVPAN004,
OUTSIDE and the destination from MapStats. The original wording uses
GLOBAL.TXT 128 and 126. OpenMM also shows food on hand and the cost.

The local dump at 0x43A5D0 starts a walk at five days. Professions
5, 6, 7 and 44 subtract one, two, three and one days respectively.
The minimum is one day. Each day costs one food for the whole party.
The confirmation path around dump lines 63950–64030 advances the
calendar in one jump and clamps remaining food at zero.

The overland call at 0x42c15b advances time with rest before checking food.
The rest routine clears days awake at 0x485113. Partial and empty supplies
add one missed rest after weakness (0x42c1b5 and 0x42c1fe). Two consecutive
hungry crossings therefore leave one missed rest. Subsequent 03:00 checks
can still advance [fatigue](checks.md#sleep-deprivation-and-temple-healing).
A live comparison of consecutive shortages remains open.

Only explicit Modern [open world](../loading-pipeline.md#experimental-connected-outdoors)
skips the walking prompt and cost. Boats, coaches, portals and EVT
entrances keep their own rules.

## Scheduled houses

Scheduled houses 48–67 have three route slots beginning at 0xC43A0. The selector at dump line 189955 uses (house − 48) × 3 + slot. Each zero-based index selects a 32-byte record at 0xC3F20. A repeated slot must not be blindly sold as another destination. OUTC2.EVT event 52 opens house 68 (Enterprise). Its 2DEvents note describes a free destination picker. In the installed executable the regular slot read at 0x49D13B and purchase at 0x49D6FD both address 0x4C43DC for the first choice, overlapping weapon stock. OpenMM uses the three observed indices explicitly to avoid coupling routes to weapon data. Verify these choices in a live original session. See [world](world.md).

House | Type | Region | Raw slots
--- | --- | --- | ---
48 | Stables | E3 | 0, 0, 0
49 | Stables | D3 | 1, 2, 3
50 | Stables | C2 | 4, 5, 6
51 | Stables | C2 | 7, 8, 9
52 | Stables | C3 | 10, 10, 10
53 | Stables | D1 | 11, 11, 11
54 | Stables | C1 | 12, 12, 12
55 | Stables | B1 | 13, 13, 13
56 | Stables | B2 | 14, 14, 14
57 | Boats | E3 | 15, 15, 15
58 | Boats | D3 | 16, 17, 18
59 | Boats | D3 | 19, 20, 21
60 | Boats | E2 | 22, 23, 24
61 | Boats | D1 | 25, 26, 27
62 | Boats | C2 | 28, 29, 30
63 | Boats | D1,N isle | 31, 31, 31
64 | Boats | E1,S isle | 32, 32, 32
65 | Boats | E1,N isle | 33, 33, 33
66 | Boats | D2,R isle | 34, 34, 34
67 | Boats | D2,L isle | 35, 35, 35
68 | Boats | C2, Lake | 1, 0, 20 (overlap)

## Routes

Offset 0 selects a one-based Games.lod file when byte 9 is zero, otherwise a MapStats ID per MMExtension TravelInfo. Bytes 1–7 mark Monday through Sunday, byte 8 gives days, and five little-endian integers at +12 give arrival XYZ, heading and quest gate. The fare calculation at 0x49CECF uses 25 times the house multiplier for stables and 50 times for boats, then applies Merchant. House 59 is free. The trip at 0x49D920 applies hireling reductions, floors the duration at one day and advances 1,440 minutes per day. The installed service tests cover all 36 route records, weekday and quest restrictions, and a stale departure that cannot debit gold or advance time.

Index | Destination | Days offered | Duration in days | Arrival XYZ | Direction | QBit
--- | --- | --- | --- | --- | --- | ---
0 | outd3.odm | Mo, We, Fr | 2 | 14317, 2696, 96 | 1024 | 0
1 | oute3.odm | Mo, We, Fr | 2 | -10464, -9386, 161 | 0 | 0
2 | outc2.odm | Tu, Sa | 4 | 5010, 13225, 161 | 1536 | 178
3 | zarena.blv | Su | 1 | 3833, 2913, 193 | 512 | 0
4 | outb2.odm | Mo, Th | 3 | -14595, 14450, 97 | 1024 | 0
5 | outb1.odm | Tu, Fr | 3 | 5627, -18515, 256 | 512 | 0
6 | outc1.odm | We, Sa | 3 | -4444, 14865, 97 | 512 | 0
7 | outd1.odm | Mo, Th | 4 | 7293, -6558, 225 | 512 | 0
8 | outd3.odm | Tu, Fr | 4 | 14317, 2696, 96 | 1024 | 0
9 | outc3.odm | We, Sa | 5 | -18439, 8569, 256 | 0 | 0
10 | outc2.odm | Mo, Fr | 5 | 5010, 13225, 161 | 1536 | 0
11 | outc2.odm | Mo, Fr | 4 | 5010, 13225, 161 | 1536 | 0
12 | outc2.odm | Mo, Th | 3 | 5010, 13225, 161 | 1536 | 0
13 | outc2.odm | We, Sa | 3 | 5010, 13225, 161 | 1536 | 0
14 | outc2.odm | Tu, Fr | 3 | 5010, 13225, 161 | 1536 | 0
15 | oute2.odm | Tu, Th, Sa | 3 | -4225, -14604, 177 | 0 | 0
16 | oute3.odm | Tu, Th, Sa | 2 | 1536, -10212, 161 | 1024 | 0
17 | oute2.odm | Mo, We, Fr | 2 | -4225, -14604, 177 | 0 | 0
18 | outd2.odm | Tu, Fr | 3 | 6923, 11118, 161 | 512 | 0
19 | oute3.odm | Su | 2 | 19889, -17320, 1 | 768 | 168
20 | oute3.odm | Su | 14 | 15953, 13520, 1 | 1544 | 168
21 | outa3.odm | Mo, Tu, We, Th, Fr, Sa, Su | 21 | -18486, -20342, 1 | 256 | 168
22 | outd3.odm | Mo, We, Fr | 2 | 21141, 8191, 192 | 1024 | 0
23 | outd1.odm | Mo, Th | 3 | 4515, -11489, 177 | 0 | 179
24 | outd2.odm | Tu, Th, Sa | 2 | 6923, 11118, 161 | 512 | 0
25 | oute2.odm | Mo, Th, Sa | 3 | -4225, -14604, 177 | 0 | 0
26 | outc2.odm | Tu, Fr | 3 | 14745, 12793, 177 | 1024 | 0
27 | oute1.odm | We | 1 | 6399, 8992, 177 | 0 | 0
28 | oute2.odm | Mo, Th | 4 | -4225, -14604, 177 | 0 | 0
29 | outd1.odm | Tu, Th | 3 | 4515, -11489, 177 | 0 | 0
30 | outd3.odm | We | 5 | 21141, 8191, 192 | 1024 | 0
31 | oute1.odm | Th | 2 | -1726, -4024, 177 | 1536 | 0
32 | oute1.odm | Sa | 1 | 6399, 8992, 177 | 0 | 0
33 | outd1.odm | Mo | 2 | 4515, -11489, 177 | 0 | 0
34 | outd2.odm | Mo, We | 1 | 875, 3945, 161 | 1024 | 0
35 | outd3.odm | Tu, Th | 4 | 21141, 8191, 192 | 1024 | 0

## Town Portal

Six 20-byte arrival records at 0xC1F98. Arrival row and picker button are both zero-based. Their order differs. See `portals_are_in_button_order_and_beacon_map_is_zero_based` in [the travel tests](../../openmm-data/src/games/mm6/save/travel.rs). MM6 uses separate map selectors. Read their offsets listed here using the same Games.lod ordering. Confirm unlock conditions and screen hit boxes separately.

Arrival row | Button | Selector file offset | Map | XYZ | Facing | Pitch
--- | --- | --- | --- | --- | --- | ---
0 | 4 | 0x2e627 | outb2.odm | -15079, 12878, 161 | 1536 | 0
1 | 3 | 0x2e61b | outc2.odm | 6991, 13438, 97 | 0 | 0
2 | 1 | 0x2e603 | oute2.odm | 3489, -14582, 257 | 0 | 0
3 | 0 | 0x2e5f7 | oute3.odm | -9705, -6858, 161 | 1536 | 0
4 | 2 | 0x2e60f | outd1.odm | 13146, -9194, 1 | 0 | 0
5 | 5 | 0x2e633 | outc1.odm | -9138, 14518, 97 | 0 | 0

OpenMM reads the MM6 portal button dispatch at 0x42e5ec and the 0x4c1f98 arrival table. The six click rectangles come from 0x4bcae4 through 0x4bcb08. Party offset 0x8b tracks the most recently visited portal region. A master picks a town. Lower ranks use the last valid region. Only Expert and Master can cast indoors.

Lloyd's Beacon uses five 28-byte records per character starting at 0x158c. Each stores the expiry in game ticks, position, yaw, pitch and zero-based Games.lod index (0x42e42c through 0x42e4b6). Placement captures feet, heading, signed camera pitch and the full clock tick. [Expiry checks](checks.md#spell-costs-and-beacon-expiry) use that precision through save, picker and cast. Tab switches Set/Recall, 1–5 selects a slot. The picker shows names and time left in place of PCX previews. [The original reads signed pitch on recall](checks.md#beacon-pitch). Beacon moves carry an absolute pose through the event queue. A zero coordinate, heading or pitch is an explicit value. Regular EVT teleports retain their omitted-axis convention. Choosing a destination rechecks casting before paying and dispatches MoveToMap. Escape cancels without spending SP.

Fly works outdoors, with Insert to ascend and Page Up to descend. Drains one SP per five continuous airborne game minutes. Jump uses the collision sweep with approximate scaled impulse and a fixed launch heading. Feather Fall caps descent. [Unprotected descents](../../openmm/src/mm6/game/player/fall.rs) greater than 512 units trigger landing damage. See `descent_warns_once_and_only_long_unprotected_landings_hurt`.
