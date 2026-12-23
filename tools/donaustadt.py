# SPDX-License-Identifier: AGPL-3.0-or-later
"""Straßenraum aus der Flächen-Mehrzweckkarte für 98A und 88B."""

import math
import random

import numpy as np
import shapely as sh
from import_wien import pairs


def station(data, line, stops):
    # Die überbauten Fahrwege des Hochbahnhofs sind im Baukörpermodell
    # bodentiefe Volumen. Das Stationsmodell ersetzt diese Teilkörper.
    start = np.array(data["stops"][0])
    f = np.diff(np.array(line.coords[:2]), axis=0)[0]
    f /= np.linalg.norm(f)
    right = np.array([-f[1], f[0]])

    def inside(house):
        center = np.array(sh.Polygon(house["base"]).centroid.coords[0]) - start
        return (
            7 < center @ right < 28
            and -78 < center @ -f < 95
            and 6 < house["height"] < 13
        )

    data["buildings"] = [h for h in data["buildings"] if not inside(h)]
    stops["stations"][data["names"][0]].extend(
        [
            {"at": [0, 0], "parts": ["aspernstrasse"]},
            {"at": [5.7, -8.6], "parts": ["ubahn"]},
            {"at": [3.35, -1.7], "parts": ["papierkorb"]},
        ]
    )


def span(items, direction, length, count, name, pos, yaw, height):
    for i in range(count):
        center = pos + direction * length * ((i + 0.5) / count - 0.5)
        items.append(
            {
                "at": pairs([center])[0],
                "yaw": round(yaw, 3),
                "scale": [round(length / count, 3), height, 1],
                "parts": [name],
            }
        )


def surroundings(data, line, surface, source, stops, parks, seestadt):
    rng = random.Random(98)
    garden = sh.union_all(
        [
            g
            for g, a in source("FMZKGRUEN2OGD", line.buffer(44))
            if a["LAYER"] in ("Grünfläche", "Sonstige Grünfläche", "Wiese")
        ]
    )
    wood = sh.union_all(
        [g for g, a in source("FMZKGRUEN1OGD", line.buffer(60)) if a["LAYER"] == "Wald"]
    )
    houses = sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    items = []
    waiting = sh.MultiPoint([p for group in stops["waits"].values() for p in group])
    clear = sh.union_all([surface.buffer(0.32), waiting.buffer(0.55), line.buffer(3.2)])
    sh.prepare(clear)
    sh.prepare(garden)
    for polygon, attrs in source("FMZKMAUOGD", line.buffer(19)):
        # Nur dünne, gerade Teilstücke durch ihre Längsachse ersetzen.
        # Die Unterbrechungen an Einfahrten müssen frei bleiben.
        rect = polygon.minimum_rotated_rectangle
        if not rect.area or polygon.area / rect.area < 0.60:
            continue
        coords = np.array(rect.exterior.coords)
        edges = np.diff(coords[:3], axis=0)
        lengths = np.linalg.norm(edges, axis=1)
        length = max(lengths)
        if min(lengths) > 0.65 or length < 1.2:
            continue
        direction = edges[lengths.argmax()] / length
        p = np.array(rect.centroid.coords[0])
        if clear.intersects(rect) or line.distance(rect.centroid) > 23:
            continue
        angle = math.degrees(math.atan2(direction[1], direction[0]))
        fence = attrs["LAYER"] == "Sockelzaun"
        kind = "zaun" if fence else "mauer"
        variant = rng.randrange(3)
        count = math.ceil(length / (2.6 if fence else 5))

        span(
            items,
            direction,
            length,
            count,
            f"{kind}-{variant}",
            p,
            angle,
            rng.choice([0.85, 1.0, 1.15]),
        )
        if length > 3 and rng.random() < 0.74:
            normal = np.array([-direction[1], direction[0]])
            for side in (-1, 1):
                q = p + side * 0.61 * normal
                hedge = sh.LineString(
                    [q - direction * length * 0.46, q + direction * length * 0.46]
                )
                if garden.contains(hedge) and not clear.intersects(hedge):
                    span(
                        items,
                        direction,
                        length,
                        count,
                        f"gartenhecke-{rng.randrange(3)}",
                        q,
                        angle,
                        rng.choice([1.0, 1.25, 1.42]),
                    )
                    break
    stops["surroundings"] = items
    # Der öffentliche Baumkataster enthält kaum private Gärten. Ergänzte
    # Kronen nur auf kartierten Grünflächen abseits der Häuser setzen.
    available = (
        garden.union(wood)
        .intersection(line.buffer(48))
        .difference(
            sh.union_all(
                [
                    houses.buffer(2.4),
                    surface.buffer(2),
                    line.buffer(6),
                    sh.MultiPoint(data["trees"]).buffer(4),
                    waiting.buffer(3),
                ]
            )
        )
    )
    # Am Ende der Auernheimergasse und links der Reinholdgasse
    # begrenzt ein dichter Gehölzsaum die Sicht über die Wiesen.
    if seestadt:
        from shapely.ops import substring

        belt = (
            substring(line, 4020, 4130)
            .buffer(34)
            .union(substring(line, 4130, 4320).buffer(-34, single_sided=True))
        )
        wood = wood.union(available.intersection(belt))
    sh.prepare(available)
    sh.prepare(wood)
    roots = {}
    samples = np.arange(0, line.length - 1, 4)
    if seestadt:
        samples = np.union1d(samples, np.arange(4010, 4320))
    for s in samples:
        p = np.array(line.interpolate(s).coords[0])
        f = np.array(line.interpolate(s + 1).coords[0]) - p
        for offset in (-1, 1):
            for lo, hi in [(7, 20), (20, 44)]:
                q = p + offset * rng.uniform(lo, hi) * np.array([-f[1], f[0]])
                point = sh.Point(q)
                if not available.contains(point):
                    continue
                forest = wood.contains(point)
                if not forest and rng.random() > 0.52:
                    continue
                cell = tuple(np.floor(q / 6))
                if any(
                    np.linalg.norm(q - roots[x, y]) < 5.5
                    for x in range(int(cell[0]) - 1, int(cell[0]) + 2)
                    for y in range(int(cell[1]) - 1, int(cell[1]) + 2)
                    if (x, y) in roots
                ):
                    continue
                roots[cell] = q
                h = rng.uniform(8, 15) if forest else rng.uniform(4.6, 10.5)
                parks["trees"].append(
                    {
                        "index": len(data["trees"]),
                        "height": round(h, 2),
                        "radius": round(min(3.7, h * rng.uniform(0.25, 0.39)), 2),
                        "trunk": round(h * 0.019, 3),
                        "offset": [0, 0],
                    }
                )
                data["trees"].extend(pairs([q]))


def houses(data):
    for house in data["buildings"]:
        shape = sh.Polygon(house["base"])
        if house.get("modern") is False or house["height"] > 11:
            continue
        house["residential"] = True
        # First zwischen den kurzen Giebelseiten rechteckiger Häuser.
        if (
            len(house["base"]) != 4
            or house["roof"] < 0.65
            or shape.area < 28
            or shape.area < 0.94 * shape.minimum_rotated_rectangle.area
        ):
            continue
        corners = np.array(house["base"])
        start = int(
            np.linalg.norm(corners[0] - corners[1])
            > np.linalg.norm(corners[1] - corners[2])
        )
        house["gable"] = start


def parking_rows(line):
    """Geschätzte Parkreihe rechts in der Auernheimergasse, mit freien Einfahrten."""
    return [
        sh.LineString([line.interpolate(a), line.interpolate(b)])
        .offset_curve(2.72)
        .buffer(1, cap_style="flat")
        for a, b in [(3782, 3818), (3827, 3869), (3883, 3917), (3934, 3964)]
    ]


def parking(data, line, surface, source, rows, route):
    import json

    from import_wien import OUTPUT
    from schleppkurve import bus_envelope
    from shapely.ops import substring

    size = json.loads(OUTPUT.with_name("leben").joinpath("verkehr.json").read_text())[
        "half_size"
    ]
    rng = random.Random(1998)
    occupied = []
    cars = []
    # In der Dumreichergasse und in der Auernheimergasse teilt sich der
    # Bus den Straßenraum mit einer einseitigen Reihe geparkter Autos.
    frames, _ = bus_envelope(line)
    sweep = sh.STRtree(sh.polygons(frames.reshape(-1, 4, 2)))
    narrow = (
        sh.union_all(rows).buffer(0.5)
        if route != "98a"
        else sh.union_all(
            [substring(line, a, b).buffer(6) for a, b in [(2760, 3160), (3515, 3710)]]
        )
    )
    clear = sh.union_all(
        [
            line.buffer(2.7).difference(narrow),
            line.buffer(1.59),
            sh.MultiPoint(data["stops"]).buffer(17),
            sh.MultiLineString(data["gates"]).buffer(0.5),
            sh.MultiLineString([c[:2] for c in data["crossings"]]).buffer(2.5),
        ]
    )
    sh.prepare(clear)
    sh.prepare(surface)
    lots = [
        polygon
        for polygon, attrs in source("FMZKVERKEHR1OGD", line.buffer(25))
        if attrs["LAYER"] == "Ruhender Verkehr"
    ]
    for polygon in lots + rows:
        rect = polygon.minimum_rotated_rectangle
        edges = np.diff(np.array(rect.exterior.coords[:3]), axis=0)
        lengths = np.linalg.norm(edges, axis=1)
        if max(lengths) < 4.8 or min(lengths) < 1.76:
            continue
        axis = edges[lengths.argmax()] / max(lengths)
        center = np.array(rect.centroid.coords[0])
        count = max(1, int(max(lengths) / 5.7))
        for i in range(count):
            if rng.random() > (0.84 if narrow.contains(rect.centroid) else 0.64):
                continue
            p = center + axis * max(lengths) * ((i + 0.5) / count - 0.5)
            right = np.array([-axis[1], axis[0]])
            footprint = sh.Polygon(
                [
                    p + x * size[0] * right + y * size[1] * axis
                    for x, y in [(1, 1), (1, -1), (-1, -1), (-1, 1)]
                ]
            )
            if (
                clear.intersects(footprint)
                or not surface.contains(footprint)
                or len(sweep.query(footprint, predicate="dwithin", distance=0.27))
                or not polygon.buffer(0.12).contains(footprint)
                or any(sh.distance(f, footprint) < 0.6 for f in occupied)
            ):
                continue
            occupied.append(footprint)
            if (
                np.array(line.interpolate(line.project(sh.Point(p))).coords[0]) - p
            ) @ right > 0:
                forward = -axis
            else:
                forward = axis
            cars.append(
                {
                    "position": pairs([p])[0],
                    "forward": [round(x, 6) for x in forward],
                    "variant": rng.randrange(9),
                }
            )
    return cars
