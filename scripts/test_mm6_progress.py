"""Checks for the MM6 evidence ledger."""
import unittest

import mm6_progress as progress


class ProgressTests(unittest.TestCase):
    def test_tracker_and_evidence_links(self):
        areas, cases = progress.read_cases()
        self.assertIn("START", areas)
        self.assertNotIn("VII", areas)
        self.assertNotIn("VIII", areas)
        self.assertIn("START-01", cases)

    def test_only_exact_passing_names_count(self):
        log = "test a::example ... ok\ntest result: ok. 1 passed"
        progress.check_log(log, {"example"})
        for invalid in [log.replace("example", "example_more"), log.replace("... ok", "... ignored"),
                        log + "\ntest b::example ... ok", log + "\ntest result: FAILED", ""]:
            with self.assertRaises(ValueError):
                progress.check_log(invalid, {"example"})

    def test_fixed_scorecard(self):
        sections = progress.mm6_scorecard.scorecard(progress.DOCS / "mm6")
        for group, count in [("Playability", 128), ("Integrated checks (subset)", 16),
                             ("Journal", 52), ("Maps", 67), ("Spells", 99)]:
            self.assertEqual(len(sections[group]), count)
        self.assertTrue(all(key.endswith("8") for key, *_ in sections["Integrated checks (subset)"]))

    def test_rejects_missing_or_double_counted_checks(self):
        text = (progress.DOCS / "mm6/acceptance.md").read_text()
        names = [name for _, _, name in progress.mm6_scorecard.checklist(text)["A"][1] if name != "-"]
        for invalid in [text.replace("A1 |", "A2 |"), text.replace("P8 |", "removed |"),
                        text.replace(names[1], names[0])]:
            with self.assertRaises(ValueError):
                progress.mm6_scorecard.checklist(invalid)
