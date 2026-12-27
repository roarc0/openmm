"""Run with python3 -B -m unittest discover -s scripts -p test_route_pixels.py."""
import json
from pathlib import Path
import tempfile
import unittest

from PIL import Image

import mm6_review
import route_pixels


class RoutePixels(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.original, self.openmm, self.diff = (
            Path(directory.name) / f"{stem}.png" for stem in ("mm6", "openmm", "diff")
        )
        self.frame = Image.new("RGB", (640, 480))
        self.frame.putpixel((0, 0), (5, 6, 7))
        self.frame.save(self.original)

    def test_scene_edges_and_hud_are_disjoint_at_different_scales(self):
        frame = self.frame.copy()
        for point in [(7, 8), (8, 8), (467, 351), (468, 351), (467, 352)]:
            frame.putpixel(point, (0, 9, 0))
        frame.putpixel((200, 200), (0, 0, 8))
        frame.resize((1280, 960), Image.Resampling.NEAREST).save(self.openmm)
        metrics = route_pixels.compare(self.original, self.openmm, self.diff, tolerance=8)
        json.dumps(metrics)
        self.assertEqual(metrics["scene"]["region_xyxy"], mm6_review.REGIONS["Scene"])
        self.assertEqual(metrics["changed_pixels"], 5)
        self.assertEqual(metrics["scene"]["changed_pixels"], 2)
        self.assertEqual(metrics["hud"]["changed_pixels"], 3)
        self.assertAlmostEqual(metrics["scene"]["changed_percent"], 200 / (460 * 344))
        self.assertAlmostEqual(metrics["hud"]["changed_percent"], 300 / (640 * 480 - 460 * 344))
        with Image.open(self.diff) as heat:
            self.assertEqual(heat.size, self.frame.size)
            self.assertEqual(heat.getpixel((468, 351)), (255, 9, 0))
            self.assertEqual(heat.getpixel((200, 200)), (0, 0, 0))

    def test_identical_frame_and_preservation_of_existing_files(self):
        self.frame.save(self.openmm)
        metrics = route_pixels.compare(self.original, self.openmm, self.diff)
        self.assertEqual(metrics["changed_pixels"], 0)
        self.assertIsNone(metrics["hud"]["changed_bounds_xyxy"])
        with self.assertRaises(FileExistsError):
            route_pixels.compare(self.original, self.openmm, self.original)

    def test_uniform_capture_cannot_give_a_false_pass(self):
        Image.new("RGB", self.frame.size).save(self.openmm)
        with self.assertRaisesRegex(ValueError, "uniform"):
            route_pixels.compare(self.openmm, self.openmm, self.diff)
        self.assertFalse(self.diff.exists())
