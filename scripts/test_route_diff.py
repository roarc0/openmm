"""Route completeness, strict comparisons and input safety."""
import json
from pathlib import Path
import tempfile
import unittest

from route_diff import ROUTE, report
from test_route_state import archive


class PairedRoute(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.a, self.b, self.out = (self.root / name for name in ("a", "b", "out"))
        for directory in (self.a, self.b):
            directory.mkdir()
            for stage, name in ROUTE.items():
                data = archive(bytearray(64720))
                start = 288 + 96 + 20
                data[start:start + len(name)] = name.encode()
                (directory / f"{stage}.mm6").write_bytes(data)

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
