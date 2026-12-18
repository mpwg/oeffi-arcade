# Wiener Fassaden gestalten

[architektur.json](architektur.json) enthält die Gestaltungsvorlagen für die drei Grafikprofile `tablet`, `mittel` und `hoch`. Die Gebäudeumrisse, Höhen, Baujahre und Geschosszahlen kommen aus [13a.json](13a.json) beziehungsweise [wien.json](wien.json). [QUELLEN.md](QUELLEN.md) erläutert die Herkunft. Farben, Geschäfte und Auslagen sind generiert. Sie beschreiben keine vermessenen Einzelhäuser oder tatsächlichen Filialen.

| Abschnitt | Einstellbare Merkmale |
| --- | --- |
| `facade` | Putz, Dach, Stein, Fensterabstände, Erdgeschosshöhe und Fensterproportionen |
| `flowers` | Kästen, Blätter und Blüten |
| `portal` | Mindestbreite der Hausfront, Platz für den Eingang, Türfarben und Oberlicht |
| `shopfront` | Breite der Auslagen, Materialien, Markisenstreifen und Schriftmaße |
| `display` | Farben der Waren, Regale, Pendelleuchten und Stückzahl pro Regalreihe |
| `shops` | Ladenname, Grundfarbe, Art der Auslage und Markise |

Farben folgen dem Format `#RRGGBB`. Maße mit `_m` stehen in Metern. Bei `_ratio` beziehen sich Höhen auf die Geschosshöhe, Breiten und seitliche Abstände auf die Fensterachse. Die Nennmaße und Geometrien für die einzelnen Teile stehen in [haus/bauteile.json](haus/bauteile.json). Die Fensterbilder sind in [material/atlas.json](material/atlas.json) zugeordnet. Die Proportionen der Zierelemente, Markisenstreifen, Leuchten und Regalfüllungen sind im jeweiligen Mesh festgelegt. Die älteren Einzelmaße und Stückzahlen bleiben in der Stildatei als Vorlagenmaße erhalten und werden auf gültige Werte geprüft. Ändere für eine neue Form auch das betreffende Mesh.

[haus/farben.json](haus/farben.json) ordnet den Farbnummern der Bauteile Pfade in der Stildatei zu. Bei Listen gilt der Index als Startwert für die zyklische Auswahl. Das höchste Byte eines Mesh-Farbwerts bestimmt das Material. `wall_slot` und `accent_slot` bezeichnen Wandfarbe und Akzentfarbe des aktuellen Ladens.

Die drei eigenen Fenstermodelle in `haus/fenster-*.mesh` haben profilierte Laibungen und gestufte Gesimse. Variante 2 trägt zusätzlich eine Balkonplatte mit Metallgeländer und Messingbesatz. Die Modelle verwenden die Stein- und Metallfarben der Stildatei. In `bauteile.json` legt `window_patterns` für jede Variante eine Folge von Indizes aus `windows` fest. Die Folge wiederholt sich von beiden Seiten zur Mitte. Ohne Folge bleibt die gewählte Variante über die ganze Front gleich.

## Ein Geschäft ändern

Ein Eintrag in `shops` kann so aussehen.

```json
{"name": "KONDITOREI", "color": "#833336", "display": "cakes", "awning": true}
```

Die Schrift unterstützt A bis Z, Ziffern, Leerzeichen, Punkt, Bindestrich und Doppelpunkt. Für `display` stehen `books`, `cakes`, `prints`, `flowers`, `products` und `bottles` zur Wahl. Eine Markise erscheint nur bei ausreichendem Platz. Das Profil `tablet` übernimmt die Ladenbeschriftung und vereinfacht die Auslagen. Die Profile `mittel` und `hoch` zeigen zusätzlich die Ware, Markisen und plastischen Fassadendetails.

Die Position des Gebäudes bestimmt die Auswahl aus den Listen. Ändert sich deren Länge oder Reihenfolge, kann sich die Zuordnung entlang der Strecke verschieben. Jede Liste braucht mindestens einen Eintrag.

## Änderungen ohne Neubau ausprobieren

Kopiere [architektur.json](architektur.json) als `entwurf.json` in den Projektordner. Setze dort zum Beispiel `facade.walls` auf `["#d2a463"]` für ockerfarbene Fassaden. Starte den vorhandenen Build mit dem Pfad zu deinem Entwurf.

```sh
./target/release/oeffi-arcade --architektur=entwurf.json --kurve
```

Der folgende Aufruf speichert die Ansicht als PNG, ohne ein Spielfenster zu öffnen.

```sh
./target/release/oeffi-arcade --architektur=entwurf.json --grafik=hoch --capture kurve entwurf.png
```

Das Spiel liest die angegebene Datei einmal beim Start. Starte es nach dem Speichern erneut, um weitere Änderungen zu sehen. Bei fehlenden oder ungültigen Dateien meldet es den Pfad und die Ursache.

Ohne `--architektur` verwendet das Spiel die Datei `architektur.json` aus dem aktiven Asset-Paket. Eine gleichnamige Datei im Arbeitsverzeichnis bleibt unberücksichtigt. Änderungen am Paket sind ab dem nächsten Start sichtbar.

## Die Straßenabschnitte unterscheiden

[haus/viertel.json](haus/viertel.json) enthält für jeden Halt eine Auswahl von Wandfarben, den Anteil der Wohnsockel und die Höhe, ab der ein hoher Baukörper auch bei unbekanntem Baujahr eine moderne Fensterteilung erhält. Bei einem Gebäude entscheidet der räumlich nächste Halt. Die im Import festgestellte moderne Bauweise hat Vorrang. Die Verteilung der Haus- und Geschäftstypen ist gestalterisch gewählt.

Unter `details` steht ein Punkt innerhalb des zugeordneten Baukörpers (`anchor`) sowie der Ursprung des zusätzlichen Modells (`origin` in Metern) und seine Drehung um Y (`yaw` in Grad). Der Test zur Straßenansicht prüft die eindeutige Zuordnung auf der Vollkarte. Die betreuten Motive sind die vorspringenden Fensterachsen in der Neubaugasse 36 und 38, die runden Erker und das Dach der Mariahilfer Straße 68, die Gliederung der Schadekgasse 2 und der Hauptbahnhof. Der Zugang, die gefaltete Dachkonstruktion über der Durchfahrt, die entfernten Hochhäuser sowie Pflanztröge und Bänke auf dem Vorplatz sind freie Entwürfe. Die zusätzlichen Bäume in den Trögen sind Teil des Bahnhofsmodells und stammen aus dem eigenen Straßenbausatz. Ihre Standorte wurden für das Spiel gewählt. Alle Ergänzungen verwenden eigene vereinfachte Geometrie. Bildquellen und Lücken stehen im [Verzeichnis der Streckenbilder](STRECKENBILDER.md).
