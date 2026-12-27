"""Read and compare route checkpoints from either engine's native MM6 saves.

This read-only probe checks gameplay fields independently of the Rust save
codec. Layout references live in openmm-data/src/games/mm6/save/{party,character,
inventory,header}.rs and assets/provider/archive/lod.rs. No extension chunks,
timestamps, save labels, character names or screenshots enter the comparison.
"""
from pathlib import Path
from struct import Struct, unpack_from

_ENTRY = Struct("<16sII4xH2x")
_DIRECTORY = 256 + _ENTRY.size
_SLOTS = ("off_hand", "main_hand", "bow", "armor", "helm", "belt", "cloak",
          "gloves", "boots", "amulet", "ring1", "ring2", "ring3", "ring4",
          "ring5", "ring6")


def members(data, wanted):
    if (len(data) < _DIRECTORY or data[:4] != b"LOD\0"
            or data[4:16].split(b"\0", 1)[0] not in (b"MMVI", b"GameMMVI")):
        raise ValueError("Expected an MM6 save LOD")
    _, base, _, count = _ENTRY.unpack_from(data, 256)
    end = _DIRECTORY + count * _ENTRY.size
    if end > len(data) or not _DIRECTORY <= base <= len(data):
        raise ValueError("Invalid LOD directory")
    chunks = {}
    for entry in range(_DIRECTORY, end, _ENTRY.size):
        raw, offset, size, _ = _ENTRY.unpack_from(data, entry)
        start = base + offset
        if start < end or start + size > len(data):
            raise ValueError(f"Invalid LOD member at {entry}")
        # Save cycles can leave tags after the NUL and duplicate entries.
        # The first case-insensitive match is the active record.
        name = raw.split(b"\0", 1)[0].lower()
        if name in wanted:
            chunks.setdefault(name, memoryview(data)[start:start + size])
    return chunks


def _chunks(data):
    chunks = members(data, (b"header.bin", b"party.bin"))
    for name, minimum in ((b"header.bin", 100), (b"party.bin", 64720)):
        if len(chunks.get(name, ())) < minimum:
            raise ValueError(f"Missing or incomplete {name.decode()}")
    return chunks[b"header.bin"], chunks[b"party.bin"]


def _bits(raw, first=0):
    return [first + i for i in range(len(raw) * 8) if raw[i // 8] & (128 >> (i % 8))]


def _possessions(raw):
    """Compare by logical location so different allocation orders are equivalent."""
    records = [unpack_from("<6I", raw, 0x144 + 28 * i) for i in range(138)]
    grid = unpack_from("<126i", raw, 0x105C)
    links = unpack_from("<16I", raw, 0x1428)
    fields = ("id", "bonus", "strength", "special", "charges", "flags")
    locations = {}

    def add(key, link):
        if not 1 <= link <= len(records) or not records[link - 1][0]:
            raise ValueError(f"Invalid item link at {key}")
        locations[key] = dict(zip(fields, records[link - 1]))

    for cell, link in enumerate(grid):
        if link > 0:
            add(f"cell{cell}", link)
    # 0x420340..0x42035a follows a negative cell back to -1 - link.
    for cell, link in enumerate(grid):
        if link < 0:
            anchor = locations.get(f"cell{-1 - link}")
            if anchor is None:
                raise ValueError(f"Invalid backpack footprint at cell {cell}")
            anchor.setdefault("also_occupies", []).append(cell)
    for slot, link in zip(_SLOTS, links):
        if link:
            add(slot, link)
    return {
        "inventory": sorted(row[0] for row in records if row[0]),
        "equipment": {slot: locations[slot]["id"] for slot in _SLOTS if slot in locations},
        "items": locations,
    }


def _beacons(raw):
    """Keep native expiry precision, including expired slots until the game clears them."""
    record = Struct("<Q3i2h2xH")
    slots = {}
    for i in range(5):
        expiry, x, y, z, yaw, pitch, index = record.unpack_from(raw, 0x158C + i * record.size)
        if expiry:
            slots[f"slot{i + 1}"] = dict(expiry_ticks=expiry, position=[x, y, z],
                                          yaw=yaw, pitch=pitch, map_index=index)
    return slots


def _member(raw):
    points, hp, sp = unpack_from("<3i", raw, 0x1410)
    return {
        "class": raw[0x12],
        "beacons": _beacons(raw),
        "level": unpack_from("<h", raw, 0x32)[0],
        "xp": unpack_from("<q", raw, 0x1420)[0],
        "hp": hp,
        "sp": sp,
        "recovery": unpack_from("<h", raw, 0x137C)[0],
        "conditions": [i for i, t in enumerate(unpack_from("<17q", raw, 0x1380)) if t],
        "awards": _bits(raw[0x7F:0x8A]),
        "skill_points": points,
        "skills": list(raw[0x60:0x7F]),
        **_possessions(raw),
    }


def read_save(path):
    """Return a JSON-ready state in native coordinates, with 256 ticks per game minute.

    Quest bits start at 0, autonotes at 1. Inventory is a multiset of item
    IDs per portrait. Located items also retain modifiers, charges, flags and footprints.
    """
    header, party = _chunks(Path(path).read_bytes())
    name = bytes(header[20:40]).split(b"\0", 1)[0].decode("ascii").lower()
    if not name.endswith((".odm", ".blv")):
        raise ValueError(f"Invalid MM6 map name {name!r}")
    x, y, z, yaw, pitch = unpack_from("<5i", party, 0x28)
    ticks = unpack_from("<Q", party, 0x98)[0]
    if not ticks:
        # Templates can have a calendar but no running party clock.
        year, month, _, day, hour, minute = unpack_from("<6I", party, 0xA0)
        months = max(0, year - 1165) * 12 + month
        ticks = (((months * 28 + day) * 24 + hour) * 60 + minute) * 256
    gold, bank, deaths = unpack_from("<3i", party, 0xE0)
    return {
        "map": name, "position": [x, y, z], "yaw": yaw % 2048, "pitch": pitch,
        "ticks": ticks, "gold": gold, "bank_gold": bank, "deaths": deaths,
        "food": unpack_from("<i", party, 0xBC)[0],
        "reputation": unpack_from("<i", party, 0xD8)[0],
        "quest_bits": _bits(party[0xFD:0x13D]),
        "autonotes": _bits(party[0x13D:0x14D], first=1),
        "members": [_member(party[0x2C4 + i * 0x161C:][:0x161C]) for i in range(4)],
    }


def compare(original, openmm):
    """Return exact field differences. Lists of IDs stay together for readability."""
    differences = []

    def visit(field, a, b):
        if isinstance(a, dict) and isinstance(b, dict):
            for key in sorted(a.keys() | b.keys()):
                visit(f"{field}.{key}" if field else key, a.get(key), b.get(key))
        elif field == "members" and isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
            for i, (left, right) in enumerate(zip(a, b)):
                visit(f"members[{i}]", left, right)
        elif a != b:
            differences.append({"field": field, "original": a, "openmm": b})

    visit("", original, openmm)
    return differences


def main():
    import argparse
    import json

    parser = argparse.ArgumentParser(description="Compare selected native MM6 party fields without writing saves.")
    parser.add_argument("original", type=Path)
    parser.add_argument("openmm", type=Path)
    parser.add_argument("--strict", action="store_true", help="exit 1 for any reported difference")
    args = parser.parse_args()
    try:
        differences = compare(read_save(args.original), read_save(args.openmm))
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(differences, indent=2))
    return int(args.strict and bool(differences))


if __name__ == "__main__":
    raise SystemExit(main())
