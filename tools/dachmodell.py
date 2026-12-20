# SPDX-License-Identifier: AGPL-3.0-or-later
"""Dreiecksnetze der Wiener Dachvermessung für passende Baukörper."""

import re
from collections import Counter, defaultdict

import numpy as np
import shapely as sh
from import_wien import roof_meshes


def survey(tiles):
    by_key = defaultdict(list)
    for key, vertices, mesh in roof_meshes(tiles):
        # DXF Polyface zählt ab eins. Negative Indizes bezeichnen
        # unsichtbare Kanten und gehören trotzdem zur Fläche.
        records = re.findall(
            rb"\n 71\n *(-?\d+)\n 72\n *(-?\d+)\n 73\n *(-?\d+)(?:\n 74\n *(-?\d+))?",
            mesh,
        )
        for record in records:
            indices = [abs(int(x)) - 1 for x in record if x and int(x)]
            if len(indices) < 3:
                continue
            for i in range(1, len(indices) - 1):
                by_key[key].append(
                    [vertices[j] for j in (indices[0], indices[i], indices[i + 1])]
                )
    return by_key


def match(base, eaves, candidates):
    if not candidates or base.area < 10:
        return None
    xyz = np.array(candidates)
    # Eine Bezugsnummer kann für mehrere Nebengebäude gelten.
    centers = xyz[:, :, :2].mean(axis=1)
    keep = sh.contains_xy(base, centers[:, 0], centers[:, 1])
    faces = xyz[keep]
    if not len(faces):
        return None
    faces[:, :, 2] -= eaves
    if faces[:, :, 2].min() < -0.55 or not 0.42 < faces[:, :, 2].max() < 12:
        return None
    faces[:, :, 2] = np.maximum(faces[:, :, 2], 0)
    # Auf der vereinfachten Wandkontur liegende Randpunkte einrasten.
    exterior = base.boundary
    for v in faces.reshape(-1, 3):
        p = sh.Point(v[:2])
        if exterior.distance(p) < 0.16:
            v[:2] = exterior.interpolate(exterior.project(p)).coords[0]
    faces = faces.round(2)
    projected = sh.polygons(faces[:, :, :2])
    valid = sh.area(projected) > 0.001
    flat = projected[valid]
    cover = sh.union_all(flat)
    if (
        abs(sh.area(flat).sum() - cover.area) > 0.015
        or cover.symmetric_difference(base).area > base.length * 0.006
        or not cover.is_valid
        or cover.geom_type != "Polygon"
        or cover.interiors
    ):
        return None
    # Die offenen Außenkanten schließen die Giebel zur Traufe ab.
    points = {}
    panels = []
    edges = Counter()
    for face in faces[valid]:
        corners = [points.setdefault((x, y, z), len(points)) for x, z, y in face]
        panels.append(corners)
        for i, j in zip(corners, corners[1:] + corners[:1]):
            edges[tuple(sorted((i, j)))] += 1
    vertices = list(points)
    sides = []
    for (i, j), n in edges.items():
        if n == 2:
            continue
        a, b = [vertices[k] for k in (i, j)]
        if (
            n != 1
            or exterior.distance(sh.Point((a[0] + b[0]) / 2, (a[2] + b[2]) / 2)) > 0.03
        ):
            return None
        if a[1] or b[1]:
            sides.append([i, j])
    return {"vertices": vertices, "panels": panels, "sides": sides}


def apply(data, area, source, tiles):
    models = survey(tiles)
    surveyed = [
        (g, a)
        for g, a in source("FMZKBKMOGD", area)
        if a["LAYER"] in ("Gebäude", "Überbauung") and a["O_KOTE"]
    ]
    index = sh.STRtree([g for g, _ in surveyed])
    for h in data["buildings"]:
        base = sh.Polygon(h["base"])
        if not base.is_valid or not area.intersects(base):
            continue
        for i in index.query(base.representative_point(), predicate="within"):
            g, a = surveyed[i]
            if (
                abs(a["O_KOTE"] - a["HOEHE_DGM"] - h["height"]) > 0.02
                or abs(g.area - base.area) > base.length * 0.2
            ):
                continue
            roof = match(base, a["O_KOTE"], models.get(a["BEZUG"]))
            if roof:
                h["survey"] = roof
                h["roof"] = max(v[1] for v in roof["vertices"])
                h.pop("gable", None)
                break
