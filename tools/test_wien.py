# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Prüft die Daten so, wie die Spielwelt sie erhält, ohne Internetzugriff."""

import json
import unittest
from pathlib import Path

from schleppkurve import bus_envelope
from shapely import (
    LineString,
    Point,
    Polygon,
    STRtree,
    polygons,
    prepare,
    union_all,
    within,
)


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


class DonaustadtTest(unittest.TestCase):
    def test_88b_to_wegmayersiedlung(self):
        self.check_88b("88b", 12, "Seestadt", "Eßling, Wegmayersiedlung", 7)

    def test_88b_to_seestadt(self):
        self.check_88b("88b-r", 13, "Eßling, Wegmayersiedlung", "Seestadt", 6)

    def check_88b(self, route, count, start, end, bends):
        import shapely as sh

        assets = Path(__file__).resolve().parents[1] / "assets"
        data = json.loads((assets / f"{route}.json").read_text())
        fixtures = json.loads((assets / f"{route}-stationen.json").read_text())
        parks = json.loads((assets / f"{route}-gruen.json").read_text())
        line = LineString(data["route"])
        self.assertEqual(len(data["names"]), count)
        self.assertEqual(data["names"][0], start)
        self.assertEqual(data["names"][-1], end)
        self.assertEqual(len(data["bends"]), bends)
        self.assertGreater(sum("survey" in b for b in data["buildings"]), 250)
        road = union_all(polygons(data["road"]))
        prepare(road)
        frames, distances = bus_envelope(line)
        bodies = polygons(frames.reshape(-1, 2, 4, 2))
        outside = ~sh.contains(road, bodies).all(axis=1)
        self.assertFalse(outside.any(), distances[outside][:6])
        self.assertTrue(
            line.disjoint(union_all(polygons(parks["surfaces"]["parkstreifen"])))
        )
        outbound = json.loads((assets / "88b.json").read_text())["names"]
        models = json.loads((assets / "strasse/szene.json").read_text())
        for name in data["names"]:
            sign = fixtures["stations"][name][0]["parts"][1]
            if name in outbound:
                self.assertEqual(sign, f"88b-{outbound.index(name) + 1:02}")
            self.assertTrue((assets / models["equipment"][sign]).is_file())
            for p, q in zip(
                fixtures["waits"][name],
                fixtures["platforms"][name]["paths"],
                strict=True,
            ):
                self.assertFalse(road.intersects(LineString([p, q])), name)

    def test_street_furniture_and_signals(self):
        for route in ("98a", "88b", "88b-r"):
            with self.subTest(route=route):
                self.check_street_furniture_and_signals(route)

    def check_street_furniture_and_signals(self, route):
        assets = Path(__file__).resolve().parents[1] / "assets"
        data = json.loads((assets / f"{route}.json").read_text())
        fixtures = json.loads((assets / f"{route}-stationen.json").read_text())
        signals = json.loads((assets / f"{route}-knoten.json").read_text())
        line = LineString(data["route"])
        road = union_all(polygons(data["road"]))
        prepare(road)
        self.assertEqual(len(signals), 6 if route == "88b-r" else 4)
        for signal in signals:
            self.assertFalse(road.intersects(Point(signal["pole"])))
            cut = LineString(signal["walk"]).intersection(line)
            self.assertFalse(cut.is_empty)
            self.assertLess(signal["line"], line.project(cut.centroid))
            self.assertGreater(signal["clear"], line.project(cut.centroid))
        for item in fixtures["surroundings"]:
            key = item["parts"][0]
            if key in {"kanal", "leitlinie", "tempo30"}:
                self.assertTrue(road.contains(Point(item["at"])), item)
            elif key != "freileitung":
                self.assertFalse(road.contains(Point(item["at"])), item)

    def test_surveyed_roofs_match_their_walls(self):
        assets = Path(__file__).resolve().parents[1] / "assets"
        data = json.loads((assets / "98a.json").read_text())
        surveyed = [h for h in data["buildings"] if "survey" in h]
        self.assertGreater(len(surveyed), 500)
        for h in surveyed:
            base = Polygon(h["base"])
            roof = h["survey"]
            vertices = roof["vertices"]
            self.assertAlmostEqual(max(v[1] for v in vertices), h["roof"])
            faces = [
                Polygon([(vertices[i][0], vertices[i][2]) for i in panel])
                for panel in roof["panels"]
            ]
            self.assertLess(
                base.symmetric_difference(union_all(faces)).area, base.length * 0.006
            )

    def test_surface_layers(self):
        assets = Path(__file__).resolve().parents[1] / "assets"
        data = json.loads((assets / "98a.json").read_text())
        parks = json.loads((assets / "98a-gruen.json").read_text())
        layers = parks["surfaces"]
        road = union_all(polygons(data["road"]))
        painted = union_all(
            [
                union_all(polygons(layers[k]))
                for k in ("asphalt", "beton", "parkstreifen")
            ]
        )
        # Die neuen Schnittpunkte sind auf ganze Zentimeter gerundet.
        self.assertLess(road.symmetric_difference(painted).area / road.area, 0.0002)
        for key in ("acker", "stoppel"):
            self.assertTrue(road.disjoint(union_all(polygons(layers[key]))))
        self.assertLess(len(parks["kerbs"]), len(data["curbs"]))
        self.assertGreater(len(parks["kerbs"]), 1000)

    def test_platform_and_parking_clearance(self):
        import numpy as np

        assets = Path(__file__).resolve().parents[1] / "assets"
        data = json.loads((assets / "98a.json").read_text())
        platforms = json.loads((assets / "98a-stationen.json").read_text())
        cars = json.loads((assets / "98a-parken.json").read_text())
        half_width, half_length = json.loads(
            (assets / "leben/verkehr.json").read_text()
        )["half_size"]
        self.assertIn(
            "aspernstrasse",
            [
                part
                for item in platforms["stations"]["Aspernstraße"]
                for part in item["parts"]
            ],
        )
        self.assertEqual(len(platforms["waits"]), 24)
        for i, name in enumerate(data["names"], 1):
            self.assertIn(f"98a-{i:02}", platforms["stations"][name][0]["parts"])
        self.assertTrue(any("gable" in h for h in data["buildings"]))
        road = union_all(polygons(data["road"]))
        prepare(road)
        for name, points in platforms["waits"].items():
            paths = platforms["platforms"][name]["paths"]
            for p, end in zip(points, paths, strict=True):
                self.assertFalse(road.intersects(LineString([p, end])), name)
        self.assertLess(platforms["stations"]["Kirschenallee"][0]["at"][0], 3.5)
        line = LineString(data["route"])
        parking = union_all(
            polygons(
                json.loads((assets / "98a-gruen.json").read_text())["surfaces"][
                    "parkstreifen"
                ]
            )
        )
        self.assertTrue(line.disjoint(parking))
        frames, _ = bus_envelope(line)
        swept = STRtree(polygons(frames.reshape(-1, 4, 2)))
        self.assertTrue(cars)
        for car in cars:
            p = np.array(car["position"])
            f = np.array(car["forward"])
            r = np.array([-f[1], f[0]])
            shape = Polygon(
                [
                    p + x * r * half_width + y * f * half_length
                    for x, y in [(1, 1), (1, -1), (-1, -1), (-1, 1)]
                ]
            )
            self.assertTrue(road.contains(shape), car)
            s = line.project(Point(p))
            narrow = 2754 < s < 3166 or 3509 < s < 3716
            self.assertGreater(shape.distance(line), 1.57 if narrow else 2.6)
            self.assertFalse(
                len(swept.query(shape, predicate="dwithin", distance=0.25)), car
            )


class FullLineTest(unittest.TestCase):
    def test_crossings_and_lamps_run_along_the_new_sections(self):
        data = json.loads(
            (Path(__file__).resolve().parents[1] / "assets/13a.json").read_text()
        )
        road = union_all(polygons(data["road"]))
        prepare(road)
        self.assertGreater(len(data["lamps"]), 70)
        for pos in data["lamps"]:
            self.assertFalse(road.contains(Point(pos)))
        self.assertGreater(len(data["crossings"]), 40)
        for a, b, width in data["crossings"]:
            self.assertGreater(width, 1.0)
            self.assertTrue(road.contains(LineString([a, b])))

    def test_articulated_bus_can_use_all_18_stops(self):
        data = json.loads(
            (Path(__file__).resolve().parents[1] / "assets/13a.json").read_text()
        )
        self.assertEqual(len(data["stops"]), 18)
        road = union_all(polygons(data["road"]))
        prepare(road)
        frames, distances = bus_envelope(LineString(data["route"]))
        bodies = polygons(frames.reshape(-1, 2, 4, 2))
        from shapely import contains

        outside = ~contains(road, bodies).all(axis=1)
        self.assertFalse(
            outside.any(), f"Bordsteinberührung bei {distances[outside][:6]} m"
        )


if __name__ == "__main__":
    unittest.main()
