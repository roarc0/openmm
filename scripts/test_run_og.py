"""Run with python3 -B -m unittest discover -s scripts -p test_run_og.py."""
import os
from pathlib import Path
import pty
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).with_name("run_og.sh")
STEAM = ".var/app/com.valvesoftware.Steam/.local/share/Steam"
FAKE_WINE = '#!/bin/sh\necho "$0|$WINEPREFIX|$*|${NoDefaultCurrentDirectoryInExePath-unset}"\n'


class ProtonSelection(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.home = Path(temporary.name)
        self.game = self.home / "game"
        self.game.mkdir()
        (self.game / "MM6.exe").touch()
        self.add("steamapps/common/Proton - Experimental")
        self.add("steamapps/common/Proton 11.0")
        self.add("compatibilitytools.d/Proton-GE Latest")
        # Steam leaves directories behind for builds that are not installed.
        (self.home / STEAM / "steamapps/common/Proton 10.0").mkdir()
        # Keep host Wine and gamescope out of the test.
        tools = self.home / "bin"
        tools.mkdir()
        for name in ("sh", "cp", "env", "mkdir", "mktemp", "readlink", "tr", "dirname"):
            source = next(p for p in ("/usr/bin", "/bin") if Path(p, name).exists())
            (tools / name).symlink_to(Path(source, name))
        self.env = {"HOME": str(self.home), "PATH": str(tools), "OPENMM_PATH_MM6": str(self.game)}

    def add(self, name):
        wine = self.home / STEAM / name / "files/bin/wine"
        wine.parent.mkdir(parents=True)
        wine.write_text(FAKE_WINE)
        wine.chmod(0o755)

    def launch(self, *args, answer=None, **env):
        command = ["/bin/sh", str(SCRIPT), *args]
        options = dict(env=self.env | env, capture_output=True, text=True, timeout=10)
        if answer is None:
            return subprocess.run(command, stdin=subprocess.DEVNULL, **options)
        master, slave = pty.openpty()
        try:
            os.write(master, answer.encode())
            return subprocess.run(command, stdin=slave, **options)
        finally:
            os.close(master)
            os.close(slave)

    def test_lists_only_builds_with_a_wine_executable(self):
        result = self.launch("--list-protons")
        self.assertEqual(
            result.stdout.splitlines(),
            ["Proton - Experimental", "Proton 11.0", "Proton-GE Latest"],
        )

    def test_proton_11_runs_without_any_input(self):
        for answer in (None, ""):
            result = self.launch("-nomovie", answer=answer)
            self.assertIn("Proton 11.0/files/bin/wine|", result.stdout)
            self.assertIn("MM6.exe -nomovie", result.stdout)
            self.assertNotIn("Choose", result.stderr)

    def test_experimental_replaces_a_missing_preferred_build(self):
        (self.home / STEAM / "steamapps/common/Proton 11.0/files/bin/wine").unlink()
        result = self.launch()
        self.assertIn("Proton - Experimental/files/bin/wine|", result.stdout)
        self.assertIn(f"|{self.home}/.wine-mm6-proton|", result.stdout)

    def test_named_build_uses_its_own_prefix(self):
        result = self.launch("--proton", "Proton-GE Latest")
        self.assertIn("Proton-GE Latest/files/bin/wine|", result.stdout)
        self.assertIn(f"|{self.home}/.wine-mm6-proton-GE-Latest|", result.stdout)

    def test_unknown_build_is_an_error(self):
        result = self.launch("--proton", "Proton 10.0")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Proton 11.0", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_menu_picks_a_number_or_the_preferred_build(self):
        self.assertIn("Proton-GE Latest/", self.launch("--choose", answer="3\n").stdout)
        self.assertIn("Proton 11.0/", self.launch("--choose", answer="\n").stdout)

    def test_menu_rejects_invalid_numbers_and_asks_again(self):
        self.assertIn("Proton-GE Latest/", self.launch("--choose", answer="9\nx\n3\n").stdout)

    def test_explicit_wine_skips_the_menu(self):
        wine = self.home / "custom-wine"
        wine.write_text(FAKE_WINE)
        wine.chmod(0o755)
        result = self.launch(answer="", WINE=str(wine))
        self.assertIn(f"{wine}|{self.home}/.wine-mm6|", result.stdout)

    def test_wine_may_find_the_game_in_the_current_directory(self):
        result = self.launch("-nomovie", NoDefaultCurrentDirectoryInExePath="1")
        self.assertIn("MM6.exe -nomovie|unset", result.stdout)

    def test_gamescope_scales_the_native_desktop_to_fullscreen(self):
        gamescope = self.home / "bin/gamescope"
        # File capabilities make the real one drop LD_LIBRARY_PATH.
        gamescope.write_text(
            '#!/bin/sh\necho "gamescope $*"\nunset LD_LIBRARY_PATH\n'
            'while [ "$1" != -- ]; do shift; done\nshift\nexec "$@"\n'
        )
        gamescope.chmod(0o755)
        wine = self.home / STEAM / "steamapps/common/Proton 11.0/files/bin/wine"
        wine.write_text('#!/bin/sh\necho "libraries=$LD_LIBRARY_PATH $*"\n')
        result = self.launch("-nomovie", OPENMM_OG_DESKTOP="1920x1080", LD_LIBRARY_PATH="/game-libs")
        self.assertIn("gamescope -f -w 640 -h 480 ", result.stdout)
        game = result.stdout.splitlines()[-1]
        self.assertIn("/game-libs", game)
        self.assertIn("/desktop=MM6,640x480 MM6.exe -nomovie", game)


if __name__ == "__main__":
    unittest.main()
