# SPDX-License-Identifier: AGPL-3.0-or-later
"""Beläge und Ausstattung auf der Fahrt von Aspern nach Eßling."""

import shapely as sh
from import_wien import pairs


def triangles(shape):
    faces = sh.constrained_delaunay_triangles(sh.set_precision(shape, 0.01))
    return [
        pairs(t.exterior.coords[:-1]) for t in sh.get_parts(faces) if t.area > 0.001
    ]


def ground(data, line, surface, source, parks):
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
    )
    concrete = sh.LineString([line.interpolate(0), line.interpolate(62)]).buffer(
        5, cap_style="flat"
    )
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


def decorate(data, line, surface, source, stops):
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

    # Freileitungen folgen jeweils einer Straßenseite. Keine Sehne
    # über eine Abzweigung oder durch ein Gebäude ziehen.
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
    for start, end, offset, step in [
        (10, 61, -1.62, 5),
        (123, 595, -1.67, 6),
        (655, 838, -1.55, 5),
        (1834, 1975, -1.55, 5),
        (2780, 3140, -1.47, 5),
        (4210, 4277, -1.53, 5),
        (5210, 5795, -1.72, 6),
        (6100, 6210, -1.6, 5),
    ]:
        for s in range(start, end, step):
            p, f, r = frame(s)
            q = p + offset * r
            run = sh.LineString([q - f, q + f])
            if surface.contains(run.buffer(0.25)) and run.distance(crossings) > 2:
                add("leitlinie", q, f, step * 0.39)
    for s in (4035, 4780, 6160):
        p, f, r = frame(s)
        if surface.contains(sh.Point(p).buffer(1.95)):
            add("tempo30", p, r)
    for s in range(117, 7740, 59):
        p, f, r = frame(s)
        if sh.Point(p).distance(crossings) > 6:
            add("kanal", p + 0.65 * r, f)
    for s in (879, 1137, 1331, 1421, 5939, 6068):
        q = rim(s)
        if q is not None:
            add("schutzwegtafel", q, frame(s)[2])
    for s in range(1428, 1446, 2):
        q = rim(s, gap=0.36)
        if q is not None:
            add("schulpoller", q, frame(s)[2])
    for s in (844, 845, 846, 5920, 5921, 5922, 5923):
        q = rim(s, -1, 0.98)
        if q is not None:
            add("radbuegel", q, frame(s)[2])
    for s in (3480, 4090, 4520, 4885, 6530, 6950, 7470):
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
    for target in (68, 606, 5439, 5671):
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
