"""Run with python3 -B -m unittest discover -s scripts -p test_visual.py."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image

import visual


class FrameComparison(unittest.TestCase):
    def test_scales_and_locates_threshold_crossings_in_mm6_coordinates(self):
        frame = Image.new("RGB", visual.SIZE)
        other = frame.copy()
        other.putpixel((10, 6), (0, 0, 9))
        other.putpixel((11, 6), (0, 8, 0))
        other.putpixel((12, 6), (255, 0, 0))
        metrics, heat = visual.compare(
            frame, other.resize((1280, 960), Image.Resampling.NEAREST),
            visual.rectangle("10,6,2,1"), 8,
        )
        self.assertEqual(metrics["changed_percent"], 50)
        self.assertEqual(metrics["changed_bounds_xyxy"], [10, 6, 11, 7])
        self.assertEqual(heat.getpixel((0, 0)), (255, 9, 0))
        self.assertEqual(heat.getpixel((1, 0)), (0, 0, 0))

    def test_bad_crop_does_not_pad_with_black(self):
        with self.assertRaises(ValueError):
            visual.crop(Image.new("RGB", (10, 20)), visual.rectangle("1,1,10,20"))

    def test_live_pair_shares_one_capture_and_preserves_output(self):
        desktop = Image.new("RGB", (8, 2))
        desktop.paste("white", (4, 0, 6, 2))
        with tempfile.TemporaryDirectory() as tmp, redirect_stdout(StringIO()):
            out = Path(tmp) / "results"
            argv = ["visual.py", "screen:0,0,2,2", "screen:4,0,2,2",
                    "--out", str(out), "--max-changed", "2"]
            with patch("sys.argv", argv), patch.object(visual.ImageGrab, "grab", return_value=desktop) as grab:
                self.assertEqual(visual.main(), 1)
                with redirect_stderr(StringIO()), self.assertRaises(SystemExit):
                    visual.main()
                grab.assert_called_once_with()
            with Image.open(out / "original.png") as original:
                self.assertEqual(original.size, (2, 2))
            self.assertEqual(json.loads((out / "metrics.json").read_text())["changed_percent"], 100)
            with patch("sys.argv", ["visual.py", str(out / "original.png"), str(out / "original.png"),
                                    "--out", str(out / "repeat"), "--max-changed", "0"]):
                self.assertEqual(visual.main(), 0)
