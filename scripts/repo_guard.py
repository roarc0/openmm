"""Check indexed Git blobs without following links or reading unstaged edits."""
import os
from pathlib import Path
import re
import subprocess
import sys

PRIVATE = set("mm6 mm7 mm8 lod snd vid smk odm ddm blv dlv evt str bin cue iso mdf mds exe dll".split())
HOME = re.compile(rb"(?i)(?:/(?:home|users)/|[a-z]:[\\/]+users[\\/]+)[\w.-]+")


def inspect_blob(name, stream, remaining):
    issue = None
    if name.lower().startswith(("data/", "dump/", "extracted/")) or (
        Path(name).suffix.lower()[1:] in PRIVATE
    ):
        issue = "private data path or file type"

    # Consume the entire record so the next header stays aligned. Keep an
    # overlap for home paths that straddle a read boundary.
    first = True
    tail = b""
    while remaining:
        block = stream.read(min(remaining, 65536))
        if not block:
            raise EOFError(name)
        remaining -= len(block)
        if first and block.startswith((b"LOD\0", b"SMK2", b"SMK4")):
            issue = "archive or movie header"
        if not issue and b"\0" not in block and HOME.search(tail + block):
            issue = "personal home directory in text"
        tail = block[-32:]
        first = False
    return issue


def inspect_index(root):
    entries = subprocess.check_output(["git", "ls-files", "--stage", "-z"], cwd=root)
    errors = []
    # One Git process for all files. Read staged versions even in a dirty worktree.
    with subprocess.Popen(["git", "cat-file", "--batch"], cwd=root,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE) as git:
        try:
            for entry in entries.split(b"\0"):
                if not entry:
                    continue
                metadata, raw_name = entry.split(b"\t", 1)
                mode, oid, stage = metadata.split()
                name = os.fsdecode(raw_name)
                if stage != b"0":
                    errors.append(f"{name!r} has unresolved conflicts")
                    continue
                if mode == b"160000":  # submodule
                    continue
                git.stdin.write(oid + b"\n")
                git.stdin.flush()
                _, kind, size = git.stdout.readline().split()
                if kind != b"blob":
                    raise ValueError(f"Expected a blob for {name!r}")
                issue = inspect_blob(name, git.stdout, int(size))
                if issue:
                    errors.append(f"{name!r} — {issue}")
                if git.stdout.read(1) != b"\n":
                    raise EOFError(name)
        finally:
            git.stdin.close()
        if git.wait():
            raise RuntimeError("git cat-file failed")
    return errors


if __name__ == "__main__":
    errors = inspect_index(Path(__file__).resolve().parents[1])
    for error in errors:
        print(error, file=sys.stderr)
    sys.exit(bool(errors))
