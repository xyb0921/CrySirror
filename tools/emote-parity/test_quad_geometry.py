import unittest

import numpy as np

from d3d9_geometry import quad_affine_bound


class QuadGeometryTests(unittest.TestCase):
    def test_reordered_quad_and_subdivided_plane(self):
        quad = np.array([[1, 1], [0, 0], [0, 1], [1, 0]], dtype=float)
        dense = np.vstack((quad, [[0.5, 0.5]]))
        transform = np.array([[5, -2], [3, 4]])
        quad_xy = quad @ transform + [12, 16]
        dense_xy = dense @ transform + [12, 16]
        self.assertAlmostEqual(quad_affine_bound(quad, quad_xy, dense, dense_xy), 0)
        dense_xy[-1] += [3, 4]
        self.assertAlmostEqual(quad_affine_bound(dense, dense_xy, quad, quad_xy), 5)

    def test_non_rectangular_quad_has_no_bound(self):
        quad = np.array([[0, 0], [1, 0], [0, 1], [0.9, 1]])
        dense = np.vstack((quad, [[0.5, 0.5]]))
        self.assertIsNone(quad_affine_bound(quad, quad, dense, dense))
