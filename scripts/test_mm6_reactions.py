import struct
import unittest

from mm6_reactions import check, compare, direct_calls, ledger, trace


class ReactionAudit(unittest.TestCase):
    def test_signed_calls_and_truncated_tail(self):
        start = 0x488D00
        code = b"".join(b"\xe8" + struct.pack("<i", target - start - offset)
                        for offset, target in [(5, 0x488CA0), (10, 0x488F50), (15, 0x488CA1)])
        self.assertEqual(list(direct_calls(code + b"\xe8", start)),
                         [(start, "animation"), (start + 5, "face")])

    def test_each_call_has_one_matching_entry(self):
        row = "face | A B | dynamic | Code | EVT | dispatch"
        sites = ledger(row)
        check(sites, {10: "face", 11: "face"})
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            ledger(row + "\n" + row)
        for actual in [{10: "face"}, {10: "face", 11: "animation"}, {10: "face", 11: "face", 12: "face"}]:
            with self.assertRaisesRegex(ValueError, "ledger sites"):
                check(sites, actual)

    def test_compare_order_speaker_kind_and_repeats(self):
        native = trace(["VI animation 2 50", "noise", "VI face 0 46"], True)
        engine = trace(["DEBUG portrait 2 Animation(50) speech None",
                        "portrait 0 Expression(46) speech None"], False)
        self.assertEqual(compare(native, engine), 2)
        for other in [engine[::-1], engine[:1], engine + engine, [("animation", 1, 50), engine[1]],
                      [engine[0], ("animation", 0, 46)]]:
            with self.assertRaisesRegex(ValueError, "Request"):
                compare(native, other)
        with self.assertRaisesRegex(ValueError, "positive control"):
            compare([], [])
