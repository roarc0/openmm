# MM6 Classic compatibility map

[Delivery ledger](progress.md) · [Project tracker](../status.md) · [Verification records](checks.md) · [Original data and edition](evidence.md)

**Classic targets the original game.** Compare rendering, timing, input, feedback and outcomes. Modern can add atmosphere, lighting and effects. Review Modern separately for readability, performance and unchanged gameplay outcomes. A Modern screenshot cannot close a Classic discrepancy.

Code review at `d27b9e5`. The visual column includes historical captures from before the shared renderer refactor. Recheck the current build before changing a rendering constant. “Open” means the evidence here does not establish a match. Only a specific documented rule can be called verified. No complete gameplay system has passed a matched campaign.

## Where to work next

| Priority and area | Implementation and executable evidence | Original versus Classic | Next check |
| --- | --- | --- | --- |
| 1 · Indoor camera and light | [Player camera](../../openmm/src/mm6/game/player/mod.rs) uses a 60° indoor projection. [Lighting](../../openmm/src/mm6/game/rendering/lighting.rs) estimates ambient brightness from sector bounds. | [Two runs](checks.md#classic-frame-review) show a much darker Goblinwatch entrance and different torch positions on screen. | Recapture at identical effective yaw, pitch, position, torch buff and game time. Match wall edges and torch centers before comparing wall brightness. Repeat at the vault. |
| 2 · Minimap and discovery | [HUD crop](../../openmm/src/mm6/screens/bindings.rs), [indoor projection](../../openmm/src/mm6/screens/indoor_map.rs) and [book](../../openmm/src/mm6/screens/map_book.rs) exist. [Zoom and arrow checks](checks.md#classic-party-panels-and-map) cover specific behavior. | Castle Ironfist minimap had 66.3% changed pixels in both runs. [Indoor discovery](checks.md#discovery-and-dropped-items) uses visibility samples. Exact edge parity remains open. | Compare scale, center, sampled map pixels and revealed areas separately. Repeat after reload. |
| 3 · Fighting and enemy AI | [Encounter tests](../../openmm/src/mm6/game/actors/encounter_tests.rs) cover release, cover and recovery. [Attack decisions](checks.md#monster-decisions-and-initiative) have executable evidence. | No matched complete exchange here. Still frames miss attack order and audio. | Log one goblin windup, interruption, missile impact, recovery and return attack in both modes. Reload mid-fight and compare the next decision. |
| 4 · Events, saves and campaign | [EVT checks](checks.md#c05), [script dispatch](../../openmm/src/mm6/game/events/scripting/dispatch.rs) and [victory test](../../openmm/src/mm6/game/save/campaign_tests/endgame.rs) exist. Later travel and some encounters are staged. | [Route](checks.md#paired-route-comparison) has one independent start and five MM6 readbacks of OpenMM exports. [Hive regression](checks.md#council-through-hive-regression) runs inside OpenMM. | Independently earn and turn in the Goblinwatch code in both games. Compare quest bits, topic, XP, gold, inventory and repeat behavior after restart. |
| Spells and conditions | [Power and timing](checks.md#spell-power-and-timing), [area targets](checks.md#area-spell-targets) and [rest](checks.md#rest-and-illness) cover subsets. | No complete paired spell matrix. | Start with one bolt, area spell and lasting buff. Record target, SP, recovery, effect frames, sound, expiry and reload. |
| Services, NPCs and items | [Dialogue](checks.md#npc-dialogue-layout), [inspection](checks.md#right-click-inspection) and [temples](checks.md#sleep-deprivation-and-temple-healing) have examples. | [Shop](checks.md#new-sorpigal-shop-comparison) and inspection samples only. | Change active member, try the same service with and without prerequisites, compare quote and refusal, then save and reopen. |
| Menus and party panels | [Menu checks](checks.md#live-menu-comparison) and [party checks](checks.md#classic-party-panels-and-map) cover selected states. | Historical changed pixels include Load 0.88%, Create Party 6.86%, Stats 13.01%. | Repeat with selected save, matched gear, pointer focus and animation phase. |
| Media and feedback | [Building audio](checks.md#building-audio) and [portrait feedback](checks.md#ground-pickups-and-portrait-feedback) have targeted checks. The generic EVT PlayVideo dispatch only warns. Its presence does not establish a missing effect in the installed campaign. | Audio and transitions need timed comparisons. | Establish which installed records reach that branch before prioritizing it. Check skip, pause and input return separately. |
| Start and skills | Verified [starting resources](checks.md#c01), [initial bits](checks.md#c02), [placement](checks.md#c03) and [raising a learned skill](checks.md#c04). | These are rule checks. Independent starts still differ in inventories and XP. | Trace starter rolls before classifying random differences as bugs. |

## Repeatable review

1. Keep original captures isolated with `scripts/run_og.sh --isolated`. Record build, edition, profile, resolution, map, effective camera, clock, party, active effects and input sequence. Preserve the difference between independent play and loading an exported save.
2. Run the [paired route](checks.md#paired-route-comparison) or put matching client PNGs in `original/` and `openmm/` under one private directory. Use a fresh output directory and Pillow.
3. Open the generated `index.html`. Use the slider to compare alignment. Inspect the heatmap and regional luma, then check state separately in the route report. Keep images and saves local.

```sh
just mm6-review target/route --out target/classic-review
# For a 2560×1440 original desktop with a centered 1920×1440 game
just mm6-review target/menus --out target/menu-review --original-crop 320,0,1920,1440 --region book=8,8,460,344
```

Record a new measurement in [checks](checks.md) with its build and scope, and update this table when priorities or evidence change. For moving scenes compare multiple frames and control the camera before treating a pixel delta as a defect.
