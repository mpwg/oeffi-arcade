# Lizenzen für Öffi Arcade

Die Mitwirkenden an Öffi Arcade stellen den eigenen Spielcode, die Tests, Shader, Importwerkzeuge und das eigene Gestaltungsmaterial unter die [GNU GPL Version 3 oder höher](../LICENSE) (`GPL-3.0-or-later)). Die Herkunft der Dateien bestimmt, welche weiteren Bedingungen für das Spielpaket gelten. Diese Hinweise und die verlinkten lokalen Quellennachweise gehören zum Paket.

| Dateien unter `assets/` | Herkunft, Änderungen und Einsatz | Lizenz |
| --- | --- | --- |
| `paket.json`, `architektur.json` | Öffi Arcade, eigene Paketbeschreibung, Farben, Maße und fiktive Ladenbezeichnungen | GPL-3.0-or-later |
| `bus/` | Öffi Arcade, [Bus und Cockpit](bus/README.md) aus den bisherigen eigenen Modellen exportiert, geglättete Flächen und bewegliche Teile | GPL-3.0-or-later |
| `leben/` | [Standorte, Verkehrsabläufe und Modelle](leben/QUELLEN.md). Angepasste Kreuzungs- und Wegdaten sowie eigene 3D-Modelle | ODbL 1.0 für OSM-Daten, CC BY 4.0 für Wiener Geodaten, GPL-3.0-or-later für die eigenen Modelle und Animationen |
| `13a-gruen.json`, `gruen.json`, Gebäude, Straßenflächen und Baumstandorte in `13a.json` und `wien.json` | Datenquelle: Stadt Wien – data.wien.gv.at. Ausschnitte, Projektion und Vereinfachung gemäß [Quellen und Import](QUELLEN.md) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) |
| Route und Halte in `13a.json`, `wien.json` und daraus abgeleitete Streckendaten | © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright). [Relation, Bearbeitung und weitere Daten](QUELLEN.md). Die bearbeiteten Datenbanken liegen mit dem Importwerkzeug im Repository vor. | [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |

Die NVIDIA-Bibliothek und das DLSS-SDK sind keine Bestandteile dieses Pakets. Für sie gelten die [Bedingungen von NVIDIA](https://github.com/NVIDIA/DLSS/blob/v310.4.0/LICENSE.txt). Der Standardbuild benötigt beide nicht.
