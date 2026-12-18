# Karte der Linie 13A in Richtung Hauptbahnhof

Der Ausschnitt umfasst die drei Haltestellen Siebensterngasse, Neubaugasse und Haus des Meeres. Die Fahrlinie zwischen erstem und letztem Halt misst rund 728 m. Vor und nach den Halten reicht die Karte weiter, damit ein 18 m langer Gelenkbus Platz hat.

## Wiener Geodaten

Datenquelle: Stadt Wien – data.wien.gv.at  
Die vier Datensätze sind unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) veröffentlicht. Für das Spiel wurden sie räumlich zugeschnitten, umgerechnet und vereinfacht.

- Die [Flächen-Mehrzweckkarte](https://www.data.gv.at/datasets/7cf0da04-1f77-4321-929e-78172c74aa0b) liefert Fahrbahnen, Schutzwege, Schwellen, Schienenflächen und Parkstreifen. Die äußeren Ränder der vereinigten Flächen bilden die Bordsteine. Das Spiel behandelt die Parkstreifen als befahrbar.
- Die Umrisse und Höhen der Gebäude stammen aus dem [Baukörpermodell](https://www.data.gv.at/datasets/76c2e577-268f-4a93-bccd-7d5b43b14efd). Die Wandhöhe ergibt sich aus der Oberkante abzüglich Geländehöhe. Baukörper mit Innenhöfen werden in einfache Polygone aufgeteilt.
- Aus dem [generalisierten Dachmodell LOD2.1](https://www.data.gv.at/datasets/25b694ad-802b-4f64-bcbc-09897b0dcbf7) kommen die zusätzlichen Dachhöhen. Verwendet wurden die DXF-Blätter 102079, 102080, 103079 und 103080. Die Auswertung sucht innerhalb jedes Baukörpers Dachpunkte mit passender Bezugsnummer und weniger als 12 m Höhe über der Traufe. Ohne passenden Punkt bleibt das Dach flach. Die Dachformen und Fassaden im Spiel sind vereinfacht. Die Straße liegt auf einer Ebene.
- Der [Baumkataster](https://www.data.gv.at/datasets/c91a4635-8b7d-43fe-9b27-d95dec8392a7) liefert die Standorte erfasster Bäume mit Höhenklasse.

## Streckenverlauf

© [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die Felder `route` und `stops` in `wien.json` bilden den abgeleiteten Streckendatensatz unter dieser Lizenz. Grundlage ist die [Relation 2185948, Version 61](https://www.openstreetmap.org/relation/2185948/history/61) mit den Haltepositionen 7843617458, 1369575535 und 257613199. Für die Vorderachse wurde eine Fahrlinie im rechten Fahrstreifen konstruiert und anhand der vermessenen Fahrbahnränder angepasst. Vor der Rechtskurve holt der Bus nach links aus. Die Fahrlinie ist keine GPS-Aufzeichnung.

## Daten neu erzeugen

Vom Projektordner aus startet `uv run tools/import_wien.py` den Import. Er benötigt `curl` und beim ersten Lauf Internetzugang. Die heruntergeladenen Originaldaten liegen in `tools/.cache/`. Die manuell angepasste Fahrlinie ist im Importer gespeichert. Neue Datenstände der Stadt können die Geometrie verändern. Mit `uv run tools/test_wien.py` lassen sich die Schleppkurve und Gebäudebeispiele ohne erneuten Kartendownload prüfen.

Alle Positionen stehen in Metern als `[x, z]`. Vom Ursprung bei Ostwert 1258,772 m und Nordwert 340333,651 m in EPSG:31256 wächst x nach Osten und z nach Süden.
