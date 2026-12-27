# Native archives and game data

`openmm-archive` owns single-directory LOD containers, sound archives, video
indexes and bounded zlib decoding. `openmm-data` re-exports the existing API
and interprets game-specific content such as MM6 maps, sprites, compressed
member headers and save structures. Both libraries work independently of Bevy.
The engine continues to open the installed archives directly.

## Tables and outdoor maps

The MM6 startup loader and table schemas live in `games/mm6/tables/`.
The original `assets` imports still work. Add new gameplay schemas under
the game that owns them. For VII and VIII, `games::presentation` joins
decoration IDs to DDecList.bin, DSFT.bin and sprites.lod. Bitmap palettes
supply the colors. The title menu reads artwork from icons.lod in VII and
EnglishD.lod in VIII. The repository stores only layout and asset references
for these screens under `openmm/assets/<game>/screens/menu.ron`. Each
preview also has a separate `hud.ron` alongside the menu. Both HUDs use
`games::presentation::icon_image` for standard Icons members, including
the map named after the ODM stem. Only VIII's EnglishD menu bitmaps
require the longer embedded name field.

`Installation::equipment_items` reads VII and VIII's `items.txt` from the
edition's table archive. It keeps icon names, weapon dice, skill, price,
description and signed paper doll offsets. Slot mapping covers starter gear.
Each game's `screens/inventory.ron` supplies item IDs and starting cells.

`Installation::mm8_companions` joins the named rows in VIII's
`roster.txt` to `class.txt`. Slot zero belongs to the player. Rows 36–50
are generic templates. The reader converts picture numbers to one-based
portrait IDs and keeps skill mastery and rank together. The original
class and skill tables do not describe an active saved party.

Each edition selects its table archive in `games/<game>/mod.rs`. VI uses
`icons.lod`, VII uses `events.lod` and VIII uses `EnglishT.lod`.
`games/tables.rs` indexes the map names and file names from `mapstats.txt`
and reads `dtile.bin` once per catalog. The full VI encounter table stays
in the VI loader.

`games/outdoor.rs` reads the three grids and BSP models for both the catalog
and VI gameplay. VII and VIII include an extra normals block. The reader
leaves the cursor after the last model so VI can continue with billboards
and spawns. The catalog reads the following decoration count, then pairs
28-byte VI or 32-byte VII/VIII records with the separate 32-byte name array.
It exposes the Party Start position and direction, plus deep water cells
from the resolved tile flags. Terrain vertices use the same centered grid in all three modes.

For VII and VIII, `games/population.rs` reads the corresponding DDM after
the exploration grids and per-face and per-decoration state. The edition
selects 836-byte or 972-byte actor records and the offsets for monster ID,
position and heading. The following 112-byte object records reference
DObjList. Null descriptors are skipped. The ODM object index and cell
offsets precede 24-byte spawn records. The preview resolves monster picture
names from MapStats through DMonList and DSFT. Directional views use the
frame palette to preserve variant colors. No preview record is written back.

## Reading and writing archives

Use `LodArchive::open(path)` or `LodArchive::from_bytes(vec)` for a single archive.
The index validates offsets once. `member(name)` borrows the first case-insensitive
match. `member_at(index)` and `members()` retain duplicates in directory order.
Use `Assets::asset_bytes` for routed lookups and `Archive::get_file` for an owned copy.
Raw members include compression headers. `SaveFile::chunk` borrows uncompressed
bytes and owns decoded data. Use `LodData::pack_like(original)` after editing a
decoded MM6 member to retain its size convention and opaque 48-byte header fields.

For editor tools, export a copy of the original container to a **new path**.
Supply raw bytes including any required member header. No conversion or
intermediate asset database is required.

```rust
use openmm_archive::LodArchive;
use std::path::Path;

fn export(source: &Path, output: &Path, member: &str, bytes: &[u8])
    -> Result<(), Box<dyn std::error::Error>>
{
    LodArchive::open(source)?.export(output, &[(member, bytes)])
}
```

For a new archive, use `LodWriter::new(Version::MM6).with_root("chapter")`,
`add_file` and `save_new` or `into_bytes`. Root names and classic member names take 1–15 UTF-8 bytes.
MMVIII member names take up to 63 bytes. New names exclude NUL. For existing data prefer `archive.into_patched(&[("name", bytes)])`
or `LodWriter::patch`. They preserve unknown records and padding, update the
first matching entry and append missing names. The last update to a name wins.
Fixed-size edits reuse the input buffer when payloads do not overlap.
`save` and `patch` replace their destination. `save_new` and save-slot writes
require a filesystem supporting same-directory hard links and refuse to overwrite.

```rust
use openmm_data::save::SaveFile;

fn copy_slot() -> Result<(), Box<dyn std::error::Error>> {
    SaveFile::open("source.mm6")?.edit_native("copy.mm6", |header, party| {
        header.save_name = "Expedition".into();
        party.gold = 500;
    })
}
```

Header time drives the party clock. The editor preserves other members, including
any existing OpenMM runtime data. Use `write_snapshot` for changes that also
require new runtime state. Save publication reopens and verifies the updated
members before linking the new slot.

### Container layout and verification

All integers are little-endian. The 256-byte header starts with LOD and NUL,
then the version tag. Offset 172 holds the directory count. The 32-byte root
has a 16-byte name, absolute directory offset at +16, size at +20 and u16
entry count at +28. Member offsets are relative to that directory.

Tag | Record bytes | Offset / size positions
---|---:|---
MMVI or GameMMVI | 32 | 16 / 20
MMVII | 32 | 16 / 20
MMVIII | 76 | 64 / 68

Legacy OpenMM GameMM* files with zero roots use 32-byte records. The reader
bounds members against the actual file because some editions understate root
size. See the [OpenEnroth layouts](https://raw.githubusercontent.com/OpenEnroth/OpenEnroth/master/src/Library/Lod/LodSnapshots.h)
and [reader](https://raw.githubusercontent.com/OpenEnroth/OpenEnroth/master/src/Library/Lod/LodReader.cpp).
The tag identifies the **container layout**. It cannot identify the installed
game. The English GOG VII installation and the base archives of VIII use MMVI
and GameMMVI tags. In VIII, EnglishD.lod and EnglishT.lod use MMVIII records.
Their names occupy up to 64 bytes before the offset field, including padding.
Choose game-specific payload codecs from the installation context.
[Installed archive checks](mm6/checks.md#original-vii-and-viii-installations)
cover raw data. Typed save support remains MM6-specific.

Installed-data tests return early when the installation is absent, including
when explicitly enabled with `--include-ignored`. Rust reports those early
returns as passing tests. Missing data therefore provides no compatibility evidence.

Run `cargo test -p openmm-archive -p openmm-data --lib` without game files.
To measure raw lookup time, run
`cargo run --release -p openmm-archive --example lod_reads -- /path/to/SPRITES.LOD`.
Optional archive
checks use `data/mm6`, `data/mm7` and `data/mm8` or the corresponding
`OPENMM_PATH_MM6`, `OPENMM_PATH_MM7` and `OPENMM_PATH_MM8` overrides.
Run `cargo run -p openmm-data --example lod_roundtrip -- /path/to/Data`
to rebuild each archive in memory and compare every member by ordinal.
Fresh archives regenerate directory metadata. Use patching for preservation.

## Extract and inspect an installation

Run `just extract 6`, `just extract 7`, `just extract 8` or `just extract all`.
The extractor reads the original LOD files directly. The default destination
is `data/dump/mm6`, `data/dump/mm7` or `data/dump/mm8`. For another pass,
choose a fresh parent directory with `just extract 7 data/second-dump`.
Existing output folders are protected. The command uses the `OPENMM_PATH_MM*`
environment variables or the workspace installation folders.

Each archive has a directory of original members prefixed by ordinal.
`members.jsonl` records the source name, layout, ordinal, output name and byte
length. `decoded/` also holds unwrapped TXT, BIN, BLV and ODM data where the
wrapper is recognized. `outdoors.json` lists the map file, display name,
terrain texture names, model count and model triangle count. Generated data
is local and ignored by Git. The engine does not read it at startup.

`games/mm6`, `games/mm7` and `games/mm8` define per-installation metadata.
`games/outdoor.rs` reads the common parts of outdoor maps. VI uses icons.lod
for MapStats and DTile, VII uses events.lod, and English VIII uses EnglishT.lod.
VII has an older MapStats copy in icons.lod that omits most filenames.

The outdoor grid begins at byte 176 in VI and VII and 180 in VIII. Three
128×128 byte grids hold heights, tile IDs and attributes. VII and VIII then
store a u32 normal count, two triangle distances and two u16 indices per cell,
and 12 bytes per normal before the model count. Model headers are 188 bytes.
The viewer uses the native images and the shared BSP geometry reader.
The camera starts above a dense group of buildings, independently of party spawns.

VII and VIII maps use a 16-byte wrapper marked `mvii` at +4 with compressed
and expanded sizes at +8 and +12. English VIII tables also use a 96-byte
wrapper with sizes at +68 and +88. The reader validates lengths before use.

## Top-level modules

- `openmm-archive/src/lod.rs` — shared LOD index and writer
- `lod_data.rs` — raw LOD entry data helpers
- `odm.rs` — Outdoor map parser (heightmap, tiles, models, billboards, spawn points), `mm6_to_bevy()` coordinate helper
- `blv.rs` — Indoor map parser (BLV): vertices, faces, sectors, BSP nodes, lights, decorations, doors
- `bsp_model.rs` — BSP model geometry (buildings, structures)
- `dtile.rs` — Tile table and texture atlas generation
- `terrain.rs` — `TerrainLookup`: tileset queries by world position
- `palette.rs` — Color palette handling (8-bit indexed color)
- `image.rs` — Sprite/texture image decoding, `tint_variant()` for monster color variants
- `billboard.rs` — Billboard/decoration sprite manager
- `ddeclist.rs`, `dsft.rs` — Decoration and sprite frame tables
- `dlv.rs` — DLV file parser (indoor delta: actors and doors per BLV map)
- `ddm.rs` — DDM file parser (actors/NPCs per map)
- `dchest.rs` — Chest descriptor table
- `dobjlist.rs` — Object list descriptor table
- `doverlay.rs` — Overlay descriptor table
- `monlist.rs` — Monster list (dmonlist.bin) with sprite name resolution
- `monsters.rs` — Per-variant monster display names from monsters.txt (e.g. "PeasantM2A" → "Apprentice Mage")
- `mapstats.rs` — Map statistics (monster groups per map zone)
- `evt.rs` — EVT event script parser → `GameEvent` enum
- `twodevents.rs` — 2DEvents.txt parser (house/building event table)
- `enums.rs` — Shared MM6 enums (face flags, object types, etc.)
- `tft.rs` — TFT (tile frame table) parser
- `dsounds.rs` — Sound descriptor table (dsounds.bin): sound ID → filename mapping
- `snd.rs` — Audio.snd container reader: extracts/decompresses WAV files
- `smk.rs` — `SmkDecoder`: safe Rust wrapper around vendored libsmacker C library; decodes SMK2/SMK4 video frames to RGBA pixels one frame at a time
- `vid.rs` — `Vid`: parses MM6 VID archives (Anims1.vid, Anims2.vid); provides index of embedded SMK files with byte-range access

## game/ sub-modules

- `game/actors.rs` — `Actor`/`Actors`: per-map DDM actor roster with pre-resolved sprites and palette variants
- `game/decorations.rs` — `DecorationEntry`/`Decorations`: per-map ODM billboard roster with pre-resolved sprite names, dimensions, and DSFT metadata
- `game/monster.rs` — `Monster`/`Monsters`: per-map spawn resolution (MapStats + monlist + DSFT → one `Monster` per group member); also `resolve_entry()` and `resolve_sprite_group()` for DDM actor sprite resolution
- `game/npc.rs` — `NpcEntry`/`StreetNpcs`: street NPC roster with generated names
- `game/font.rs` — Font loading from LOD bitmaps
- `game/global.rs` — `GameData`: top-level container for all global game tables
