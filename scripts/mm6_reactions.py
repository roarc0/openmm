"""Reconcile the VI reaction ledger with the reference executable and optional paired action logs."""
import argparse
from collections import Counter
from hashlib import sha256
from pathlib import Path
import re
import struct

from mm6_fixtures import ROOT, installation

REFERENCE = "b804fda03f56c38cfeecd1a620ac97c2eeebe916e3048189520b34d43688e3e6"
TARGETS = {0x488CA0: "animation", 0x488F50: "face"}
LEDGER = ROOT / "docs/mm6/reactions.md"


def direct_calls(code, start):
    """Signed x86 near calls, limited to .text in the fingerprinted build."""
    for match in re.finditer(b"\xe8", code):
        pos = match.start()
        if pos + 5 <= len(code):
            displacement, = struct.unpack_from("<i", code, pos + 1)
            target = start + pos + 5 + displacement
            if target in TARGETS:
                yield start + pos, TARGETS[target]


def ledger(text):
    sites = {}
    for line in text.splitlines():
        if not line.startswith(("animation |", "face |", "delay |")):
            continue
        kind, addresses, cues, status, action, evidence = map(str.strip, line.split("|"))
        if status not in {"Test", "Code", "Partial", "Gap"} or not action or not evidence:
            raise ValueError(f"Bad ledger row: {line}")
        for address in addresses.split():
            site = int(address, 16)
            if site in sites:
                raise ValueError(f"Duplicate site {address}")
            sites[site] = (kind, status, action, () if cues == "dynamic" else tuple(map(int, cues.split())))
    return sites


def check(sites, detected):
    listed = {site: row[0] for site, row in sites.items()}
    if detected != listed:
        differences = sorted(set(detected.items()) ^ set(listed.items()))
        raise ValueError("Check ledger sites: " + ", ".join(f"{site:X} {kind}" for site, kind in differences))


def trace(lines, native):
    # Compare requests before random variant selection. Preserve duplicates and order.
    result = []
    for line in lines:
        if native:
            match = re.search(r"VI (animation|face) (\d+) (\d+)", line)
            if match:
                kind, member, cue = match.groups()
        else:
            match = re.search(r"portrait (\d+) (Animation|Expression)\((\d+)\) speech ", line)
            if match:
                member, label, cue = match.groups()
                kind = "animation" if label == "Animation" else "face"
        if match:
            if int(member) >= 4 or int(cue) > 255:
                raise ValueError("Invalid member or cue in reaction trace")
            result.append((kind, int(member), int(cue)))
    return result


def compare(native, engine):
    if not native and not engine:
        raise ValueError("Both logs have no requests. Capture a positive control too.")
    for i in range(max(len(native), len(engine))):
        left = native[i] if i < len(native) else None
        right = engine[i] if i < len(engine) else None
        if left != right:
            raise ValueError(f"Request {i + 1}: VI {left}, OpenMM {right}")
    return len(native)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--gaps", action="store_true")
    parser.add_argument("--compare", type=Path, nargs=2, metavar=("VI_LOG", "OPENMM_LOG"))
    args = parser.parse_args()
    try:
        exe = (installation() / "MM6.exe").read_bytes()
        if sha256(exe).hexdigest() != REFERENCE:
            raise ValueError("Different VI executable. Recheck addresses before using this ledger.")
        sites = ledger(LEDGER.read_text())
        code = exe[0x1000:0xB9000]
        detected = dict(direct_calls(code, 0x401000))
        # Immediate word stores to the pending cue slot, consumed by 0x486902.
        store = bytes.fromhex("66 c7 05") + struct.pack("<I", 0x970BE8)
        for match in re.finditer(re.escape(store), code):
            site = 0x401000 + match.start()
            cue, = struct.unpack_from("<H", code, match.end())
            if site in sites and sites[site][3] != (cue,):
                raise ValueError(f"Wrong delayed cue at {site:X}")
            detected[site] = "delay"
        check(sites, detected)
        for kind in ("animation", "face", "delay"):
            counts = Counter(status for k, status, _, _ in sites.values() if kind == k)
            print(f"{kind}: {counts.total()} sites", dict(sorted(counts.items())))
        candidates = {cue for kind, _, _, cues in sites.values() if kind != "face" for cue in cues}
        rows = [exe[p:p+8] for p in range(0xC22F0, 0xC22F0 + 103 * 8, 8)]
        populated = {i for i, row in enumerate(rows) if any(row[:2] + row[3:])}
        print("Populated rows without a listed native trigger:", sorted(populated - candidates))
        if args.gaps:
            for site, (kind, status, action, cues) in sorted(sites.items()):
                if status in {"Partial", "Gap"}:
                    print(f"{site:X} {status:7} {kind} {'/'.join(map(str, cues))}  {action}")
        if args.compare:
            with args.compare[0].open(errors="replace") as vi, args.compare[1].open(errors="replace") as engine:
                print("Matched requests:", compare(trace(vi, True), trace(engine, False)))
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
