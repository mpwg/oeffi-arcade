# Straßenbild des 13A

Die Modelle sind für Öffi Arcade entstanden und stehen unter GPL-3.0-or-later. Die Haltestellen, Plakate und Bäume sind eigene Entwürfe. Für die Standorte gelten die Quellen und Lizenzen der [Wiener Spielkarte](../QUELLEN.md).

## Dateien

- `szene.json` ordnet die Modelle ihren Aufgaben zu. Pfade gelten ab `assets/`. Ersetze eine Datei oder ändere ihren Pfad und starte das Spiel neu. `full` und `light` enthalten die Varianten für Straße und Vegetation.
- `standorte.json` enthält die zusätzlichen Leuchten, Bänke, Poller, Straßentafeln, U-Bahn-Zugänge und neun Schutzwege der Kurzkarte. Beide Karten verwenden diese Standorte. Die Positionen der Masten und Wartehäuschen sind an die Straßenbreiten im Spiel angepasst. An vier engen Halten steht nur ein Mast mit Fahrplan.
- `querungen.json` ergänzt die Vollkarte um vier Schutzwege. Die Achsen folgen kartierten Querungen und sind an die Bordsteine im Spiel angepasst. © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Simulation und Markierungen nutzen dieselben Achsen.
- `einbauten.json` setzt Kanaldeckel und Einlaufgitter an frei gewählte Stellen innerhalb der Fahrbahn. `common` gilt für beide Karten, `extra` nur für die Vollkarte. Die Einträge enthalten Kartenposition und Drehwinkel im Bogenmaß.

## Koordinaten und Materialien

Abstände sind in Metern angegeben. Auf der Karte zeigt X nach Osten und Z nach Süden. Y ist die Höhe. Bei einer Haltestelle zeigt die lokale X-Achse nach rechts und die negative Z-Achse in Fahrtrichtung. Der Ursprung ist die Vorderachse des haltenden Busses. `pole` gibt den Fuß des Masts an. `shelter` enthält den Mittelpunkt des Wartehäuschens und die Plakatnummer ab null. Bei `null` entfällt das Häuschen.

Die Modelle für Randstein, Bodenlinie und Zielmuster sind entlang X einen Meter lang und werden an das jeweilige Segment angepasst. Der Pfeil weist entlang der positiven X-Achse. Beim Schutzweg entspricht die Länge entlang X einer Streifenperiode und die Länge entlang Z der Breite des Schutzwegs. Die Baumkronen haben den Bezugsradius eins und werden nach den Maßen aus dem Wiener Baumkataster skaliert. `fork` bezeichnet die relative Höhe der Astgabel innerhalb der Krone.

Bei den Flächenfarben bilden die obersten acht Bits die Materialnummer, die übrigen 24 Bits die sRGB-Farbe. Asphalt verwendet Material 2, Randsteine 15 und Granit 16. Die konvexen Umrisse in `surfaces` grenzen den Granitbereich der Neubaugasse zwischen Burggasse und Mariahilfer Straße näherungsweise ein. Sie ändern ausschließlich den sichtbaren Belag. Der Spielraum für die Fahrt bleibt gleich.
