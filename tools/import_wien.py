# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Erzeugt die 13A-Karte aus der Wiener Mehrzweckkarte und der Dachvermessung."""

import json
import re
import subprocess
from collections import defaultdict
from pathlib import Path
from zipfile import ZipFile

import numpy as np
from shapely import (
    LineString,
    Point,
    STRtree,
    constrained_delaunay_triangles,
    get_parts,
    set_precision,
    transform,
    union_all,
)
from shapely.geometry import Polygon, shape
from shapely.ops import split

CACHE = Path(__file__).resolve().parent / ".cache"
OUTPUT = CACHE.parents[1] / "assets/wien.json"
ORIGIN = np.array([1258.7717978866797, 340333.6514984518])  # GK M34, EPSG:31256
BBOX = "16.3465,48.1957,16.3566,48.2029,EPSG:4326"

# Vorderachse. Der Verlauf folgt der OSM-Relation 2185948 in Richtung
# Hauptbahnhof. Die Fahrlinie ist an die vermessenen Fahrbahnränder angepasst.
# Vor der Kaunitzgasse holt der Bus links aus, damit der Nachläufer Platz hat.
ROUTE = [
    [-3.23, -24],
    [-2.08, 0],
    [0.2, 42],
    [2.28, 81],
    [3.3, 89],
    [7.05, 115],
    [8.52, 126],
    [12.1, 151],
    [14.1, 162],
    [17.12, 176],
    [28.45, 220],
    [37.6, 249],
    [46, 276],
    [48.45, 282],
    [61.1, 312],
    [65.35, 321.78],
    [69.75, 331],
    [78.8, 349],
    [83.7, 358.7],
    [85.6, 362],
    [87.6, 364.55],
    [90.15, 366.15],
    [92.9, 367],
    [96, 367.15],
    [100, 366.85],
    [107.5, 366.4],
    [135, 368.25],
    [170, 370.3],
    [183, 370.85],
    [202.5, 370.75],
    [246, 374.1],
    [292, 377.42],
    [324, 379.7],
    [325.93, 379.87],
    [327.85, 380.05],
    [329.81, 380.19],
    [331.85, 380.25],
    [334.01, 380.19],
    [336.26, 380.04],
    [338.56, 379.84],
    [340.86, 379.64],
    [343.12, 379.48],
    [345.28, 379.42],
    [347.32, 379.48],
    [349.18, 379.72],
    [350.88, 380.12],
    [352.53, 380.57],
    [354.23, 380.97],
    [355.93, 381.44],
    [357.54, 381.92],
    [359.01, 382.49],
    [360.31, 383.29],
    [361.39, 384.31],
    [362.27, 385.53],
    [362.94, 386.96],
    [363.46, 388.54],
    [363.91, 390.19],
    [364.39, 391.81],
    [364.93, 393.37],
    [365.5, 394.9],
    [366.08, 396.42],
    [366.64, 397.96],
    [367.16, 399.54],
    [367.63, 401.17],
    [368.07, 402.83],
    [368.47, 404.53],
    [368.85, 406.25],
    [369.2, 408],
    [369.54, 409.76],
    [369.86, 411.54],
    [370.1, 413.4],
    [370.25, 415.35],
    [370.31, 417.39],
    [370.34, 419.46],
    [370, 436],
    [369.9, 455.75],
    [368.9, 466.9],
    [367.35, 478],
]
STOPS = [ROUTE[1], ROUTE[15], ROUTE[-3]]
CORRIDOR = LineString(ROUTE).buffer(95)
# An den Abzweigungen und an der Endhaltestelle blickt man weit über
# die Sperren hinaus. Für die Kulisse reichen hier Straßen und Baukörper.
SCENERY = union_all(
    [
        CORRIDOR,
        LineString([(95, 370), (164, 500), (233, 600)]).buffer(52),
        LineString([(360, 385), (425, 401), (577, 365)]).buffer(55),
        LineString([(370, 465), (365, 610)]).buffer(44),
    ]
)


def download(name, url):
    CACHE.mkdir(exist_ok=True)
    file = CACHE / name
    if not file.exists():
        temp = file.with_suffix(".part")
        subprocess.run(
            ["curl", "-fsSL", "--retry", "2", url, "-o", str(temp)], check=True
        )
        temp.replace(file)
    return file


def layer(name, area=CORRIDOR):
    url = (
        "https://data.wien.gv.at/daten/geo?service=WFS&request=GetFeature&version=1.0.0"
        f"&typeName=ogdwien:{name}&outputFormat=application/json&srsName=EPSG:31256&bbox={BBOX}"
    )
    data = json.loads(download(name + ".json", url).read_bytes())
    if data["totalFeatures"] != len(data["features"]):
        raise ValueError(f"{name} unvollständig")
    for record in data["features"]:
        geometry = transform(
            shape(record["geometry"]), lambda xy: (xy - ORIGIN) * [1, -1]
        )
        if geometry.intersects(area):
            yield geometry, record["properties"]


def pairs(points):
    return [[round(x, 2), round(z, 2)] for x, z in points]


def roads(area=SCENERY, source=layer, clearance=None):
    pavement = {
        "Fahrbahn",
        "Schienenbereich",
        "Zebrastreifen",
        "Fahrbahnschwelle",
        "Ruhender Verkehr",
    }
    tiles = [
        geom
        for geom, data in source("FMZKVERKEHR1OGD", area)
        if data["LAYER"] in pavement
    ]
    road = set_precision(union_all(tiles), 0.01).simplify(0.05)
    if clearance:
        road = clearance(road)
    # Erst vereinigen, dann den Rand ausschneiden. So entstehen keine
    # Kollisionskanten an Blattgrenzen oder an den Enden des Ausschnitts.
    edges = get_parts(road.boundary.intersection(area))
    curbs = [
        pairs([p, q])
        for line in edges
        for p, q in zip(line.coords, line.coords[1:])
        if p != q
    ]
    triangular = constrained_delaunay_triangles(road.intersection(area))
    return [pairs(face.exterior.coords[:-1]) for face in get_parts(triangular)], curbs


def roof_meshes(tiles):
    """Im Wiener LOD2-DXF trägt das Dachnetz die Farbe 24, der Layer die Bezugsnummer."""
    for tile in tiles:
        name = f"{tile}_lod2_dxf.zip"
        url = (
            f"https://www.wien.gv.at/ma41datenviewer/downloads/geodaten/lod2_dxf/{name}"
        )
        with ZipFile(download(name, url)) as archive:
            dxf = archive.read(archive.namelist()[0]).replace(b"\r", b"")
        for mesh in dxf.split(b"\nPOLYLINE\n")[1:]:
            header = re.search(rb"\n  8\n(\d+)\n 62\n *24\n", mesh[:180])
            if not header:
                continue
            key = header[1].decode()
            vertices = []
            for x, y, z in re.findall(
                rb"\n 10\n([^\n]+)\n 20\n([^\n]+)\n 30\n([^\n]+)\n 70\n *192\n", mesh
            ):
                vertices.append(
                    (float(x) - ORIGIN[0], ORIGIN[1] - float(y), float(z))
                )
            yield key, vertices, mesh


def roof_vertices(tiles):
    roofs = defaultdict(list)
    for key, vertices, _ in roof_meshes(tiles):
        roofs[key].extend(vertices)
    return roofs


def outlines(polygon):
    """Einfache Umringe für das Mesh erzeugen, ohne die Innenhöfe zu überbauen."""
    if not polygon.interiors:
        for piece in get_parts(set_precision(polygon, 0.01)):
            if not piece.is_empty:
                yield piece.exterior.coords[:-1]
        return
    courtyard = Polygon(polygon.interiors[0])
    x = courtyard.representative_point().x
    _, low, _, high = polygon.bounds
    section = LineString([(x, low - 1), (x, high + 1)])
    for part in get_parts(split(polygon, section)):
        yield from outlines(part)


def architecture(addresses):
    """Nur eindeutige Angaben übernehmen, auch bei mehreren Adressen im Baukörper."""
    years = {a["BAUJAHR"] for a in addresses if a["BAUJAHR"]}
    floors = {a["GESCH_ANZ"] for a in addresses if a["GESCH_ANZ"]}
    postwar = {"nach 1945", "1946-1976", "Nach 1976"}
    eras = {
        a["BAUJAHR"] > 1945 if a["BAUJAHR"] else a["L_BAUJ"] in postwar
        for a in addresses
        if a["BAUJAHR"] or a["L_BAUJ"] not in (None, "Keine Angabe")
    }
    return {
        key: next(iter(values))
        for key, values in (("year", years), ("floors", floors), ("modern", eras))
        if len(values) == 1
    }


def buildings(
    area=SCENERY, source=layer, tiles=("102079", "102080", "103079", "103080")
):
    roofs = roof_vertices(tiles)
    addresses = list(source("GEBAEUDEINFOOGD", area))
    points = STRtree([point for point, _ in addresses])
    by_code = {record["ACD"]: record for _, record in addresses}
    result = []
    for geom, data in source("FMZKBKMOGD", area):
        if data["LAYER"] not in {"Gebäude", "Überbauung"} or not data["O_KOTE"]:
            continue
        eaves = data["O_KOTE"]
        height = eaves - data["HOEHE_DGM"]
        if height <= 0:
            continue
        for part in get_parts(geom):
            if part.area < 3:
                continue
            # Der Adresscode kann vom BEZUG abweichen. Punkte im tatsächlichen
            # Baukörper sind eindeutiger als die Zuordnung zur ganzen Liegenschaft.
            records = [addresses[i][1] for i in points.query(part, predicate="covers")]
            if not records and data["BEZUG"] in by_code:
                records = [by_code[data["BEZUG"]]]
            details = architecture(records)
            outline = part.simplify(0.15)
            # Mehrere Baukörper können dieselbe Bezugsnummer besitzen.
            # Nur Stützpunkte an diesem Grundriss für den First berücksichtigen.
            peak = max(
                (
                    z
                    for x, y, z in roofs.get(data["BEZUG"], ())
                    if eaves < z < eaves + 12 and part.contains(Point(x, y))
                ),
                default=eaves,
            )
            for ring in outlines(outline):
                result.append(
                    {
                        "base": pairs(ring),
                        "height": round(height, 2),
                        "roof": round(peak - eaves, 2),
                        **details,
                    }
                )
    return result


def main():
    road, curbs = roads()
    trees = pairs(g.coords[0] for g, p in layer("BAUMKATOGD") if p["BAUMHOEHE"])
    city = {
        "route": ROUTE,
        "stops": STOPS,
        "road": road,
        "curbs": curbs,
        "buildings": buildings(),
        "trees": trees,
    }
    OUTPUT.write_text(json.dumps(city, separators=(",", ":"), allow_nan=False) + "\n")


if __name__ == "__main__":
    main()
