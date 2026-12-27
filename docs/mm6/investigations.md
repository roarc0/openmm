# VI investigation queue

[Playability assessment](playability.md) · [Run instructions](validation.md) · [Scorecard](acceptance.md) · [Case ledger](progress.md)

Use the existing v1 IDs to pick work. This is the investigation plan for the 34 unlinked checks at `1e684b5`. Keep the instructions as rerun recipes after a check gains evidence. Always get current gaps from `just mm6-progress --gaps`. A focused result can help diagnose a continuous run. Close each only for its own acceptance scope.

## First sessions

| Checks | Experiment | Stop and retain evidence when |
| --- | --- | --- |
| A7 A8 | [Custom start](campaign-runs.md#custom-start). Change every portrait and at least one stat and skill per character. Save in town, quit, reopen by visible name. | The first wrong portrait, skill, location or duplicate starting item appears. |
| J7 J8 | [Save safety and interchange](save-runs.md). Interrupt a replacement and follow a charged wand and enchanted gear in both directions. | A previously valid slot becomes unreadable, a source changes or a modifier disappears. |
| B7 B8 | [Letter routes](campaign-runs.md#opening-quests). Compare direct delivery with an introduction on separate fresh parties. | A recipient pays early, repeats payment or leaves a stale topic. |
| C8 | [Dungeon loop](campaign-runs.md#opening-quests). Walk both dungeons with normal encounters, rest, save and return after restart. | A player needs a debug transition, a supplied item or disabled enemies to proceed. |
| K7 K8 | [Combat trace](combat-runs.md#fight-timeline). Start with a single goblin, then a group near a doorway in both modes. | Target, path, windup, impact or recovery diverges before the damage roll. |

## Sustained play

| Checks | Experiment | Decisive observation |
| --- | --- | --- |
| D7 D8 | [Services](world-runs.md#town-services). Repeat a sale, repair, identification and buyback by eligible shop type. Train to the cap and cross restock. | Item identity and money reconcile across each action and restart, including rejected purchases. |
| E7 E8 | [Promotions](campaign-runs.md#promotions-and-council). Earn all twelve with eligible and honorary recipients. Carry one custom party through training, promotion, learning and a cast. | Compare actual class, honorary award, skill access and XP for each member. |
| F7 F8 | [Timed scripts](world-runs.md#traps-and-timers). Count CD1 waves, then exercise T7, T1, CD1 and CD3 while actors and effects are active. | Compare first activation, cap, deadline, unloading, resumption and repeat activation. |
| G6 G7 G8 | [Travel](world-runs.md#travel). Exercise six destinations, saved beacon recall and expiry. Join ship, coach, hireling, portal, beacon, death and reload. | Reconcile party clock, fees, destination pose, NPC and status at each boundary. |
| L7 L8 | [Spell effects](combat-runs.md#spell-effects). Exercise valid masteries, refusal and actual effects. Learn, equip, cast, cure, rest and reload in sequence. | Distinguish accepted command, charged cost, affected target and actual expiry. |
| M7 M8 | [Map lifecycle](world-runs.md#map-lifecycle). Build entrance pairs, walk in both directions, rest across midnight and return after reload. | A legitimate transition lands on supported ground with the correct door, pickup and encounter state. |
| N7 N8 | [Optional objectives](campaign-runs.md#optional-objectives) and [professions](world-runs.md#town-services). Hire, use, pay and dismiss. Acquire proofs in the world. | Measure the effect with and without the hireling. Verify proof consumption and duplicate rewards. |

## Finish and ship

| Checks | Experiment | Decisive observation |
| --- | --- | --- |
| H7 H8 | [Council to Control Center](campaign-runs.md#promotions-and-council). Retrieve the four crystals under pressure and walk from first admission to the blasters. | Every proof has an acquisition and a matching use. No inventory injection or skipped travel. |
| I7 I8 | [Hive](campaign-runs.md#hive-and-results). Branch before the final decisions. Complete a fresh uninterrupted campaign through credits with ordinary saves allowed. | Compare score, result, postgame behavior and reload on both branches. |
| O7 O8 | [Inputs and media](presentation-runs.md#inputs-and-media). Skip, switch focus, remove an audio device and reach town at both aspect ratios. | Held controls, cursor ownership, music and speech resume exactly where expected. |
| P5 P6 P7 P8 | [Classic and performance](presentation-runs.md). Match indoor pose, torch and map discovery. Loop loads, flight and combat at multiple frame rates and profiles. | Preserve simulation state. Attribute visual differences and frame stalls separately. |

Use [the backlog](../todo.md) for tooling and feature ideas. When a run isolates a new discrepancy, assign a tracker ID in the ledger and link the original observation or regression. Keep the v1 denominator fixed.
