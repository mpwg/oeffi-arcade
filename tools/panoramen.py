# SPDX-License-Identifier: AGPL-3.0-or-later
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Prüft die 13A-Auswahl und die Sensor-ZIPs ohne Bilder zu entpacken."""

import argparse
import csv
import io
import re
import sys
import zipfile
from collections import Counter, defaultdict
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from urllib.request import urlopen

TABLE = "https://www.wien.gv.at/ogdgeodata/ogddl/sheets/Anonymisierung_Geodata.csv"
ROOT = Path(__file__).resolve().parents[1]
SITES = ROOT / "aufnahmen/panoramen/standorte/auswahl-geoportal.csv"


@dataclass(frozen=True)
class Site:
    lot: str
    track: int
    group: str


def selection(stream):
    sites = {}
    for row in csv.DictReader(stream, restval=""):
        name = row["bildname"].strip().casefold()
        if not name.endswith(".jpg") or name in sites or not row["los"] or not row["gruppe"]:
            raise ValueError(f"Unvollständiger oder doppelter Standort {name}")
        sites[name] = Site(row["los"].strip().casefold(), int(row["trajektorie"]), row["gruppe"])
    if not sites:
        raise ValueError("Keine Standorte in der Auswahl")
    return sites


def redactions(stream):
    rows = csv.DictReader(stream, delimiter=";", restval="")
    if not {"Los", "Trajektorie", "Bildname"}.issubset(rows.fieldnames or []):
        raise ValueError("Unerwartete Verpixelungstabelle")
    entries = set()
    for row in rows:
        name = row["Bildname"].strip().casefold()
        lot = row["Los"].strip().casefold()
        if not name.endswith(".jpg") or not lot:
            raise ValueError("Unvollständige Verpixelungsangaben")
        entries.add((lot, int(row["Trajektorie"]), name))
    return entries


def current_table(path=None):
    if path:
        raw = path.read_bytes()
    else:
        with urlopen(TABLE, timeout=30) as response:
            raw = response.read()
    return redactions(io.StringIO(raw.decode("utf-8-sig")))


def images(folder, crc):
    # Die Pfadteile können außerhalb oder innerhalb des Sensor-ZIPs liegen.
    for path in folder.rglob("*"):
        if path.suffix.casefold() != ".zip" or not path.is_file():
            continue
        with zipfile.ZipFile(path) as archive:
            if crc and (bad := archive.testzip()) is not None:
                raise zipfile.BadZipFile(f"Prüfsummenfehler in {path.name} bei {bad}")
            for entry in archive.infolist():
                member = PurePosixPath(entry.filename.replace("\\", "/"))
                if member.suffix.casefold() == ".jpg" and entry.file_size:
                    yield member.name.casefold(), path.parts + member.parts[:-1]


def audit(sites, blocked, folder=None, crc=False):
    errors = defaultdict(set)
    sensors = defaultdict(Counter)
    for lot, track, name in blocked:
        if name in sites and (sites[name].lot, sites[name].track) == (lot, track):
            errors[name].add("Verpixelung prüfen")
    if folder is not None:
        if not folder.is_dir():
            raise ValueError(f"Kein Lieferordner unter {folder}")
        for name, parts in images(folder, crc):
            if name not in sites:
                continue
            track = sensor = lot = None
            for index, part in enumerate(parts):
                if part.casefold() == "bild-rohdaten" and index:
                    lot = parts[index - 1].casefold()
                if match := re.match(r"Trajektorie_(\d+)\b", part, re.I):
                    track = int(match[1])
                if match := re.match(r"Sensor_(\d+)(?:\D|$)", part, re.I):
                    sensor = int(match[1])
            if lot is not None and lot != sites[name].lot:
                errors[name].add("Los weicht ab")
            elif track != sites[name].track:
                errors[name].add("Trajektorie fehlt oder weicht ab")
            elif sensor is None:
                errors[name].add("Sensor unbekannt")
            else:
                sensors[name][sensor] += 1
        for name in sites:
            counts = sensors[name]
            if len(counts) != 6:
                errors[name].add(f"{len(counts)}/6 Seiten")
            if any(n > 1 for n in counts.values()):
                errors[name].add("Sensor doppelt")
    return {name: ", ".join(sorted(errors[name])) for name in sites if name in errors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--auswahl", type=Path, default=SITES)
    parser.add_argument("--tabelle", type=Path, help="Lokale CSV statt Live-Abfrage bei der Stadt")
    parser.add_argument("--lieferung", type=Path, help="Verzeichnis mit Sensor-ZIPs")
    parser.add_argument("--crc", action="store_true", help="Zusätzlich alle ZIP-Prüfsummen lesen")
    args = parser.parse_args()
    if args.crc and not args.lieferung:
        parser.error("--crc benötigt --lieferung")
    with args.auswahl.open(encoding="utf-8-sig", newline="") as stream:
        sites = selection(stream)
    blocked = current_table(args.tabelle)
    issues = audit(sites, blocked, args.lieferung, args.crc)
    for name, issue in issues.items():
        print(f"{sites[name].group} · {name} · {issue}")
    check = "Verpixelungstabelle und Sensor-ZIPs" if args.lieferung else "Nur Verpixelungstabelle"
    print(f"{check} · {len(sites)} Standorte · {len(issues)} zu prüfen")
    return int(bool(issues))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, csv.Error) as error:
        sys.exit(f"Prüfung abgebrochen. {error}")
