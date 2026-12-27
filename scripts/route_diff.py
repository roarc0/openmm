"""Export OpenMM checkpoints, compare paired directories or run isolated Wine readback."""
import argparse
import json
import os
from pathlib import Path
import subprocess

from gameplay import test_binary
from mm6_fixtures import ROOT, installation, route_environment
from route_report import write_page
from route_state import read_save, compare as state_diff

TOWN = {
    "new-sorpigal": "oute3.odm",
    "janice-key": "oute3.odm",
    "goblinwatch": "d01.blv",
    "vault-code": "d01.blv",
    "janice-reward": "oute3.odm",
}
IRONFIST = {"castle-ironfist": "outd3.odm"}
ROUTE = {**TOWN, **IRONFIST}
TEMPLE_ROUTE = {
    **TOWN,
    "abandoned-temple": "d02.blv",
    "spider-proof": "oute3.odm",
    "buford-reward": "oute3.odm",
    **IRONFIST,
}


def checkpoint(folder, stage, route):
    state = read_save(folder / f"{stage}.mm6")
    if state["map"] != route[stage]:
        raise ValueError(f"{folder}/{stage} expected {route[stage]}, got {state['map']}")
    return state


def check_temple(folder):
    """Check quest milestones in the native files, ignoring elapsed time and combat damage."""
    entry, proof, reward = [checkpoint(folder, stage, TEMPLE_ROUTE)
                            for stage in ("abandoned-temple", "spider-proof", "buford-reward")]
    for state, active, count in ((entry, True, 0), (proof, True, 1), (reward, False, 0)):
        if (130 in state["quest_bits"]) != active:
            raise ValueError(f"{folder} has an unexpected Spider Queen journal state")
        if sum(member["inventory"].count(481) for member in state["members"]) != count:
            raise ValueError(f"{folder} expected {count} Spider Queen hearts")
        for member in state["members"]:
            if 53 not in member["awards"] or (42 in member["awards"]) == active:
                raise ValueError(f"{folder} lost the Goblinwatch award or has an unexpected Buford award")
    if reward["gold"] - proof["gold"] != 1000:
        raise ValueError(f"{folder} expected Buford to pay 1000 gold")
    for before, after in zip(proof["members"], reward["members"], strict=True):
        if after["xp"] - before["xp"] != 3000:
            raise ValueError(f"{folder} expected 3000 XP per character from Buford")


def export(folder, route=ROUTE):
    folder.mkdir(parents=True)
    env = route_environment()
    if "OPENMM_PATH_MM6" in env:
        env["OPENMM_PATH_MM6"] = str(Path(env["OPENMM_PATH_MM6"]).resolve())
    env["OPENMM_ROUTE_EXPORT"] = str(folder.resolve())
    test = "goblinwatch_through_abandoned_temple" if "abandoned-temple" in route else "goblinwatch_round_trip"
    subprocess.run([test_binary(), "--exact", f"mm6::game::save::goblinwatch::{test}",
                    "--ignored", "--nocapture"], cwd=ROOT / "openmm", check=True, env=env, timeout=180)
    for stage in route:
        checkpoint(folder, stage, route)
    if "abandoned-temple" in route:
        check_temple(folder)


def report(original, candidate, out, tolerance, *, frames=False, readback=False, route=ROUTE):
    if not 0 <= tolerance <= 255:
        raise ValueError("RGB tolerance must be in [0,255]")
    pairs = []
    for stage in route:
        left, right = (checkpoint(folder, stage, route) for folder in (original, candidate))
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
        if readback and stage != "new-sorpigal":
            from route_combat import readback_summary
            row["encounter"] = readback_summary(original, candidate, stage, left, right)
            summary += f"  matched slots {row['encounter']['slots']}"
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
    save = commands.add_parser("export")
    save.add_argument("out", type=Path)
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
    for sub in (save, paired, live):
        sub.add_argument("--temple", action="store_true", help="Include the Abandoned Temple and Buford hand-in")
    args = parser.parse_args()
    route = TEMPLE_ROUTE if args.temple else ROUTE
    if args.command in ("export", "live"):
        try:
            game = installation()
        except (ValueError, OSError) as error:
            parser.error(str(error))
        if args.out.resolve().is_relative_to(game):
            parser.error("Choose an output directory outside the MM6 installation")
        os.environ["OPENMM_PATH_MM6"] = str(game)
    if args.command == "export":
        export(args.out, route)
        return
    if args.command == "live":
        from route_live import capture
        root = args.out.resolve()
        root.mkdir(parents=True)
        export(root / "openmm", route)
        capture(root, route, args.binary)
        rows = report(root / "original", root / "openmm", root / "diff", args.tolerance,
                      frames=True, readback=True, route=route)
    else:
        rows = report(args.original, args.openmm, args.out, args.tolerance, frames=args.require_frames, route=route)
    if args.command == "live" and args.temple:
        check_temple(root / "original")
    if args.strict and any(r["differences"] or r.get("pixels", {}).get("changed_pixels") for r in rows):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
