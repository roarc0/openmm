"""Route completeness, strict comparisons and input safety."""
import json
from pathlib import Path
import tempfile
import unittest
from struct import pack_into

from route_diff import ROUTE, TEMPLE_ROUTE, check_temple, report
from test_route_state import archive


class PairedRoute(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.a, self.b, self.out = (self.root / name for name in ("a", "b", "out"))
        for directory in (self.a, self.b):
            directory.mkdir()
            for stage, name in TEMPLE_ROUTE.items():
                data = archive(bytearray(64720))
                start = 288 + 96 + 20
                data[start:start + len(name)] = name.encode()
                (directory / f"{stage}.mm6").write_bytes(data)

    def test_temple_route_checks_proof_and_return_maps(self):
        rows = report(self.a, self.b, self.out, 0, route=TEMPLE_ROUTE)
        self.assertEqual([row["stage"] for row in rows][-4:],
                         ["abandoned-temple", "spider-proof", "buford-reward", "castle-ironfist"])
        (self.a / "spider-proof.mm6").write_bytes((self.a / "abandoned-temple.mm6").read_bytes())
        with self.assertRaisesRegex(ValueError, "expected oute3"):
            report(self.a, self.b, self.out, 0, route=TEMPLE_ROUTE)

    def test_native_temple_rewards_require_all_four_members(self):
        for stage in ("abandoned-temple", "spider-proof", "buford-reward"):
            path = self.a / f"{stage}.mm6"
            data = bytearray(path.read_bytes())
            party = memoryview(data)[-64720:]
            rewarded = stage == "buford-reward"
            if not rewarded:
                party[0xFD + 130 // 8] |= 0x20
            if stage == "spider-proof":
                pack_into("<I", party, 0x2C4 + 0x144, 481)
            if rewarded:
                pack_into("<i", party, 0xE0, 1000)
            for i in range(4):
                member = 0x2C4 + i * 0x161C
                party[member + 0x7F + 53 // 8] |= 0x04
                if rewarded:
                    party[member + 0x7F + 42 // 8] |= 0x20
                    pack_into("<q", party, member + 0x1420, 3000)
            path.write_bytes(data)
        check_temple(self.a)
        reward = self.a / "buford-reward.mm6"
        damaged = bytearray(reward.read_bytes())
        pack_into("<q", damaged, -64720 + 0x2C4 + 3 * 0x161C + 0x1420, 2999)
        reward.write_bytes(damaged)
        with self.assertRaisesRegex(ValueError, "3000 XP"):
            check_temple(self.a)

    def test_exact_delta_and_no_overwrite(self):
        file = self.b / "vault-code.mm6"
        data = bytearray(file.read_bytes())
        data[-64720 + 224] = 17
        file.write_bytes(data)
        report(self.a, self.b, self.out, 0)
        rows = json.loads((self.out / "report.json").read_text())["checkpoints"]
        self.assertEqual([row["stage"] for row in rows], list(ROUTE))
        page = (self.out / "index.html").read_text()
        self.assertIn("<td>gold</td>", page)
        self.assertEqual(page.count("<section id="), len(ROUTE))
        self.assertEqual([d for row in rows for d in row["differences"]],
                         [{"field": "gold", "original": 0, "openmm": 17}])
        with self.assertRaises(FileExistsError):
            report(self.a, self.b, self.out, 0)

    def test_mixed_maps_and_incomplete_pairs_are_errors(self):
        (self.a / "castle-ironfist.mm6").write_bytes((self.a / "goblinwatch.mm6").read_bytes())
        with self.assertRaisesRegex(ValueError, "expected outd3"):
            report(self.a, self.b, self.out, 0)
        (self.b / "janice-key.png").touch()
        with self.assertRaisesRegex(ValueError, "both frames"):
            report(self.a, self.b, self.out, 0)
        self.assertFalse(self.out.exists())
