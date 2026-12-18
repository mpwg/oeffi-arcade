# Straßenleben auf der Linie 13A

## Lage und Fahrtrichtung

Die Positionen sind in Metern im Koordinatensystem der [Spielkarte](../QUELLEN.md) angegeben. Der Längsbezug entspricht der Vorderachslinie in `13a.json`.

- © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die [Relation 2185948, Version 61](https://www.openstreetmap.org/relation/2185948/history/61) enthält die Knoten und Straßenabschnitte in Fahrtrichtung Hauptbahnhof. Die daraus abgeleiteten Standort- und Wegdaten stehen unter ODbL 1.0.
- Datenquelle: Stadt Wien – data.wien.gv.at, [Flächen-Mehrzweckkarte](https://www.data.gv.at/datasets/7cf0da04-1f77-4321-929e-78172c74aa0b) und [Baukörpermodell](https://www.data.gv.at/datasets/76c2e577-268f-4a93-bccd-7d5b43b14efd) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de). Die in die Spielkarte übernommenen Flächen begrenzen die verfügbaren Gehwege und Fahrbahnen.

`knoten.json` gruppiert die in OpenStreetMap erfassten Ampeln und geregelten Querungen zu 23 Konfliktbereichen. Gegensignale für die entgegengesetzte Fahrtrichtung wurden ausgelassen. `line` bezeichnet den angepassten Streckenmeter der Haltelinie, `clear` den letzten freizuhaltenden Meter. Ampelmasten und begehbare Schutzwege sind an die Bordsteine der Spielkarte angepasst. Durchgehende Querstraßen mit ausreichend Platz erhalten zusätzlich eine Fahrspur. Die Annäherungsabstände und Startphasen sind für das Spiel festgelegt. Sie bilden keine gemessenen Wiener Schaltzeiten ab.

## Eigene Modelle

Die 3D-Modelle und ihre Bewegungsdaten wurden für Öffi Arcade erstellt und stehen unter AGPL-3.0-or-later. `ampel.json` verweist auf Ampelmast, Lichtflächen und Haltelinie. Der Ursprung der Modelle liegt auf der Fahrbahn, vorne ist jeweils die negative Z-Achse.

## Menschen und Tiere

Für die Nahansicht wurden die eigenen Figuren in `mensch/` entlang gekrümmter Flächen unterteilt und ihre Normalen geglättet. Daumen, Schnürsenkel, Reißverschlussgriff und Taschenknöpfe ergänzen die Modelle. Die vereinfachten Fernmodelle und die Gelenkpunkte bleiben unverändert.

`wege.json` enthält vier geprüfte Warteplätze je Halt, Fußwege sowie Start- und Landepunkte für Tauben. Die Wege sind aus der freien Fläche zwischen den Gebäuden und den Bordsteinen der Spielkarte abgeleitet. Die Zugänge der U-Bahn-Station Neubaugasse haben eigene Gehwege. Die Verteilung der Figuren ist erfunden.

`menschen.json`, `hund.json` und `taube.json` bilden jeweils eine Hierarchie aus Modellteilen. `variants` bestimmt die sichtbaren Zubehörteile, `styles` die Größenskalierung und die Farbersetzungen. Die Animation im Elternteil wirkt auch auf dessen Kinder. Die Rotationsachse ist ein Einheitsvektor, die Winkel sind im Bogenmaß angegeben. `clock` folgt der Spielzeit, `stride` der zurückgelegten Wegstrecke, `flight` der Flügelschlagphase in der Luft und `roll` der Raddrehung. Änderungen an diesen Dateien benötigen keine Neukompilierung.

Mit `uv run tools/test_leben.py` lassen sich die Gehwege, Warteplätze und Ampelstandorte auf der vollständigen Karte prüfen.

## Fahrzeuge

Die 250 Parkpositionen in `verkehr.json` verwenden die Kategorie „Ruhender Verkehr“ aus der Flächen-Mehrzweckkarte. Für jede Position wurden Abstand zu Haltestellen, Kurven und Querungen sowie die Fahrzeugkontur auf der Spielkarte geprüft. In der Begegnungszone an der Siebensterngasse gibt es daher keine der bisherigen Parkpositionen mehr.

Die neun Fahrspuren entlang der Strecke umfassen zusammen rund 1.012 m. `start`, `end` und `wake` geben die Start- und Endpunkte sowie den Aktivierungsort des 13A in Streckenmetern an. Der seitliche Versatz `offset` ist rechts der Busfahrlinie positiv. Die Richtung ergibt sich aus der Reihenfolge von Start und Ende. Die Einbahnabschnitte der Neubaugasse berücksichtigen die OSM-Angabe `oneway:bus=no`. Im Bereich Siebensterngasse fahren deshalb Kleinbusse in Gegenrichtung. Die übrigen Fahrzeuge fahren auf ausgewählten breiten Abschnitten parallel oder entgegen. Sie bremsen vor dem Bus, vor einem vorausfahrenden Fahrzeug und am Ende der geprüften Fahrspur. Es gibt keine durchgehende Simulation des Wiener Verkehrsnetzes.

Die separaten Querstraßen orientieren sich an der freien Fahrbahnfläche der Karte. Ihre Fahrtrichtungen und Belegung sind für das Spiel gewählt. Die Ampeln lassen bereits begonnene Querungen auslaufen und halten die Konfliktfläche dann für den Gelenkbus frei.

`fahrzeuge.json` ordnet den Farbvarianten die Modelle für Limousine, Kompaktwagen, Kombi und Kleinbus zu. Ab 48 m werden vereinfachte Modelle an identischen Positionen verwendet. Die Kollisionsmaße für die Fahrsimulation und der Bezugspunkt der Kurzkarte stehen unabhängig davon in `verkehr.json`. Der Kartentest vergleicht parkende und fahrende Fahrzeuge mit der Schleppkurve des Gelenkbusses einschließlich Nachläufer.

Die Fernmodelle von Menschen und Hunden in `*-fern.mesh` sind geometrisch vereinfachte Fassungen der eigenen Teile. Ab 42 m Abstand zum Bus verwenden sie dieselben Bewegungen und Farbvarianten. Die zugehörigen Dateinamen und Abstände stehen in `menschen.json` und `hund.json`. Auch diese Fassungen stehen unter AGPL-3.0-or-later.
