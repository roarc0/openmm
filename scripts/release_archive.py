"""Package the engine and check the extracted download outside the checkout."""

import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import zipfile


def package(binary: Path, archive: Path, foreign_arch: str | None = None) -> None:
    files = {Path(binary.name): binary, Path("LICENSE"): Path("LICENSE"), Path("NOTICE"): Path("NOTICE")}
    tracked = subprocess.check_output(["git", "ls-files", "-z", "--", "openmm/assets"])
    for item in tracked.split(b"\0"):
        if not item:
            continue
        path = Path(os.fsdecode(item))
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"expected regular file {path}")
        files[path.relative_to("openmm")] = path
    for required in ("mm6/screens/menu.ron", "mm7/screens/menu.ron", "mm8/screens/menu.ron",
                     "shared/shaders/sky.wesl"):
        if Path("assets", required) not in files:
            raise ValueError(f"missing runtime asset {required}")

    with tempfile.TemporaryDirectory(prefix="OpenMM release ") as directory:
        root = Path(directory)
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as bundle:
                for name, source in files.items():
                    bundle.write(source, name)
            with zipfile.ZipFile(archive) as bundle:
                bundle.extractall(root)
        else:
            with tarfile.open(archive, "w:gz") as bundle:
                for name, source in files.items():
                    bundle.add(source, arcname=name)
            with tarfile.open(archive) as bundle:
                bundle.extractall(root, filter="data")

        extracted = {p.relative_to(root) for p in root.rglob("*") if p.is_file()}
        if extracted != files.keys():
            raise ValueError(f"unexpected archive contents: {extracted ^ files.keys()}")
        for name, source in files.items():
            if (root / name).read_bytes() != source.read_bytes():
                raise ValueError(f"archive mismatch for {name}")

        if foreign_arch:
            check_foreign_mac(root / binary.name, foreign_arch)
            print(f"Verified {archive} ({len(files)} files, {foreign_arch}). Not launched on this machine")
        else:
            check_launch(root / binary.name)
            print(f"Verified {archive} ({len(files)} files) and launched {binary.name} --help")


def check_foreign_mac(exe: Path, arch: str) -> None:
    """Check a cross-compiled macOS binary that this machine cannot start."""
    subprocess.run(["codesign", "--verify", "--strict", exe], check=True)
    found = subprocess.check_output(["lipo", "-archs", exe], text=True).split()
    if found != [arch]:
        raise ValueError(f"expected {arch} executable, found {found}")


def check_launch(exe: Path) -> None:
    if sys.platform == "darwin":
        subprocess.run(["codesign", "--verify", "--strict", exe], check=True)
    env = os.environ.copy()
    for key in ("LD_LIBRARY_PATH", "DYLD_LIBRARY_PATH", "BEVY_ASSET_ROOT", "OPENMM_PATH_MM6"):
        env.pop(key, None)
    if sys.platform == "win32":
        env["PATH"] = str(Path(env["SYSTEMROOT"]) / "System32")
    result = subprocess.run([exe, "--help"], cwd=exe.parent, env=env, check=True,
                            stdout=subprocess.PIPE, timeout=30)
    if b"--game" not in result.stdout:
        raise ValueError("the packaged executable did not print OpenMM help")


if __name__ == "__main__":
    package(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:4])
