# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1", "pyproj>=3.6"]
# ///
"""Gesamte Linie 13A, in der Projektion der Wiener Mehrzweckkarte."""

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


def records(name):
    seen = set()
    for i, box in enumerate(BBOXES):
        url = (
            "https://data.wien.gv.at/daten/geo?service=WFS&request=GetFeature&version=1.0.0"
            f"&typeName=ogdwien:{name}&outputFormat=application/json&srsName=EPSG:31256&bbox={box},EPSG:4326"
        )
        data = json.loads(city.download(f"linie-{i}-{name}.json", url).read_bytes())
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


def layer(name, area):
    for record in records(name):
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


def driving_line(track):
    # Die OSM-Wegstücke treffen sich am Kreuzungsmittelpunkt. Die
    # Vorderachse beschreibt stattdessen einen gleichmäßigen Bogen.
    d = np.arange(0, track.length, 1.0)
    xy = np.array([p.coords[0] for p in track.interpolate(d)])
    tangent = np.gradient(xy, axis=0)
    xy += (
        np.column_stack((-tangent[:, 1], tangent[:, 0]))
        * np.interp(d, *zip(*OFFSETS))[:, None]
    )
    before = xy[0] + np.arange(-25, 0)[:, None] * tangent[0]
    after = xy[-1] + np.arange(1, 26)[:, None] * tangent[-1]
    xy = np.vstack((before, xy, after))
    weights = np.exp(-0.5 * (np.arange(-20, 21) / 6.7) ** 2)
    smooth = np.column_stack(
        [np.convolve(v, weights / weights.sum(), mode="valid") for v in xy.T]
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


def main():
    import import_gruen as green
    import shapely as sh

    data = itinerary()
    line = LineString(data["route"])
    area = line.buffer(80)
    scenery = area.union(city.SCENERY)
    tiles = [attrs["MZK1000"] for _, attrs in layer("MZKBLATT1000OGD", scenery)]
    road, curbs = city.roads(scenery, layer, lambda road: widen(road, line))
    print("Straße", len(road), len(curbs), flush=True)
    buildings = city.buildings(scenery, layer, tiles)
    print("Gebäude", len(buildings), flush=True)
    trees = city.pairs(
        g.coords[0] for g, a in layer("BAUMKATOGD", area) if a["BAUMHOEHE"]
    )
    surface = sh.union_all(sh.polygons(road))
    data.update(road=road, curbs=curbs, buildings=buildings, trees=trees)
    parks = {
        "grass": green.park_triangles(surface, area, layer),
        "trees": green.inventory(data, surface, area, layer),
    }
    for name, value in [("13a.json", data), ("13a-gruen.json", parks)]:
        city.OUTPUT.with_name(name).write_text(
            json.dumps(
                value, separators=(",", ":"), allow_nan=False, ensure_ascii=False
            )
            + "\n"
        )


if __name__ == "__main__":
    main()
