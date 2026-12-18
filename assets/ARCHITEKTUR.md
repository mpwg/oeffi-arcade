# Wiener Fassaden gestalten

[architektur.json](architektur.json) enthält die Gestaltungsvorlagen für die drei Grafikprofile `tablet`, `mittel` und `hoch`. Die Gebäudeumrisse, Höhen, Baujahre und Geschosszahlen kommen aus [wien.json](wien.json). [QUELLEN.md](QUELLEN.md) erläutert die Herkunft. Farben, Geschäfte und Auslagen sind generiert. Sie beschreiben keine vermessenen Einzelhäuser oder tatsächlichen Filialen.

| Abschnitt | Einstellbare Merkmale |
| --- | --- |
| `facade` | Putz, Dach, Stein, Fensterabstände, Erdgeschosshöhe und Fensterproportionen |
| `flowers` | Kästen, Blätter und Blüten |
| `portal` | Mindestbreite der Hausfront, Platz für den Eingang, Türfarben und Oberlicht |
| `shopfront` | Breite der Auslagen, Materialien, Markisenstreifen und Schriftmaße |
| `display` | Farben der Waren, Regale, Pendelleuchten und Stückzahl pro Regalreihe |
| `shops` | Ladenname, Grundfarbe, Art der Auslage und Markise |

Farben folgen dem Format `#RRGGBB`. Maße mit `_m` stehen in Metern. Bei `_ratio` beziehen sich Höhen auf die Geschosshöhe, Breiten und seitliche Abstände auf die Fensterachse. Die Positionen von Sims und Sturz müssen zu den gezeichneten Fenstern in `src/city.wgsl` passen.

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

Ohne `--architektur` verwendet das Spiel ausschließlich die beim Bauen eingebettete Vorlage. Auch eine gleichnamige Datei im Arbeitsverzeichnis bleibt unberücksichtigt. Um einen Entwurf zum eingebetteten Standard zu machen, übernimm ihn in `assets/architektur.json` und baue das Spiel mit `cargo build --release --locked` neu.
