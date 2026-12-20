# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Grünflächen und Baummaße für die 13A-Karte. Nach import_wien.py aufrufen."""

import json
from math import tau

import numpy as np
from import_wien import CORRIDOR, OUTPUT, layer, pairs
from shapely import (
    LineString,
    Point,
    constrained_delaunay_triangles,
    get_coordinates,
    get_parts,
    polygons,
    set_precision,
    union_all,
)
from shapely.ops import nearest_points


def park_triangles(road, area=CORRIDOR, source=layer, fields=None):
    beds = [
        g
        for g, attrs in source("FMZKGRUEN2OGD", area)
        if attrs["LAYER"] in {"Grünfläche", "Sonstige Grünfläche"}
    ]
    if fields is not None:
        beds.extend(
            g for g, attrs in source("FMZKGRUEN2OGD", area) if attrs["LAYER"] == "Wiese"
        )
        beds.append(fields)
    turf = union_all(beds).intersection(area).simplify(0.12)
    turf = set_precision(turf.difference(road.buffer(0.18)), 0.01)
    faces = constrained_delaunay_triangles(turf)
    return [
        pairs(part.exterior.coords[:-1])
        for part in get_parts(faces)
        if part.area > 0.002
    ]


def inventory(city, road, area=CORRIDOR, source=layer):
    # Die Kamera befindet sich rund zwölf Meter hinter der letzten Achse.
    route = LineString(city["route"])
    samples = get_coordinates(route.interpolate(np.arange(0, route.length, 1)))
    eye = LineString(samples[:-1] - np.diff(samples, axis=0) * 12)
    keep_clear = union_all([road.buffer(0.14), route.buffer(1.95), eye.buffer(1.6)])
    survey = {
        (round(point.x, 2), round(point.y, 2)): attrs
        for point, attrs in source("BAUMKATOGD", area)
        if attrs["BAUMHOEHE"]
    }
    trees = []
    for index, xy in enumerate(city["trees"]):
        root = Point(xy)
        data = survey[tuple(xy)]
        # Mittlere Höhe und mittlerer Durchmesser der jeweiligen Klasse.
        height = max(4.5, 5 * data["BAUMHOEHE"] - 2)
        radius = max(1.34, 1.5 * data["KRONENDURCHMESSER"] - 0.5)
        trunk = max(0.056, data["STAMMUMFANG"] / 100 / tau)
        distance = keep_clear.distance(root)
        # Einige Katastereinträge liegen auf älteren Fahrbahnflächen.
        if distance < max(0.32, trunk * 1.6):
            continue
        # Straßenbäume zum Gehsteig hin ausladen lassen. Beide Kreise um
        # Stamm und Krone liegen außerhalb des befahrbaren Bereichs.
        offset = np.zeros(2)
        if distance < radius:
            obstacle = nearest_points(root, keep_clear)[1]
            outward = (np.array(xy) - obstacle.coords[0]) / distance
            offset = outward * min(radius - distance, radius * 0.45, distance)
            room = Point(xy + offset).distance(keep_clear)
            if room < distance:
                # Auf Verkehrsinseln ist die gegenüberliegende Fahrbahn nah.
                offset = np.zeros(2)
                room = distance
            radius = min(radius, room)
        trees.append(
            {
                "index": index,
                "height": height,
                "radius": round(radius, 2),
                "trunk": round(trunk, 3),
                "offset": offset.round(2).tolist(),
            }
        )
    return trees


def main():
    city = json.loads(OUTPUT.read_bytes())
    road = union_all(polygons(city["road"]))
    data = {"grass": park_triangles(road), "trees": inventory(city, road)}
    OUTPUT.with_name("gruen.json").write_text(
        json.dumps(data, separators=(",", ":"), allow_nan=False) + "\n"
    )


if __name__ == "__main__":
    main()
