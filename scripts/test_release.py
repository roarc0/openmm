"""Exercise the release command against a local bare remote."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.git("init", "-q")
        self.git("config", "user.name", "Release Test")
        self.git("config", "user.email", "test@example.org")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "tag.gpgsign", "false")
        self.git("init", "--bare", "-q", "../origin")
        self.git("remote", "add", "origin", "../origin")
        (self.repo / "scripts").mkdir()
        shutil.copy(Path(__file__).with_name("release.sh"), self.repo / "scripts")
        self.git("add", "scripts")
        self.git("commit", "-qm", "candidate")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, text=True).strip()

    def release(self, *args, success=True):
        result = subprocess.run(["bash", "scripts/release.sh", *args], cwd=self.repo,
                                text=True, capture_output=True)
        self.assertEqual(result.returncode == 0, success, result.stderr)

    def test_only_requested_tag_points_to_head(self):
        head = self.git("rev-parse", "HEAD")
        self.git("config", "push.followTags", "true")
        self.git("tag", "-a", "other", "-m", "unrelated")
        self.release("--dry-run", "0.1")
        self.assertEqual(self.git("tag"), "other")
        self.assertFalse(self.git("ls-remote", "origin"))
        self.release("v0.1.0")
        self.assertEqual(self.git("ls-remote", "origin").splitlines(), [
            self.git("rev-parse", "v0.1.0") + "\trefs/tags/v0.1.0",
            head + "\trefs/tags/v0.1.0^{}",
        ])
        self.git("tag", "-d", "v0.1.0")
        self.release("0.1", success=False)
        self.release("0.0.9", success=False)
        self.release("0.2")
        self.assertEqual(self.git("rev-parse", "v0.2.0^{}"), head)

    def test_reject_invalid_or_dirty(self):
        for version in ("v01.1.0", "0", "v0.1.2.3", "0.1;exit"):
            self.release(version, success=False)
        (self.repo / "untracked").touch()
        self.release("v0.1.0", success=False)
        self.assertFalse(self.git("tag"))
        self.assertFalse(self.git("ls-remote", "origin"))


class ReleaseVersionTest(unittest.TestCase):
    def test_stamp_real_workspace_copy(self):
        import sys
        import tomllib

        root = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as temp:
            checkout = Path(temp)
            for name in ("Cargo.toml", "Cargo.lock"):
                shutil.copy(root / name, checkout)
            subprocess.run([sys.executable, root / "scripts/release_version.py", "v0.1.0"],
                           cwd=checkout, check=True)
            manifest = tomllib.loads((checkout / "Cargo.toml").read_text())
            self.assertEqual(manifest["workspace"]["package"]["version"], "0.1.0")
            expected = tomllib.loads((root / "Cargo.lock").read_text())
            for package in expected["package"]:
                if "source" not in package:
                    package["version"] = "0.1.0"
            self.assertEqual(tomllib.loads((checkout / "Cargo.lock").read_text()), expected)
