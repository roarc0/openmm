# MM6 Actor & Sprite System

## File Structure

- **ODM** (`oute3.odm`) — terrain, BSP models, decorations (billboards), spawn point definitions
- **DDM** (`oute3.ddm`) — runtime delta: actors, sprite objects, chests, face attributes, decoration flags

## Actor Data (DDM file)

### Actor_MM7 struct (836 bytes)
```
offset  size  field
0x000   32    name (char[32])
0x020   2     npcId (i16)
0x022   2     padding
0x024   4     attributes (u32, ActorAttributes flags)
0x028   2     hp (i16)
0x02A   2     padding
0x02C   88    monsterInfo (MonsterInfo_MM7)
0x084   2     field_84 (i16)
0x086   2     monsterId (i16)
0x088   2     radius (u16, collision)
0x08A   2     height (u16, sprite height)
0x08C   2     moveSpeed (u16)
0x08E   6     position (Vec3s: x,y,z as i16)
0x094   6     velocity (Vec3s)
0x09A   2     yawAngle (u16, 0-65535 = 360°)
0x09C   2     pitchAngle (u16)
0x09E   2     sectorId (i16)
0x0A0   2     currentActionLength (u16)
0x0A2   6     initialPosition (Vec3s, spawn point)
0x0A8   6     guardingPosition (Vec3s, patrol center)
0x0AE   2     tetherDistance (u16, max wander range)
0x0B0   2     aiState (i16, AIState enum)
0x0B2   2     currentActionAnimation (u16, ActorAnimation enum)
0x0B4   2     carriedItemId (u16)
0x0B6   2     padding
0x0B8   4     currentActionTime (u32)
0x0BC   16    spriteIds (u16[8], one per animation state)
0x0CC   8     soundSampleIds (u16[4])
...           buffs, items, group, scheduled jobs, etc.
```

### MM6 vs MM7 differences
- MM6 Actor struct is smaller (no `group` field, 20-byte spawn points vs 24)
- MonsterInfo is similar but MM6 may have different padding
- Core fields (position, hp, spriteIds, aiState) are the same concept

## Actor Animation System

### 8 Animation States (ActorAnimation enum)
```
0 = Standing    — idle stance
1 = Walking     — movement
2 = AtkMelee    — melee attack
3 = AtkRanged   — ranged/spell attack
4 = GotHit      — hurt reaction
5 = Dying       — death animation
6 = Dead        — corpse (static, lootable)
7 = Bored       — idle fidget
```

Each actor has `spriteIds[8]` — one sprite frame table index per animation state.

### AI States → Animation Mapping
```
Standing/Tethered → ANIM_Standing (or ANIM_Bored if idle long)
Pursuing/Fleeing  → ANIM_Walking
AttackingMelee    → ANIM_AtkMelee
AttackingRanged   → ANIM_AtkRanged
Dying             → ANIM_Dying
Dead              → ANIM_Dead
Stunned           → ANIM_Standing
```

## Directional Sprites (8 directions)

Each animation frame can have up to 8 directional variants:
```
0 = Front (facing camera)
1 = Front-Right
2 = Right
3 = Back-Right
4 = Back (facing away)
5 = Back-Left
6 = Left
7 = Front-Left
```

### Sprite Name Convention
Base texture name + direction digit suffix:
- `goblinA0` = goblin attack, front view
- `goblinA2` = goblin attack, right view
- `goblinA4` = goblin attack, back view

### Loading Strategies (SpriteFrameFlags)
1. **Single image** — same sprite for all 8 directions (trees, decorations)
2. **3-view mirrored** — only front(0), side(2), back(4); others mirror
3. **Full 8 directions** — unique sprite per direction, with optional mirror flags
4. **Fidget** — special idle animation variant

### Direction Calculation
```
angle = atan2(camera.x - actor.x, camera.z - actor.z)
relative_angle = angle - actor.yaw
direction_index = ((relative_angle + PI/8) / (PI/4)) mod 8
```

## Monster Description (MonsterDesc)

Loaded from `monsters.txt` or monster list files:
```
- monsterHeight, monsterRadius — collision dimensions
- movementSpeed — how fast it moves
- soundSampleIds[4] — attack, hurt, death, idle sounds
- spriteNames[8] — one sprite group name per animation state
  e.g. ["goblinSt", "goblinWa", "goblinAt", "goblinSh",
        "goblinHi", "goblinDi", "goblinDe", "goblinBo"]
```

## Monster Variant System (A/B/C)

Each variant has its own entry in `dmonlist.bin`. Variants can share indexed
sprite images and select different palettes through DSFT. Use the resolved
monster palette even for variant A. In the installed MM6 data the bat flight, attack, hit and
death frames have a different header palette from their animation groups.
The installed test `bat_animations_use_dsft_palettes` compares the
render textures against those groups for all three variants.

Actor textures use nearest-neighbor filtering when enlarged and linear
filtering when reduced. Depth of field and motion blur can still soften
the whole scene when enabled.

### Variant selection is fully deterministic — there is no randomness

**Fixed map monsters** (the actors you see walking around) come from the DDM file. Each
DDM actor has a specific `monlist_id` that directly encodes its variant — GoblinA, GoblinShaman
(=B), GoblinKing (=C) are separate entries. No formula is applied; the variant is embedded.

**Random encounter monsters** (spawned during resting) use ODM spawn points. The variant is
determined by the map's difficulty for each slot. The encoding is `'A' + (difficulty - 1)`:

| mapstats difficulty | Variant letter | Our variant code |
|--------------------|----------------|-----------------|
| 1                  | A (65 + 0)     | 1               |
| 2                  | B (65 + 1)     | 2               |
| 3                  | C (65 + 2)     | 3               |
| 4–5                | C (clamped)    | 3               |

### ODM Spawn Point Index → Slot and Variant

| Index | Monster Slot | forced_variant |
|-------|-------------|----------------|
| 1     | Mon1        | 0 (use difficulty → `variant_for_slot`) |
| 2     | Mon2        | 0 |
| 3     | Mon3        | 0 |
| 4     | Mon1        | 1 (A) |
| 5     | Mon2        | 1 (A) |
| 6     | Mon3        | 1 (A) |
| 7     | Mon1        | 2 (B) |
| 8     | Mon2        | 2 (B) |
| 9     | Mon3        | 2 (B) |
| 10    | Mon1        | 3 (C) |
| 11    | Mon2        | 3 (C) |
| 12    | Mon3        | 3 (C) |

### TODO: Combat Stats per Variant
- [ ] Use monlist stats (HP, damage, speed, resistances) per variant
- [ ] Display monster name + variant label in HUD on hover/target
- [ ] Different loot tables per variant
- [ ] Variant affects XP reward

## Outdoor monster source: DDM is authoritative

All fixed outdoor monsters are loaded from the DDM file (`oute3.ddm`, etc.) via
`openmm_data::game::actors::Actors::new()`. The DDM contains every monster instance with its
exact position and monlist_id (which directly encodes the variant). There is no
generation from ODM spawn points for fixed map monsters.

Outdoor actor spawn height resolves from terrain plus BSP building floors at the
spawn XZ, so actors authored on balconies and raised walkways spawn at the
correct elevation instead of falling back to terrain.

ODM spawn points (`spawn_type=3`) describe **random encounter** templates. They are not
used for the monsters the player sees on the map. `Monsters::new()` parses ODM spawn
points and is reserved for future random encounter implementation.

## Spawn Points (ODM file)

### SpawnPoint_MM6 (20 bytes)
```
position: Vec3i (12 bytes)
radius: u16 (wander range)
type: u16 (1=monster, 2=item)
monsterIndex: u16 (1-12, see variant mapping above)
attributes: u16
```

---

## Sprite System (openmm)

### Sprite resolution

- NPC sprites are resolved from the DSFT table at runtime — no hardcoded sprite list. Preloaded during the loading screen via `build_npc_sprite_table()`.
- `load_entity_sprites` falls back to progressively shorter root names if a sprite isn't found (e.g. `"gobla"` → `"gobl"` → `"gob"`).

### Cache key format

`"root"`, `"root@v2"`, `"root@v2p223"`, `"root@64x128"`, `"root@64x128@v2"`, or `"root@64x128@v2p223"`

- `@v2` — variant. Included for variants above 1 or whenever a palette is specified.
- `p223` — a nonzero palette ID, including for base variants such as `root@v1p223`.
- `@64x128` — minimum dimensions to pad to (walking sprites determine this, standing sprites are padded to match).

The frame quad and hit mask use the full logical size. GPU images only
retain one transparent texel on each padded edge. The UV transform maps the
quad into the smaller texture, where clamp-to-edge sampling reproduces the
transparent area. The shadow pass and the Modern coverage shader use the
same UV transform. The bottom edge stays aligned with the feet.

### SpriteSheet component

`states[state_idx][frame_idx] = [Handle<StandardMaterial>; 5]` (5 directions).
- State 0 = standing, state 1 = walking (if available).
- Walking sprites are loaded first (tend to be wider) to set target dimensions.

### Lazy spawning

`spawn_world` creates the active terrain and models immediately. Background maps batch buildings before spawning sprites. `lazy_spawn` spawns billboards, NPCs, and monsters in time-budgeted batches per frame, sorted by distance from the player.

### Per-frame systems

- `distance_culling` — hides entities beyond `cfg.draw_distance`; runs before sprite updates.
- `billboard_face_camera` — skips entities with `SpriteSheet` (those are handled by `update_sprite_sheets`).
- Static scenery copies on parked maps share one visibility and change check per map. A crossing, reveal or new child refreshes the group. Turning in place can skip the copies when all are outside the 96-unit blend. Camera translation still uses the original yaw and 128 rotation bins. Interactive sprites stay on the individual update path.
- Billboard orientation uses blended yaw: very close uses camera-parallel (`-camera_forward`) for stability, farther away uses camera-position facing (`atan2(camera - sprite)`) for classic panning feel.
- `FacingYaw` component — for directional decorations (e.g. ships) whose sprite depends on camera angle; distinct from `Actor.facing_yaw` which drives live rotation.

---

## Wander AI

### Actor component fields

`name`, `hp`/`max_hp`, `move_speed`, `initial_position`, `guarding_position`, `tether_distance`, `wander_timer`, `wander_target`, `facing_yaw`, `hostile`.

### Behaviour

- Walk timing: 3–6 s walking, 2–5 s idle.
- Walk speed is capped at 60 units/step regardless of `move_speed`.
- Tether effectively defaults to 300 units minimum.
- Collision uses `BuildingColliders::resolve_movement` and door colliders with a
  per-actor cylinder radius derived from sprite width and reduced for transparent
  padding (`sprite_width / 2 * 0.5`, min 20), plus `eye_height=140`.

### Desynchronization

Wander uses position-based seeding (`initial_position.x * 7.3 + z * 13.7`) to desynchronize actors. Using a shared `time.elapsed_secs()` seed caused all actors to fire collision checks in the same frame.

---

## Interaction System

---

## NPC Identity System

### Outdoor records and street identities

The 15 original MM6 outdoor DDMs store the actor count at byte 1944. Six maps have zero actors. The reader validates the length using both actor and object counts and preserves the sections around the actor table. Saves with other layouts and indoor records still use the existing fallback scanner.

- For fixed NPCs, a positive ID selects the name, portrait, profession, Join and News flags, location and three events from `npcdata.txt`.
- For peasants, a positive ID enables a generated identity. The sprite type in `dmonlist.bin` determines which name and portrait pools to use. Outc2 slot 11 has a female sprite and ID 2. Zero-flag peasants are neutral and have no dialogue.
- `GeneratedNpc::for_actor` uses separate deterministic draws for name, portrait and profession, keyed by map stem and original actor slot. This keeps identities stable through filtering, distance sorting and reloading. MM6 itself randomizes these choices.
- Names come from `npcnames.txt`. The two sorted portrait lists live in the installed MM6.exe data section at file offset 0xc13f0 (120 male and 66 female little-endian u32 IDs). Only the header signature and table bytes are read. Missing or unsupported executables leave generated portraits blank.
- Professions use the Random Chance weights in `npcprof.txt`. The same row supplies the personality, hire cost, benefit, action and offer text. Fixed NPCs require the Join flag for an offer.
- Spawning registers the resolved identity in `MapEvents::generated_npcs` at `GENERATED_NPC_ID_BASE + source_index`. These IDs are internal to OpenMM.
- The dialogue profile reads personality greetings from `npcbtb.txt` and Sunday-first daily topics from `proftext.txt`. The party leader supplies the speaker name and form of address. The current screen displays the name and greeting. Hiring and quest topic selection still need gameplay and UI support.

Run `cargo run -p openmm-data --example test_npc` to inspect the installed outdoor rosters.

### NPC display rules

- **Status text (hover crosshair)**: Shows the **actor type** — generic category name. Peasants → "Peasant". Quest NPCs → first name from npcdata.txt. Monsters → monster type name (e.g. "Goblin"). Never shows the personal name for peasants.
- **NPC dialogue HUD (on click)**: Shows portrait + **first name** (e.g. "Alice") + **"the Profession"** (e.g. "the Farmer").
- NPC greeting text visual scale is controlled by `Text.font_size` in `openmm/assets/mm6/screens/npc_speak.ron` (`id: "npc_greeting"`). Use `font_size: 0.0` to fall back to the text box height (`size.y`).

### Components

- `BuildingInfo` — on BSP model entities: model name, position, event_ids list.
- `DecorationInfo` — on billboard entities: event_id, position, billboard_index for SetSprite targeting.
- `NpcInteractable` carries a hover name and dialogue ID. A zero ID prevents conversation with a living bystander. The actor keeps its hit target so the player can [search the body](mm6/checks.md#corpse-searches) after death.

### Trigger conditions

- Space or gamepad West searches the center strip for nearby interactions, including fallen bodies and dropped items below the crosshair. In turn-based combat only loot is eligible.
- E or gamepad East targets the crosshair while exploring. Left click uses the pointer or the crosshair when captured. Enter toggles turn-based combat.
- Hold right mouse or R3 to inspect an enemy at range. The free mouse uses the HUD viewport and the active camera target size. R3 and captured mouse input use the crosshair. The nearest living monster under an opaque sprite pixel wins, subject to the same wall and door occlusion grid used for sight. The panel shows the actor's current health bar, front-facing idle frames and active conditions. Numeric HP requires the Horn of Ros in any party member's items. Additional combat stats come from the monster table.
- Close range (no ray): `INTERACT_RANGE = 250` units.
- Ray range: `RAYCAST_RANGE = 2000` units, cone with `RAY_ANGLE_TAN = 0.12` (~7°), minimum perpendicular threshold `RAY_MIN_PERP = 60`.

### HUD exit

`interaction_input` also handles exiting `Building` / `NpcDialogue` / `Chest` views when the player presses E/Enter/click while `HudView != World`.

### Fixed update cadence

Actor movement, gravity and combat timers account for one, two or four fixed
steps per update depending on distance. Phases spread the work over frames.
An actor outside the draw distance stays paused and accrues no backlog.

## Physical attacks and turn timing

`Attack()` on A requests the nearest living hostile whose centre is in the camera frustum and passes the existing indoor occluder check. World interaction can instead supply a specific monster from the billboard hit test. Both paths use the selected party member and reject recovery, incapacitation and covered screens. The red readiness range permits melee. Beyond that range a working bow is required. The targeting query is shared with offensive spells.

In `openmm-data`, `SaveCharacter::strike` rolls the equipped weapons' ITEMS.TXT Mod1 dice and adds Mod2. The melee path uses both hands, an extra die for a spear with the other hand empty, Might and the saved melee bonus. Broken items are skipped. References are MM6.exe 0x47e410 and 0x47ead0. Attack delay uses the one-based equipment skill index into 0x4c2750, speed and armor/shield mastery penalties from 0x481a80. The character's existing recovery counter controls turn rotation. Damage feedback comes from GLOBAL.TXT 164, 175 and 189. Attack rolls use the target’s armor class (0x421cb0), Accuracy, weapon rank and item bonuses. Resistances can halve or cancel physical damage. Bow attacks consume recovery on launch and resolve against the first living hostile struck.

Lethal events enter the dying state in PostUpdate, even when turn simulation is paused. The death timer advances when simulation resumes. Indoor kill records use the original DLV slot, which remains stable after dead actors are filtered out. Monster chase and melee checks compare feet to feet so small actors can reach the player regardless of sprite or camera height. Sideways steering tapers near the party. Only hostile monsters in active pursuit can deal melee damage. The attack checks the existing indoor occluders and rolls against armor class (0x421d50). Speed, intact equipment and armor/shield skills contribute to defense. Attack 1 physical melee dice come from MONSTERS.TXT (0x446c20). Unknown attack types do not receive invented damage.

Damage wakes sleepers and updates HP and condition timers for the struck member. Zero or negative HP causes unconsciousness, or death if HP plus base Endurance reaches zero. At −10 HP or below, worn armor breaks. The native reaction table supplies speech and portrait frames for damage cue 24 (0x47fee0), melee hit/miss cues 51/52 and kill cues 1/2 (0x4312b8, 0x431a9c). The kill handler splits integer XP among members without unconsciousness, death, stone or eradication. Learning adds 9% plus rank times mastery, capped at 4 billion total XP per character (0x421520). Teacher and Instructor add 10% and 15% respectively before rounding a member’s share. Each profession contributes once across hired story NPCs and the party’s two hired NPC slots (0x4215b9 and 0x467f30).

Spells and weapons share the same death handler. It credits the first death once, records the placed actor ID when present and increments the group count read by EVT IsActorKilled. A scripted group override takes priority over the actor’s original group. Reanimating an existing corpse keeps its credit marker.

Weapon sounds follow the skill jump table at 0x42a408. A successful attack request plays the main weapon swing or bow release. Arrows, Flame Arrow and Magic Arrow use DSOUNDS 28 on contact (0x4321da). Surviving actors struck by a damaging spell play their own GotHit cue.

### Projectile flight

The executable maps spell IDs to object IDs via the four-byte table at 0x4bdbd4 (0x422758 and 0x4051e6). Monster missile names in both attack slots map to objects 500–590 via 0x404f60. The first percentage column controls secondary attacks. DOBJLIST supplies speed, radius, lifetime and a DSFT frame index. Sprite names, palette, timing and scale come from DSFT. The renderer caches frame meshes and materials on first use and switches to the corresponding explosion group on contact where present.

Arrows, targeted spell bolts and monster missiles share the projectile system. A flight remembers its initial heading and spell or weapon roll, so the party can dodge and another monster can intercept an outgoing shot. Movement sweeps against indoor occluders, outdoor walls, sampled terrain and target spheres. A single arrival message carries each impact to the appropriate damage handler. The world and top-level turn screen allow flights to complete. Opening a modal pauses them. Incapacitated, frightened and charmed enemies cannot attack. Slow, curse and shrink affect recovery, success and damage. Stone blocks incoming hits. Damaging a charmed monster breaks the charm.

### Map spell traps

EVT CastSpell uses a separate jump table at 0x43ecbd. The opcode supplies spell ID, zero-based mastery, level and two MM6 positions. A zero destination aims at the party’s current eye position (0x43eb08). A nonzero destination sets a heading. Both paths use the shared flight simulation, including wall contact and dodging, without spending player mana or changing recovery. A hit rolls spell damage against a party member, or against each member in range for area damage. Active resistances apply before wounds and reactions.

The native table remaps IDs 2, 35 and 45 to Cold Beam (0x43ecc4). Sparks uses 3, 5 or 7 projectiles (0x43f24a). Curse checks a 4096-unit range (0x43f962). IDs 46, 56, 59 and 83 apply boons. Unhandled map spell IDs, including 12, 94 and 98, fall through the original switch. The spell sound comes from the same index used by 0x43f99c.

Remaining gaps include monster target preferences, nonphysical melee, Stun trap effects and enchantments. Projectile spread, vertical aim and barrage placement are approximations. The simulation does not reproduce ricochets, gravity, particle trails or precise character silhouettes.

## Party defeat

The active world and turn overlay check whether anyone can act. A sleeping member gets the first chance to wake (0x488ad2). Menus, character creation, rest and covered gameplay layers skip the check. A full defeat interrupts turn mode and shows the installed LOSEGAME clip (0x4a6c70) in a skippable modal. Missing or invalid videos run their end actions so the game can proceed.

MM6.exe 0x453d47–0x4540f3 adds seven days, clears hirelings, party and character buffs, and conditions, increments party deaths and grants award 82. The party retains bank funds, inventory, food and spell points. An ordinary defeat removes carried gold and restores one HP each. A saved Guardian Angel effect preserves half the carried gold, with half HP at expert or full HP at master. The standard EVT MoveToMap path returns the party to oute3.odm at (−9728, −11319, 160), heading 512. The return plays reaction 99 and shows GLOBAL.TXT 524. In New Sorpigal the party teleports in place and clears flight, jump and fall state. Elsewhere the destination map loads normally. Both paths keep the current Caps Lock and F3 choices and restore cursor capture to match mouse look. The recovery itself never writes a save. Awards 81–87 resolve their count placeholders from party.bin.
