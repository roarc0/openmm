"""Regression cases for the offline Classic review."""
import json
from pathlib import Path
import tempfile
import unittest

from PIL import Image

import mm6_review as review


class ReviewTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for side in ("original", "openmm"):
            (self.root / side).mkdir()
        self.out = self.root / "review"

    def test_incomplete_pairs_do_not_create_output(self):
        with self.assertRaisesRegex(ValueError, "matching PNGs"):
            review.review(self.root, self.out)
        (self.root / "openmm/only.png").touch()
        with self.assertRaisesRegex(ValueError, "Unpaired"):
            review.review(self.root, self.out)
        self.assertFalse(self.out.exists())

    def test_crop_and_threshold_and_escaped_labels(self):
        name = "panel<1>.png"
        original = Image.new("RGB", (800, 480), "white")
        original.save(self.root / "original" / name)
        with self.assertRaisesRegex(ValueError, "crop"):
            review.frame(self.root / "original" / name, None)
        candidate = Image.new("RGB", (640, 480), "white")
        candidate.putpixel((8, 8), (247, 255, 255))
        candidate.putpixel((9, 8), (0, 0, 0))
        candidate.save(self.root / "openmm" / name)
        review.review(self.root, self.out, regions={"<widget>": (8, 8, 10, 9)},
                      crops=((80, 0, 720, 480), None))
        stats = json.loads((self.out / "metrics.json").read_text())[name]["<widget>"]
        self.assertEqual(stats["changed_percent"], 50)
        self.assertEqual(stats["changed_bounds_xyxy"], [9, 8, 10, 9])
        self.assertEqual(stats["mean_luma"][0], 255)
        html = (self.out / "index.html").read_text()
        self.assertIn("panel&lt;1&gt;", html)
        self.assertIn("&lt;widget&gt;", html)
        self.assertTrue((self.out / "0-heat.png").is_file())
        with self.assertRaises(FileExistsError):
            review.review(self.root, self.out)
