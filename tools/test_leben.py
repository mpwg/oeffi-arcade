# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Prüft die Daten des Straßenlebens unabhängig vom Renderer und ohne Netz."""

import itertools
import json
import unittest
from pathlib import Path

import numpy as np
import shapely as sh
from schleppkurve import bus_envelope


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
        for a, b in itertools.pairwise(segments):
            self.assertTrue(
                any(
                    a < self.route.project(sh.LineString(path["ends"]).centroid) < b
                    for path in paths
                ),
                f"Keine Fußgänger zwischen {a} und {b}",
            )

    def test_arrivals_and_departures_use_the_pavement(self):
        stops = read("leben/wege.json")["platforms"]
        life = read("leben/alltag.json")
        self.assertEqual(stops.keys(), life["platforms"].keys())
        self.pavement(sh.Point(life["reader"]["position"]))
        for name, stage in life["platforms"].items():
            lines = []
            for wait, goal in zip(stops[name], stage["paths"], strict=True):
                walk = sh.LineString([wait, goal])
                self.pavement(walk)
                self.assertGreater(walk.length, 1)
                self.assertTrue(all(walk.distance(p) > 0.75 for p in lines), name)
                lines.append(walk)

    def test_skodagasse_walk_stays_between_the_fence_and_the_kerb(self):
        scene = read(read("leben/alltag.json")["encounters"])[
            "Alser Straße, Skodagasse"
        ]
        walk = sh.LineString(scene["path"])
        self.pavement(walk, 0.55)
        self.assertGreater(walk.length, 3.5)
        for path in read("leben/wege.json")["paths"]:
            ends = np.array(path["ends"])
            self.assertGreater(walk.distance(sh.LineString(ends)), 0.85)
            if "companion" in path:
                self.assertGreater(
                    walk.distance(sh.LineString(ends + path["companion"])), 0.85
                )
        fence = read("strasse/szene.json")["equipment"]["bauzaun"]
        file = Path(__file__).resolve().parents[1] / "assets" / fence
        feet = np.fromfile(file, dtype="<f4").reshape(-1, 9)[:, [0, 2]]
        pieces = []
        for item in read("strasse/standorte.json")["extra"]:
            if "bauzaun" in item["parts"]:
                angle = np.deg2rad(item["yaw"])
                c, s = np.cos(angle), np.sin(angle)
                pieces.append(
                    sh.MultiPoint(feet @ [[c, s], [-s, c]] + item["at"]).convex_hull
                )
        clearance = walk.distance(sh.union_all(pieces))
        self.assertGreater(clearance, 0.7)
        self.assertLess(clearance, 1.3)

    def test_walking_pairs_and_window_shoppers(self):
        companions = windows = 0
        for path in read("leben/wege.json")["paths"]:
            ends = np.array(path["ends"])
            if "companion" in path:
                self.assertFalse(path["dog"])
                offset = np.array(path["companion"])
                self.assertGreater(np.linalg.norm(offset), 0.8)
                self.pavement(sh.LineString(ends + offset), 0.39)
                companions += 1
            if "window" in path:
                self.assertLess(np.linalg.norm(path["window"] - ends[1]), 4.3)
                distance = self.walls.query(
                    sh.Point(path["window"]), predicate="dwithin", distance=0.01
                )
                self.assertGreater(len(distance), 0)
                windows += 1
        self.assertGreater(companions, 100)
        self.assertGreater(windows, 100)

    def test_park_borders_bicycles_and_planters_leave_space_for_walkers(self):
        stops = read("strasse/standorte.json")
        models = read("strasse/szene.json")["equipment"]
        life = read("leben/wege.json")
        walks = []
        for path in life["paths"]:
            ends = np.array(path["ends"])
            walks.append(sh.LineString(ends).buffer(0.82 if path["dog"] else 0.39))
            if "companion" in path:
                walks.append(sh.LineString(ends + path["companion"]).buffer(0.39))
        for name, stage in read("leben/alltag.json")["platforms"].items():
            for a, b in zip(life["platforms"][name], stage["paths"], strict=True):
                walks.append(sh.LineString([a, b]).buffer(0.40))
        index = sh.STRtree(walks)
        shapes = []
        borders = {"parkhecke", "vorgarten"}
        parts = {"radbuegel", "stadtrad", "pflanztrog", "parkbogen"} | borders
        present = set()
        for item in stops.get("common", []) + stops["extra"]:
            for part in parts.intersection(item["parts"]):
                path = Path(__file__).resolve().parents[1] / "assets" / models[part]
                vertices = np.fromfile(path, dtype="<f4").reshape(-1, 9)[:, [0, 2]]
                angle = np.deg2rad(item.get("yaw", 0))
                c, s = np.cos(angle), np.sin(angle)
                points = vertices @ [[c, s], [-s, c]] + item["at"]
                shape = sh.MultiPoint(points).convex_hull
                self.pavement(shape, 0.15)
                self.assertEqual(
                    len(index.query(shape, predicate="intersects")), 0, item
                )
                for other, kind in shapes:
                    # Zaunfelder derselben Reihe schließen direkt aneinander an.
                    if part in borders and kind == part:
                        self.assertLess(shape.intersection(other).area, 0.01, item)
                    else:
                        self.assertGreater(shape.distance(other), 0.1, item)
                shapes.append((shape, part))
                present.add(part)
        self.assertEqual(present, parts)

    def test_leashed_dogs_have_room_to_turn_on_both_ends(self):
        # Beim Richtungswechsel beschreibt die Schnauze einen größeren
        # Bogen als die Körperbreite auf dem geraden Abschnitt.
        for path in read("leben/wege.json")["paths"]:
            if not path["dog"]:
                continue
            walk = sh.LineString(path["ends"])
            for offset in (1.24, -1.24):
                self.pavement(walk.interpolate(offset), 1.30)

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

    def test_oncoming_traffic_in_donaustadt(self):
        for route in ("98a", "88b", "88b-r"):
            with self.subTest(route=route):
                self.check_oncoming_traffic(route)

    def check_oncoming_traffic(self, route):
        track = sh.LineString(read(f"{route}.json")["route"])
        pavement = read(f"{route}-gruen.json")["surfaces"]
        road = sh.union_all(sh.polygons(pavement["asphalt"]))
        half = np.array(read("leben/verkehr.json")["half_size"])
        frames, _ = bus_envelope(track)
        bus = sh.STRtree(sh.polygons(frames.reshape(-1, 4, 2)))

        def footprints(p, f):
            r = f[:, ::-1] * [-1, 1]
            return sh.polygons(
                np.stack(
                    [
                        p + i * half[0] * r + j * half[1] * f
                        for i, j in [(1, 1), (1, -1), (-1, -1), (-1, 1)]
                    ],
                    axis=1,
                )
            )

        parked = read(f"{route}-parken.json")
        obstacles = sh.STRtree(
            footprints(
                np.array([c["position"] for c in parked]),
                np.array([c["forward"] for c in parked]),
            )
        )
        self.assertEqual(
            bus.query(obstacles.geometries, predicate="dwithin", distance=0.25).size, 0
        )
        sh.prepare(road)
        pts = np.array(track.coords)
        ds = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]

        def xy(s):
            return np.array([np.interp(s, ds, q) for q in pts.T]).T

        for lane in read(f"{route}-verkehr.json"):
            s = np.arange(lane["end"], lane["start"] + 0.1, 0.2)
            f = xy(s + 2) - xy(s - 2)
            f /= np.linalg.norm(f, axis=1)[:, None]
            cars = footprints(xy(s) + lane["offset"] * f[:, ::-1] * [-1, 1], f)
            self.assertTrue(sh.contains(road, cars).all(), lane)
            for index in (obstacles, bus):
                self.assertEqual(
                    index.query(cars, predicate="dwithin", distance=0.25).size, 0, lane
                )

    def test_parked_and_moving_vehicles_leave_room_for_the_articulated_bus(self):
        fleet = read("leben/verkehr.json")
        half = np.array(fleet["half_size"])
        frames, _ = bus_envelope(self.route)
        bus = sh.STRtree(sh.polygons(frames.reshape(-1, 4, 2)))

        def verify(p, f):
            normal = np.array([-f[1], f[0]])
            footprint = sh.Polygon(
                [
                    p + across * half[0] * normal + along * half[1] * f
                    for across, along in ((1, 1), (1, -1), (-1, -1), (-1, 1))
                ]
            )
            self.assertTrue(self.road.contains(footprint), f"Gehsteig bei {p}")
            self.assertFalse(
                len(bus.query(footprint, predicate="dwithin", distance=0.25)),
                f"Schleppkurve bei {p}",
            )

        for car in fleet["parked"]:
            verify(np.array(car["position"]), np.array(car["forward"]))
        for lane in fleet["lanes"]:
            for s in np.linspace(
                lane["start"], lane["end"], int(abs(lane["end"] - lane["start"]) * 2)
            ):
                a, p, b = [
                    np.array(self.route.interpolate(t).coords[0])
                    for t in (s - 2, s, s + 2)
                ]
                f = (b - a) / np.linalg.norm(b - a)
                verify(p + lane["offset"] * np.array([-f[1], f[0]]), f)


if __name__ == "__main__":
    unittest.main()
