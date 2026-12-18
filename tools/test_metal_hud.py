# SPDX-License-Identifier: AGPL-3.0-or-later
import contextlib
import io
import unittest

from metal_hud import intervals, report


class MetalHUD(unittest.TestCase):
    def test_present_and_gpu_times_are_separate(self):
        samples = ["Text", "App metal-HUD: 2,100,200,8.33,4.0,16.67,9.0"]
        self.assertEqual(list(intervals(samples)), [(8.33, 4), (16.67, 9)])

    def test_truncated_logs_are_rejected(self):
        with self.assertRaises(ValueError):
            report(["metal-HUD: 1,100,200,8.33,4"])
        with self.assertRaises(ValueError):
            list(intervals(["metal-HUD: 1,100,200,8.33"]))

    def test_a_single_slow_section_fails_the_drive(self):
        def drive(slow):
            for i in range(452):
                pairs = "20,5," * 50 if i in slow else "10,5," * 100
                yield f"metal-HUD: {i+1},100,200,{pairs[:-1]}"

        with contextlib.redirect_stdout(io.StringIO()):
            self.assertTrue(report(drive(range(29))))
            self.assertFalse(report(drive(range(190, 195))))


if __name__ == "__main__":
    unittest.main()
