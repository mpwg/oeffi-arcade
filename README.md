# Öffi Arcade

Fahre mit dem 18-Meter-Gelenkbus auf der Wiener Linie **13A Richtung Hauptbahnhof**. Die erste Runde führt von der **Siebensterngasse** über **Neubaugasse** zum **Haus des Meeres**. Auf rund 728 Metern zählen genaue Halte und zwei saubere Kurven. Du hast keinen Zeitdruck.

## Losfahren unter Linux

Im Projektordner startet der vorhandene Build mit

```sh
./target/release/oeffi-arcade
```

Die Fahrgäste steigen an der Siebensterngasse ein. Warte, bis die Türen geschlossen sind. Gib dann mit **RT** oder **W** Gas. Folge der türkisen Linie auf der Karte. Die gelb-schwarzen Sperren markieren gesperrte Abzweigungen.

Für die erste Kurvenprobe drückst du **Steuerkreuz links** oder **1**. Du startest direkt an der Neubaugasse und kannst sofort losfahren. Probiere etwa 13 km/h für die Linkskurve in die Schadekgasse. Hole vor der Rechtskurve in die Kaunitzgasse etwas nach links aus, damit der Nachläufer am Gehsteig vorbeikommt.

## Steuerung

| Aktion | Xbox-Controller | Tastatur und Maus |
| --- | --- | --- |
| Gas geben und bremsen | RT und LT | W und S oder ↑ und ↓ |
| Rückwärts rangieren | Im Stand LT halten | Im Stand S oder ↓ halten |
| Lenken | Linker Stick | A und D oder ← und → |
| Umschauen | Rechter Stick | Mit linker oder rechter Maustaste ziehen |
| Cockpit und Verfolgerkamera wechseln | Y | C |
| Gang von Hand wechseln | X | Q |
| Türen manuell öffnen oder schließen | A | Leertaste |
| Türbetrieb wechseln | RB | T |
| Hupen | B | H |
| Pause, Hilfe und Weiterfahren | Menü | P |
| Aktuelle Fahrt neu starten | Ansicht | R oder Eingabe |
| Kurve üben ab Neubaugasse | Steuerkreuz links | 1 |
| Ganze Runde ab Siebensterngasse | Steuerkreuz rechts | 2 |
| Ton ein- und ausschalten | | M |
| Spiel beenden | | In der Pause Esc |

Die **Menütaste** trägt drei Striche, die **Ansichtstaste** zwei überlappende Rechtecke. Beim Trennen des aktiven Controllers pausiert das Spiel. Verbinde ihn wieder und drücke die Menütaste zum Weiterfahren. Du kannst auch mit P auf der Tastatur fortsetzen.

## Halten und Punkte sammeln

- Fahre in die **gelbe Fläche** mit dem H auf der Straße. Sobald sie **grün** wird, kannst du anhalten. Die Vorderachse zählt. Das Heck darf noch aus der Zone ragen. Der Spielraum beträgt 10 Meter vor und hinter dem Haltepunkt sowie 3,2 Meter zu beiden Seiten. Die Markierung erscheint nur auf dem Asphalt.
- Zu weit gefahren? Halte **LT**, **S** oder **↓** beim Bremsen weiter gedrückt. Nach einer halben Sekunde im Stand fährt der Bus rückwärts. Lass die Taste los, wenn die Zone wieder grün ist. Der Bus bremst dann selbst. Mit RT oder W fährst du wieder vorwärts. Du kannst bis 30 Meter hinter dem Halt Neubaugasse zurücksetzen.
- Während des Fahrgastwechsels bleibt der Bus stehen. Löse danach die Bremse, bevor du rückwärts rangierst. Falls du lieber von Hand schaltest, wähle mit **X** oder **Q** den Gang R. Gib dann mit RT oder W Gas. Drücke erneut X oder Q für den Vorwärtsgang.
- Standardmäßig öffnen und schließen die Türen automatisch. Im manuellen Betrieb drückst du zum Öffnen A oder die Leertaste. Drücke erst bei der Anzeige „Türen schließen“ erneut.
- Nach dem Start bringen die beiden folgenden Halte je nach Genauigkeit 75 bis 200 Punkte. Eine saubere Kurve bringt 150 Punkte, sobald auch das Heck durch ist.
- Für jede weitere gelungene Aktion in der Kombo steigt der Bonus um 25 Punkte. Ein Kontakt oder ein verpasster Halt unterbricht die Serie. Am Haus des Meeres siehst du die Auswertung.

## Technik und Daten

Das Spiel läuft nativ mit Rust, winit, wgpu und Vulkan. SDL3 übernimmt Controller und Ton, egui die Anzeige. Fahrmodell, Gelenk, Spielregeln, Stadtgeometrie und Shader sind Teil des Projekts. Der Compiler verbietet eigenen `unsafe`-Code. Die Kartendaten sind eingebettet. Du kannst offline spielen.

Die Karte verwendet Wiener Straßenflächen, Gebäudeumrisse, Höhen und Baumstandorte sowie den Linienverlauf aus OpenStreetMap. Die Straße ist eben. Fassaden und Auslagen werden generiert, Dachformen, Fahrgäste und Verkehr sind vereinfacht. Die Karte ist auf den 13A-Abschnitt beschränkt. Weitere Linien, Freischaltungen, Zeitmodi und eine Android-Version sind spätere Ausbaustufen.

Datenquelle: Stadt Wien – data.wien.gv.at ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de)). © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright) (ODbL 1.0). Die [Quellendokumentation](assets/QUELLEN.md) erläutert Datensätze, Anpassungen und Kartenimport.

## Bauen und prüfen

Zum Bauen brauchst du aktuelles Rust mit Cargo, pkg-config, SDL3 mit Entwicklungsdateien und einen Linux-Desktop mit Vulkan-Treiber. Lokal getestet mit Rust 1.100.1 und SDL 3.4.22.

```sh
cargo run --release --locked
cargo run --release --locked -- --kurve
cargo run --release --locked -- --manuell
```

Die Optionen für Kurvenprobe und manuelle Türen lassen sich kombinieren. Die folgenden Prüfungen laufen im Projektordner. Die Bildtests brauchen Vulkan. Der gesonderte Fenstertest öffnet kurz das Spiel und beendet es nach der Probefahrt.

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --test fenster -- --ignored
uv run tools/test_wien.py
```

Der Xbox-Test steuert über ein virtuelles SDL-Gamepad alle drei Haltestellen an. Er prüft auch den Wechsel zwischen Geräten, das Trennen und Wiederverbinden sowie die Eingaben beim Fensterwechsel. Für vier PNG-Aufnahmen aus dieser Fahrt kannst du ein Zielverzeichnis angeben.

```sh
mkdir -p aufnahmen
OEFFI_CAPTURE_DIR=aufnahmen cargo test --locked --bin oeffi-arcade xbox_drives
```
