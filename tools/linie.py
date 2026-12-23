# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1", "pyproj>=3.6"]
# ///
"""Linien 13A, 98A und 88B, in der Projektion der Wiener Mehrzweckkarte."""

import json

import import_wien as city
import numpy as np
from pyproj import Transformer
from shapely import LineString, Point

BBOXES = [
    "16.345,48.200,16.353,48.217",
    "16.346,48.192,16.358,48.201",
    "16.349,48.187,16.365,48.194",
    "16.364,48.184,16.379,48.193",
]


BOXES_98A = [
    "16.471,48.211,16.484,48.226",
    "16.483,48.206,16.497,48.218",
    "16.496,48.203,16.512,48.213",
    "16.511,48.203,16.524,48.217",
    "16.523,48.211,16.537,48.219",
    "16.536,48.211,16.548,48.222",
]


BOXES_88B = [
    "16.504,48.213,16.516,48.228",
    "16.515,48.208,16.529,48.218",
    "16.510,48.199,16.528,48.209",
    "16.506,48.209,16.515,48.214",
]


def records(name, route="13a"):
    boxes = {
        "13a": BBOXES,
        "98a": BOXES_98A,
        "88b": BOXES_88B,
        "88b-r": [*BOXES_88B, "16.528,48.207,16.533,48.216"],
    }[route]
    prefix = "linie" if route == "13a" else route.removesuffix("-r")
    seen = set()
    for i, box in enumerate(boxes):
        url = (
            "https://data.wien.gv.at/daten/geo?service=WFS&request=GetFeature&version=1.0.0"
            f"&typeName=ogdwien:{name}&outputFormat=application/json&srsName=EPSG:31256&bbox={box},EPSG:4326"
        )
        data = json.loads(city.download(f"{prefix}-{i}-{name}.json", url).read_bytes())
        if data["totalFeatures"] != len(data["features"]):
            raise ValueError(f"{name} unvollständig")
        for record in data["features"]:
            if record["id"] not in seen:
                seen.add(record["id"])
                yield record


def osm():
    data = json.loads(
        city.download(
            "osm.json",
            "https://api.openstreetmap.org/api/0.6/relation/2185948/full.json",
        ).read_bytes()
    )
    all_items = {(e["type"], e["id"]): e for e in data["elements"]}
    members = all_items["relation", 2185948]["members"]
    projection = Transformer.from_crs(4326, 31256, always_xy=True)

    def xy(ref):
        n = all_items["node", ref]
        return (projection.transform(n["lon"], n["lat"]) - city.ORIGIN) * [1, -1]

    ids = []
    stops = {}
    for member in members:
        ref = member["ref"]
        if member["role"] == "stop":
            stops[all_items["node", ref]["tags"]["name"]] = xy(ref)
        elif member["role"] == "":
            path = all_items["way", ref]["nodes"]
            if ids:
                if path[0] != ids[-1]:
                    path = path[::-1]
                assert ids[-1] == path[0]
                path = path[1:]
            ids.extend(path)
    return LineString([xy(ref) for ref in ids]), stops


def layer(name, area, route="13a"):
    for record in records(name, route):
        geom = city.transform(
            city.shape(record["geometry"]), lambda xy: (xy - city.ORIGIN) * [1, -1]
        )
        if geom.intersects(area):
            yield geom, record["properties"]


# Querabstand der Vorderachse von der OSM-Achse nach rechts (Meter).
# Vor scharfen Rechtskurven über die Fahrbahnmitte ausholen.
OFFSETS = [
    (0, 1.9),
    (32, 1),
    (55, 1.4),
    (85, 1.7),
    (160, 1.6),
    (185, 2.1),
    (220, 0.6),
    (250, 0.4),
    (275, -0.5),
    (310, 0.4),
    (425, 0.5),
    (470, 0),
    (540, -0.6),
    (565, 0),
    (590, 1.3),
    (615, -0.4),
    (760, 0.25),
    (810, 0),
    (908, 1.6),
    (930, 1.3),
    (950, 1.2),
    (970, 0.6),
    (990, 1.4),
    (1020, 0),
    (1170, 0),
    (1257, 1.3),
    (1435, 1.25),
    (1510, 1.8),
    (2263, 1.58),
    (2325, 0.9),
    (2375, -0.3),
    (2420, 1.2),
    (2450, 2),
    (2480, 1),
    (2540, 0.2),
    (2561, -0.3),
    (2578, 0.4),
    (2590, 1.3),
    (2620, 1.1),
    (2660, 0),
    (2688, -0.8),
    (2720, 1.7),
    (2800, 2.7),
    (2820, 2.5),
    (2857, 6.1),
    (2874, 4),
    (2910, 2.3),
    (3030, 2.7),
    (3055, 4.2),
    (3115, 2.3),
    (3160, 1.8),
    (3184, 1),
    (3220, 2),
    (3300, 1.5),
    (3339, 0),
    (3352, -1),
    (3395, 1.5),
    (3450, 0.4),
    (3610, 0.3),
    (3625, 0.4),
    (3653, 1.1),
    (3739, 0.5),
    (3800, 0),
    (3870, 1.5),
    (3911, -0.9),
    (3940, 1),
    (3975, -0.6),
    (3989, -0.4),
    (4029, 0.7),
    (4170, 0.2),
    (4201, -0.7),
    (4238, 2),
    (4290, 1),
    (4325, -0.85),
    (4405, -0.95),
    (4450, -0.2),
    (4525, -0.3),
    (4554, 1.2),
    (4580, -0.8),
    (4620, 0.1),
    (4775, 0.1),
    (4836, 3.4),
    (4895, 2.2),
    (4915, 2.2),
    (4928, 1.55),
    (4950, 0.7),
    (5010, 0.9),
    (5050, 0.1),
    (5075, 0.1),
    (5100, 0.5),
    (5130, 1.6),
    (5207, 2.8),
]


# Abstand von der GTFS-Achse nach rechts. Die Achse verläuft auf der
# Erzherzog-Karl-Straße teils im Mittelstreifen. Die Inseln vor der
# Haberlandtgasse und bei der Hoechlegasse rechts passieren.
OFFSETS_98A = [
    (0, 1.35),
    (39, 1.35),
    (83, 5.9),
    (260, 6.1),
    (338, 8.35),
    (477, 8.9),
    (548, 6.8),
    (570, 5.6),
    (587, 2.4),
    (606, 1.35),
    (950, 1.35),
    (985, 2.6),
    (1010, 1.35),
    (1120, 1.35),
    (1150, 2.6),
    (1190, 1.35),
    (1280, 1.35),
    (1306, 3.2),
    (1325, 1.35),
    (1800, 1.35),
    (1831, 3.8),
    (1861, 3.8),
    (1895, 1.35),
    (2370, 1.35),
    (2420, 0.8),
    (2465, 0.7),
    (2490, 1.35),
    (2630, 0.85),
    (2710, 1.35),
    # In der Dumreichergasse wechseln die Parkstreifen die Seite.
    # Bis Mühlau bleibt der Bus rechts neben den linken Parkbuchten.
    (2735, 0.74),
    (2820, 1.21),
    (2940, 1.51),
    (2958, 1.12),
    (2985, 1.7),
    (3010, 1.74),
    (3160, 1.69),
    (3170, 1.65),
    (3180, 0.9),
    (3200, -0.6),
    (3211, -0.6),
    (3240, 1.05),
    (3455, 1.05),
    (3487, 0.05),
    (3504, 0.04),
    (3520, -0.08),
    (3560, -0.32),
    (3655, -0.56),
    (3700, -0.55),
    (3720, -0.63),
    (3736, -0.1),
    (3800, -0.55),
    (3859, -1.12),
    (3882, -1.01),
    (3895, 1.35),
    (3960, 0.85),
    (4060, 1.35),
    (4100, 0.25),
    (4140, 1.35),
    (4725, 0.85),
    (4780, 1.35),
    # Durch die Busbucht an der Kirschenallee und zurück in die rechte Spur.
    (5200, 1.35),
    (5230, 3.15),
    (5300, 3.15),
    (5350, 5.5),
    (5380, 7.1),
    (5410, 7.75),
    (5422, 7.1),
    (5450, 4.65),
    (5480, 4.55),
    (5510, 3.15),
    (5640, 3.05),
    (5750, 2.45),
    (5790, 2.25),
    (5820, 1.35),
    (5846, 3.35),
    (5870, 1.35),
    (6070, 1.35),
    (6095, 3.2),
    (6114, 1.35),
    (6370, 1.35),
    (6440, 0.85),
    (6520, 0.85),
    (6600, 1.35),
    (7505, 1.35),
    (7545, 0.8),
    (7630, 0.7),
    (7660, 0.25),
    (7780, 0.35),
]


# 88B: Rechts an den Inseln auf der Seestadtstraße vorbeifahren.
# Vor dem Abbiegen in die Raphael-Donner-Allee ausholen, dann
# zwischen Parkbuchten und Fahrbahnverschwenkungen einfädeln.
OFFSETS_88B = [
    (0, 3.8),
    (14, 3.6),
    (38, 1.4),
    (104, 1.4),
    (154, 2.3),
    (204, 2.4),
    (232, 3.15),
    (257, 3.15),
    (290, 2.35),
    (309, 2.35),
    (350, 1.75),
    (400, 1.75),
    (429, 3.15),
    (438, 3.1),
    (462, 1.5),
    (1180, 1.5),
    (1255, 1.65),
    (1280, 1.9),
    (1306, 3.5),
    (1357, 3.5),
    (1440, 2.5),
    (1520, 2.5),
    (1575, 3.15),
    (1830, 3.15),
    (1880, 5.5),
    (1910, 7.1),
    (1944, 7.6),
    (1965, 6.1),
    (2000, 4.1),
    (2040, 3.1),
    (2180, 2.5),
    (2290, 2.3),
    (2337, 0.1),
    (2351, 0.1),
    (2372, 1.05),
    (2385, 1.1),
    (2410, -0.5),
    (2440, -0.9),
    (2453, -0.85),
    (2485, 1.15),
    (2920, 1.15),
    (2952, 0.55),
    (2986, 0),
    (3050, 0.15),
    (3090, 1.45),
    (3320, 1.4),
    (3340, 0),
    (3350, 0),
    (3370, 1.1),
    (3400, -0.38),
    (3455, -0.55),
    (3500, 0.85),
    (3550, -0.55),
    (3600, -0.62),
    (3640, -1.6),
    (3675, 1.45),
    (3728, 1.45),
    # Vor der Parkreihe in der Auernheimergasse nach links ziehen.
    (3761, -0.55),
    (3962, -0.55),
    (3990, 1.45),
    (4030, 1.1),
    (4090, 1.1),
    (4118, 0),
    (4300, 0),
    (4355, -0.45),
    (4390, 0.6),
]


# Von der Bambergergasse durch die schmalen Wohnstraßen, danach
# in die Buchten der B3 und rechts an den Inseln in der Seestadt vorbei.
OFFSETS_88B_R = [
    (0, 1.05),
    (185, 1.15),
    (257, 0.96),
    (404, 1.2),
    (425, -0.5),
    (443, 0.3),
    (480, 0.8),
    (560, 1.3),
    (640, 1.25),
    (685, 1.85),
    (995, 1.8),
    (1020, 1.15),
    (1045, 1.05),
    (1220, 1.05),
    (1250, 0.55),
    (1275, -0.65),
    (1305, 1.05),
    (1344, 0.25),
    (1370, 0.28),
    (1410, 1.2),
    (1480, 1.15),
    (1500, 1.4),
    (1545, 1.6),
    (1590, 2.1),
    (1740, 2.1),
    (1870, 1.65),
    (2010, 1.75),
    (2040, 2.0),
    (2067, 5.75),
    (2080, 5.8),
    (2114, 2.05),
    (2280, 2.15),
    (2305, 4.6),
    (2323, 4.7),
    (2347, 1.65),
    (2375, 1.65),
    (2530, 2.15),
    (2640, 2.9),
    (2750, 2.7),
    (2810, 3.8),
    (2850, 5.25),
    (2890, 5.1),
    (2960, 3.1),
    (3400, 3.1),
    (3460, 4.35),
    (3520, 4.35),
    (3540, 2.5),
    (3560, 2.15),
    (3600, 1.95),
    (3680, 1.65),
    (4280, 1.5),
    (4360, 1.65),
    (4400, 3.35),
    (4415, 3.35),
    (4450, 1.7),
    (4495, 1.7),
    (4530, 3.6),
    (4560, 3.65),
    (4600, 2.85),
    (4640, 2.6),
    (4700, 2.5),
    (4740, 1.5),
    (4790, 1.5),
    (4820, 3.85),
    (4838, 4.05),
]


def driving_line(track, route="13a"):
    offsets = {
        "13a": OFFSETS,
        "98a": OFFSETS_98A,
        "88b": OFFSETS_88B,
        "88b-r": OFFSETS_88B_R,
    }[route]
    # Die OSM-Wegstücke treffen sich am Kreuzungsmittelpunkt. Die
    # Vorderachse beschreibt stattdessen einen gleichmäßigen Bogen.
    d = np.arange(0, track.length, 1.0)
    xy = np.array([p.coords[0] for p in track.interpolate(d)])
    tangent = np.gradient(xy, axis=0)
    xy += (
        np.column_stack((-tangent[:, 1], tangent[:, 0]))
        * (np.interp(d, *zip(*offsets))[:, None])
    )
    before = xy[0] + np.arange(-25, 0)[:, None] * tangent[0]
    after = xy[-1] + np.arange(1, 26)[:, None] * tangent[-1]
    xy = np.vstack((before, xy, after))
    weights = np.exp(-0.5 * (np.arange(-20, 21) / 6.7) ** 2)
    smooth = np.column_stack(
        [np.convolve(v, weights / weights.sum(), mode="valid") for v in xy.T]
    )
    if route != "13a":
        return LineString(
            city.pairs(
                LineString([before[0], *smooth, after[-1]]).simplify(0.08).coords
            )
        )
    # Den handvermessenen Mittelabschnitt unverändert einfügen.
    north = LineString([before[0], *smooth[:1505]]).simplify(0.12)
    south = LineString([*smooth[2300:], after[-1]]).simplify(0.12)
    return LineString(city.pairs([*north.coords, *city.ROUTE, *south.coords]))


def itinerary():
    track, stops = osm()
    line = driving_line(track)
    positions = [line.interpolate(line.project(Point(p))) for p in stops.values()]
    positions[5:8] = map(Point, city.STOPS)
    bends = [
        55,
        614,
        2373,
        2579,
        2612,
        2688,
        2819,
        3038,
        3150,
        3184,
        3230,
        3345,
        3739,
        3911,
        4201,
        4580,
        5045,
        5109,
    ]
    corners = [track.interpolate(s) for s in bends] + [Point(88, 365), Point(360, 384)]
    return {
        "route": list(line.coords),
        "names": list(stops),
        "stops": city.pairs(p.coords[0] for p in positions),
        "bends": sorted(round(line.project(p), 2) for p in corners),
    }


def gtfs(name):
    import csv
    from io import TextIOWrapper
    from zipfile import ZipFile

    feed = city.download(
        "98.zip", "https://www.wienerlinien.at/ogd_realtime/doku/ogd/gtfs/gtfs.zip"
    )
    with ZipFile(feed) as archive:

        def rows(table):
            with TextIOWrapper(
                archive.open(table + ".txt"), encoding="utf-8-sig"
            ) as file:
                yield from csv.DictReader(file)

        number = name.removesuffix("-r").upper()
        direction = ".R" if name.endswith("-r") else ".H"
        shapes = {}
        for row in rows("shapes"):
            if f"-{number}-" in row["shape_id"] and row["shape_id"].endswith(direction):
                shapes.setdefault(row["shape_id"], []).append(row)
        shape = max(shapes, key=lambda k: float(shapes[k][-1]["shape_dist_traveled"]))
        trip = next(r["trip_id"] for r in rows("trips") if r["shape_id"] == shape)
        names = {r["stop_id"]: r["stop_name"] for r in rows("stops")}
        times = [r for r in rows("stop_times") if r["trip_id"] == trip]

    projection = Transformer.from_crs(4326, 31256, always_xy=True)
    points = [
        (
            projection.transform(float(r["shape_pt_lon"]), float(r["shape_pt_lat"]))
            - city.ORIGIN
        )
        * [1, -1]
        for r in shapes[shape]
    ]
    track = LineString(points)
    line = driving_line(track, name)
    distances = [float(r["shape_dist_traveled"]) for r in shapes[shape]]
    along = np.r_[0, np.cumsum(np.linalg.norm(np.diff(points, axis=0), axis=1))]
    stops = [
        track.interpolate(np.interp(float(r["shape_dist_traveled"]), distances, along))
        for r in times
    ]
    # In der engen S-Kurve bei Simonsgasse heben sich die beiden
    # Richtungswechsel auf 36 m fast auf. Auch über 20 m messen.
    from shapely import get_coordinates

    samples = np.arange(18, line.length - 18)
    center = get_coordinates(line.interpolate(samples))

    def heading(v):
        return np.arctan2(v[:, 1], v[:, 0])

    def turn(radius):
        incoming = center - get_coordinates(line.interpolate(samples - radius))
        outgoing = get_coordinates(line.interpolate(samples + radius)) - center
        return np.cos(heading(outgoing) - heading(incoming))

    angle = np.minimum(turn(18), turn(10))
    bends = []
    for i in np.argsort(angle):
        if angle[i] > 0.8:
            break
        if all(abs(samples[i] - b) > 40 for b in bends):
            bends.append(int(samples[i]))
    return {
        "route": list(line.coords),
        "names": [names[r["stop_id"]] for r in times],
        "stops": city.pairs(line.interpolate(line.project(p)).coords[0] for p in stops),
        "bends": sorted(bends),
    }


def widen(road, line):
    """An Engstellen nur die vom Wagenkasten benötigte Fläche ergänzen."""
    import shapely as sh
    from schleppkurve import bus_envelope

    frames, _ = bus_envelope(line)
    bodies = sh.polygons(frames.reshape(-1, 4, 2))
    sh.prepare(road)
    missing = bodies[~sh.contains(road, bodies)]
    return sh.set_precision(
        road.union(sh.union_all(missing).buffer(0.22)), 0.01
    ).simplify(0.04)


def streets(data, line, surface, source, east):
    """Sperren an Ausfahrten, vermessene Schutzwege und Leuchten am Straßenrand."""
    import shapely as sh

    start, end = [line.project(Point(data["stops"][i])) for i in (5, 7)]

    def extension(point):
        return east or not start - 34 < line.project(point) < end + 10

    gates = []
    # Die Querstraßen am Rand des Linienkorridors schneiden. Breite
    # Parallelfahrbahnen und die handgesetzten Sperren auslassen.
    for road in sh.get_parts(line.buffer(10).boundary.intersection(surface)):
        if not 3 < road.length < 24 or not extension(road.centroid):
            continue
        edge = LineString([road.coords[0], road.coords[-1]])
        s = line.project(edge.centroid)
        if edge.length > 3 and edge.distance(line) > 6 and 40 < s < line.length - 32:
            gates.append(city.pairs(edge.coords))
    # Der Kartenausschnitt reicht für das Rangieren über den Zielhalt hinaus.
    last = line.project(Point(data["stops"][-1])) + 14
    p = np.array(line.interpolate(last).coords[0])
    dx, dz = np.array(line.interpolate(last + 1).coords[0]) - p
    gates.append(city.pairs([p + [-dz * 4, dx * 4], p + [dz * 4, -dx * 4]]))
    data["gates"] = gates

    # Den Mittelstreifen der längeren Achse auf die tatsächliche
    # Schutzwegfläche begrenzen, etwa bei schrägen Kreuzungen.
    crossings = []
    for g, a in source("FMZKVERKEHR1OGD", line.buffer(18)):
        if a["LAYER"] != "Zebrastreifen" or not extension(g.centroid):
            continue
        corners = np.array(g.minimum_rotated_rectangle.exterior.coords)
        edges = np.diff(corners[:3], axis=0)
        lengths = np.linalg.norm(edges, axis=1)
        if max(lengths) < 3 or min(lengths) < 1.6:
            continue
        span = edges[lengths.argmax()]
        mid = np.array(g.centroid.coords[0])
        width = min(4.0, g.area / max(lengths) * 0.8)
        if width < 1.1:
            continue
        strip = g.buffer(-0.15).intersection(LineString([mid - span, mid + span]))
        for piece in sh.get_parts(strip):
            if piece.length < 2.8:
                continue
            axis = city.pairs([piece.coords[0], piece.coords[-1]])
            if surface.contains(LineString(axis)):
                crossings.append([*axis, round(width, 2)])
    data["crossings"] = crossings

    walls = sh.STRtree([sh.Polygon(h["base"]) for h in data["buildings"]])
    lamps = []
    for i, s in enumerate(np.arange(45, line.length - 12, 32)):
        point = line.interpolate(s)
        if not extension(point):
            continue
        p = np.array(point.coords[0])
        dx, dz = np.array(line.interpolate(s + 1).coords[0]) - p
        right = np.array([-dz, dx]) * (-1 if i % 2 else 1)
        edge = surface.boundary.intersection(LineString([p, p + 9 * right]))
        if edge.is_empty:
            continue
        offset = edge.distance(point) + 0.55
        root = Point(p + offset * right)
        if offset < 3 or surface.intersects(root.buffer(0.2)):
            continue
        if not len(walls.query(root, predicate="dwithin", distance=0.75)):
            lamps.append(root.coords[0])
    data["lamps"] = city.pairs(lamps)


def curb(edge, p, f, right, d):
    a = p + d * f
    hit = edge.intersection(LineString([a, a + 12 * right]))
    return max(2, Point(a).distance(hit)) if not hit.is_empty else 4


def platforms(data, line, surface, route):
    """Wartepositionen rechts neben der Fahrbahn, relativ zur Vorderachse."""
    result = {"stations": {}, "waits": {}, "platforms": {}}
    import shapely as sh

    edge = surface.boundary
    obstacles = surface.union(
        sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    ).buffer(0.25)
    sh.prepare(obstacles)
    for i, (name, stop) in enumerate(zip(data["names"], data["stops"])):
        s = line.project(Point(stop))
        p = np.array(stop)
        f = np.array(line.interpolate(s + 0.1).coords[0]) - np.array(
            line.interpolate(s).coords[0]
        )
        f /= np.linalg.norm(f)
        right = np.array([-f[1], f[0]])

        if route == "88b-r":
            slim = i < 8
            # Gemeinsame Halte verwenden dieselben Namenstafeln wie die Hinfahrt.
            sign = {
                "Eßling, Wegmayersiedlung": "88b-12",
                "Bambergergasse": "88b-bambergergasse",
                "Ultzmanngasse": "88b-ultzmanngasse",
                "Raphael-Donner-Allee": "88b-08",
                "Wiethestraße": "88b-07",
                "Mühlhäufelgasse": "88b-muehlhaeufelgasse",
                "Rosalia-Chladek-Gasse": "88b-rosalia-chladek-gasse",
                "Seefeldergasse": "88b-seefeldergasse",
                "Eßling Schule": "88b-05",
                "Kirschenallee": "88b-04",
                "Lannesstraße": "88b-03",
                "Christine-Touaillon-Straße": "88b-02",
                "Seestadt": "88b-01",
            }[name]
        else:
            slim = i >= 4 if route == "88b" else 5 <= i <= 15 or i >= 19
            sign = f"{route}-{i + 1:02}"
        pole = "haltestange" if slim else "haltestelle"
        result["stations"][name] = [
            {
                "at": [round(curb(edge, p, f, right, 3) + 0.5, 2), -3],
                "parts": [f"{pole}-{route.removesuffix('-r')}", sign],
            }
        ]
        # An Ausfahrten und Querstraßen entlang des Steigs ausweichen.
        waits = []
        paths = []
        for door in (1, -3, -9, -13):
            choices = []
            for shift in (0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5):
                d = door + shift
                w = p + d * f + (curb(edge, p, f, right, d) + 0.8) * right
                if any(np.linalg.norm(w - other) < 1.15 for other in waits):
                    continue
                for direction in (1, -1):
                    end = w + direction * 1.6 * f
                    if not obstacles.intersects(LineString([w, end])):
                        choices.append(
                            (
                                abs(shift) + max(0, curb(edge, p, f, right, d) - 3),
                                w,
                                end,
                            )
                        )
                        break
            if not choices:
                raise ValueError(f"Kein freier Warteplatz bei {name}")
            _, w, end = min(choices, key=lambda c: c[0])
            waits.append(w)
            paths.append(end)
        result["waits"][name] = city.pairs(waits)
        result["platforms"][name] = {
            "id": {"98a": 100, "88b": 200, "88b-r": 300}[route] + i,
            "paths": city.pairs(paths),
            "activities": ["phone", "watch", "wave"],
            "meet": [None, 1, None, 3],
        }
    return result


def main():
    import argparse
    from functools import partial

    import import_gruen as green
    import shapely as sh

    parser = argparse.ArgumentParser()
    parser.add_argument(
        "line", choices=["13a", "98a", "88b", "88b-r"], nargs="?", default="13a"
    )
    name = parser.parse_args().line
    east = name != "13a"
    seestadt = name.startswith("88b")
    source = partial(layer, route=name)
    data = gtfs(name) if east else itinerary()
    print(data["names"], data["bends"], flush=True)
    line = LineString(data["route"])
    area = line.buffer(80)
    if east:
        area = area.union(Point(data["stops"][0]).buffer(245)).union(
            Point(data["stops"][-1]).buffer(185)
        )
    # Durchblick über den Busbahnhof und den Gürtel hinaus.
    scenery = (
        area
        if east
        else area.union(city.SCENERY).union(Point(data["stops"][-1]).buffer(202))
    )
    tiles = [attrs["MZK1000"] for _, attrs in source("MZKBLATT1000OGD", scenery)]

    # Für diese Blätter stellt Wien kein LOD2-DXF bereit.
    if seestadt:
        tiles = [t for t in tiles if t not in {"127085", "125086", "129080"}]

    def clearance(road):
        if east:
            from shapely.ops import substring

            service = substring(
                line,
                line.project(Point(data["stops"][0])),
                line.project(Point(data["stops"][-1])),
            )
            outside = service.difference(road).length
            if outside > 0.1:
                raise ValueError(
                    f"{outside:.2f} m Fahrlinie außerhalb der Fahrbahn vor Verbreiterung"
                )
        return widen(road, line)

    road, curbs = city.roads(scenery, source, clearance)
    print("Straße", len(road), len(curbs), flush=True)
    buildings = city.buildings(scenery, source, tiles)
    print("Gebäude", len(buildings), flush=True)
    trees = city.pairs(
        g.coords[0] for g, a in source("BAUMKATOGD", area) if a["BAUMHOEHE"]
    )
    surface = sh.union_all(sh.polygons(road))
    data.update(road=road, curbs=curbs, buildings=buildings, trees=trees)
    streets(data, line, surface, source, east)
    fields = None
    if east:
        # Große Freiflächen am Stadtrand als Wiesen darstellen. Breite
        # Gehsteige und Innenhöfe bleiben gepflastert.
        houses = sh.union_all([sh.Polygon(h["base"]) for h in buildings])
        free = area.difference(surface.union(houses))
        fields = free.buffer(-16, quad_segs=2).buffer(12, quad_segs=2)
    parks = {
        "grass": green.park_triangles(surface, area, source, fields),
        "trees": green.inventory(data, surface, area, source),
    }
    files = [(f"{name}.json", data), (f"{name}-gruen.json", parks)]
    if east:
        import dachmodell
        from donaustadt import houses, parking, parking_rows, station, surroundings

        stops = platforms(data, line, surface, name)
        if name == "88b":
            stops["stations"]["Seestadt"].extend(
                [
                    {"at": [0, 0], "parts": ["seestadt"]},
                    {"at": [6.8, -2], "parts": ["ubahn"]},
                    {"at": [5.9, 6], "parts": ["wartehaus"]},
                    {"at": [4.1, -3.6], "parts": ["papierkorb"]},
                ]
            )
            stops["stations"]["Christine-Touaillon-Straße"].extend(
                [
                    {"at": [8.8, 12], "yaw": -0.7, "parts": ["sonnenschutz"]},
                    {"at": [5.4, 6], "parts": ["wartehaus"]},
                ]
            )
            stops["stations"]["Kirschenallee"].extend(
                [
                    {"at": [5.1, -8], "yaw": 2, "parts": ["ballfang"]},
                    {"at": [-15.5, -2], "yaw": 180, "parts": ["wartehaus"]},
                ]
            )
            stops["stations"]["Auernheimergasse"].append(
                {"at": [4.1, 5.2], "parts": ["wartehaus"]}
            )
            stops["stations"]["Schlachthammerstraße"].extend(
                [
                    {"at": [-9.9, z], "yaw": 90, "parts": ["sitzbank"]}
                    for z in (-19, -15, -11, 0, 4)
                ]
            )
        elif name == "88b-r":
            # Bezugspunkt ist jeweils der Steig in Richtung Seestadt.
            # U2, Paneele und Ballfang stehen an denselben Weltpositionen
            # wie auf der Hinfahrt, jenseits der Gegenfahrbahn.
            fixtures = stops["stations"]
            fixtures["Seestadt"].extend(
                [
                    {"at": [-7.65, 4.71], "yaw": 178.93, "parts": ["seestadt"]},
                    {"at": [-14.42, 6.83], "yaw": 178.93, "parts": ["ubahn"]},
                    {"at": [-13.67, -1.18], "yaw": 178.93, "parts": ["wartehaus"]},
                    {"at": [5.1, 6], "parts": ["wartehaus"]},
                ]
            )
            fixtures["Christine-Touaillon-Straße"].extend(
                [
                    {"at": [-15.52, -65.98], "yaw": -180.49, "parts": ["sonnenschutz"]},
                    {"at": [-12.14, -59.97], "yaw": -179.79, "parts": ["wartehaus"]},
                ]
            )
            fixtures["Kirschenallee"].extend(
                [
                    {"at": [-17.16, -5.15], "yaw": 179.63, "parts": ["ballfang"]},
                    {"at": [4.35, -11], "parts": ["sitzbank"]},
                ]
            )
            fixtures["Eßling, Wegmayersiedlung"].append(
                {"at": [2.8, -2.4], "parts": ["papierkorb"]}
            )
        elif name == "98a":
            station(data, line, stops)
        surroundings(data, line, surface, source, stops, parks, name == "88b")
        houses(data)
        from strassenraum import decorate, evergreens, gardens, ground, skyline

        rows = parking_rows(line) if name == "88b" else []
        ground(data, line, surface, source, parks, rows, name)
        skyline(data, line, source)
        sites = decorate(data, line, surface, source, stops, name)
        gardens(data, line, surface, source, stops, name)
        evergreens(data, line, surface, source, stops, name)
        dachmodell.apply(data, area, source, tiles)
        files.append((f"{name}-knoten.json", sites))
        files.append((f"{name}-stationen.json", stops))
        files.append(
            (f"{name}-parken.json", parking(data, line, surface, source, rows, name))
        )
    for name, value in files:
        city.OUTPUT.with_name(name).write_text(
            json.dumps(
                value, separators=(",", ":"), allow_nan=False, ensure_ascii=False
            )
            + "\n"
        )


if __name__ == "__main__":
    main()
