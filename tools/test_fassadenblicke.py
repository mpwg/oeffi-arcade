# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Prüft die Blickrichtungen von der Straße zur Fassade in Spielkoordinaten."""

import unittest

from shapely import STRtree, box

from fassadenblicke import candidates, fronts


class Sicht(unittest.TestCase):
    def test_sections_include_unmarked_portals_in_offsets(self):
        row = {"edge": [[0, 0], [8, 0]], "units": [
            {"until": .25},
            {"until": 1, "shop": {"name": "Lokal"}, "source": "n"},
        ]}
        [front] = fronts([row])
        self.assertEqual(list(front.start), [2, 0])
        self.assertEqual(list(front.end), [8, 0])
        self.assertEqual(front.name, "Lokal")

    def test_front_faces_the_street_and_bearing_points_north(self):
        hits = candidates([-3, 0], [3, 0], [[0, -4], [6, 8], [0, 9]], STRtree([]))
        self.assertEqual([hit.index for hit in hits], [2, 1])
        self.assertEqual(hits[0].bearing, 0)
        self.assertAlmostEqual(hits[1].distance, 10)
        self.assertAlmostEqual(hits[1].angle, 36.87, places=2)

    def test_looking_east_and_occluded_by_a_neighbour(self):
        hits = candidates([0, -3], [0, 3], [[-10, 0], [-4, 0], [2, 0]],
                          STRtree([box(-8, -1, -6, 1), box(0, -3, 10, 3)]))
        self.assertEqual([hit.index for hit in hits], [1])
        self.assertEqual(hits[0].bearing, 90)

    def test_views_are_separated_and_far_or_grazing_views_discarded(self):
        hits = candidates([-1, 0], [1, 0], [[0, 8], [0, 8.5], [0, 55], [25, 1]], STRtree([]))
        self.assertEqual([hit.index for hit in hits], [0])


if __name__ == "__main__":
    unittest.main()
