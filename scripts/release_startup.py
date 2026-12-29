"""Check the real binary's missing-data diagnostics without any installed games."""

import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def check_startup(binary: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="OpenMM startup ") as directory:
        root = Path(directory)
        exe = root / binary.name
        shutil.copy2(binary, exe)
        launcher = root / "launcher"
        launcher.mkdir()
        env = os.environ.copy()
        env.pop("OPENMM_PATH_MM6", None)
        data = root / "mm6" / "data"
        data.mkdir(parents=True)
        (data / "Games.lod").touch()
        for missing in ("new.lod", "games.lod"):
            if missing == "games.lod":
                # A missing explicit installation must override the partial one next to the executable.
                env["OPENMM_PATH_MM6"] = str(root / "override")
            result = subprocess.run([exe], cwd=launcher, env=env, capture_output=True, timeout=30)
            message = result.stderr.decode(errors="replace")
            expected = (f"missing {missing}", "OPENMM_PATH_MM6", "mm6/data/new.lod")
            if result.returncode != 1 or not all(text in message for text in expected) or "panicked" in message:
                raise RuntimeError(f"Unexpected startup failure ({result.returncode}): {message}")
        print("Verified missing data and installation lookup outside the launch directory")


if __name__ == "__main__":
    check_startup(Path(sys.argv[1]))
