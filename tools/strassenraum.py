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
