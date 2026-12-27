"""Export OpenMM checkpoints, compare paired directories or run isolated Wine readback."""
import argparse
import json
import os
from pathlib import Path
import subprocess

from gameplay import ROOT, test_binary
from route_report import write_page
from route_state import read_save, compare as state_diff

ROUTE = {
    "new-sorpigal": "oute3.odm",
    "janice-key": "oute3.odm",
    "goblinwatch": "d01.blv",
    "vault-code": "d01.blv",
    "janice-reward": "oute3.odm",
    "castle-ironfist": "outd3.odm",
}


def checkpoint(folder, stage):
    state = read_save(folder / f"{stage}.mm6")
    if state["map"] != ROUTE[stage]:
        raise ValueError(f"{folder}/{stage} expected {ROUTE[stage]}, got {state['map']}")
    return state


def export(folder):
    folder.mkdir(parents=True)
    env = os.environ.copy()
    if "OPENMM_PATH_MM6" in env:
        env["OPENMM_PATH_MM6"] = str(Path(env["OPENMM_PATH_MM6"]).resolve())
    for name in ("OPENMM_GOBLINWATCH_STAGE", "OPENMM_GOBLINWATCH_CHECKPOINT"):
        env.pop(name, None)
    env["OPENMM_ROUTE_EXPORT"] = str(folder.resolve())
    subprocess.run([test_binary(), "--exact", "mm6::game::save::goblinwatch::goblinwatch_round_trip",
                    "--ignored", "--nocapture"], cwd=ROOT / "openmm", check=True, env=env, timeout=180)
    for stage in ROUTE:
        checkpoint(folder, stage)


def report(original, candidate, out, tolerance, *, frames=False, readback=False):
    if not 0 <= tolerance <= 255:
        raise ValueError("RGB tolerance must be in [0,255]")
    pairs = []
    for stage in ROUTE:
        left, right = (checkpoint(folder, stage) for folder in (original, candidate))
        images = [folder / f"{stage}.png" for folder in (original, candidate)]
        if (frames or any(p.exists() for p in images)) and not all(p.is_file() for p in images):
            raise ValueError(f"{stage} needs both frames")
        pairs.append((stage, left, right, images))
    out.mkdir(parents=True)
    rows = []
    for stage, left, right, images in pairs:
        delta = state_diff(left, right)
        source = "paired files"
        if readback:
            source = "independent Quick Starts" if stage == "new-sorpigal" else "MM6 re-save of OpenMM checkpoint"
        row = dict(stage=stage, source=source, original=left, openmm=right, differences=delta)
        summary = f"{stage}  {len(delta)} state differences"
        if images[0].is_file():
            from route_pixels import compare
            pixels = compare(*images, out / f"{stage}.png", tolerance)
            row["pixels"] = pixels
            summary += "".join(f"  {area} {pixels[area]['changed_percent']:.2f}%" for area in ("scene", "hud"))
        print(summary)
        rows.append(row)
    result = dict(tolerance=tolerance, checkpoints=rows)
    (out / "report.json").write_text(json.dumps(result, indent=2) + "\n")
    write_page(out, original, candidate, rows, tolerance)
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("export").add_argument("out", type=Path)
    paired = commands.add_parser("compare")
    paired.add_argument("original", type=Path)
    paired.add_argument("openmm", type=Path)
    paired.add_argument("--require-frames", action="store_true")
    live = commands.add_parser("live")
    live.add_argument("--binary", type=Path, help="Built OpenMM executable (defaults to just build)")
    for sub in (paired, live):
        sub.add_argument("out", type=Path)
        sub.add_argument("--tolerance", type=int, default=8)
        sub.add_argument("--strict", action="store_true", help="Exit 1 for any state or above-tolerance pixel difference")
    args = parser.parse_args()
    if args.command == "export":
        export(args.out)
        return
    if args.command == "live":
        from route_live import capture
        root = args.out.resolve()
        root.mkdir(parents=True)
        export(root / "openmm")
        capture(root, ROUTE, args.binary)
        rows = report(root / "original", root / "openmm", root / "diff", args.tolerance,
                      frames=True, readback=True)
    else:
        rows = report(args.original, args.openmm, args.out, args.tolerance, frames=args.require_frames)
    if args.strict and any(r["differences"] or r.get("pixels", {}).get("changed_pixels") for r in rows):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
