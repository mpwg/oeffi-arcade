# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Prüft die Daten so, wie die Spielwelt sie erhält, ohne Internetzugriff."""

import json
import unittest
from math import hypot
from pathlib import Path

import numpy as np
from shapely import (
    LineString,
    Point,
    Polygon,
    get_coordinates,
    polygons,
    prepare,
    union_all,
    within,
)


def bus_envelope(track):
    def unit(v):
        return v / hypot(*v)

    def corners(a, direction, front, rear):
        dx, dz = direction
        edge = np.array([-dz, dx]) * 1.275
        return [
            a + l * direction + s * edge
            for l, s in [(front, -1), (front, 1), (-rear, 1), (-rear, -1)]
        ]

    axle = np.array(track.coords[0])
    cab = trailer = unit(np.array(track.coords[1]) - axle)
    link = axle - 7.4 * cab
    frames = []
    ds = np.arange(0, track.length, 0.2)
    for position in get_coordinates(track.interpolate(ds)):
        cab = unit(5.9 * cab + (position - axle))
        axle = position
        new_link = axle - 7.4 * cab
        trailer = unit(4.5 * trailer + (new_link - link))
        link = new_link
        frames.append(corners(axle, cab, 2.7, 7.4) + corners(link, trailer, 0, 7.9))
    return np.array(frames), ds


class MapTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.city = json.loads(
            (Path(__file__).resolve().parents[1] / "assets/wien.json").read_text()
        )

    def building_at(self, x, z):
        return next(
            b
            for b in self.city["buildings"]
            if Polygon(b["base"]).contains(Point(x, z))
        )

    def test_neubaugasse_36_and_38_keep_their_distinct_floor_counts(self):
        # GEBAEUDEINFOOGD 011660 und 011661. Für 38 weicht der Bezug
        # Z89516 am tatsächlichen Straßenbaukörper vom Adresscode ab.
        for x, z, floors in [(11.37, 14.79, 6), (10.23, -11.87, 5)]:
            house = self.building_at(x, z)
            self.assertEqual(house.get("year"), 1912)
            self.assertEqual(house.get("floors"), floors)
            self.assertFalse(house.get("modern"))

    def test_postwar_period_does_not_invent_an_exact_year(self):
        # Westbahnstraße 1, drei Adresspunkte mit der Angabe „nach 1945“.
        house = self.building_at(-20.74, -27.89)
        self.assertTrue(house.get("modern"))
        self.assertNotIn("year", house)
        self.assertEqual(house.get("floors"), 6)

    def test_kaunitzgasse_1_preserves_known_data_across_incomplete_addresses(self):
        house = self.building_at(388.17, 436.42)
        self.assertEqual(house.get("year"), 1983)
        self.assertEqual(house.get("floors"), 7)
        self.assertTrue(house.get("modern"))

    def test_split_courtyards_keep_simple_rings_after_rounding(self):
        for building in self.city["buildings"]:
            self.assertTrue(Polygon(building["base"]).is_valid, building["base"])

    def test_articulated_bus_stays_on_road_through_both_turns(self):
        road = union_all(polygons(self.city["road"]))
        prepare(road)
        frames, distances = bus_envelope(LineString(self.city["route"]))
        bodies = polygons(frames.reshape(-1, 2, 4, 2))
        outside = ~within(bodies, road).all(axis=1)
        self.assertFalse(
            outside.any(), f"Bordsteinberührung bei {distances[outside][:6]} m"
        )

    def test_sightlines_continue_past_the_two_turn_barriers(self):
        # Blick aus dem Bus in die abzweigenden Straßen hinter den Sperren.
        roads = union_all(polygons(self.city["road"]))
        for x, z in [(161, 498), (204, 556), (515, 400), (365, 615)]:
            self.assertTrue(roads.contains(Point(x, z)), (x, z))
        for x, z in [(148, 500), (516, 385)]:
            self.assertGreater(self.building_at(x, z)["height"], 2)

    def test_real_roof_of_neubaugasse_at_first_stop(self):
        # Baukörper 011830. DGM 46,1 m, Traufe 67,8 m, First rund 72 m.
        front = next(
            b
            for b in self.city["buildings"]
            if Polygon(b["base"]).contains(Point(-8, 8))
        )
        self.assertAlmostEqual(front["height"], 21.7, places=1)
        self.assertAlmostEqual(front["roof"], 4.2, delta=0.6)

    def test_building_courtyards_are_open(self):
        # Hof von 011660 mit rund 111 m², direkt östlich der ersten Haltestelle.
        self.assertFalse(
            any(
                Polygon(b["base"]).contains(Point(25.08, 16.58))
                for b in self.city["buildings"]
            )
        )

    def test_adjoining_taller_roof_is_not_inherited_by_the_lower_annex(self):
        # 010514 enthält mehrere Baukörper. Der niedrige Anbau endet bei
        # 39,492 m über Wiener Null, das angrenzende Dach bei über 50 m.
        annex = next(
            b
            for b in self.city["buildings"]
            if Polygon(b["base"]).contains(Point(358.18, 360.07))
        )
        self.assertAlmostEqual(annex["height"] + annex["roof"], 4.19, delta=0.25)


if __name__ == "__main__":
    unittest.main()
