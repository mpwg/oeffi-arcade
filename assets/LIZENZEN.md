# Lizenzen für Öffi Arcade

Die Mitwirkenden an Öffi Arcade stellen den eigenen Spielcode, die Tests, Shader, Importwerkzeuge und das eigene Gestaltungsmaterial unter die [GNU Affero General Public License Version 3 oder höher](../LICENSE) (`AGPL-3.0-or-later`). Die Herkunft der Dateien bestimmt, welche weiteren Bedingungen für das Spielpaket gelten. Diese Hinweise und die verlinkten lokalen Quellennachweise gehören zum Paket.

| Dateien unter `assets/` | Herkunft, Änderungen und Einsatz | Lizenz |
| --- | --- | --- |
| `paket.json`, `architektur.json` | Öffi Arcade, eigene Paketbeschreibung, Farben, Maße und Vorlagen unbeschrifteter Fronten | AGPL-3.0-or-later |
| `strasse/` | Öffi Arcade, [eigene Ausstattung und Straßenmodelle](strasse/README.md), [Haltestellen, Orientierungstafeln und Baustellen](strasse/LIZENZEN.md), [Räder, Bügel und Pflanztröge](strasse/PLATZ.md), vier selbst gestaltete, asymmetrisch geformte und farblich abgestufte Baumkronen in jeweils zwei Detailstufen. [Geodaten der Stadt Wien und OSM-Standorte](QUELLEN.md) an die Spielkarte angepasst | AGPL-3.0-or-later für eigene Modelle, CC BY 4.0 für die Wiener Daten und ODbL 1.0 für die OSM-Daten |
| `haus/` | Öffi Arcade, [eigene Fassadenbauteile und Auslagen](ARCHITEKTUR.md) mit [Ladenstandorten, Sonderfassaden und Buchstaben](haus/LIZENZEN.md) | Eigene Modelle AGPL-3.0-or-later, Ladenverzeichnis ODbL 1.0, Wiener Geometrie CC BY 4.0, `buchstaben.json` Ubuntu Font Licence 1.0 |
| Gebäudeanker in `haus/viertel.json` | Datenquelle: Stadt Wien – data.wien.gv.at, Adresspunkte aus der [Gebäudeinformation](QUELLEN.md) in Spielkoordinaten, Bahnhofspunkt und weitere Fassadenanker aus dem Baukörpermodell abgeleitet | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) |
| `bus/` | Öffi Arcade, [Bus und Cockpit](bus/README.md) aus den bisherigen eigenen Modellen exportiert, geglättete Flächen, bewegliche Teile und eigene Dachdetails mit Gebrauchsspuren. Eigenes [App-Symbol](bus/oeffi-arcade.svg) für macOS und Android, beim Paketbau aus SVG in die benötigten Symbolgrößen gerastert | AGPL-3.0-or-later |
| `leben/` | [Standorte, Verkehrsabläufe und Modelle](leben/QUELLEN.md) sowie [Begegnungen, Figuren, Kleidung und Gepäck](leben/LIZENZEN.md). Angepasste Kreuzungs- und Wegdaten sowie eigene 3D-Modelle | ODbL 1.0 für OSM-Daten, CC BY 4.0 für Wiener Geodaten, AGPL-3.0-or-later für die eigenen Modelle und Animationen |
| `98a.json`, `98a-gruen.json`, `98a-stationen.json`, `98a-parken.json`, `98a-knoten.json`, `98a-verkehr.json` | Datenquellen: Wiener Linien und Stadt Wien – data.wien.gv.at. GTFS-Fahrweg, Halte, Stadtgeometrie einschließlich LOD2.1-Dachflächen, Beläge, Felder und Bepflanzung für den 98A [umgerechnet, zugeschnitten und ergänzt](QUELLEN.md). Eigene Zuordnung von Wartepositionen, Aktivitäten, parkenden Autos und Gegenverkehr durch Öffi Arcade | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de), eigene Abläufe AGPL-3.0-or-later |
| `strasse/holzmast.mesh`, `strasse/freileitung.mesh`, `strasse/leitlinie.mesh`, `strasse/tempo30.mesh`, `strasse/schutzwegtafel.mesh`, `strasse/restmuell.mesh`, `strasse/altpapier.mesh` | Öffi Arcade, eigene Geometrie, Piktogramme, Ziffern und Farben für Straßenbeleuchtung, Markierungen, Schutzwege und Abfallbehälter des 98A | AGPL-3.0-or-later |
| `haus/balkon.mesh`, `haus/giebel.mesh`, `strasse/folientunnel.mesh` | Öffi Arcade, eigene Modelle mit selbst gestalteter Geometrie und Farbgebung für Balkone mit Blumenkästen, Dachfenster und Gärtnerei auf dem 98A | AGPL-3.0-or-later |
| `strasse/aspernstrasse.mesh`, `strasse/zaun-*.mesh`, `strasse/mauer-*.mesh`, `strasse/gartenhecke-*.mesh`, `strasse/fichte.mesh`, `strasse/thuje.mesh`, `haus/siedlung-*.mesh` | Öffi Arcade, eigene Geometrie und Farbgebung für die vereinfachte [Hochstation](QUELLEN.md), Gartengrenzen, Nadelgehölze, Fenster und Türen des 98A. Keine fremden Bildbestandteile | AGPL-3.0-or-later |
| `strasse/haltestelle-98a.mesh` | Öffi Arcade, [eigene Haltestellenstele](strasse/LIZENZEN.md) mit neu gestaltetem Linienfeld für den 98A. Ergänzt um `strasse/haltestange-98a.mesh` mit schlankem Mast und Fahrplankasten sowie beidseitige Namen auf `strasse/98a-01.mesh` bis `strasse/98a-24.mesh`. Eigene Anpassung des Tafelkopfs. Haltenamen aus den [Fahrplandaten](QUELLEN.md) der Wiener Linien unter CC BY 4.0, Buchstaben aus `haus/buchstaben.json` | AGPL-3.0-or-later, Schrift gemäß [Ubuntu Font Licence](lizenzen/UFL.txt) |
| `13a-gruen.json`, `gruen.json`, Gebäude, Straßenflächen und Baumstandorte in `13a.json` und `wien.json` | Datenquelle: Stadt Wien – data.wien.gv.at. Ausschnitte, Projektion und Vereinfachung gemäß [Quellen und Import](QUELLEN.md) | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) |
| Route und Halte in `13a.json`, `wien.json`, `linie.json` und daraus abgeleitete Streckendaten | © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright). [Relation, Bearbeitung und weitere Daten](QUELLEN.md). Die bearbeiteten Datenbanken liegen mit dem Importwerkzeug im Repository vor. | [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/) |

Die NVIDIA-Bibliothek und das DLSS-SDK sind keine Bestandteile dieses Pakets. Für sie gelten die [Bedingungen von NVIDIA](https://github.com/NVIDIA/DLSS/blob/v310.4.0/LICENSE.txt). Der Standardbuild benötigt beide nicht.

## Eingebettete Schriften der Bedienoberfläche

Über egui gelangen die vier Schriftdateien aus [epaint_default_fonts 0.38.1](https://docs.rs/epaint_default_fonts/0.38.1/src/epaint_default_fonts/lib.rs.html) unverändert in die ausführbare Datei. Die Urheberangaben stammen aus den Schriftdateien und den Lizenztexten des Pakets. Die vier Texte unter `lizenzen/` sind unveränderte Kopien und gehören bei der Weitergabe zum Spielpaket.

| Schriftdatei | Urheber und Verwendung | Mitgelieferte Lizenz |
| --- | --- | --- |
| [Ubuntu-Light.ttf](https://design.ubuntu.com/font) | Copyright 2011 Canonical Ltd. Gestaltung von Dalton Maag Ltd. Proportionale Schrift für Fahranzeigen und Menüs | [Ubuntu Font Licence 1.0](lizenzen/UFL.txt) |
| [Hack-Regular.ttf](https://github.com/source-foundry/Hack) | Copyright 2018 Source Foundry Authors und Copyright 2003 Bitstream, Inc. Enthält gemeinfreie Beiträge aus DejaVu. Standard für Text mit fester Zeichenbreite in egui | [MIT und Bitstream Vera License](lizenzen/Hack-Regular.txt) |
| [NotoEmoji-Regular.ttf](https://fonts.google.com/noto/specimen/Noto+Emoji) | Copyright 2013 Google Inc. All Rights Reserved. Gestaltung durch das Monotype Design Team. Ersatzschrift für fehlende Emoji-Zeichen | [SIL Open Font License 1.1](lizenzen/OFL.txt) |
| [emoji-icon-font.ttf](https://github.com/jslegers/emoji-icon-font) | Copyright (c) 2014 John Slegers. Weitere Ersatzschrift für Symbole | [MIT](lizenzen/emoji-icon-font-mit-license.txt) |

Die 3D-Modelle verwenden eigene Zeichen aus `haus/schrift.json` und den Busmodellen. Die [Haltestellentafeln](strasse/LIZENZEN.md) verwenden gesetzte Texte aus Ubuntu Light. Die Ladenfronten verwenden die aus Ubuntu Light abgeleitete [Ubuntu derivative Auslage](haus/LIZENZEN.md).

## Texturen und Vorlagen

Die Spieltexturen sind lokal gespeichert. Die neun Poly-Haven-Dateien sind unveränderte 1K-JPEGs. Zu jedem Farbbild gehören die OpenGL-Normalenkarte und die kombinierte ARM-Karte derselben Serie. Beim Laden packt Öffi Arcade die X- und Y-Komponente der Normale, die Umgebungsverdeckung und die Rauheit für das Licht auf Straßen und Fassaden in eine weitere Texturschicht. Die [Lizenzangabe von Poly Haven](https://polyhaven.com/license) gilt für die eigentlichen Assets. In der Darstellung ändern sich Maßstab, Farbton, Glanz und Beleuchtung. Die Aufnahmen zeigen Materialmuster, keine vermessenen Beläge an den Haltestellen.

| Datei in `material/` | Werk und Urheber | Nutzung und Lizenz |
| --- | --- | --- |
| `asphalt_02.jpg`, `asphalt_02_nor_gl_1k.jpg`, `asphalt_02_arm_1k.jpg` | [Asphalt 02](https://polyhaven.com/a/asphalt_02) von Rob Tuytel | Fahrbahn mit Rissen, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `granite_tile_04.jpg`, `granite_tile_04_nor_gl_1k.jpg`, `granite_tile_04_arm_1k.jpg` | [Granite Tile 04](https://polyhaven.com/a/granite_tile_04) von Amal Kumar | Granitfahrbahn, Gehsteig und Kanten, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `plastered_wall.jpg`, `plastered_wall_nor_gl_1k.jpg`, `plastered_wall_arm_1k.jpg` | [Plastered Wall](https://polyhaven.com/a/plastered_wall) von Amal Kumar | Putz, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| `schadekgasse.jpg` | [Schadekgasse 2 2017](https://commons.wikimedia.org/wiki/File:Schadekgasse_2_2017.jpg), © Linie29, 5. Februar 2017, Wikimedia Commons | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Blick schräg von oben auf die Straßenfassade. Unveränderte Originaldatei. Das Spiel projiziert drei Fensterausschnitte auf ebene Flächen, passt Farben an und berechnet Licht und Reflexionen neu. Wiederverwendung auch auf ähnlichen Häusern. |
| `atlas.json`, `licht.json`, `glas.png`, `laub.png`, `halt.png` | Öffi Arcade, eigene UV-Zuordnung, Licht- und Materialwerte mit reduziertem Dunst, Fenstergrafik, Blattmaske und Haltemarkierung | AGPL-3.0-or-later |

Die Wiedergabe der Gebäudedetails ist eine Annäherung. Das Foto zeigt auch andere Teile der Straße. Ausschließlich die Fenster des Obergeschosses werden im Spiel als Textur genutzt. Die Namensnennung bedeutet keine Unterstützung des Projekts durch die Urheber.

## Bildrecherche entlang der Linie

Die [Übersicht der 18 Halte und ihrer Verbindungen](STRECKENBILDER.md) nennt Urheber, Jahre, Lizenzen und offene Perspektiven. Das [Straßenbild der Neubaugasse](https://commons.wikimedia.org/wiki/File:Wien_07_Neubaugasse_013.jpg) von Gugerell, 13. März 2020, CC0 1.0, diente der Orientierung bei Erdgeschossen und Markisen. Die Baustelle zeigt einen früheren Zustand vor Abschluss der [Umgestaltung zur Begegnungszone](https://www.wien.gv.at/stadtplanung/begegnungszone-neubaugasse). Aus den nur als Vorlagen bezeichneten Bildern und den Stadtpanoramen sind keine Bilddaten im Paket enthalten.

## Ultra auf dem Mac

Die Mitwirkenden an Öffi Arcade haben die folgenden Ergänzungen für dieses Spiel erstellt und stellen sie unter AGPL-3.0-or-later bereit. Es wurden keine fremden Inhalte hinzugefügt.

- `bus/lamellen.mesh` und `bus/wischer.mesh` sind eigene Dreieckslisten für Kühlgitter, Befestigungen, Positionsleuchten und Scheibenwischer. `bus/modell.json` ordnet sie dem Nachläufer und dem Fahrerplatz zu.
- `material/blatt.mesh` ist ein eigenes beidseitiges Blattmodell. `material/licht.json` enthält die Bewegung von Laub und Baumkronen im Wind und am Bus sowie eine eigene Lichtstimmung für Ultra, zusätzliche Reliefstärken und die optische Fenstertiefe. Der Shader nutzt dafür die vorhandenen, unveränderten Materialkarten.
- Die Mitwirkenden haben in `bus/modell.json` die Federung des Aufbaus und die ungefederten Radbaugruppen für die Fahranimation festgelegt (AGPL-3.0-or-later).
- `bus/vorderwagen-kontakt.mesh` und `bus/nachlaeufer-kontakt.mesh` enthalten die aus den gleichnamigen eigenen Wagenmodellen herausgelösten Bodenschatten. Die Mitwirkenden von Öffi Arcade haben die vorhandenen Dreiecke für die ungefederte Darstellung getrennt (AGPL-3.0-or-later).
- Die eigenen Ultra-Materialwerte `wear` in `material/licht.json` steuern Rollspuren, Ausbesserungen und Spritzschmutz im Straßenraum (Öffi Arcade, AGPL-3.0-or-later). Die Spuren sind gestalterische Annahmen.

- Die Mitwirkenden von Öffi Arcade haben für das Busmodell die Dachkonturen, Radläufe, Frontscheinwerfer, Kamerafassung und Heckleuchten in `bus/linie-vorn.mesh` und `bus/linie-hinten.mesh` neu modelliert und die eigenen Brems- und Rückfahrlichtzustände ersetzt. Beide Wagen, Dachflächen und Türflügel erhielten lokale UV-Koordinaten für Schmutz und Laufspuren. Eigene Gestaltung für die Außenansicht unter AGPL-3.0-or-later.
- Die Mitwirkenden von Öffi Arcade haben den Gelenkbus nach Sichtvergleich mit Wiener Citaro G überarbeitet (AGPL-3.0-or-later). Die Meshes linie-vorn, linie-hinten, nachlaeufer, lamellen und die Signalzustände modellieren Frontmaske, Radlaufstreifen, seitliche Lüftung, Heckscheibe, Klappe und Leuchten. Bildvorlagen für Proportionen und Farbaufteilung waren [Wagen 8873 im Februar 2026](https://fotobus.msk.ru/photo/3792137/), [Wagen 8996](https://www.bus-bild.de/1200/1022024-8996-wiener-linien-steht-212031.jpg), [8991](https://www.bus-bild.de/1200/222024-wiener-linien-citaro-g-211912.jpg), [8767](https://nahundfernverkehr.startbilder.de/1200/04102019--oesterreich-wien-801994.jpg) und [8013](https://fotobus.msk.ru/photo/3444596/). Die Darstellung kombiniert Merkmale mehrerer Fahrzeuge. Fotos, Werbung und Markenlogos wurden nicht übernommen.

- Die Mitwirkenden von Öffi Arcade haben die integrierten Dachgeräte aus Vorderwagen und Nachläufer herausgelöst und für die Außenkamera die eigenen Modelle dach-vorn, dach-hinten, lamellen und faltenbalg neu gestaltet. Breite Klimahauben, Antennen, Luken, Gelenkrahmen und gerundete Falten orientieren sich an einer [erhöhten Aufnahme des Citaro C2 G aus Darmstadt](https://fotobus.msk.ru/photo/3560391/) und den Wiener Seitenansichten oben. Keine Fotoübernahme, keine exakte Vermessung der Wiener Ausführung. Alle Änderungen stehen unter AGPL-3.0-or-later.

- `bus/luft.png` ist eine eigene prozedural gezeichnete RGBA-Textur der Mitwirkenden von Öffi Arcade für die beiden Klimahauben (AGPL-3.0-or-later). Die gefilterten Rotoren, Schutzringe und Lamellen ersetzen feine Einzelstreben der Dachmodelle. Die UV-Flächen in dach-vorn und dach-hinten verwenden Material 17 und die zehnte Farbebene des Atlas.
- Die Mitwirkenden haben die Haubenoberflächen mit Fugen und Schraubenköpfen in der eigenen Textur `bus/luft.png` zusammengefasst und die entsprechenden Einzelteile und überlagerten Flächen aus beiden Dachmodellen entfernt (AGPL-3.0-or-later).
