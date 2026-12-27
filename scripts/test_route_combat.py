"""Combat timing and independent actor-table checks for the native route probe."""
from pathlib import Path
from struct import pack_into
import tempfile
import unittest
import zlib

from route_combat import compare_exit, roster


class Encounter(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name) / "route.mm6"

    def test_native_count_cannot_consume_the_trailer(self):
        data = bytearray(883 + 4 + 548 + 60)
        data[887 + 52] = 76
        for count in (1, 2):
            pack_into("<I", data, 883, count)
            raw = bytes(8) + zlib.compress(data)
            directory = bytearray(320)
            directory[:8] = b"LOD\0MMVI"
            pack_into("<16sII4xH", directory, 256, b"root", 288, 32+len(raw), 1)
            pack_into("<16sII", directory, 288, b"D01.DLV", 32, len(raw))
            self.path.write_bytes(directory + raw)
            if count == 1:
                self.assertEqual(roster(self.path, "d01.blv")[0][52], 76)
            else:
                with self.assertRaisesRegex(ValueError, "actor table"):
                    roster(self.path, "d01.blv")

    def test_exit_pairs_nearest_tick_after_placed_slots(self):
        self.path.write_text("TRACE party 120 [4, 3, 2, 1]\nTRACE party 124 [4, 3, 1, 1]\n"
                             "TRACE enemy 124 0 3 4 5 Aggro 234 21\n")
        monster = bytearray(548)
        monster[52] = monster[118] = 136
        pack_into("<i", monster, 108, 234)
        rows = [bytes(548), monster]
        party = {"members": [{"hp": 4}] * 4}
        result = compare_exit(self.path, 123, party, party, rows, rows)
        self.assertEqual(result["tick_error"], 1)
        self.assertEqual(result["nearby"][0]["slot"], 1)
        self.assertEqual(result["nearby"][0]["original"]["recovery"], 234)
        with self.assertRaisesRegex(ValueError, "eight ticks"):
            compare_exit(self.path, 150, party, party, rows, rows)
