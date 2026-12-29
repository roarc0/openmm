"""Exercise the release command against a local bare remote."""

import shutil
import subprocess
import sys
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
        self.git("init", "-q", "-b", "candidate")
        self.git("config", "user.name", "Release Test")
        self.git("config", "user.email", "test@example.org")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "tag.gpgsign", "false")
        self.git("init", "--bare", "-q", "../origin")
        self.git("remote", "add", "origin", "../origin")
        (self.repo / "scripts").mkdir()
        shutil.copy(Path(__file__).with_name("release.sh"), self.repo / "scripts")
        shutil.copy(Path(__file__).with_name("release_version.py"), self.repo / "scripts")
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copy(Path(__file__).resolve().parents[1] / name, self.repo)
        subprocess.run([sys.executable, "scripts/release_version.py", "v0.0.1"],
                       cwd=self.repo, check=True)
        self.git("add", "scripts", "Cargo.toml", "Cargo.lock")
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
        self.assertEqual(self.git("rev-parse", "HEAD"), head)
        self.assertFalse(self.git("status", "--porcelain"))
        self.release("v0.1.0")
        self.assertEqual(self.git("rev-parse", "HEAD^"), head)
        head = self.git("rev-parse", "HEAD")
        self.assertIn('[workspace.package]\nversion = "0.1.0"', self.git("show", "v0.1.0:Cargo.toml"))
        for name in ("openmm", "openmm-data", "openmm-archive"):
            self.assertIn(f'name = "{name}"\nversion = "0.1.0"', self.git("show", "v0.1.0:Cargo.lock"))
        self.assertFalse(self.git("status", "--porcelain"))
        self.assertEqual(self.git("ls-remote", "origin").splitlines(), [
            self.git("rev-parse", "v0.1.0") + "\trefs/tags/v0.1.0",
            head + "\trefs/tags/v0.1.0^{}",
        ])
        self.git("tag", "-d", "v0.1.0")
        self.release("0.1", success=False)
        self.release("0.0.9", success=False)
        self.release("0.2")
        self.assertEqual(self.git("rev-parse", "v0.2.0^"), head)

    def test_matching_version_reuses_head(self):
        head = self.git("rev-parse", "HEAD")
        self.release("v0.0.1")
        self.assertEqual(self.git("rev-parse", "v0.0.1^{}"), head)

    def test_no_version_commit_on_main(self):
        self.git("branch", "-m", "main")
        self.release("v0.1.0", success=False)
        self.assertFalse(self.git("status", "--porcelain"))
        self.assertFalse(self.git("tag"))

    def test_reject_invalid_or_dirty(self):
        for version in ("v01.1.0", "0", "v0.1.2.3", "0.1;exit"):
            self.release(version, success=False)
        (self.repo / "untracked").touch()
        self.release("v0.1.0", success=False)
        self.assertFalse(self.git("tag"))
        self.assertFalse(self.git("ls-remote", "origin"))


class ReleaseVersionTest(unittest.TestCase):
    def test_stamp_real_workspace_copy(self):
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


@unittest.skipUnless(sys.platform == "linux", "Linux fixtures")
class ArchiveTest(unittest.TestCase):
    def test_extract_and_start_outside_checkout(self):
        from release_archive import package

        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "openmm"
            binary.write_text("#!/bin/sh\nset -e\ntest -f assets/mm6/screens/menu.ron\n"
                              "test -f LICENSE\ntest -f NOTICE\ntest \"$1\" = --help\necho --game\n")
            binary.chmod(0o755)
            archive = Path(temp) / "game.tar.gz"
            package(binary, archive)
            binary.write_text("#!/bin/sh\nexit 1\n")
            with self.assertRaises(subprocess.CalledProcessError):
                package(binary, archive)

    def test_windows_zip_contents(self):
        from unittest.mock import patch
        from release_archive import package

        with tempfile.TemporaryDirectory() as temp:
            binary = Path(temp) / "openmm.exe"
            binary.write_bytes(b"fixture")
            with patch("release_archive.check_launch") as launch:
                package(binary, Path(temp) / "game.zip")
                self.assertEqual(launch.call_args.args[0].name, "openmm.exe")

    def test_windows_launch_restricts_path(self):
        from unittest.mock import patch
        from release_archive import check_launch

        env = {"SYSTEMROOT": "C:/Windows", "PATH": "developer-tools"}
        with patch("release_archive.os.environ", env), patch("release_archive.sys.platform", "win32"), \
                patch("release_archive.subprocess.run") as run:
            run.return_value.stdout = b"--game"
            check_launch(Path("openmm.exe"))
            self.assertEqual(run.call_args.kwargs["env"]["PATH"], "C:/Windows/System32")
