"""Exercise the actual Git index, including ignored and partially staged files."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from repo_guard import inspect_index


class RepositoryTests(unittest.TestCase):
    def setUp(self):
        # Never inherit the caller's repository or index in these disposable repos.
        env = patch.dict(os.environ)
        env.start()
        self.addCleanup(env.stop)
        for key in ("GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR",
                    "GIT_OBJECT_DIRECTORY", "GIT_ALTERNATE_OBJECT_DIRECTORIES"):
            os.environ.pop(key, None)
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.git("init", "-q")
        (self.root / ".gitignore").write_bytes(
            (Path(__file__).resolve().parents[1] / ".gitignore").read_bytes()
        )

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.root)

    def test_force_added_data_is_rejected(self):
        names = ("Save.Mm6", "save.MM7", "quick.mm8", "MAP.Blv", "Game.LOD",
                     "MM6.exe", "disc.ISO", "Intro.SmK", "events.EVT", "npc.STR",
                     "music.SND", "movies.Vid", "data/dump/table.csv")
        for name in names:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"synthetic")
            self.git("check-ignore", "-q", name)
            self.git("add", "-f", name)
        self.assertEqual(len(inspect_index(self.root)), len(names))

    def test_only_staged_bytes_count(self):
        path = self.root / "sample file"
        for payload in (b"LOD\0", b"SMK2", b"SMK4", b"x" * 65533 + b"/home/" + b"someone/file",
                        b"C:\\Users\\" + b"someone\\game", b"/Users/" + b"someone/game"):
            path.write_bytes(payload)
            self.git("add", path.name)
            path.write_bytes(b"clean")
            self.assertEqual(len(inspect_index(self.root)), 1)
            self.git("add", path.name)
            path.write_bytes(payload)
            self.assertEqual(inspect_index(self.root), [])

    def test_safe_fixture_and_relative_link(self):
        (self.root / "AGENTS.md").write_text("Use $HOME and OPENMM_PATH_MM6")
        (self.root / "CLAUDE.md").symlink_to("AGENTS.md")
        (self.root / "fixture.rs").write_bytes(br'let magic = b"LOD\0";')
        self.git("add", ".")
        self.assertEqual(inspect_index(self.root), [])
