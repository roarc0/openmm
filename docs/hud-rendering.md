# HUD, Rendering, and Shaders

## VII and VIII outdoor HUDs

Each game's `screens/hud.ron` defines a 640 × 480 layout in its own asset
folder. The preview loads the selected installation's Icons archive once
on entry and composites its static panels. A separate 2D camera draws the
overlay. The world camera fits the opening in the frame and uses the full
window when H hides the HUD. The frame keeps its aspect ratio on wide screens.

`shared/preview/hud/minimap.rs` projects world X and Z onto a north-up map.
The eight arrow images start at northeast and advance counterclockwise.
The compass artwork repeats every 240 pixels. Tab expands the map and Esc
closes it before leaving the preview. Each edition's `screens/party.ron` defines
the preview party, portrait prefixes, gauges and tab positions. The
portrait animation follows group 25 in the selected game's `dpft.bin`.
The seven-second interval between glances is a preview choice. The
Stats and Skills screens use original bitmap fonts and backgrounds.
Each edition's `screens/inventory.ron` defines its own 14 × 9 grid origin,
starter items and drawing order for each body, hand pose and armor layer.
Weapon positions use signed offsets from the item table. The same layers
drive hit testing so a click through a transparent pixel reaches the item
behind it. Changing a character, tab, jewelry view or equipment invalidates
the cached sheet. The backpack belongs to the active preview character.
In VIII each named companion has a separate preview backpack. The shield
targets the most recently viewed companion, initially Devlin. Companion
packs support storage and retrieval without changing the active lineup.

`inventory/actions.rs` applies item use, learning and restoration. Each
pack entry carries its own ring roll and brewed strength. Giving an item
reserves space in the receiving pack before removing the source. Only
equipped rings affect the wearer's current attribute or resistance.
The edition's inventory RON supplies bottle recipes and spell requirements.

## VI HUD Camera

- HUD uses a 2D camera (order=1, no clear color, `IsDefaultUiCamera`) that renders on top of the 3D camera (order=0)
- Reference dimensions: `REF_W=640`, `REF_H=480`
- All asset positions scale by `scale_x = window_w / 640` and `scale_y = window_h / 480` independently (non-uniform scaling for widescreen)
- Runtime screen images use `NodeImageMode::Stretch` so textures fill their scaled bounds. At 1920×1080, a 40×12 reference image or bitmap label occupies 120×27 pixels.

At reduced render scales, the camera reuses its GPU image across frames. A replacement camera binds the same image. Player motion and camera pitch updates avoid marking an unchanged pose dirty. Stationary billboards reuse their facing until the camera, sprite transform or visibility changes.

## Advanced preferences

The small lower-left button and the A and S shortcuts in `menu.ron` open
Advanced on the title camera. The existing background, music and window
geometry stay in place. The normal screen handlers pause while the sheet is
open. First launch uses the same panel before starting the normal sequence.

The egui panel uses the installed calendar texture and Book font. The normal
game registers the primary egui context explicitly on the welcome, menu and
in-game HUD cameras. The `bevy_ui` feature draws egui above the current screen.
The player camera remains separate.

During play, F1 opens Advanced on the Console tab. Options → Advanced opens
Controls. The Console tab appears only during gameplay with the console
enabled. The panel grows to 1040 × 720 logical pixels and keeps a 16-pixel
margin on smaller windows. Rows are 32 pixels high with a 15-point font.
Long labels are clipped before the control, and the list scrolls when a page
does not fit. The command prompt keeps its input and history across tab
changes. Game Update runs each queued command once, even when egui repeats a
layout pass. Live command changes update the corresponding draft fields
without being written to the file.

There is no Save step. Each frame, a changed and valid draft replaces the
live `GameConfig`, so scene sync applies it at once. During play, runtime mouse
look, running and wireframe modes update only if those preferences changed.
Temporary gameplay toggles survive unrelated edits. An invalid aspect ratio
or empty MM6 folder shows an error and stays out of the live configuration.
Applied edits reach the configuration file after 0.75 seconds without
another change, or immediately when the sheet closes. Preset changes and **Reset** require confirmation.
Reset restores Modern world and input defaults and keeps the three game folders.
Classic disables tone mapping. Modern selects Tony McMapface. Audio and Startup
have separate categories. Fixed sun is a comparison setting outside the panel.

Search by label or configuration key. Turn pages with the category buttons or
controller bumpers. Scroll with the wheel or move through rows with the D-pad.
Left and right adjust values. A toggles or steps a value, X cycles profiles,
Start or B closes the sheet. Click a number to type or drag to adjust it.
Keyboard entry is needed for paths and other text.

`welcome/settings.rs` lists the editable fields. The three profile buttons
share one draft with the list. Editing a preset-controlled visual option
switches to Custom. Selecting Custom restores the last saved combination of
world, display, controls and sound settings. Until the first Custom save,
it keeps the current draft. Paths and debug options stay shared. After defeat,
mouse look and running return to the saved preferences. Autosave writes only the differences to the current TOML or YAML
file. Clearing the start map removes its key. Window and startup settings may
need a restart. The two flight preferences are stored but currently unused by
movement. The legacy `capslock_toggle_mouse_look` key controls F3.

`debug_play_area` controls the outdoor boundary gizmos independently of `debug` and `console`. The Advanced panel and the left bracket shortcut update the same configuration field.

## Compact MM6 HUD

The experimental HUD is off by default, including in Modern. To enable it,
choose Modern or Custom and select **Advanced → World → Compact HUD (experimental)**, or start with
`--profile modern --modern-hud`. The saved key is `modern_hud`.
Changing it in Advanced switches the HUD in place. Turn the option off to
restore the original layout without changing lighting or leaving Modern.
Switching from Classic or Custom to Modern starts with the original layout.
An explicit Modern opt-in survives a restart. Switching back to Custom
restores its saved HUD preference.

The camera fills the letterboxed play area. Click the time for the calendar or
the round minimap for the map book. The map uses the original terrain and indoor
outlines, heading arrow, zoom controls and Wizard Eye markers. The lower left
holds Quick Reference, Auto Notes, Quests, Cast Spell and Options. The lower
right holds Rest beside separate food and gold rows. The compact layout skips
the fixed-position food and gold sparkles. Switching back restores both
animations without flashing the current balances. Both meters sit to the
right of each portrait. Vertical oval lights use the same recovery and threat
rules as Classic. Hover hints and timed messages share the footer above the
party. The shaded backing disappears with the message. The footer and resource
counts use 14 reference pixels. The clock and map name draw behind modal
backgrounds so the character heading stays readable.

On the VI character sheet, use plain `leather` at (8, 8). The alternate
`detbgrnd` has button shadows baked in at a different offset. A 640×480
MM6.exe capture places the tabs at x = 22, 115, 208, 301 and y = 318,
with the 64×32 `buttexi1` at (394, 318). The portrait popup uses Arrus at its native size.
Its title starts at (120, 22) relative to the panel, and `FACEMASK` at
(22, 22) frames the portrait at (24, 24).

`screens/modern_hud` arranges the resolved gameplay screens before spawning.
`assets/mm6/modern/hud.ron` defines extra labels and resource icons.
`icons.png` is a strip of ten transparent 64-pixel cells in the order listed
in `modern_hud/icons.rs`. The compact controls use gold linework inspired by
the VI book spines, with open circular rims and transparent centers.
Edit `icons.svg` and run `rsvg-convert icons.svg -o icons.png`
in that directory to rebuild the strip. The apple, coins, fonts, map and
party portraits come from the game.

A live switch rebuilds only the active `ingame` and `playing` layers. It keeps
the screen stack and camera and skips screen activation callbacks. The
viewport and picking use the active layout. A load failure leaves the
previous screens in place.

## Classic HUD Elements

- Six border pieces (border1–6)
- Tap frames: tap1=morning, tap2=day, tap3=evening, tap4=night
- Compass strip
- Eight directional arrows run counterclockwise from MAPDIR1 (northeast) to MAPDIR8 (east).
- Footer strip

### Text Layout

- Negative bitmap glyph bearings are clipped at the left edge before indexing the output buffer.
- Screen text elements are positioned from their declared `(position, size)` bounds.
- Horizontal alignment follows `align` (`left`, `center`, `right`).
- Vertical placement is centered within the text box height in runtime layout.

## Debug Gizmos

- In debug mode, event gizmo rendering also draws collision overlays:
	- actor collision cylinders (current runtime radius + body height)
	- indoor door collision walls/panels from `DoorColliders`
- This helps diagnose pathing issues where monsters appear to have visual space but are blocked by collision.
- Gizmos render only in the player 3D camera (dedicated render layer), not in screen/UI cameras.

## FooterText

The [examined MM6 executable](mm6/evidence.md#scope-of-the-investigation) loads Lucida at 0x418140. The footer at 0x418E50 centers both kinds of text in a 450-pixel span starting at x=11, y=355. Classic uses the installed font’s 17-pixel height. On widescreen both HUD layouts scale footer glyphs by window height so letters keep their proportions while the frame stretches.

- `set(text)` shows a white hover hint.
- `set_status(text, duration, now)` shows a pale yellow message (`#ffff9b`), including closed building hours. It blocks hints until dismissal or expiry.
- `tick(now)` expires the lock each frame.

For O8, compare a door hint, its closed-hours message and the return to white at 4:3 and widescreen. The installed `house_audio_dispatch_reaches_nonspatial_players_only_when_open` test checks the closed and open visits through event dispatch. Live visual comparison remains open.

## Classic bitmap fonts and colors

For O8, the addresses below refer to the [examined VI edition](mm6/evidence.md#scope-of-the-investigation). Heights come from the installed fonts. Positions use the 640×480 frame. A row can advance by less than the font height. For example, Skills advances 14 pixels while drawing a 17-pixel font.

| Screen | Draw calls | Observed use |
|---|---|---|
| Skills | 0x415540–0x4161C5 | Arrus 19 at (24,18) and group headers at y=47. Lucida 17 rows start at y=61. Text columns start at x=24 and 248. The 204-pixel hit areas start at x=24 and 246. |
| Stats and Quick Reference | 0x413A8B–0x4150D8, 0x41692E–0x417379 | Arrus 19. Color the current value green above base, white at base, yellow below base and red at an integer percentage of 25 or lower. The base stays white. Conditions have a separate severity palette. |
| Awards, HUD counters and Rest | 0x416544, 0x417A4C, 0x417F23, 0x41DA2D | Arrus 19 for awards. Food and gold use yellow Smallnum 14 at y=356. Rest uses Create 18 with its clock at (368,168). |
| Books | 0x40C94B–0x40CBAB, 0x40DEC7–0x40E044, 0x40E0E0, 0x40E659, 0x40EBBB | Book2 30 headings, Book 25 calendar, Autonote 18 journal, Spell 16 beacon destinations and spell labels. Selected spells are red, quick spells blue and a selected quick spell magenta. |
| Dialogue and prompts | 0x4977B0–0x497B11, 0x43A718–0x43AA3D | Arrus 19 for replies and questions, Create 18 for house titles and long replies, Lucida 17 for typed input. |
| Creation and saves | 0x450F53, 0x45122A, 0x4846D0, 0x44E413, 0x45061E | CChar 29 title and Create 18 attributes. A reduced starting attribute uses orange-red. Save and load rows use Smallnum 14 and pale yellow for the selected slot. |
| Inspection and story | 0x41D180, 0x41ACB5, 0x452E33 | Comic 19 and Smallnum 14 in inspection, Quick 20 for the prologue. The victory screen uses the installed Endgame 20 font. |

With enough points for the next rank, a skill is blue and turns green under the pointer. Otherwise the name and rank are white, mastery is pale yellow, and the whole row turns red under the pointer. At 0x41F8D5 the price goes through the white hint path. A rejected purchase uses a timed status. The installed `skill_sheet_colors_follow_focus_and_remaining_points` test changes the points while the same row has focus and checks all three labels and the hit areas.

The checks cover the executable and headless rendering. Live comparison of long localized strings, award-specific colors, mixed fonts in inspection help and widescreen placement remains open. OpenMM compresses very full skill lists to keep the tabs accessible. Custom Modern controls have no original placement.

## Layered Screens

Screen input follows insertion order from front to back. The top modal and the layers opened above it receive keys, hover actions and clicks. A covered button cannot fire a delayed action when its click animation finishes. Leaving the game clears the active overlay so the HUD can reopen after loading a map.

- Open `chdetails` and one of `chdetails_stats`, `chdetails_skills`, `chdetails_inventory` or `chdetails_awards` in one batch. The parent closes the tabs with `on_close`. A default tab in `on_load` would arrive a frame late.
- I opens inventory. C opens the spellbook. M, T and Q use the same routes as the corresponding map, calendar and quest buttons. R opens rest. On the title screen N and L follow the New and Load buttons.
- The minimap backing, map crop, heading arrow and compass belong to `ingame`.
  Opening `chest` replaces `playing` and keeps these shared HUD elements in
  place. The modal owns the chest controls.
- The outdoor overview shares the minimap texture through `map.overview`. The `map.player` arrow uses the same world projection as the minimap and scales to the overview rectangle. MAPSTATS supplies the title. The calendar reads the current time, day, month and year.
- While mouse look has grabbed the cursor, clicks aim into the world and the hidden pointer cannot hover or press HUD buttons. If that click frees the cursor, such as by taking an item, HUD buttons ignore it until the mouse button is released. Releasing the cursor with Escape restores pointer input even if the mouse look preference stays on.
- Controller focus follows the rendered button positions on the active layers. The D-pad moves between choices and wraps at the edges. A/Cross uses the highlighted button’s hover and click handlers. B/Circle follows the screen’s Escape binding. The controls panel and travel pickers use their own hit areas. Moving the mouse restores pointer control.
- Escape and the close button use the current screen actions. Unbound E and Enter also request `CloseWindow()` in building, chest and NPC modes.

R and the camp button request `OpenRest()`. The handler checks turn mode, footing, water and hostile actors before opening the panel. MM6 0x42a680 uses center distance under 2560 indoors or 5120 outdoors. The footer shows the installed refusal text and a blocked site triggers character reaction 13. GLOBAL.TXT supplies the panel labels. Terrain food costs follow the jump table at 0x47c24c, from one ration on grass to five in the desert. Indoors and on structures the base cost is two. Hireling discounts and random camp encounters remain outstanding.

Five minutes, one hour and waiting until the next 05:00 consume no food and restore no health. `RestAndHeal()` spends food once and advances eight hours. As at 0x41d330, the clock advances in steps of six minutes or the final remainder. The TERRA image follows the clock from frame 000 to 239. Exit completes any pending time immediately. Healing closes the panel, while waiting leaves it open. Camp and inn healing clear spell buffs and use the condition rules of 0x484d40. Weakness, sleep, fear, drunkenness and unconsciousness clear. Poison and disease reduce recovery, insanity prevents spell point recovery, and dead, petrified or eradicated members cannot recover here.

In the options menu, C opens the Controls modal. Its original `controlbg` graphic includes the labels. The panel begins at (8, 132), as drawn at 0x40f56c. The detail and turn overlays use X positions 21, 96 and 171 from 0x4bcddc. The volume markers occupy ten 16-pixel cells per row, starting at (278, 161), (278, 212) and (278, 262). Select an individual cell or use the arrow buttons. The sound, music and character voice controls are independent. Walksound switches footsteps and Show Damage switches the physical attack report. Keyboard turning supports 16 or 32 steps per revolution and continuous rotation. Low, medium and high detail map to 50%, 75% and 100% render scale in this renderer. Changes last for the current session. Resume and Escape return to the options panel.

C opens the selected character's spellbook. Keys 1–4 change characters. The nine school pages use the icon positions from the installed executable. School tabs depend on the character's skills and only learned spells can be selected. Hovering shows the spell-point cost at the current mastery. Select a spell and click the bottom spell tab to ready it. Clicking that tab without a selection clears the quick spell. These changes apply to the live character record.

### MM6 book reference

The local MM6 dump shows the following construction at 640×480. Offsets in the drawing routine address a 16-bit pixel buffer with a 1280-byte stride. Divide the offset by 1280 for Y and divide the remaining bytes by two for X.

| Routine | Evidence |
| --- | --- |
| `0x40CFE0` | Loads Book, PageMask, TabExit and MapBordr. |
| `0x40EBD0` | Draws Book at (8, 8) and TabExit at (360, 332) before dispatching the current page. |
| `0x40D210` | Registers the exit region and 50×34 page targets at (415, 13) and (415, 48). |
| `0x40E0E0` | Draws quest paper at (47, 22), tab art at X 418 and text starting at (48, 70) with width 360. |
| `0x40E390` | Draws the autonote page with its own artwork and category tabs. |
| `0x40E8D0` | Draws the map border at (75, 22). |
| `0x40ED20` | Draws the calendar background, moon and time fields. |

`QuestLog()` and `Autonotes()` select the journal section and open the modal in one batch. The journal filters the live event flags by player-facing text. The second tab-separated column of `icons/quests.txt` is the player text. The old text and notes columns remain available for event diagnostics only.

The RON implementation is partial. It uses the installed book images and fonts. Text placement, pagination, pressed states and hit areas still need comparison against original frames. Category filtering, separators, moon phases and map navigation are missing.

### Shared building screens

A RON file containing only `Template("building")` uses the full layout from `building.ron` under the variant's own file ID. References must point directly to a concrete screen. Saving a variant in the editor creates a standalone copy. Edit the base to update all linked variants.

A screen may also use `Compose(base: "building", parts: ["shop_services", "armor_rack"])`. Parts live in `screens/parts/` and supply additional elements, key bindings and lifecycle actions in order. The base owns the modal kind and music. Duplicate element IDs fail loading. Saving from the editor materializes a standalone variant. For long localized labels, `fit_width: true` scales the bitmap font down to fit the element.

Use `feedback_sounds: { GoldChanged: "gold01" }` to bind a gameplay outcome to a DSounds name. The HUD supplies defaults for `GoldChanged`, `ItemPickedUp`, `HouseEntered`, `HouseExited` and `TempleHealed`. Later parts override earlier bindings. At runtime the topmost mounted screen defining the cue wins. An empty name mutes it. Keep purchase feedback off the click handler so mouse and controller actions both wait for a successful trade.

Scripted passages use [transition.ron](../openmm/assets/mm6/screens/transition.ron).
The modal shares house movie playback, panel art and wrapped notice text.
It has no shop services or residents. `ConfirmTransition()` releases one
pending destination to EVT dispatch. `CloseWindow()` discards it and restores
the world. Exits without a house show the current view behind the question.

`SpeakInHouse` checks the current hour against the installed 2DEvents schedule. The closing hour is exclusive. Overnight service wraps through midnight. A closed door leaves the world active, displays GLOBAL.TXT 414 in the footer for two seconds and requests an available Closed voice line for the selected portrait. Hours stay out of the side panel.

The data provider reads HouseMovies from the installed executable once. Picture IDs select the looping 460×344 SMK, EVPAN panel, owner portrait and greeting sound. LOD-only installations retain static fallbacks. The house remains mounted behind resident dialogue. `Resident` opens a conversation through SpeakNPC. `NpcTopic` dispatches the chosen GLOBAL.EVT sequence separately from the paused map queue. NPC text indices are full-width. Saved NPC locations and all three topic slots take precedence over NPCdata defaults. MoveNPC and SetNPCTopic can change them during play. A house with a sole resident and no service or proprietor queues SpeakNPC directly. Escape then exits to the world. Multiple occupants keep the picker.

NPC replies use the Arrus bitmap font on a leather panel that grows upward from the bottom of the view. Longer messages reflow in Create. The right panel shows the name and profession in Create and centers the visible Arrus choices as a group. Wrapped labels keep their original topic actions. See the [dialogue layout checks](mm6/checks.md#npc-dialogue-layout).

NPC topics 200–259 and 381–397 enter the native offer handler before GLOBAL.EVT, as in MM6 at 0x496b4f. Other topics continue through GLOBAL.EVT. The dialogue uses NPCTOPIC for titles, NPCTEXT for introductions and refusals, and GLOBAL.TXT 534 for the lesson quote. Escape cancels an offer. Confirming checks the current topic and funds again.

For expert and master lessons, select the pupil from the four names. The skill pairs skip slot 28. The switches at 0x496c90, 0x497198 and 0x497220 determine fees and prerequisites including promotion awards, attributes, fame, reputation and blaster ownership. Attribute checks currently use live base stats and temporary bonuses. Equipment and aging modifiers remain unmodeled. Successful lessons preserve rank and replace the mastery bits in both the live party and the in-memory character record, then request portrait cue 85.

Guild membership has one confirmation for the whole party. The active speaker must be capable and lack the membership award. MM6 charges once and grants the award to all four characters in the loop at 0x496aad. The speaker requests cue 86. Fees and guild requirements come from MM6 tables at 0x4c3e10 and 0x4c3e94. Guilds check membership on purchases and study.

The `pack` fragment expands a `14x9` image grid. Each `{index}` identifies a backpack cell. Sell, identify and repair show eligible items for the chosen character. The command checks the item record again before changing gold or inventory. Purchase quotes use that character's Merchant skill and the value floor from 0x49ea80. Inn rooms charge once and restore eligible party members. The current wake time approximates the original with four hours after the next dawn.

EVT ShowFace, CharacterAnimation and service outcomes share the portrait reaction handler. It reads speech and expression choices from the installed executable at 0x4c22f0 and advances frames using DPFT.BIN. The character voice and the building sound are separate cues.

`HouseService` chooses a service or recipient from the visible panel. Native service messages run in the game event module. Banks accept digits, Backspace and Enter. Transfers clamp to the available balance. Each row keeps its action and label together. Backing out clears the current service hint. Shop racks use palette-masked item icons, quote prices on hover and move complete stock records into the selected backpack on purchase. Escape backs out of a transaction first. Training checks class tier, level cap and experience. A first training session advances the clock. Taverns refill provisions. Temples quote a price for each injured member and accept donations. The quote uses the house multiplier and the saved condition timers. Healing clears the timers and live condition flags. Donations affect reputation, including the exception for house 78. MM6 routines 0x49dad0, 0x49dcc0 and 0x49e910 provide the eligibility, transaction and price rules. Scheduled transport checks weekday and quest bits, debits the fare and submits MoveToMap with the route's destination, coordinates and facing.

F3 or Save Game writes the live session to a [local checkpoint](game-state.md#checkpoints). In-game Load returns to Options on cancel. New Game and Quit require a second click within three seconds. A map crossing preserves session state, while opening a save initializes it again. Map teardown despawns the highest marked ancestor of each actor or decoration. Bevy removes its children recursively, including those beneath unmarked intermediate nodes. New Game reads the template in memory. Name edits accept up to 15 printable ASCII bytes. Enter confirms an edit and Escape cancels it. Confirming the party applies class, portrait, attributes and skills and clears prior character progression. Both New Game paths start on 1 January 1165 at 09:00 outside New Sorpigal with 200 gold, 7 food and quest bits 81 and 181. The first member gets item 505. Starting equipment follows skills. Initial shop stock comes from the template. Load selection uses the discovered file path and requires a timed double-click or explicit confirmation.

Remaining UI work includes full equipment bonuses, spell targeting and effects, indoor exploration persistence, tavern news, camp encounters, bounty and special building dialogs, hirelings, weekday blessings, item bonuses, restocking and special transport. Class growth comes from the executable tables used by 0x481ea0 and 0x482090. New characters start at calculated maxima. Loading and training preserve higher current totals. Equipment, age and temporary effects remain incomplete. The selected party member supplies the merchant skill for taverns and transport. Weapon racks use fixed vertical placement. Some NPC scripts still reach unimplemented EVT operations.

Run `cargo test -p openmm --lib -- --ignored` with installed game data for native service and save tests. The data tests `original_buildings_use_their_own_movies`, `npc_topics_use_full_width_text_indices` and `new_sorpigal_services` require the installed executable and archives.

Run `cargo test -p openmm --lib navigation_tests` to validate the shipped screen files, key names, screen references and modal routing. Run `cargo test -p openmm --lib journal_resolves_live_asset_labels -- --ignored` with local game data to check label lookup and removal. With a display and game data, `cargo run -p openmm --example ui_smoke -- --map oute3` cycles through HUD shortcuts and exits. This checks rendering manually and does not assert pixel equality.

## Inspection

Right click a portrait for health, spell points, conditions and remaining personal and party effects. Character sheet rows, spellbook icons and names, creation classes, attributes and skills use descriptions from the installed tables. Spell costs appear alongside the three mastery effects. Shop cards show the current merchant quote for the selected character. These lookups respect modal input order.

Hold the right mouse button over a creature, visible corpse, backpack item or equipped gear to see details. R3 inspects creatures and bodies at the crosshair. The panel follows the target and disappears on release. Holding either inspection input pauses virtual time during gameplay. Release, focus loss or leaving gameplay restores a pause owned by inspection. The monster portrait uses real time. The panel uses bitmap fonts and the dark `parchment` texture. Left-click a body within reach to search it.

Inventory inspection uses the same pixel map as dragging. An equipment slot or backpack anchor resolves to one 28-byte record. Identification and breakage come from the flags at offset 20. Standard enchantments use the index at offset 4 and strength at 8. Special enchantments use the index at 12. Wands show charges from offset 16. Unidentified items hide the description, stats and price. Weapon damage shows the item's base dice and flat bonus before character skills and situational modifiers.

Right clicking an unknown or broken item attempts identification and then repair with the selected character and hired specialists. Inspection in shops and spell targeting is read-only. With an ingredient in hand, right click another to mix. Right click a portrait, in the sheet or in the world, to use the held item on that member. Other right clicks still show the item card. See the [MM6 inspection checks](mm6/checks.md#right-click-inspection).

## Party selection and inventory

Keys 1–4 and the four portraits select a party member. Clicking the active portrait opens inventory. Tab cycles through ready members. The character view can inspect recovering members. EVT Active resolves to the same selection, while ForPartyMember remains a separate script target. Enter toggles the first turn mode implementation. Space or the animated hand passes a turn. When nobody is ready, actor simulation runs until recovery makes someone available. Attacks, initiative and movement phases still need combat integration.

I opens the selected backpack. Click a pack or worn item to pick it up. It leaves its owner and follows the pointer in the save's held-item slot, the same one that carries NPC rewards, so closing the sheet or changing member keeps it in hand. Click a cell to put it down, another item to swap, a portrait to give it, or the paper doll to wear it or use it on that member. Gear it replaces comes to the hand. Dragging does the same in one gesture. See the [held item checks](mm6/checks.md#ground-pickups-and-portrait-feedback). The magnifier reveals gloves, an amulet and six rings. Shifted positions for off-hand weapons come from 0x4bcf30 and 0x4bcf8c. The paper doll uses the body, arm and armor tables referenced by 0x412370 and signed item coordinates. The renderer retains a pixel hit map for each layer. The UI sends actions to the game event handler, which owns every change to the held item.

In each party.bin character record, the equipment table at 0x1428 has sixteen one-based item references. The item record stores the one-based body slot at byte 24. Books 300–398 map to spells 1–99. Pick up a book and click the character to learn it. The school skill is required. A failed or duplicate read preserves the item. Reactions 20 and 21 use the character voice and portrait tables.

The Skills tab shows the selected character's remaining points. Hover a learned skill for its next price or point deficit. Click to spend that price and advance one rank. Both `InspectSkill` and `RaiseSkill` address the visible row and resolve it through the same list that renders the text. MM6 0x41f8f7 and 0x42d0c7 use the next rank as the price. Rank stops at 60 and mastery is preserved. Success updates the character record, refreshes derived health and mana, and requests character cue 14 plus sound 20001. GLOBAL.TXT entries 468, 469, 487 and 488 supply feedback.

Stats, skills and awards use live character data and installed strings. Up and Down scroll awards. RON text templates with `rows: Some((count, rows_per_column))` expand in column order using their rectangle for spacing and `{index}` for bindings.

## Portrait feedback

The HUD draws the six AFRAME sprites around the selected member (MM6 0x4353f0). Each capable member with no recovery delay has a separate ready gem (0x486840). Hostile creatures change all visible gems to yellow within 5120 units and red below 307.2 units. Distance uses MM6 rounding and the engine’s current collision radius.

RON actions can use `evt:CharacterAnimation(active, 21)` for the learned-spell reaction or `evt:ShowFace(2, 25)` for a silent expression on the third portrait. Each member has an independent animation track. Frames use DPFT timing at 32 Hz and return to the highest-priority condition or idle animation. Voice selection uses the installed variant counts at 0x4c20d0 and the numeric sound IDs from 0x488ca0.

## Portrait meters

The image sources `party.health` and `party.mana` take a zero-based `member` binding. The bottom of the RON rectangle stays fixed. Health uses the low, middle and default images at the quarter and half boundaries. Each band covers 19, 21 or 38 pixels of the 78-pixel range, following MM6 0x417df0. Mana uses a single linear strip. Empty meters hide their image.

## StatsBar

- Displays gold and food from `WorldState.game_vars`
- Rendered as bitmapped text using `GameFonts`
- Bitmap font shadow pixels use a dark black alpha of `192` for closer MM6 contrast
- Updates only when values change (change detection)

## Minimap

- 512×512 LOD icon image (e.g. `"oute3"`) scrolled to keep the player dot at center
- Zoom = 3.0×
- Indoors and outdoors, the HUD (`arrow`) and map book (`map.player`) use the same eight MAPDIR frames. North is up. Facing east selects MAPDIR8, north MAPDIR2, west MAPDIR4 and south MAPDIR6. Only the book marker moves across the page.

## Lighting and Day/Night Cycle

- `fixed_sun = true` in `openmm.toml` (not on the Advanced sheet) holds the outdoor sun, ambient light, fog, sky color and sprite tints at noon. The game clock, cloud scroll and waves keep running. Shadow maps still render when enabled. The default is false.
- Compare the same scene with `just run map=oute3 --fixed-sun true` and `just run map=oute3 --fixed-sun false`. Use `--shadows false` to test the cost of shadow rendering separately.
- `GameTime::lighting_time()` samples the clock ten times per game minute for outdoor light, sky and sprite tints. See [Game state](game-state.md).
- The CPU updates Bevy’s directional light roughly ten times per second while time advances. The sky and water shaders use the same light direction and sun visibility as the renderer. The shadow camera uses a fixed Z up vector so it stays stable through noon.
- The player camera owns the ambient light. Dynamic outdoor light comes from `enhanced_outdoor_light` in [lighting.rs](../openmm/src/mm6/game/rendering/lighting.rs). The sun turns white once it clears the horizon and stays golden only near it. Its strength is `800 + 500 × elevation` lux, so late afternoon keeps most of noon's light under VI's full daytime sky. The fill is 500 by day and 600 by night, in blue moonlight. AgX crushes dim values, so a smaller night fill renders black.
- Unlit sprites take their tint from the same light. One lux of overhead sun matches about 0.8 units of fill on terrain, so trees and actors stay as bright as the ground at dusk and night.
- On the hillside view of the bundled sweep, ground luma is about 34 at 05:30, 82 at noon, 53 at 19:00 and 23 at midnight under AgX. `enhanced_outdoors_stays_readable_and_sprites_follow_the_ground` checks the ratios.
- Indoors the ambient light follows the current sector. Both dynamic modes multiply it by four with a near-neutral fill and lift sprites to match.
- Basic lighting and zero-illuminance nights skip directional shadow maps.

### Lighting modes

Choose Lighting in Advanced settings or run `lighting classic` in the console.
Classic selects classic lighting and Modern selects modern lighting. Changing a
preset's lighting selects Custom and retains the other settings, including
shadows, bloom, reflections and tone mapping.

| Mode | World lighting | Texture detail |
| --- | --- | --- |
| `basic` | Flat outdoors with a day/night tint | Native model and terrain sampling, masked sprites |
| `classic` | Dynamic sun, shadows when enabled, Modern night and indoor fill | Finer model detail, partial distance filtering and a lighter environmental tint on daytime sprites |
| `modern` | Dynamic light and full environmental tint | Filtered model and terrain mipmaps, smoothed masked sprites with compatible MSAA |

In VI, both dynamic modes retain the configured magnification filter.
Classic delays the transition to coarse model mipmaps by 1.5 levels and
Modern by 0.75 levels. TAA controls its own bias. Classic terrain and
eligible MSAA sprites use 40% of Modern’s distance blend.
Modern terrain blends from native sampling to full filtering as the footprint
grows from one to three texture pixels per screen pixel. Classic reaches its
partial blend at two. Water samples bypass this terrain filter.
Fine details may still shimmer in motion. Outdoor surfaces use separate
brightness gains for walls, pools and ground. Self-lit sprites retain their
reduced tint. Both dynamic modes support local actor lighting. Switching modes
updates the active materials without a reload.

Modern lighting uses Bevy’s additive bloom with a 0.6 threshold and 0.2
softness. The Modern preset sets intensity to 0.05 and enables SSAO with SMAA.
Other lighting modes retain the natural bloom filter if enabled manually.

Auto exposure is off in both named presets. In Custom it adapts by about
half a stop in either direction and leaves ordinary daylight near its
original brightness. Auto exposure uses linear tone mapping when no tone
mapper or bloom is selected. Bloom keeps its existing AgX fallback.

## Sky

- Large flat quad above the camera rendered with custom `SkyMaterial` (WESL shader `shared/shaders/sky.wesl`) with time-scrolling UVs
- The vertex shader centers the quad on the camera. The CPU leaves the mesh transform unchanged.
- Indoor maps skip the sky dome and set `ClearColor = BLACK`
- Sky texture name from `Odm.sky_texture`; falls back to `"plansky1"` if empty or missing

## Terrain Material

`TerrainMaterial = ExtendedMaterial<StandardMaterial, WaterExtension>` (defined in `game/map/outdoor/spawn_terrain.rs`).

`WaterExtension` adds two extra textures:
- `water_texture` — animated water
- `water_mask` — R8 image, white = water pixel

The WESL shader (`mm6/shaders/water.wesl`) replaces cyan marker pixels in the terrain atlas with animated water.

Water mask uses **nearest** filtering to keep cell boundaries sharp even when the terrain atlas uses linear filtering.

Modern enables reflective water. Turning it off in Advanced settings or passing
`--reflective-water false` with Modern selects Custom. Classic always uses animated
water. Custom remembers the saved choice. When reflections are enabled,
`game/rendering/water.rs` adds a masked surface sharing the outdoor terrain mesh
and replaces the animated material on whole `WtrTyl` faces. The original terrain
stays in the opaque pass so its depth and color are available for reflections.
The opaque shader skips legacy waves and PBR lighting on covered water pixels.
The two passes share one single-channel R8 mask.
Switching to Classic removes the overlay, restores original BSP pool and
fountain materials and releases the scene color copy. The depth prepass stays
when required by another effect. The reflection preference remains saved.
The outdoor camera enables a depth prepass and one scene color copy through
Bevy’s screen-space transmission pass.

`shared/shaders/reflective_water.wesl` traces rippled reflection rays through the depth
buffer and blends hits with the moving sky plane and sun. Only visible opaque
geometry can appear in the scene reflection. Misses and screen edges fade to
the sky. Indoor maps, collision and water movement rules are unchanged.

The shallow-water experiment estimates depth from distance to land and
shore tiles. At load time it builds a 128×128 R8 texture from the collision
water map without modifying it. Cardinal steps count as 64 and diagonal
steps as 91, saturating at 255. The shader interpolates those values and
projects a refracted ray onto a virtual bottom 32–260 units below the
surface. It uses the ODM primary terrain or dirt under grassy shores.
Bottom visibility fades with depth, distance and grazing angle. This
approximates depth because the original maps have no underwater mesh.

The shared atlas mask keeps land at zero. Water stays above the 0.5 cutoff
and the remaining range fades reflections near the edge of each bank.
The blue water tint continues to the last water pixel without a soil-colored rim.
The reflection ray uses a smoother normal than the refracted ray. Four
bisections refine the first depth crossing to keep reflected silhouettes
intact. Test the tower and trees beside the New Sorpigal pier, the dirt
bank and open water with a fixed sun and clear weather. Pool and fountain
faces have no terrain bed or shoreline mask.

### Alternate screen catalogs

Set `OPENMM_SCREEN_DIR` to a complete directory of screen RON files to use it
for runtime loading, template lookup and editor reads, saves and deletes.
An empty or unset variable uses `openmm/assets/mm6/screens`. There is no per-file fallback.

Use `default`, `hover` and `clicked` for image states. The reader accepts
`hover_texture` and `pressed` as aliases. Canonical entries win on conflict.
Text colors accept named colors, `#RRGGBB` and `#RRGGBBAA`.
Use `ShowSprite("journal#book")` or `HideSprite("journal#book")` to target
an element in one layer. Bare IDs still affect every matching layer.

Plain image buttons can specify `hit_area: Some((offset: (-1.0, -7.0), size: (30.0, 87.0)))`.
The offset is relative to the image's top left. The rectangle scales with
the screen and may extend past the artwork. Hover, press and animation
use the same input node. Omit it to use the normal sprite bounds.

### Title menu and loading

The title screen uses N for New Game, L for Load Game and C for Credits.
The credits movie comes from the installed VID archives. Escape returns
to the title. Finished movies leave the layer before their end actions run. Preloading a movie's soundtrack skips video decoding.
On party selection C opens character creation and Q starts a quick game.
Run `cargo run -p openmm --example ui_smoke` with the intro logos skipped
to exercise the title menu and enter character creation. Append `-- --map oute3` for the HUD.

The loading screen uses progress tracks on images. Each track has inclusive
`first` and `last` ticks. The highest last tick determines the duration
in steps. An optional `to` moves the image from its authored origin one
tick before the visible interval to the destination on its final tick.
Positions truncate to reference pixels before scaling.

MM6's full-screen loading routine at `0x438e20` draws a caster at (122,151)
on ticks 0 and 1, the fireball on ticks 2 through 19 and two demon frames
at (449,56) on ticks 20 and 21. The projectile travels from (205,173)
to (450,183) for the installed 29-pixel sprite. OpenMM maps its own map
preparation stages and sprite queue progress onto that sequence. It limits
advancement to 30 steps per second and one step per update to show the
impact even when loading finishes quickly. A new load resets the timeline.

### Party creation

The party editor handles typed creation actions only while `makeme` has input.
Click a name to type a replacement (up to 15 printable ASCII bytes). Enter
accepts the name and Escape cancels the edit. Outside an edit Enter confirms
the party. The game checks skill choices and points and displays the installed
GLOBAL.TXT entry 412 on invalid confirmation. Switching classes refunds the
net allocation, including reductions below base.

Confirmation starts with the installed new-game template in memory, applying
names, faces, classes, base stats and the four chosen and fixed skills per
member before loading. Quick and custom starts initialize gear, books, spells and vitals through `SaveParty::give_starting_equipment`.
The MM6 class IDs follow Knight, Cleric, Sorcerer, Paladin, Archer and Druid,
with three promotion levels per group. Character level is at byte 0x32.

### Character sheet glass and jewelry

The installed executable loads MAGNIF-B at 0x411e8c and draws at byte offset 0x5dbb6 on the 640-wide 16-bit surface (603,299). MAGNIF-A has an extra white outline. BACKHAND is drawn at (481,0) with the same masked blitter (0x40a710). Only palette index zero is transparent. Preserve the black checkerboard and draw GUY_UP at (527,300) to return.

The active rim uses the 128 Hz timer at 0x420ec0 divided by eight at 0x44415b. The first frame holds through remainder one (inclusive comparison at 0x44416e). Portrait expressions have their own clock. Rest uses elapsed time for playback at a chosen 16 six-minute steps per second. The last step is capped at the requested time. The 240 TERRA pictures follow the resulting clock and the panel stays at the final time until dismissed.

### Indoor automap

Two installed GOG maps, CD3 (Castle Kriegspire) and D08 (Shadow Guild), have complete deflate streams followed by a mismatched Adler-32 value and unused padding. `Blv::load` corrects only the in-memory trailer for these two archive entries after matching their byte length and CRC32. The original LOD remains untouched. Standard zlib and output length checks still apply. The corrected streams consume the expected BLV sections including 1,991 and 1,120 outlines, respectively.

During indoor loading, `map_edges` resolves the BLV outline vertex indices into world coordinates. It skips edges when either adjacent face is invisible, matching 0x43734b and 0x437362. The map cache fits the remaining outlines to the journal page without stretching them. It draws separate textures for the book paper and the HUD. Both share a north-up projection with the party arrow and Wizard Eye markers.

MM6 loads MAPBACK at 0x4183a0 and draws it at (482,25) at 0x4178f8. The call at 0x43524c passes the rectangle (480,25) to (632,140). The integer midpoint is (556,82), and 0x4378d3 subtracts three pixels on each axis for the 7×7 MAPDIR sprite.

The current implementation displays the full static outline. Native discovery at 0x43736b–0x4373ad checks outline flag 1 or adjacent face bit 0x80 and stores seen edges in a high-bit-first bitset. Recording visible faces and persisting discovery remain open. The ink colors and fit are approximations. Native height shading at 0x4374ea uses the absolute difference from the average endpoint height divided by eight and capped at 100.

### Quick reference and reputation

The HUD reference button and Z open the same QUIKREF layout. Its ARRUS column positions and row order follow 0x41692e–0x417379. Four character columns show current values from the party, equipment, spell effects, conditions and ready spell. The bottom row uses the signed tiers from 0x489c60, hired profession modifiers from 0x47d600 and combined experience divided by 1000 from 0x485510. The Z route reuses this native panel because there is no verified separate reputation layout.

### Chest contents and disarming

The chest screen receives the current EVT map and zero-based chest slot. Its board uses CHEST01 through CHEST08 and the original 460×344 panel at (8,8). MM6.exe 0x41eaad reads the item origins at 0x4bd14c and 0x4bd16c. The nine-column grid starts at (18,30) on pictures 2, 3 and 7, and (42,34) on the other five. The icon centering rule at 0x41eba1 permits up to thirteen pixels of overhang. Hover and click use the same per-pixel mask as drawing. The number keys select the backpack recipient. Clicking transfers one whole record or credits gold after follower fees. Escape closes the panel.

A trapped chest checks the active member’s Disarm Trap rank, intact equipped artifacts, enchantments and hirelings (0x4853e0). The game multiplies the score by 2, 3 or 4 according to mastery. A nonzero score plus a random 0–9 must exceed five times the map lock rating (0x41e585). Success triggers portrait cue 4 and opening sound 208. Failure clears the trap, plays sound 8 and leaves the chest closed until another attempt. The damage uses the map’s d20 count and the party’s elemental defenses. The direct party damage approximates the original blast, which spawned a trap object in the world. Chest state persists through [the game save](game-state.md#chest-contents).

### Remaining screen checks

Static audit of the original 54 screens and seven fragments. The event prompt was added afterward. The navigation tests exercise action parsing, target names, key bindings and layering. Pixel alignment and native input behavior still require playthroughs.

- [x] Restore startup order from 0x4a6b45–0x4a6b87. The logos precede MM6Intro before the menu. Each skip flag works independently and playback leaves preferences unchanged.
- [ ] Verify the MM6TITLE transition picture and both party starts. Retire the unused `char_detail` and `member_menu` copies after checking editor references.
- [ ] Complete the save dialog. F3 and Options currently create a timestamped checkpoint. Verify manual names, selection and overwrite confirmation against the original.
- [x] Connect chest IDs, item transfer, trap checks, ToggleChestFlag and persistence.
- [x] Route EVT GiveItem and RemoveItems through physical backpacks and test the Chime of Harmony hand-in.
- [ ] Check full-backpack behavior during multi-step quest rewards and compare random equipment modifiers.
- [ ] Persist indoor discovery and check height shading. Check panning, zoom, note categories and calendar phases.
- [ ] Compare busy building panels with MM6. Services can occupy all visible resident rows. Check overflow, bounty and circus interactions, jail, library and throne scripts behind the shared building template.
- [ ] Verify monster inspection, right-click item and spell details, active-effect timers and condition colors. Check damage and reputation colors on Quick Reference.
- [ ] Compare the two sets of inventory and combat controls with the original. Playing binds Space to the Pending sound while turn battle binds it to PassTurn. Verify the world interaction using keyboard and mouse.

### Portrait and voice IDs

A reaction chooses an animation group and an optional voice. DPFT resolves the group into a sequence of bitmap suffixes. A PortraitFrame identifies one such bitmap (1–53), while a VoiceLine identifies one sound family (1–44). Frame 1 is the neutral fallback. Voice 42 is the character creation selection cue. Numeric IDs remain valid even without a verified descriptive name. The runtime checks each range before use. Character creation and the reaction fallback share one DSOUNDS variant lookup.

### Comparing route captures

`scripts/route_pixels.py` compares cropped client frames using the same nearest-neighbor sampling and RGB tolerance as `just visual`. Supply gameplay images without letterboxing or title bars. The scene covers 460×344 pixels starting at (8, 8) on the classic 640×480 layout. The HUD covers every other pixel. Each percentage uses its own region size. Bounds are in full-frame coordinates with the right and bottom edges excluded.

Uniform captures are invalid. The heatmap marks changed pixels in red and adds green proportional to the largest channel difference. Lighting, movement and animation can change the scene while the HUD stays aligned. Compare frames at the same camera pose and game time before attributing changes to rendering.
