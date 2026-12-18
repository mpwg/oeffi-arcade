# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy>=2", "shapely>=2.1"]
# ///
"""Ordnet den Ladenfronten mögliche Blickrichtungen aus der Straßenbefahrung zu."""

import argparse
import csv
import json
import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from shapely import LineString, Polygon, STRtree

import panoramen
from import_wien import ORIGIN


@dataclass
class Front:
    name: str
    source: str
    start: np.ndarray
    end: np.ndarray


@dataclass
class View:
    index: int
    distance: float
    bearing: float
    angle: float


def fronts(rows):
    for row in rows:
        a, b = np.asarray(row["edge"], dtype=float)
        start = a
        for unit in row["units"]:
            end = a + unit["until"] * (b - a)
            if "shop" in unit:
                yield Front(unit["shop"]["name"], unit["source"], start, end)
            start = end


def candidates(start, end, cameras, buildings):
    a, b = np.asarray([start, end], dtype=float)
    cameras = np.asarray(cameras, dtype=float)
    if not len(cameras):
        return []
    center = (a + b) / 2
    width = np.linalg.norm(b - a)
    # Die Kanten verlaufen von links nach rechts, Z zeigt nach Süden.
    dx, dz = (b - a) / width
    normal = np.array([-dz, dx])
    delta = cameras - center
    distance = np.linalg.norm(delta, axis=1)
    cosine = (delta @ normal) / np.maximum(distance, 1e-6)
    valid = (distance >= 2) & (distance <= 45) & (cosine >= .5)
    # Geringe Schrägsicht bevorzugen. Sehr nahe Bilder zeigen oft nur ein Detail.
    score = 35 * (1 - cosine) + abs(distance - max(8, width * .8))
    result = []
    for i in np.argsort(np.where(valid, score, np.inf), kind="stable"):
        if not valid[i]:
            break
        if any(np.linalg.norm(cameras[i] - cameras[v.index]) < 3 for v in result):
            continue
        # Vor der Hauskante enden, damit das Zielhaus nicht selbst verdeckt.
        sight = LineString([cameras[i], center + .1 * normal])
        if buildings.query(sight, predicate="intersects").size:
            continue
        bearing = math.degrees(math.atan2(-delta[i, 0], delta[i, 1])) % 360
        angle = math.degrees(math.acos(min(1, cosine[i])))
        result.append(View(int(i), float(distance[i]), bearing, angle))
        if len(result) == 2:
            break
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--auswahl", type=Path, default=panoramen.SITES)
    parser.add_argument("--tabelle", type=Path, help="Lokale Verpixelungstabelle")
    parser.add_argument("--lieferung", type=Path, help="Nur vollständige Sensor-ZIPs zulassen")
    args = parser.parse_args()
    with args.auswahl.open(encoding="utf-8-sig", newline="") as stream:
        sites = panoramen.selection(stream)
        stream.seek(0)
        rows = list(csv.DictReader(stream))
    issues = panoramen.audit(sites, panoramen.current_table(args.tabelle), args.lieferung)
    rows = [r for r in rows if r["bildname"].strip().casefold() not in issues]
    cameras = [(float(r["ost_epsg31256_m"]) - ORIGIN[0], ORIGIN[1] - float(r["nord_epsg31256_m"]))
               for r in rows]
    assets = panoramen.ROOT / "assets"
    city = json.loads((assets / "13a.json").read_text())
    buildings = STRtree([Polygon(house["base"]) for house in city["buildings"]])
    shops = json.loads((assets / "haus/lokale.json").read_text())
    writer = csv.writer(sys.stdout)
    writer.writerow(["front", "geschaeft", "osm", "rang", "bildname", "los", "trajektorie",
                     "aufnahmezeit", "streckenmeter", "blick_grad", "schraeg_grad", "abstand_m"])
    counts = [0, 0, 0]
    for number, front in enumerate(fronts(shops), 1):
        hits = candidates(front.start, front.end, cameras, buildings)
        counts[len(hits)] += 1
        key = [number, front.name, front.source]
        if not hits:
            writer.writerow(key + [0] + [""] * 8)
        for rank, hit in enumerate(hits, 1):
            row = rows[hit.index]
            writer.writerow(key + [rank, row["bildname"], row["los"], row["trajektorie"],
                                   row["aufnahmezeit"], row["streckenmeter"],
                                   round(hit.bearing, 1) % 360, round(hit.angle, 1),
                                   round(hit.distance, 2)])
    print(f"{sum(counts)} Fronten · zwei Ansichten {counts[2]} · eine {counts[1]} · "
          f"offen {counts[0]} · gesperrte oder fehlende Standorte {len(issues)}", file=sys.stderr)
    return int(not rows)


if __name__ == "__main__":
    sys.exit(main())
