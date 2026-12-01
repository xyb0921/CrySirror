import unittest

from compare import trace_clock


class ClockTests(unittest.TestCase):
    def test_recorded_updates_preserve_zero_duration_and_stage_boundaries(self):
        steps = [{"frames": 2}, {"frames": 0}, {"frames": 2}]
        timestamps = [0, 17, 17, 267, 283]
        time_ms = trace_clock({"steps": steps, "update_times_ms": timestamps})
        self.assertEqual([time_ms(tick) for tick in range(5)], timestamps)
        self.assertEqual(trace_clock({"steps": steps})(3), 50)
        self.assertEqual(trace_clock({"steps": steps, "tick_ms": 24})(3), 72)

    def test_invalid_recordings_do_not_fall_back_to_the_fixed_clock(self):
        steps = [{"frames": 2}]
        for timestamps in ([], [1, 10, 11], [0, 1], [0, 3, 2], [0, 2.0, 3],
                           [0, True, 2], [0, 1, 2**31 + 1]):
            with self.subTest(timestamps=timestamps), self.assertRaises(ValueError):
                trace_clock({"steps": steps, "update_times_ms": timestamps})
        with self.assertRaises(ValueError):
            trace_clock({"steps": steps, "tick_ms": 17, "update_times_ms": [0, 17, 34]})
