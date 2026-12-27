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
