# Straßenleben auf der Linie 13A

## Lage und Fahrtrichtung

Die Positionen sind in Metern im Koordinatensystem der [Spielkarte](../QUELLEN.md) angegeben. Der Längsbezug entspricht der Vorderachslinie in `13a.json`.

- © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die [Relation 2185948, Version 61](https://www.openstreetmap.org/relation/2185948/history/61) enthält die Knoten und Straßenabschnitte in Fahrtrichtung Hauptbahnhof. Die daraus abgeleiteten Standort- und Wegdaten stehen unter ODbL 1.0.
- Datenquelle: Stadt Wien – data.wien.gv.at, [Flächen-Mehrzweckkarte](https://www.data.gv.at/datasets/7cf0da04-1f77-4321-929e-78172c74aa0b) und [Baukörpermodell](https://www.data.gv.at/datasets/76c2e577-268f-4a93-bccd-7d5b43b14efd) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de). Die in die Spielkarte übernommenen Flächen begrenzen die verfügbaren Gehwege und Fahrbahnen.

`knoten.json` gruppiert die in OpenStreetMap erfassten Ampeln und geregelten Querungen zu 23 Konfliktbereichen. Gegensignale für die entgegengesetzte Fahrtrichtung wurden ausgelassen. `line` bezeichnet den angepassten Streckenmeter der Haltelinie, `clear` den letzten freizuhaltenden Meter. Ampelmasten und begehbare Schutzwege sind an die Bordsteine der Spielkarte angepasst. Durchgehende Querstraßen mit ausreichend Platz erhalten zusätzlich eine Fahrspur. Die Annäherungsabstände und Startphasen sind für das Spiel festgelegt. Sie bilden keine gemessenen Wiener Schaltzeiten ab.

## Eigene Modelle

Die 3D-Modelle und ihre Bewegungsdaten wurden für Öffi Arcade erstellt und stehen unter GPL-3.0-or-later. `ampel.json` verweist auf Ampelmast, Lichtflächen und Haltelinie. Der Ursprung der Modelle liegt auf der Fahrbahn, vorne ist jeweils die negative Z-Achse.
