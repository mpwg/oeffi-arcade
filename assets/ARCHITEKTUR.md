# Wiener Fassaden gestalten

[architektur.json](architektur.json) enthält die Gestaltungsvorlagen für beide Grafikprofile. Die Gebäudeumrisse, Höhen, Baujahre und Geschosszahlen kommen aus [wien.json](wien.json). [QUELLEN.md](QUELLEN.md) erläutert die Herkunft. Farben, Geschäfte und Auslagen sind generiert. Sie beschreiben keine vermessenen Einzelhäuser oder tatsächlichen Filialen.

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

Die Schrift unterstützt A bis Z, Ziffern, Leerzeichen, Punkt, Bindestrich und Doppelpunkt. Für `display` stehen `books`, `cakes`, `prints`, `flowers`, `products` und `bottles` zur Wahl. Eine Markise erscheint nur bei ausreichendem Platz. Das sparsame Profil übernimmt die Ladenbeschriftung und vereinfacht die Auslagen.

Die Position des Gebäudes bestimmt die Auswahl aus den Listen. Ändert sich deren Länge oder Reihenfolge, kann sich die Zuordnung entlang der Strecke verschieben. Jede Liste braucht mindestens einen Eintrag.

Cargo bettet die Datei beim Bauen ein. Das Spiel liest und prüft sie einmal beim ersten Gebäude. Nach Änderungen prüft `cargo test --locked --bin oeffi-arcade architecture` die Ressource und die Geometrie. Mit `cargo run --release --locked -- --kurve` sieht man die Fassaden an der Neubaugasse.
