"""Check MM6's native active roster and pair temple-exit combat by party ticks."""
import json
from struct import unpack_from
import zlib

from route_state import members


def roster(path, map_name):
    stem, ext = map_name.split(".")
    suffix, offset = (".ddm", 1944) if ext == "odm" else (".dlv", 883)
    name = (stem + suffix).lower().encode()
    raw = members(path.read_bytes(), {name}).get(name)
    if raw is None or len(raw) < 8:
        raise ValueError(f"Missing {name} in {path}")
    decoder = zlib.decompressobj()
    data = decoder.decompress(raw[8:], 4 << 20)
    if not decoder.eof or len(data) < offset + 4:
        raise ValueError(f"Invalid compressed map in {path}")
    count, = unpack_from("<I", data, offset)
    start = offset + 4
    if count > 500 or len(data) < start + count * 548 + 60:
        raise ValueError(f"Invalid actor table in {path}")
    return [data[i:i+548] for i in range(start, start + count * 548, 548)]


def samples(log):
    result = {}
    for line in log.read_text(errors="replace").splitlines():
        if "TRACE party " in line and line.endswith("]"):
            tick, hp = line.split("TRACE party ")[1].split(" ", 1)
            result[int(tick)] = json.loads(hp)
    return result


def compare_exit(log, target, initial, final, rows, saved):
    frames = samples(log)
    if not frames:
        raise ValueError("No OpenMM combat samples")
    tick = min(frames, key=lambda t: abs(t - target))
    if abs(tick - target) > 8:
        raise ValueError("No OpenMM sample within eight ticks of MM6")
    # The outdoor placed actors precede the generated monsters. Only the
    # latter have the template type at +0x76 in this exported OUTE3 map.
    base = next(i for i, row in enumerate(rows) if row[118:120] != b"\0\0")
    nearby = []
    for line in log.read_text(errors="replace").splitlines():
        marker = f"TRACE enemy {tick} "
        if marker not in line:
            continue
        index, x, y, z, mode, recovery, action = line.split(marker)[1].split()
        slot = base + int(index)
        row = saved[slot]
        nearby.append(dict(slot=slot, monster=row[52], start=unpack_from("<3h", rows[slot], 126),
                           original=dict(feet=unpack_from("<3h", row, 126), state=row[160],
                                         recovery=unpack_from("<i", row, 108)[0],
                                         action_length=unpack_from("<H", row, 144)[0],
                                         action_elapsed=unpack_from("<I", row, 168)[0]),
                           openmm=dict(feet=[int(x), int(y), int(z)], mode=mode,
                                       recovery=int(recovery), windup=max(0, int(action)))))
    if not nearby:
        raise ValueError("Missing temple-exit enemy samples")
    hp = [member["hp"] for member in initial["members"]]
    return dict(sample_tick=tick, tick_error=tick-target, initial_hp=hp,
                original_hp=[m["hp"] for m in final["members"]], openmm_hp=frames[tick],
                nearby=nearby)


def readback_summary(original, candidate, stage, left, right):
    rows = roster(candidate / f"{stage}.mm6", right["map"])
    saved = roster(original / f"{stage}.mm6", left["map"])
    if [r[52] for r in rows] != [r[52] for r in saved]:
        raise ValueError(f"Native monster count or type changed at {stage}")
    result = dict(slots=len(rows), elapsed_ticks=left["ticks"]-right["ticks"])
    if stage == "spider-proof":
        result["combat"] = compare_exit(candidate.parent / f"{stage}.log", left["ticks"],
                                        right, left, rows, saved)
    return result
