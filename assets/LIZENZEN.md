# Lizenzen für Öffi Arcade

Die Mitwirkenden an Öffi Arcade stellen den eigenen Spielcode, die Tests, Shader, Importwerkzeuge und das eigene Gestaltungsmaterial unter die [GNU GPL Version 3 oder höher](../LICENSE) (`GPL-3.0-or-later)). Die Herkunft der Dateien bestimmt, welche weiteren Bedingungen für das Spielpaket gelten. Diese Hinweise und die verlinkten lokalen Quellennachweise gehören zum Paket.

| Dateien unter `assets/` | Herkunft, Änderungen und Einsatz | Lizenz |
| --- | --- | --- |
| `paket.json`, `architektur.json` | Öffi Arcade, eigene Paketbeschreibung, Farben, Maße und fiktive Ladenbezeichnungen | GPL-3.0-or-later |
| `strasse/` | Öffi Arcade, [eigene Ausstattung und Straßenmodelle](strasse/README.md). [Geodaten der Stadt Wien und OSM-Standorte](QUELLEN.md) an die Spielkarte angepasst | GPL-3.0-or-later für eigene Modelle, CC BY 4.0 für die Wiener Daten und ODbL 1.0 für die OSM-Daten |
| `haus/` | Öffi Arcade, [eigene Fassadenbauteile und Auslagen](ARCHITEKTUR.md) als 3D-Modelle aus dem Projekt exportiert | GPL-3.0-or-later |
| Gebäudeanker in `haus/viertel.json` | Datenquelle: Stadt Wien – data.wien.gv.at, Adresspunkte aus der [Gebäudeinformation](QUELLEN.md) in Spielkoordinaten, Bahnhofspunkt aus dem Baukörper abgeleitet | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) |
| `bus/` | Öffi Arcade, [Bus und Cockpit](bus/README.md) aus den bisherigen eigenen Modellen exportiert, geglättete Flächen und bewegliche Teile | GPL-3.0-or-later |
| `leben/` | [Standorte, Verkehrsabläufe und Modelle](leben/QUELLEN.md). Angepasste Kreuzungs- und Wegdaten sowie eigene 3D-Modelle | ODbL 1.0 für OSM-Daten, CC BY 4.0 für Wiener Geodaten, GPL-3.0-or-later für die eigenen Modelle und Animationen |
| `13a-gruen.json`, `gruen.json`, Gebäude, Straßenflächen und Baumstandorte in `13a.json` und `wien.json` | Datenquelle: Stadt Wien – data.wien.gv.at. Ausschnitte, Projektion und Vereinfachung gemäß [Quellen und Import](QUELLEN.md) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) |
| Route und Halte in `13a.json`, `wien.json`, `linie.json` und daraus abgeleitete Streckendaten | © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright). [Relation, Bearbeitung und weitere Daten](QUELLEN.md). Die bearbeiteten Datenbanken liegen mit dem Importwerkzeug im Repository vor. | [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |

Die NVIDIA-Bibliothek und das DLSS-SDK sind keine Bestandteile dieses Pakets. Für sie gelten die [Bedingungen von NVIDIA](https://github.com/NVIDIA/DLSS/blob/v310.4.0/LICENSE.txt). Der Standardbuild benötigt beide nicht.

## Texturen und Vorlagen

Die Spieltexturen sind lokal gespeichert. Die drei Poly-Haven-Dateien sind unveränderte 1K-Diffuse-JPEGs. Die [Lizenzangabe von Poly Haven](https://polyhaven.com/license) gilt für die eigentlichen Assets. In der Darstellung ändern sich Maßstab, Farbton, Glanz und Beleuchtung. Die Aufnahmen zeigen Materialmuster, keine vermessenen Beläge an den Haltestellen.

| Datei in `material/` | Werk und Urheber | Nutzung und Lizenz |
| --- | --- | --- |
| `asphalt_02.jpg` | [Asphalt 02](https://polyhaven.com/a/asphalt_02) von Rob Tuytel | Fahrbahn mit Rissen, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `granite_tile_04.jpg` | [Granite Tile 04](https://polyhaven.com/a/granite_tile_04) von Amal Kumar | Granitfahrbahn, Gehsteig und Kanten, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `plastered_wall.jpg` | [Plastered Wall](https://polyhaven.com/a/plastered_wall) von Amal Kumar | Putz, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `schadekgasse.jpg` | [Schadekgasse 2 2017](https://commons.wikimedia.org/wiki/File:Schadekgasse_2_2017.jpg), © Linie29, 5. Februar 2017, Wikimedia Commons | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Blick schräg von oben auf die Straßenfassade. Unveränderte Originaldatei. Das Spiel projiziert drei Fensterausschnitte auf ebene Flächen, passt Farben an und berechnet Licht und Reflexionen neu. Wiederverwendung auch auf ähnlichen Häusern. |
| `atlas.json`, `licht.json`, `glas.png`, `laub.png`, `halt.png` | Öffi Arcade, eigene UV-Zuordnung, Licht- und Materialwerte, Fenstergrafik, Blattmaske und Haltemarkierung | GPL-3.0-or-later |

Die Wiedergabe der Gebäudedetails ist eine Annäherung. Das Foto zeigt auch andere Teile der Straße. Ausschließlich die Fenster des Obergeschosses werden im Spiel als Textur genutzt. Die Namensnennung bedeutet keine Unterstützung des Projekts durch die Urheber.

## Bildrecherche entlang der Linie

Die [Übersicht der 18 Halte und ihrer Verbindungen](STRECKENBILDER.md) nennt Urheber, Jahre, Lizenzen und offene Perspektiven. Das [Straßenbild der Neubaugasse](https://commons.wikimedia.org/wiki/File:Wien_07_Neubaugasse_013.jpg) von Gugerell, 13. März 2020, CC0 1.0, diente der Orientierung bei Erdgeschossen und Markisen. Die Baustelle zeigt einen früheren Zustand vor Abschluss der [Umgestaltung zur Begegnungszone](https://www.wien.gv.at/stadtplanung/begegnungszone-neubaugasse). Aus den nur als Vorlagen bezeichneten Bildern und den Stadtpanoramen sind keine Bilddaten im Paket enthalten.
