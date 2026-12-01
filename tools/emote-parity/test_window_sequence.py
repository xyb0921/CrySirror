import unittest

import numpy as np

from window_sequence import chronological_matches


class SequenceTests(unittest.TestCase):
    def test_independent_minima_would_reverse_the_recording(self):
        cost = np.array([[9, 4, 0], [9, 0, 8], [9, 9, 0]])
        self.assertEqual(chronological_matches(cost), [1, 1, 2])
