# SPDX-License-Identifier: AGPL-3.0-or-later
"""Beläge und Ausstattung auf der Fahrt nach Eßling."""

import itertools

import shapely as sh
from import_wien import pairs


def triangles(shape):
    faces = sh.constrained_delaunay_triangles(sh.set_precision(shape, 0.01))
    return [
        pairs(t.exterior.coords[:-1]) for t in sh.get_parts(faces) if t.area > 0.001
    ]


def ground(data, line, surface, source, parks, rows, route):
    # Die befahrbare Fläche bleibt vollständig erhalten. Nur die sichtbare
    # Deckschicht wird an den Grenzen der Parkbuchten und Bussteige geteilt.
    area = (
        line.buffer(80)
        .union(sh.Point(data["stops"][0]).buffer(245))
        .union(sh.Point(data["stops"][-1]).buffer(185))
    )
    lots = sh.union_all(
        [
            g
            for g, a in source("FMZKVERKEHR1OGD", area)
            if a["LAYER"] == "Ruhender Verkehr"
        ]
        + rows
    )
    station = (line.length - 62, line.length) if route == "88b-r" else (0, 62)
    concrete = sh.LineString(line.interpolate(station)).buffer(5, cap_style="flat")
    remaining = surface
    layers = {}
    for key, mask in [("beton", concrete), ("parkstreifen", lots)]:
        layers[key] = triangles(remaining.intersection(mask))
        remaining = remaining.difference(mask)
    layers["asphalt"] = triangles(remaining)
    parks["surfaces"] = layers

    # Auf den unbefestigten Banketten endet der Asphalt ohne Randstein.
    paths = sh.union_all(
        [
            g
            for g, a in source("FMZKVERKEHR2OGD", area)
            if a["LAYER"] in ("Gehsteig", "Gehweg, Radweg", "Befestigte Fläche")
        ]
    )
    # Schmale Steige zwischen Fahrbahn und Grünstreifen.
    platforms = {
        "88b": [(2612, 2632, 2.55), (3119, 3139, 3.2), (3994, 4014, 3.25)],
        "88b-r": [(9, 30, 2.65), (417, 439, 2.85), (1480, 1501, 2.75)],
        "98a": [],
    }[route]
    if platforms:
        for start, end, side in platforms:
            strip = sh.LineString([line.interpolate(start), line.interpolate(end)])
            platform = strip.offset_curve(side).buffer(1.16, cap_style="flat")
            paths = paths.union(platform)
        parks["grass"] = triangles(
            sh.union_all(sh.polygons(parks["grass"])).difference(paths)
        )
    banks = paths.buffer(0.33, quad_segs=2)
    sh.prepare(banks)
    parks["kerbs"] = [
        i
        for i, edge in enumerate(data["curbs"])
        if banks.intersects(sh.LineString(edge).centroid)
    ]
    layers["gehweg"] = triangles(
        paths.intersection(line.buffer(17)).difference(surface).simplify(0.08)
    )
    # Ackerflächen am östlichen Stadtrand bis zum Horizont fortsetzen.
    crop = {}
    houses = sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    clear = surface.buffer(1.35).union(houses).union(paths)
    for polygon, attrs in source("FMZKGRUEN1OGD", area):
        if attrs["LAYER"] != "Feld, Acker":
            continue
        key = "stoppel" if int(polygon.area) % 5 == 0 else "acker"
        crop.setdefault(key, []).extend(
            triangles(polygon.simplify(0.12).difference(clear))
        )
    layers.update(crop)
    # Gras an den unbefestigten Rändern. Kein Rasen unter Ackerflächen.
    verge = (
        surface.buffer(1.45, quad_segs=2)
        .difference(surface.buffer(0.09))
        .intersection(line.buffer(10))
        .difference(paths.union(houses))
    )
    lawn = sh.union_all(sh.polygons(parks["grass"])).union(verge)
    farms = sh.union_all([sh.Polygon(t) for faces in crop.values() for t in faces])
    parks["grass"] = triangles(lawn.difference(farms).difference(surface.buffer(0.08)))
    # Kronen der Allee dürfen über den Fahrbahnrand ragen. Der Stamm
    # bleibt am Katasterpunkt und das Lichtraumprofil des Busses frei.
    for tree in parks["trees"]:
        root = sh.Point(data["trees"][tree["index"]])
        if tree["height"] > 8 and tree["radius"] < 2.6:
            space = line.distance(root) - 1.9
            tree["radius"] = round(
                max(tree["radius"], min(space, tree["height"] * 0.29, 4.2)), 2
            )


def skyline(data, line, source):
    """Über die Felder sieht man die Häuser am gegenüberliegenden Rand."""
    from import_wien import outlines

    close = (
        line.buffer(80)
        .union(sh.Point(data["stops"][0]).buffer(245))
        .union(sh.Point(data["stops"][-1]).buffer(185))
    )
    distant = line.buffer(245)
    for polygon, attrs in source("FMZKBKMOGD", distant):
        if (
            attrs["LAYER"] != "Gebäude"
            or not attrs["O_KOTE"]
            or polygon.intersects(close)
            or polygon.area < 46
        ):
            continue
        height = attrs["O_KOTE"] - attrs["HOEHE_DGM"]
        if height < 3:
            continue
        for part in sh.get_parts(polygon):
            for base in outlines(part.simplify(0.65)):
                data["buildings"].append(
                    {
                        "base": pairs(base),
                        "height": round(height, 2),
                        "residential": True,
                        "roof": 1.55 if height < 8 else 0.25,
                    }
                )


def decorate(data, line, surface, source, stops, route):
    """Setze Ausstattung in den lokalen Achsen der Straßenabschnitte."""
    import math

    import numpy as np

    items = stops["surroundings"]
    edge = surface.boundary
    buildings = sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    obstacles = sh.union_all(
        [
            surface,
            buildings,
            sh.MultiPoint(data["trees"]).buffer(0.42),
            sh.MultiPoint(
                [p for points in stops["waits"].values() for p in points]
            ).buffer(0.65),
        ]
    )
    sh.prepare(obstacles)

    def frame(s):
        p = np.array(line.interpolate(s).coords[0])
        f = np.array(line.interpolate(s + 0.5).coords[0]) - p
        f /= np.linalg.norm(f)
        return p, f, np.array([-f[1], f[0]])

    def rim(s, side=1, gap=0.47):
        p, _, r = frame(s)
        cut = edge.intersection(sh.LineString([p, p + side * 12 * r]))
        if cut.is_empty:
            return None
        q = p + side * (sh.Point(p).distance(cut) + gap) * r
        if not obstacles.intersects(sh.Point(q).buffer(min(gap * 0.8, 0.32))):
            return q
        return None

    def add(key, p, axis, length=1):
        angle = math.degrees(math.atan2(axis[1], axis[0]))
        item = {"parts": [key], "at": pairs([p])[0], "yaw": round(angle, 3)}
        if length != 1:
            item["scale"] = [round(length, 3), 1, 1]
        items.append(item)

    # Abstände entlang der geglätteten Fahrlinie. Die Rückfahrt erreicht
    # die Hauptstraße erst an der Seefeldergasse.
    if route == "88b-r":
        spans = [
            (23, 432, -1),
            (463, 1005, 1),
            (1075, 1260, 1),
            (1310, 1500, -1),
            (1535, 1750, 1),
        ]
        markings = [
            (580, 1010, -1.7, 6),
            (1085, 1240, -1.42, 6),
            (1590, 1850, -1.56, 6),
            (2095, 2290, -1.9, 6),
            (2390, 2795, -2.5, 6),
            (2810, 2950, -2.1, 5),
            (2990, 3450, -2.95, 6),
            (3630, 4270, -1.55, 6),
            (4445, 4510, -1.8, 5),
            (4630, 4700, -2.65, 5),
        ]
        speed = (65, 510, 1320)
        signs = (2050, 2850, 4553)
        bollards = range(2365, 2381, 2)
        racks = (2095, 2096, 2097, 2906, 2907, 2908)
        bins = (150, 345, 708, 1130, 1854, 2910)
        lights = (2060, 2361, 2623, 2856, 3541, 4711)
    elif route == "88b":
        spans = [
            (2430, 2940, 1),
            (3000, 3330, -1),
            (3670, 4000, -1),
            (4040, 4110, 1),
            (4145, 4350, 1),
            (4380, 4430, -1),
        ]
        markings = [
            (145, 224, -2.35, 5),
            (318, 410, -1.7, 5),
            (552, 1185, -1.52, 6),
            (1395, 1840, -2.65, 6),
            (2030, 2320, -2.5, 6),
            (2480, 2925, -1.68, 6),
            (3360, 3635, -1.97, 5),
            (3690, 3745, -2.35, 5),
            (3780, 3960, -0.55, 5),
            (4145, 4330, -1.48, 5),
        ]
        speed = (2520, 3680)
        signs = (278, 450, 2360)
        bollards = (*range(2380, 2396, 2), 4014, 4016, 4018)
        racks = (225, 226, 227, 2600, 2601, 2602)
        bins = (2750, 3240, 3770, 3950, 4225)
        lights = (126, 1307, 2017, 2249)
    else:
        spans = [
            (1510, 2440, 1),
            (2550, 2735, 1),
            (2760, 3745, -1),
            (3770, 3910, 1),
            (3950, 4260, 1),
            (4320, 5140, -1),
            (6420, 7130, -1),
            (7180, 7760, 1),
        ]
        markings = [
            (10, 61, -1.62, 5),
            (123, 595, -1.67, 6),
            (655, 838, -1.55, 5),
            (1834, 1975, -1.55, 5),
            (2780, 3140, -1.47, 5),
            (4210, 4277, -1.53, 5),
            (5210, 5795, -1.72, 6),
            (6100, 6210, -1.6, 5),
        ]
        speed = (4035, 4780, 6160)
        signs = (879, 1137, 1331, 1421, 5939, 6068)
        bollards = range(1428, 1446, 2)
        racks = (844, 845, 846, 5920, 5921, 5922, 5923)
        bins = (3480, 4090, 4520, 4885, 6530, 6950, 7470)
        lights = (68, 606, 5439, 5671)

    # Freileitungen folgen jeweils einer Straßenseite. Keine Sehne
    # über eine Abzweigung oder durch ein Gebäude ziehen.
    data["lamps"] = [
        pt
        for pt in data["lamps"]
        if not any(a <= line.project(sh.Point(pt)) <= b for a, b, _ in spans)
    ]
    for start, end, side in spans:
        prev = None
        for s in range(start, end, 32):
            for delta in (0, -2, 2, -5, 5, -8, 8):
                q = rim(s + delta, side, 0.62)
                if q is None or line.distance(sh.Point(q)) > 7.5:
                    continue
                add("holzmast", q, -side * frame(s + delta)[2])
                if prev is not None:
                    seg = sh.LineString([prev, q])
                    if seg.length < 53 and buildings.disjoint(seg):
                        add("freileitung", (q + prev) / 2, q - prev, seg.length)
                prev = q
                break
    # Markierungen nur auf durchgehender Fahrbahn zwischen Querungen.
    crossings = sh.MultiLineString([c[:2] for c in data["crossings"]])
    for start, end, offset, step in markings:
        for s in range(start, end, step):
            p, f, r = frame(s)
            q = p + offset * r
            run = sh.LineString([q - f, q + f])
            if surface.contains(run.buffer(0.25)) and run.distance(crossings) > 2:
                add("leitlinie", q, f, step * 0.39)
    for s in speed:
        p, f, r = frame(s)
        if surface.contains(sh.Point(p).buffer(1.95)):
            add("tempo30", p, r)
    for s in (
        range(117, int(line.length) - 30, 59)
        if route != "98a"
        else range(117, 7740, 59)
    ):
        p, f, r = frame(s)
        if sh.Point(p).distance(crossings) > 6:
            add("kanal", p + 0.65 * r, f)
    for s in signs:
        q = rim(s)
        if q is not None:
            add("schutzwegtafel", q, frame(s)[2])
    for s in bollards:
        q = rim(s, gap=0.36)
        if q is not None:
            add("schulpoller", q, frame(s)[2])
    for s in racks:
        q = rim(s, -1, 0.98)
        if q is not None:
            add("radbuegel", q, frame(s)[2])
    for s in bins:
        for i in range(6 if s == 6530 else 2):
            q = rim(s + 0.72 * i, 1, 0.65)
            if q is not None:
                add("altpapier" if i % 2 else "restmuell", q, -frame(s)[1])
    for g, a in source("FMZKBKMOGD", line.buffer(10)):
        if a["LAYER"] != "Stationseinrichtung" or not 5 < g.area < 8:
            continue
        pos = np.array(g.centroid.coords[0])
        p, f, r = frame(line.project(g.centroid))
        axis = r * np.sign((pos - p) @ r)
        box = sh.LineString([pos - 2.7 * f, pos + 2.7 * f]).buffer(
            1.15, cap_style="flat"
        )
        if not box.intersects(surface.union(buildings)):
            add("wartehaus", pos, axis)
    for name in data["names"][1:]:
        station = stops["stations"][name]
        x, z = station[0]["at"]
        station.append({"at": [x + 0.15, z + 0.45], "parts": ["papierkorb"]})
    # Die Querungen werden aus den Schutzwegachsen der Wiener Karte
    # bestimmt. Phasen und Rufabstände sind Spielparameter.
    sites = []
    for target in lights:
        a, b, width = min(
            data["crossings"],
            key=lambda c: (
                abs(line.project(sh.LineString(c[:2]).centroid) - target)
                if line.intersects(sh.LineString(c[:2]))
                else math.inf
            ),
        )
        s = line.project(sh.LineString([a, b]).intersection(line).centroid)
        stop = round(s - width / 2 - 2.2, 2)
        for delta in (0, -1, 1, -2, 2, -3):
            q = rim(stop + delta)
            if q is not None:
                break
        if q is None:
            raise ValueError(f"Kein Ampelmast bei {target}")
        sites.append(
            {
                "line": stop,
                "clear": round(s + 21, 2),
                "pole": pairs([q])[0],
                "walk": [a, b],
                "advance": 65,
                "offset": target % 13,
            }
        )
    return sites


def gardens(data, line, surface, source, stops, route):
    import math

    import numpy as np
    from donaustadt import span

    items = stops["surroundings"]
    houses = sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    shops = {
        "88b": [(1750, 2400)],
        "88b-r": [(2110, 3050)],
        "98a": [(110, 600), (5220, 5810)],
    }[route]
    balconies = {
        "88b": [(2440, 2860)],
        "88b-r": [(1750, 2020), (2800, 2990)],
        "98a": [(640, 840), (1750, 2010), (5900, 6100)],
    }[route]
    for h in data["buildings"]:
        g = sh.Polygon(h["base"])
        if g.contains(sh.Point(14518, -2033)):
            h.update(gable=1, roof=3.45, floors=2)
        if g.distance(line) > 22:
            continue
        s = line.project(g.centroid)
        if any(a < s < b for a, b in shops) and h["height"] >= 6.5 and g.area > 85:
            h.pop("residential", None)
            h["retail"] = True
        if any(a < s < b for a, b in balconies) and h["height"] >= 8 and g.area > 120:
            h["balconies"] = True
            h["residential"] = True

    waiting = sh.MultiPoint([p for points in stops["waits"].values() for p in points])
    blocked = sh.union_all(
        [
            surface.buffer(0.35),
            houses.buffer(0.4),
            waiting.buffer(0.9),
            sh.MultiPoint([i["at"] for i in items]).buffer(0.65),
        ]
    )
    sh.prepare(blocked)
    green = sh.union_all(
        [
            g
            for g, a in source("FMZKGRUEN2OGD", line.buffer(14))
            if a["LAYER"] in ("Grünfläche", "Sonstige Grünfläche")
        ]
    )
    sh.prepare(green)
    # Nur straßenseitige Gartenränder. Tore und befestigte Zufahrten frei lassen.
    for patch in sh.get_parts(green):
        if patch.area < 15 or patch.distance(houses) > 4:
            continue
        coords = np.array(patch.simplify(0.22).exterior.coords)
        for a, b in itertools.pairwise(coords):
            length = np.linalg.norm(b - a)
            if not 3.8 < length < 54:
                continue
            u = (b - a) / length
            mid = (a + b) * 0.5
            s = line.project(sh.Point(mid))
            f = (
                np.array(line.interpolate(s + 0.5).coords[0])
                - line.interpolate(s).coords[0]
            )
            if abs(u @ f) < 0.43:
                continue
            normal = np.array([-u[1], u[0]])
            v = np.array(line.interpolate(s).coords[0]) - mid
            if not 3.5 < np.linalg.norm(v) < 10:
                continue
            p = mid - np.sign(normal @ v) * 0.55 * normal
            segment = sh.LineString(
                [p - u * (length / 2 - 0.4), p + u * (length / 2 - 0.4)]
            )
            if not green.contains(segment) or blocked.intersects(segment.buffer(0.36)):
                continue
            span(
                items,
                u,
                length - 0.45,
                math.ceil(length / 2.5),
                f"gartenhecke-{int(s) % 3}",
                p,
                math.degrees(math.atan2(u[1], u[0])),
                0.84 + int(s) % 5 * 0.12,
            )
    if route != "98a":
        return
    # Einfache Folientunnel in der Gärtnerei gegenüber der U2.
    start = sh.Point(data["stops"][0])
    f = np.array(line.interpolate(26).coords[0]) - line.interpolate(25).coords[0]
    f /= np.linalg.norm(f)
    right = np.array([-f[1], f[0]])
    trees = sh.MultiPoint(data["trees"])
    for offset in (11.8, 23.8):
        p = np.array(start.coords[0]) - right * offset
        shape = sh.LineString([p - 16 * f, p + 16 * f]).buffer(2.84, cap_style="flat")
        if (
            shape.intersects(houses)
            or shape.intersects(surface)
            or shape.distance(trees) < 0.5
        ):
            continue
        items.append(
            {
                "parts": ["folientunnel"],
                "at": pairs([p])[0],
                "yaw": round(math.degrees(math.atan2(f[1], f[0])), 3),
                "scale": [32, 0.88, 1],
            }
        )
    for key, offset in [("zaun-2", 7.45), ("gartenhecke-1", 8.0)]:
        span(
            items,
            f,
            38,
            16,
            key,
            np.array(start.coords[0]) + f * 2 - right * offset,
            math.degrees(math.atan2(f[1], f[0])),
            0.84,
        )


def evergreens(data, line, surface, source, stops, route):
    """Ergänzte Nadelgehölze in Vorgärten, keine Katasterbäume."""
    import math
    import random

    import numpy as np

    rng = random.Random(98)
    garden = sh.union_all(
        [
            g
            for g, a in source("FMZKGRUEN2OGD", line.buffer(22))
            if a["LAYER"] in ("Grünfläche", "Sonstige Grünfläche")
        ]
    )
    walls = sh.union_all([sh.Polygon(h["base"]) for h in data["buildings"]])
    items = stops["surroundings"]
    obstacles = sh.union_all(
        [
            walls,
            surface.buffer(0.9),
            sh.MultiPoint(data["trees"]).buffer(1.5),
            sh.MultiPoint([i["at"] for i in items]).buffer(0.55),
        ]
    )
    space = garden.intersection(walls.buffer(12)).difference(obstacles)
    sh.prepare(space)
    start, end = {
        "88b-r": (25, 2180),
        "88b": (2450, int(line.length)),
        "98a": (1450, 7750),
    }[route]
    for s in range(start, end, 5):
        if 5170 < s < 5920:
            continue
        p = np.array(line.interpolate(s).coords[0])
        f = np.array(line.interpolate(s + 1).coords[0]) - p
        r = np.array([-f[1], f[0]])
        for side in (-1, 1):
            if rng.random() > 0.46:
                continue
            for offset in (rng.uniform(5, 9), rng.uniform(9, 15)):
                q = p + side * r * offset
                fir = rng.random() < 0.54
                radius = rng.uniform(1.25, 2.1) if fir else rng.uniform(0.53, 0.98)
                if not space.contains(sh.Point(q).buffer(radius, quad_segs=4)):
                    continue
                height = radius * (
                    rng.uniform(4.4, 6.3) if fir else rng.uniform(2.7, 4.2)
                )
                items.append(
                    {
                        "parts": ["fichte" if fir else "thuje"],
                        "at": pairs([q])[0],
                        "yaw": round(math.degrees(math.atan2(f[1], f[0])), 2),
                        "scale": [round(radius, 2), round(height, 2), round(radius, 2)],
                    }
                )
                break
