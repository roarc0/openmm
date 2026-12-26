# Quest log and bit cross-reference

[MM6 guide](README.md) · [Evidence and method](evidence.md)

The source has 512 numbered rows and 52 nonempty current journal strings. The labels below are abbreviated objectives, in bit order. Blank strings may still control essential state. The second table indexes direct operands, including hidden bits. See [events](events.md) and [campaign](campaign.md).

## Journal objectives

Bit | Objective | Direct script references
--- | --- | ---
81 | Show letter to Andover | G1, G9, G46
82 | Deliver letter to Humphrey | G1, G9, G46
83 | Goblinwatch vault combination | G3, G4
84 | Chime of Harmony | G5, G6
86 | Retrieve Kilburn’s shield | G10, G11
88 | Rescue the damsel | G13, G14
89 | Longfang Witherhide | G15, G16
90 | Entertain Nicolai | G18, G20, OUTD3 43
95 | Return Nicolai | G20, OUTD3 43
96 | Third Eye | G26, G27, G77, OUTD3 231
98 | Capture the Prince of Thieves | G32, G33, SEWER 8
105 | Hire a stonecutter and carpenter | G35, G36, OUTC2 19
107 | Sacred Chalice | G37, G38, OUTC2 19
110 | Hourglass of Time | G51, G52
111 | Fountain of Magic | G55, G58, OUTD2 220
112 | Crystal of Terrax | G59, G60
113 | Devil outpost | G61, G62
114 | Knight nomination | G65, G69
115 | Defeat Warlord | G70, G71
116 | Fix prices at nine stables | G79, G80
118 | Altar of the Sun | G82, G365, OUTD1 211
119 | Altar of the Moon | G84, G366, T5 27
120 | End winter | G87, G89
121 | Dragon Tower key | G91, G92
122 | Reset Dragon Towers | G93, G100
124 | Kill Snergle | G290, G291
125 | Silver Helm stronghold | G292, G293
126 | Candelabra | G296, G297
128 | Harp | G303, G304
129 | Ethric’s skull | G305, G306
130 | Spider Queen in D02 | G308, G309
131 | Monolith altar | G310, G311
134 | Temple of the Fist crystal | G315, G316
136 | Rescue Emmanuel | G317, G318
137 | Artifact in Dragoons’ Keep | G322, G323
138 | Rescue Sharry | G324, G325
139 | Rescue Angela | G328, G329
140 | Rescue Sherell | G331, G332
141 | Destroy the Werewolf altar | G334, G335
143 | Pearl of Putrescence | G340, G341
144 | Jewelled egg from Castle Kriegspire | G355, G356
145 | Hall of the Fire Lord wards | G357, G360
162 | Install crystal Alpha | G73, G76
163 | Install crystal Beta | G73, G76
164 | Install crystal Delta | G73, G76
165 | Install crystal Epsilon | G73, G76
166 | Control Cube | G76
200 | Investigate Silvertongue | G101, G102, G380
201 | Present evidence to council | G102, G380
204 | Book of Liches | G122, G123
219 | Five statuettes | G351, G354
235 | Archibald’s magic | G30, G77

## All directly referenced bits

G means GLOBAL.EVT. Other names are map stems followed by the decimal event ID. A cell lists unique events, even when multiple branches touch the same bit. Set and Add are distinct opcodes. Verify engine-driven and new-game changes separately. A dash means no matching instruction in the scanned set.

Bit | Compare | Set | Add | Subtract
--- | --- | --- | --- | ---
1 | D09 41 | D09 41 | — | —
2 | D11 50 | D11 50 | — | —
3 | D06 43 | D06 43 | — | —
4 | D10 42 | D10 29 | — | —
5 | D18 48 | D18 48 | — | —
6 | T3 30 | T3 30 | — | —
8 | T7 40 | T7 40 | — | —
9 | CD2 26, CD2 47, CD2 48, CD2 49, CD2 50, CD2 51, CD2 52, CD2 34, CD2 58, G123 | — | CD2 34 | —
11 | D07 16, D18 16 | D07 16 | — | —
12 | D03 22, D03 25 | D03 22 | — | —
14 | D06 38 | D06 38 | — | —
17 | D17 74, G335 | D17 54 | — | —
20 | D17 54, D17 56 | D17 56 | — | —
21 | G316, T2 9, T2 11 | — | T2 9 | —
23 | D13 24, D13 26, G311 | D13 24 | — | —
25 | D15 25 | D15 25 | — | —
27 | D05 9 | G291 | — | —
32 | D02 14 | D02 14 | — | —
34 | D02 26 | D02 26 | — | —
35 | D17 55, D17 90 | — | G341 | —
41 | D04 10, D04 20 | D04 52 | — | —
42 | PYRAMID 41 | PYRAMID 41 | — | —
51 | T4 13 | T4 13 | — | —
52 | D16 36 | D16 36 | — | —
53 | T6 32, T6 33 | T6 32 | — | —
54 | CD1 47, CD1 59, CD1 60 | CD1 59 | — | —
71 | D04 10, D04 20, D04 61, G360 | D04 10, D04 20 | — | —
75 | D04 42, D04 61 | D04 42 | — | —
81 | G46 | — | — | G1, G9
82 | G46 | G1 | — | G9
83 | — | G3 | — | G4
84 | — | — | G5 | G6
86 | — | G10 | — | G11
88 | — | — | G13 | G14
89 | — | — | G15 | G16
90 | OUTD3 43 | — | G18 | G20
91 | D12 22, D12 23 | D12 23 | — | —
95 | OUTD3 43 | G20 | — | OUTD3 43
96 | G77, OUTD3 231 | — | G26 | G27
97 | — | — | — | G30
98 | SEWER 8 | G32 | — | G33
100 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | — | —
101 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | — | —
102 | CD2 57, CD2 58, ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | — | —
103 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17 | — | —
104 | CD3 62, CD3 63 | CD3 62 | — | —
105 | OUTC2 19 | — | G35 | G36
106 | G36, OUTC2 19 | OUTC2 19 | — | —
107 | OUTC2 19 | — | G37 | G38
108 | G38 | OUTC2 19 | — | —
109 | — | — | G47 | —
110 | — | — | G51 | G52
111 | OUTD2 220 | — | G55 | G58
112 | — | — | G59 | G60
113 | — | — | G61 | G62
114 | — | — | G65 | G69
115 | — | — | G70 | G71
116 | — | — | G79 | G80
117 | G80 | — | — | —
118 | OUTD1 211 | — | G82 | G365
119 | T5 27 | — | G84 | G366
120 | — | — | G87 | G89
121 | — | — | G91 | G92
122 | — | — | G93 | G100
124 | — | — | G290 | G291
125 | — | — | G292 | G293
126 | — | — | G296 | G297
127 | G299 | G31 | — | —
128 | — | — | G303 | G304
129 | — | — | G305 | G306
130 | — | — | G308 | G309
131 | — | — | G310 | G311
133 | — | — | G313 | —
134 | — | — | G315 | G316
136 | — | — | G317 | G318
137 | — | — | G322 | G323
138 | — | — | G324 | G325
139 | — | — | G328 | G329
140 | — | — | G331 | G332
141 | — | — | G334 | G335
142 | D17 56 | D17 90 | G339 | G342
143 | — | — | G340 | G341
144 | — | — | G355 | G356
145 | — | — | G357 | G360
156 | G100, OUTE3 230, OUTE3 231, OUTE3 232 | OUTE3 231 | — | —
157 | G100, OUTE2 210, OUTE2 211, OUTE2 213 | OUTE2 211 | — | —
158 | G100, OUTD1 209, OUTD1 210, OUTD1 226 | OUTD1 210 | — | —
159 | G100, OUTC2 209, OUTC2 210, OUTC2 214 | OUTC2 210 | — | —
160 | G100, OUTB2 210, OUTB2 211, OUTB2 213 | OUTB2 211 | — | —
161 | G100, OUTC1 209, OUTC1 210, OUTC1 214 | OUTC1 210 | — | —
162 | G73 | — | G73 | G76
163 | — | — | G73 | G76
164 | — | — | G73 | G76
165 | — | — | G73 | G76
166 | G76 | — | G76 | G76
167 | — | G11, G33, G52, G62, G80, G89, G380 | — | —
168 | G46 | G380 | — | —
169 | — | — | G77 | —
170 | SEWER 8 | SEWER 8 | — | —
171 | D07 56 | D07 56 | — | —
172 | D07 55 | D07 55 | — | —
173 | OUTD1 211 | — | G365 | —
174 | T5 27 | — | G366 | —
175 | — | G89 | — | —
176 | SEWER 27, SEWER 28 | T6 31 | — | —
177 | G30, OUTD3 42 | — | G30 | —
178 | OUTC2 212 | OUTC2 212 | — | —
179 | OUTD1 223 | OUTD1 223 | — | —
180 | HIVE 100 | — | — | —
181 | — | — | — | G9
182 | — | OUTB2 68 | — | G11
183 | — | D18 48 | — | G52
184 | — | — | — | G62
185 | — | — | — | G16
186 | — | D11 50 | — | G60
187 | — | D16 36 | — | G71
188 | — | T4 13 | — | OUTC2 19
189 | — | D15 25 | — | —
190 | — | T7 40 | — | G380
191 | — | T6 32 | — | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17
192 | — | CD1 59 | — | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17
193 | — | CD2 57 | — | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17
194 | — | CD3 62 | — | ORACLE 5, ORACLE 15, ORACLE 16, ORACLE 17
195 | — | PYRAMID 41 | — | G76
196 | — | OUTD3 231 | — | G27
197 | — | G27 | — | G30
198 | — | — | G30 | HIVE 60
199 | D18 16 | D07 16 | — | D18 16
200 | G380 | G101 | — | G102, G380
201 | — | G102 | — | G380
202 | HIVE 60 | — | — | —
203 | T8 25 | T8 25 | — | —
204 | — | — | G122 | G123
206 | OUTB1 261, OUTB1 262, OUTB2 261, OUTC1 261, OUTC2 261, OUTC3 261, OUTD1 261, OUTD2 261, OUTD3 261, OUTE1 261, OUTE2 261, OUTE3 261 | OUTB1 261, OUTB1 262, OUTB2 261, OUTC1 261, OUTC2 261, OUTC3 261, OUTD1 261, OUTD2 261, OUTD3 261, OUTE1 261, OUTE2 261, OUTE3 261 | — | —
207 | OUTD2 261 | OUTD2 261 | — | —
208 | OUTE2 261 | OUTE2 261 | — | —
209 | OUTD1 261 | OUTD1 261 | — | —
210 | OUTC1 261 | OUTC1 261 | — | —
211 | OUTC2 261 | OUTC2 261 | — | —
212 | OUTC3 261 | OUTC3 261 | — | —
213 | OUTE3 261 | OUTE3 261 | — | —
214 | OUTB1 262 | OUTB1 262 | — | —
215 | OUTD3 261 | OUTD3 261 | — | —
216 | OUTB1 261 | OUTB1 261 | — | —
217 | OUTE1 261 | OUTE1 261 | — | —
218 | OUTB2 261 | OUTB2 261 | — | —
219 | — | — | G351 | G354
220 | OUTB2 73 | — | G351 | —
221 | OUTB2 73 | — | G354 | —
222 | OUTA1 104, OUTB1 150, OUTB3 105, OUTC3 221, OUTD2 221 | OUTA1 103 | — | —
223 | OUTA1 103, OUTB1 151, OUTB3 105, OUTC3 221, OUTD2 221 | OUTB1 150 | — | —
224 | OUTA1 103, OUTB1 150, OUTB3 106, OUTC3 221, OUTD2 221 | OUTB3 105 | — | —
225 | OUTA1 103, OUTB1 150, OUTB3 105, OUTC3 222, OUTD2 221 | OUTC3 221 | — | —
226 | OUTA1 103, OUTB1 150, OUTB3 105, OUTC3 221, OUTD2 122 | OUTD2 221 | — | —
227 | OUTB2 73 | OUTB2 73 | — | —
228 | OUTC1 211 | G96 | — | —
229 | — | PYRAMID 42 | — | PYRAMID 21
230 | — | PYRAMID 43 | — | PYRAMID 25
231 | — | PYRAMID 44 | — | PYRAMID 1
232 | — | PYRAMID 45 | — | PYRAMID 22
233 | — | PYRAMID 27 | — | PYRAMID 24
234 | — | PYRAMID 26 | — | PYRAMID 23
235 | — | G77 | — | G30
236 | — | OUTD2 220 | — | —
237 | OUTA1 90 | HIVE 60 | — | —
276 | SCI-FI 61 | SCI-FI 61 | — | —
280 | ORACLE 5, ORACLE 51 | ORACLE 5 | — | —
281 | ORACLE 15, ORACLE 51 | ORACLE 15 | — | —
282 | ORACLE 16, ORACLE 51 | ORACLE 16 | — | —
283 | ORACLE 17, ORACLE 51 | ORACLE 17 | — | —
299 | CD3 42 | CD3 42 | — | —
300 | OUTE3 101 | OUTE3 101 | — | —
301 | OUTE2 61, OUTE2 91 | OUTE2 61 | G398 | —
302 | OUTE3 226 | OUTE3 226 | — | —
303 | OUTD3 225 | OUTD3 225 | — | —
304 | OUTB2 68 | OUTB2 68 | — | —
305 | G77, OUTD3 231 | OUTD3 231 | — | —
306 | D06 51 | D06 51 | — | —
310 | OUTD1 220 | OUTD1 220 | — | —
311 | OUTD1 221 | OUTD1 221 | — | —
312 | OUTD1 222 | OUTD1 222 | — | —
313 | OUTE1 226 | OUTE1 226 | — | —
315 | T6 40, T6 43, T6 44, T6 45, T6 46 | T6 40 | — | —
316 | T6 41, T6 43, T6 44, T6 45, T6 46 | T6 41 | — | —
317 | T6 42, T6 43, T6 44, T6 45, T6 46 | T6 42 | — | —
318 | T6 43 | T6 43 | — | —
319 | T6 44 | T6 44 | — | —
320 | T6 45 | T6 45 | — | —
321 | T6 46 | T6 46 | — | —
340 | CD3 13 | — | — | —
359 | G360 | — | G360 | —
360 | — | OUTA1 210 | — | —
361 | OUTB3 108 | OUTA2 200 | — | —
362 | OUTB3 108 | OUTA3 210 | — | —
363 | OUTB3 108 | OUTB1 152 | — | —
364 | OUTB3 108 | OUTB2 212 | — | —
365 | OUTB3 108 | OUTB3 107 | — | —
366 | OUTB3 108 | OUTC1 213 | — | —
367 | OUTB3 108 | OUTC2 213 | — | —
368 | OUTB3 108 | OUTC3 223 | — | —
369 | OUTB3 108 | OUTD1 224 | — | —
370 | OUTB3 108 | OUTD2 223 | — | —
371 | OUTB3 108 | OUTD3 232 | — | —
372 | OUTB3 108 | OUTE1 227 | — | —
373 | OUTB3 108 | OUTE2 212 | — | —
374 | OUTB3 108 | OUTE3 240 | — | —
375 | OUTB3 108 | OUTB3 108 | — | —
376 | D18 16 | — | D18 16 | —
