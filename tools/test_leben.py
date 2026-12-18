# SPDX-License-Identifier: GPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Prüft die Daten des Straßenlebens unabhängig vom Renderer und ohne Netz."""

import json
import unittest
from pathlib import Path

import shapely as sh


def read(name):
    return json.loads(
        (Path(__file__).resolve().parents[1] / "assets" / name).read_bytes()
    )


class StreetLifeTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.city = read("13a.json")
        cls.route = sh.LineString(cls.city["route"])
        cls.road = sh.union_all(sh.polygons(cls.city["road"]))
        sh.prepare(cls.road)
        cls.walls = sh.STRtree([sh.Polygon(h["base"]) for h in cls.city["buildings"]])

    def pavement(self, line, margin=0.36):
        area = line.buffer(margin)
        self.assertFalse(self.road.intersects(area), f"Auf der Fahrbahn: {line}")
        self.assertFalse(
            len(self.walls.query(area, predicate="intersects")), f"Gebäude: {line}"
        )

    def test_waiting_positions_are_on_the_pavement_at_all_stops(self):
        stops = read("leben/wege.json")["platforms"]
        self.assertEqual(set(stops), set(self.city["names"]))
        for name, pos in zip(self.city["names"], self.city["stops"]):
            self.assertEqual(len(stops[name]), 4)
            for point in stops[name]:
                p = sh.Point(point)
                self.pavement(p)
                self.assertLess(p.distance(sh.Point(pos)), 18.0)

    def test_walking_people_and_dogs_keep_clear_of_walls_and_roads(self):
        paths = read("leben/wege.json")["paths"]
        dogs = 0
        for path in paths:
            dogs += path["dog"]
            self.pavement(sh.LineString(path["ends"]), 0.82 if path["dog"] else 0.39)
        self.assertGreater(dogs, 5)
        segments = [self.route.project(sh.Point(p)) for p in self.city["stops"]]
        for a, b in zip(segments, segments[1:]):
            self.assertTrue(
                any(
                    a < self.route.project(sh.LineString(path["ends"]).centroid) < b
                    for path in paths
                ),
                f"Keine Fußgänger zwischen {a} und {b}",
            )

    def test_lights_and_pedestrian_crossings(self):
        for j in read("leben/knoten.json"):
            self.pavement(sh.Point(j["pole"]), 0.27)
            for p in j["walk"]:
                self.pavement(sh.Point(p))
            crossing = sh.LineString(j["walk"])
            self.assertTrue(crossing.intersects(self.route))
            self.assertFalse(
                len(self.walls.query(crossing.buffer(0.35), predicate="intersects"))
            )
            if j["cross"]:
                axis = sh.LineString(j["cross"])
                self.assertTrue(self.road.contains(axis.buffer(0.93)))
                self.assertGreater(axis.distance(crossing), 3.0)


if __name__ == "__main__":
    unittest.main()
