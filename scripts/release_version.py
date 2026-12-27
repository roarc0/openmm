"""Stamp the disposable Actions checkout without resolving new dependencies."""

import re
import sys
from pathlib import Path


def stamp(tag: str) -> None:
    if not re.fullmatch(r"v(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", tag):
        raise ValueError(f"invalid release tag {tag!r}")
    version = tag[1:]
    manifest = Path("Cargo.toml")
    lock = Path("Cargo.lock")
    source = manifest.read_text()
    match = re.search(r'(?m)^\[workspace\.package\]\nversion = "([^"]+)"$', source)
    if not match:
        raise ValueError("missing workspace version")
    old = match[1]
    packages = lock.read_text()
    for name in ("openmm", "openmm-archive", "openmm-data"):
        entry = f'[[package]]\nname = "{name}"\nversion = "{old}"'
        if packages.count(entry) != 1:
            raise ValueError(f"expected one lockfile entry for {name} {old}")
        packages = packages.replace(entry, entry.replace(old, version))
    manifest.write_text(source[:match.start(1)] + version + source[match.end(1):])
    lock.write_text(packages)


if __name__ == "__main__":
    stamp(sys.argv[1])
