"""Visual route captures must leave desktop audio alone."""
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


class CaptureAudio(unittest.TestCase):
    def test_only_sway_starts_and_audio_cannot_fall_back_to_hardware(self):
        import route_live

        inherited = dict(PIPEWIRE_RUNTIME_DIR="/run/host", PIPEWIRE_REMOTE="host",
                         PULSE_SERVER="unix:/run/host/pulse/native", ALSA_CONFIG_PATH="/etc/asound.conf")
        with tempfile.TemporaryDirectory() as logs, patch.dict(os.environ, inherited), \
                patch.object(route_live, "process") as process, patch.object(Path, "is_socket", return_value=True), \
                patch.object(Path, "read_text", return_value=":1234\nwayland-test\n"), \
                patch.object(Path, "exists", return_value=True):
            with route_live.desktop(Path(logs), "pixman") as env:
                process.assert_called_once()
                self.assertEqual(process.call_args.args[0][0], "sway")
                runtime = env["XDG_RUNTIME_DIR"]
                self.assertEqual(env["PIPEWIRE_RUNTIME_DIR"], runtime)
                self.assertEqual(env["PIPEWIRE_REMOTE"], "pipewire-0")
                self.assertEqual(env["PULSE_SERVER"], f"unix:{runtime}/pulse/native")
                self.assertEqual(env["ALSA_CONFIG_PATH"], os.devnull)
            self.assertEqual(os.environ["PULSE_SERVER"], inherited["PULSE_SERVER"])
