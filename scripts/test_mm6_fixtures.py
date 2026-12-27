"""Use synthetic files only. No Cargo, Wine or installed game required."""
import contextlib
import io
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import gameplay
import route_diff


class Fixtures(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name) / "game"
        self.data = self.root / "data"
        self.data.mkdir(parents=True)
        for name in ("Games.lod", "new.lod", "BITMAPS.LOD", "icons.lod", "SPRITES.LOD"):
            (self.data / name).write_bytes(b"fixture")
        (self.root / "MM6.exe").write_bytes(b"MZ")
        env = patch.dict(os.environ, OPENMM_PATH_MM6=os.path.relpath(self.root))
        env.start()
        self.addCleanup(env.stop)

    def test_relative_root_and_direct_data_resolve_to_same_installation(self):
        self.assertEqual(gameplay.installation(), self.root.resolve())
        os.environ["OPENMM_PATH_MM6"] = str(self.data)
        self.assertEqual(gameplay.installation(), self.root.resolve())

    def test_empty_and_missing_inputs_stop_before_build(self):
        (self.root / "MM6.exe").unlink()
        (self.data / "icons.lod").write_bytes(b"")
        error = io.StringIO()
        with patch("gameplay.test_binary") as build, patch("sys.argv", ["gameplay.py", "combat"]), \
                contextlib.redirect_stderr(error), self.assertRaises(SystemExit):
            gameplay.main()
        build.assert_not_called()
        for filename in ("MM6.exe", "icons.lod"):
            self.assertIn(filename, error.getvalue())

    def test_campaign_needs_movie_archives(self):
        with self.assertRaisesRegex(ValueError, "vid"):
            gameplay.installation(campaign=True)
        (self.root / "Anims").mkdir()
        (self.root / "Anims/Anims2.VID").write_bytes(b"fixture")
        self.assertEqual(gameplay.installation(campaign=True), self.root.resolve())

    def test_child_gets_absolute_root(self):
        worker_keys = ("OPENMM_ROUTE_EXPORT", "OPENMM_GOBLINWATCH_STAGE", "OPENMM_GOBLINWATCH_CHECKPOINT")
        os.environ.update(dict.fromkeys(worker_keys, "stale"))
        name = "test::goblinwatch_round_trip"
        with patch("sys.argv", ["gameplay.py", "goblinwatch"]), patch("gameplay.test_binary", return_value="bin"), \
                patch.dict(gameplay.ROUTES, {"campaign": ["goblinwatch_round_trip"]}, clear=True), \
                patch("gameplay.subprocess.check_output", return_value=name + ": test"), \
                patch("gameplay.subprocess.run") as run, contextlib.redirect_stdout(io.StringIO()):
            run.return_value.returncode = 0
            run.return_value.stdout = "test result: ok. 1 passed;"
            self.assertEqual(gameplay.main(), 0)
            child = run.call_args.kwargs["env"]
            self.assertEqual(child["OPENMM_PATH_MM6"], str(self.root.resolve()))
            for key in worker_keys:
                self.assertFalse(key in child, key)
                self.assertEqual(os.environ[key], "stale")

    def test_route_rejects_output_inside_installation_before_export(self):
        link = self.root.parent / "alias"
        link.symlink_to(self.root, target_is_directory=True)
        for mode in ("live", "export"):
            out = link / mode
            with patch("sys.argv", ["route_diff.py", mode, str(out)]), patch("route_diff.export") as export, \
                    contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                route_diff.main()
            export.assert_not_called()
            self.assertFalse(out.exists())

    def test_gameplay_report_cannot_write_into_installation(self):
        report = self.data / "report.json"
        with patch("sys.argv", ["gameplay.py", "combat", "--report", str(report)]), \
                patch("gameplay.test_binary", side_effect=AssertionError("built before checking output")), \
                contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            gameplay.main()
        self.assertFalse(report.exists())

    def test_games_lod_spelling_must_be_discoverable_by_rust(self):
        path = self.data / "Games.lod"
        path.rename(self.data / "GaMeS.lod")
        if path.exists():
            self.skipTest("case-insensitive filesystem")
        with self.assertRaisesRegex(ValueError, "games.lod"):
            gameplay.installation()
