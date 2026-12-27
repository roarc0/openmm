"""Run with python3 -B -m unittest discover -s scripts -p test_route_state.py."""
from pathlib import Path
from struct import pack_into
import tempfile
import unittest

import route_state


def archive(party, version=b"MMVI"):
    """Build raw LOD records without any engine or installed game assets."""
    index = bytearray(288 + 3 * 32)
    index[:4] = b"LOD\0"
    index[4:4 + len(version)] = version
    pack_into("<I8xH", index, 272, 288, 3)
    pack_into("<16sII", index, 288, b"HEADER.BIN\0\xff", 96, 100)
    pack_into("<16sII", index, 320, b"header.bin", 196, 100)
    pack_into("<16sII", index, 352, b"party.bin", 296, len(party))
    headers = bytearray(200)
    headers[20:27] = b"D01.BLV"
    headers[120:129] = b"outd3.odm"
    return index + headers + party


class Checkpoint(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.path = Path(tmp.name) / "route.mm6"
        self.party = bytearray(64720)

    def read(self, data):
        self.path.write_bytes(data)
        return route_state.read_save(self.path)

    def test_native_offsets_and_clock(self):
        pack_into("<5i", self.party, 40, -100, 4, -7, -1, 23)
        pack_into("<6I", self.party, 160, 1165, 1, 0, 0, 1, 30)
        pack_into("<i", self.party, 188, 12)
        pack_into("<3i", self.party, 224, 123, 80, 2)
        self.party[253] = 0x81
        self.party[316] = 1
        self.party[317] = 128
        char = 708 + 3 * 5660
        pack_into("<3i4xq", self.party, char + 0x1410, 1, -3, 10, 2**40)
        pack_into("<Q", self.party, char + 0x1380 + 48, 1)
        self.party[char + 0x7F] = 64
        state = self.read(archive(self.party))
        self.assertEqual(state["map"], "d01.blv")
        self.assertEqual(state["position"], [-100, 4, -7])
        self.assertEqual((state["yaw"], state["pitch"]), (2047, 23))
        self.assertEqual(state["ticks"], (28 * 1440 + 90) * 256)
        self.assertEqual((state["food"], state["gold"], state["bank_gold"]), (12, 123, 80))
        self.assertEqual(state["quest_bits"], [0, 7, 511])
        self.assertEqual(state["autonotes"], [1])
        member = state["members"][3]
        self.assertEqual((member["xp"], member["hp"], member["sp"]), (2**40, -3, 10))
        self.assertEqual(member["conditions"], [6])
        self.assertEqual(member["awards"], [1])
        pack_into("<Q", self.party, 152, 1001)
        self.assertEqual(self.read(archive(self.party, b"GameMMVI"))["ticks"], 1001)

    def test_beacons_keep_signed_pitch_and_exact_expiry_per_slot(self):
        # Last slot of the second member. Leave a stale pose in an empty slot.
        base = 0x2C4 + 0x161C + 0x158C
        pack_into("<h", self.party, base + 22, 36)
        slot = base + 4 * 28
        pack_into("<Q3i2h2xH", self.party, slot, 2**35 + 17, -55, 95, -3, 512, -150, 17)
        original = self.read(archive(self.party))
        self.assertEqual(original["members"][0]["beacons"], {})
        self.assertEqual(original["members"][1]["beacons"], {
            "slot5": {"expiry_ticks": 2**35 + 17, "position": [-55, 95, -3],
                      "yaw": 512, "pitch": -150, "map_index": 17},
        })
        pack_into("<h", self.party, slot + 22, 0)
        self.assertEqual(route_state.compare(original, self.read(archive(self.party))), [
            {"field": "members[1].beacons.slot5.pitch", "original": -150, "openmm": 0}
        ])

    def test_item_ownership_is_independent_of_allocation(self):
        items = 708 + 324
        links = 708 + 5160
        pack_into("<I", self.party, items, 544)
        pack_into("<I", self.party, items + 28, 65)
        pack_into("<I", self.party, links + 4, 2)
        original = self.read(archive(self.party))
        pack_into("<I", self.party, items, 65)
        pack_into("<I", self.party, items + 28, 544)
        pack_into("<I", self.party, links + 4, 1)
        changed = route_state.compare(original, self.read(archive(self.party)))
        self.assertEqual(changed, [])
        pack_into("<I", self.party, items + 56, 544)
        pack_into("<I", self.party, links + 4, 0)
        changed = route_state.compare(original, self.read(archive(self.party)))
        self.assertEqual(changed[-1]["field"], "members[0].items.main_hand")
        self.assertEqual(changed[:-1], [
            {"field": "members[0].equipment.main_hand", "original": 65, "openmm": None},
            {"field": "members[0].inventory", "original": [65, 544], "openmm": [65, 544, 544]},
        ])

    def test_pack_links_and_modifiers_survive_reordering(self):
        base = 708 + 0x144
        grid = 708 + 0x105C
        pack_into("<6I", self.party, base, 99, 2, 4, 7, 21, 1)
        pack_into("<ii", self.party, grid + 4, 1, -2)
        original = self.read(archive(self.party))
        self.assertEqual(original["members"][0]["items"]["cell1"]["also_occupies"], [2])
        self.party[base + 28:base + 56] = self.party[base:base + 28]
        self.party[base:base + 28] = bytes(28)
        pack_into("<i", self.party, grid + 4, 2)
        self.assertFalse(route_state.compare(original, self.read(archive(self.party))))
        pack_into("<II", self.party, base + 28 + 12, 8, 20)
        changes = route_state.compare(original, self.read(archive(self.party)))
        self.assertEqual([d["field"] for d in changes],
                         ["members[0].items.cell1.charges", "members[0].items.cell1.special"])
        for bad in (-999, -3, 1, 139):
            pack_into("<i", self.party, grid + 8, bad)
            with self.assertRaises(ValueError):
                self.read(archive(self.party))

    def test_reject_invalid_or_incomplete_lods(self):
        for data in [b"", archive(self.party, b"MMVII"), archive(self.party)[:-1],
                     archive(self.party[:-1])]:
            with self.assertRaises(ValueError):
                self.read(data)


class SaveDiffCommand(unittest.TestCase):
    def test_strict_diff_is_read_only_and_reports_fields(self):
        import json
        import subprocess
        import sys

        with tempfile.TemporaryDirectory() as tmp:
            left, right = Path(tmp) / "original.mm6", Path(tmp) / "openmm.mm6"
            party = bytearray(64720)
            original = archive(party)
            pack_into("<i", party, 224, 25)
            changed = archive(party)
            left.write_bytes(original)
            right.write_bytes(changed)
            command = [sys.executable, "-B", route_state.__file__, str(left), str(right), "--strict"]
            run = subprocess.run(command, capture_output=True, text=True)
            self.assertEqual(run.returncode, 1, run.stderr)
            self.assertEqual(json.loads(run.stdout), [{"field": "gold", "original": 0, "openmm": 25}])
            self.assertEqual((left.read_bytes(), right.read_bytes()), (original, changed))
            right.write_bytes(original)
            self.assertEqual(subprocess.check_output(command, text=True).strip(), "[]")
            right.write_bytes(b"bad")
            self.assertEqual(subprocess.run(command, capture_output=True).returncode, 2)
