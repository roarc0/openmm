"""Check the common VI route inputs before building. Never edit the installation."""
import argparse
from hashlib import sha256
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def installation(*, campaign=False):
    root = Path(os.environ.get("OPENMM_PATH_MM6", ROOT / "data/mm6")).resolve()
    if root.name.lower() == "data" and not (root / "data").is_dir():
        root = root.parent
    data = root / "data"
    files = {p.name.lower(): p for p in data.iterdir()} if data.is_dir() else {}
    required = [root / "MM6.exe", data / "new.lod"]
    # Match has_mm6_lods in openmm-data/src/lib.rs before the general archive scan.
    names = ("games.lod", "Games.lod", "GAMES.LOD")
    required.append(next((data / name for name in names if (data / name).is_file()), data / names[0]))
    for name in ("icons.lod", "sprites.lod", "bitmaps.lod"):
        required.append(files.get(name, data / name))
    missing = [str(p) for p in required if not p.is_file() or not p.stat().st_size]
    if campaign:
        dirs = [data]
        if root.is_dir():
            dirs.extend(p for p in root.iterdir() if p.name.lower() in ("anims", "sounds") and p.is_dir())
        if not any(p.suffix.lower() == ".vid" and p.is_file() and p.stat().st_size
                   for folder in dirs if folder.is_dir() for p in folder.iterdir()):
            missing.append(str(root / "Anims/*.vid"))
    if missing:
        raise ValueError("Missing or empty MM6 fixtures: " + ", ".join(missing))
    return root


def check_output(path, root):
    if path.resolve().is_relative_to(root):
        raise ValueError("Choose an output path outside the MM6 installation")


def route_environment():
    """Only the route exporter and Goblinwatch workers may set these for their children."""
    env = os.environ.copy()
    for key in ("OPENMM_ROUTE_EXPORT", "OPENMM_GOBLINWATCH_STAGE", "OPENMM_GOBLINWATCH_CHECKPOINT"):
        env.pop(key, None)
    return env


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--campaign", action="store_true", help="also require a video archive")
    args = parser.parse_args()
    try:
        root = installation(campaign=args.campaign)
        for path in (root / "MM6.exe", root / "data/new.lod"):
            print(sha256(path.read_bytes()).hexdigest(), path.relative_to(root))
    except (OSError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
