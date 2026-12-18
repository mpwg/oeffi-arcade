# Linie 13A · Wien im Juni 2026

Öffne [vergleich.html](vergleich.html) lokal im Browser. Am Halt Neubaugasse kannst du den Regler über die neue Stationstafel, die Bank und die Geschäftslokale ziehen. Der [Film](aufnahmen/wien/13A-Wien.mp4) zeigt fünf Ausschnitte je vier Sekunden lang. An der Pilgramgasse siehst du die Einfahrt aus dem Cockpit. Alle Aufnahmen stammen aus dem Spiel.

| Auswahl | Was du vergleichen kannst |
| --- | --- |
| Bildvergleich | Sechs Stellen vor und nach dem Umbau in den Profilen Hoch, Mittel und Tablet |
| 18 Haltestellen | Vorher und nachher bei der Anfahrt und beim Fahrgastwechsel, zwei Besetzungen oder den Ablauf eines Halts |
| 17 Abschnitte | Zwei Fahrten in der Mitte jeder Verbindung, jeweils Richtung Hauptbahnhof |

Die zweite und dritte Reihe verwenden das Profil Hoch. Die Kamera lässt sich in allen Reihen wechseln. Der Bus startet bereits in der ersten Haltezone. Weiter hinten auf der Strecke beginnt die Aufnahme der Anfahrt jeweils rund 25 m vor dem Halt. An allen 18 Halten und auf allen 17 Abschnitten ist in mindestens einer der beiden Perspektiven ein Unterschied zwischen den Besetzungen zu sehen. Bei zwei der 106 Bildpaare ist im Blickfeld der gewählten Kamera kein Unterschied sichtbar.

## Messung am 18. Dezember 2026

Verglichen wurden `4574559` und `045af02` auf einem Apple M4 Pro mit Metal. Die automatische Fahrt erreichte in allen Durchläufen **18 Halte, 20 gewertete Kurven, 22.948 Punkte und Kombo 37**. Für die neuen [Geschäftsfronten](assets/haus/LIZENZEN.md), [Bussteige](assets/strasse/LIZENZEN.md), [Figuren](assets/leben/LIZENZEN.md) und Straßenmaterialien stieg der Median im Profil Hoch um 0,56 ms. An der dicht bebauten Linkskurve in die Schadekgasse stieg er von 3,06 auf 4,00 ms.

**Bildzeit einschließlich Simulation in Millisekunden.** Pro Fassung und Profil liefen drei Release-Fahrten mit 1280 × 720 Ausgabepixeln. An sechs Stellen folgen auf acht Aufwärmbilder jeweils 60 Messbilder in der Außenansicht. Die Zeit umfasst Simulation, Zeichnen, Übertragung und Warten auf die GPU. Fenster, VSync und das Speichern der PNGs sind ausgenommen. Jede Tabellenzelle zeigt den Median der drei jeweiligen Laufwerte. Das 95. Perzentil gibt an, welche Zeit 95 Prozent der Bilder höchstens benötigten.

| Profil und interne Auflösung | Median vorher | Median nachher | 95. Perzentil vorher | 95. Perzentil nachher |
| --- | ---: | ---: | ---: | ---: |
| Hoch · 1280 × 720 | 2,99 | 3,55 | 4,25 | 4,94 |
| Mittel · 1126 × 634 | 2,54 | 2,77 | 3,48 | 4,23 |
| Tablet · 960 × 540 | 1,84 | 2,21 | 2,60 | 3,45 |

Für **3456 × 2234** lief zusätzlich je eine Fahrt mit dem neuen Stand. Die letzte Variante rekonstruiert das Bild aus 75 Prozent der Auflösung je Achse.

| Hoch auf dem M4 Pro | Median | 95. Perzentil | Maximum |
| --- | ---: | ---: | ---: |
| Planare Spiegelungen | 8,11 | 9,59 | 12,89 |
| Hardware-Raytracing | 9,79 | 11,59 | 13,65 |
| MetalFX und planare Spiegelungen | 12,83 | 14,51 | 15,91 |

Diese Messung belegt keine Bildrate am Bildschirm. Linux, DLSS und Mobilgeräte wurden für diesen Vergleich nicht gemessen. Die automatisierten Prüfungen umfassen 212 reguläre Rust-Tests, den separaten Fenstertest, drei GPU-Prüfungen sowie elf Karten- und acht Straßenlebenstests. Der Browser überprüfte die Auswahl aller 356 Bildpfade. Beim Start außerhalb des Projektordners änderte eine andere Farbe des Anker-Geschäfts im Modellpaket das Bild. Mit dem ursprünglichen Paket war die Aufnahme wieder bytegleich.

## Bilder lokal erzeugen

Die Bilder und der Film liegen lokal in `aufnahmen/wien` und sind von Git ausgenommen. Für eine Wiederholung brauchst du die [Build-Abhängigkeiten](README.md) und Metal oder Vulkan. Die folgenden Befehle laufen in einer POSIX-Shell im Projektordner. Verwende für den Vergleich vor dem Umbau das Paket aus dem jeweiligen Quellverzeichnis. Eine gesetzte Variable `OEFFI_ASSETS` würde es überschreiben.

```sh
unset OEFFI_ASSETS
alt=$(mktemp -d)
git archive 4574559 | tar -x -C "$alt"
bilder="$PWD/aufnahmen/wien"
profil=hoch
OEFFI_BENCH="$profil" OEFFI_BENCH_SIZE=1280x720 OEFFI_BENCH_CAPTURES="$bilder/vorher/$profil" cargo test --manifest-path "$alt/Cargo.toml" --release --locked --bin oeffi-arcade benchmark::reference_drive -- --ignored --exact --nocapture
OEFFI_BENCH="$profil" OEFFI_BENCH_SIZE=1280x720 OEFFI_BENCH_CAPTURES="$bilder/nachher/$profil" cargo test --release --locked --bin oeffi-arcade benchmark::reference_drive -- --ignored --exact --nocapture
```

Wiederhole die beiden letzten Befehle mit `profil=mittel` und `profil=tablet`. Für die Haltestellen und Verbindungen folgen drei Aufnahmeläufe. `OEFFI_STORY` bestimmt die Besetzung. Ohne Angabe ist sie 0. Die Nummer der Streckenbilder bezeichnet den nächsten Halt.

```sh
OEFFI_STATION_CAPTURES="$bilder/vorher/stationen" cargo test --manifest-path "$alt/Cargo.toml" --release --locked --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
OEFFI_STRETCHES=1 OEFFI_STATION_CAPTURES="$bilder/stationen" cargo test --release --locked --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
OEFFI_STORY=42 OEFFI_STRETCHES=1 OEFFI_STATION_CAPTURES="$bilder/fahrt-42" cargo test --release --locked --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
```

Der stumme Film besteht aus 600 Bildern der durchgehenden Simulation. Zum Zusammenfügen benötigst du FFmpeg mit libx264. Bei Weitergabe gehören die [Quellen und Lizenzen](assets/LIZENZEN.md) dazu.

```sh
OEFFI_FRAMES="$bilder/film" cargo test --release --locked --bin oeffi-arcade benchmark::neighbourhoods -- --ignored --exact --nocapture
ffmpeg -framerate 30 -i "$bilder/film/%04d.png" -c:v libx264 -preset fast -crf 16 -pix_fmt yuv420p -movflags +faststart "$bilder/13A-Wien.mp4"
```

---

# Archiv der früheren Vergleichsfahrt vom 18. Dezember 2026

Die folgenden Ergebnisse stammen aus der Zeit vor dem Umbau der Geschäfte, Schutzwege und Haltestellen. Die Bildbeschreibungen und Messungen beziehen sich auf die damaligen Versionen.

**Vom Start bis zum Hauptbahnhof** erreichte die automatisierte Referenzfahrt in allen drei Profilen 18 von 18 Halten, 20 von 20 Kurven, 22.948 Punkte und Kombo 37. Kein Kontakt trat auf. Die zusätzliche Darstellung der Stadt kostet im Profil Hoch im Median 1,39 ms pro Bild einschließlich Simulation.

Öffne [vergleich.html](vergleich.html) lokal im Browser. Die erste Ansicht vergleicht sechs Szenen mit dem bisherigen Spiel. Du kannst den Regler verschieben, die Kamera wechseln und in allen drei Profilen vergleichen. Unter **18 Haltestellen** siehst du die jeweilige Anfahrt und den Fahrgastwechsel im Profil Hoch. Die Fahrt beginnt in der ersten Haltezone, deshalb steht der Bus dort in beiden Aufnahmen bereits am Halt.

## Was sich im Bild geändert hat

- An der Skodagasse und in der Neubaugasse sind die veränderten Fenster, Hauseingänge, Auslagen, Gehsteige und Menschen besonders gut zu sehen. Vor der Schadekgasse gehen Granit und Asphalt ineinander über. Nasse Stellen spiegeln das Umfeld nur örtlich.
- Vor der Kaunitzgasse erscheinen im Vergleichsbild der Hinweis auf die rote Ampel und die Fußgänger am Park. Die gelben Pfeile kennzeichnen gesperrte Abzweigungen. In der Pilgramgasse bleibt die Haltezone auf der Fahrbahn sichtbar.
- An der letzten Kurve schließen die Bahnhofshalle und der begrünte Vorplatz den Horizont. Am Bussteig bleiben die Zielflagge und die Haltefläche sichtbar.

Die [55 Fotovorlagen und ihre Blickrichtungen](assets/STRECKENBILDER.md) belegen einzelne Motive. Viele Fassaden und der Bahnhofsbereich sind Annäherungen. Die Fenster stammen teilweise aus demselben [Foto der Schadekgasse 2](assets/LIZENZEN.md). Wiederholungen und Lichtspuren im Glas können sichtbar bleiben. Die Geometrie folgt der ebenen Spielkarte. Fahrende Autos entlang der Busspur sind auf neun geeignete Teilstücke begrenzt. Die Phasen der 23 Ampelbereiche wurden für die Busbevorzugung im Spiel gewählt.

## Messung

Verglichen wurden `ee584d7` mit der bisherigen Stadt und `9155215` mit dem neuen Modellpaket. Beide Fassungen liefen als Release unter Linux auf einem Ryzen 5 5600 und einer GeForce RTX 3060 Ti mit Vulkan, Treiber 620.85.02. Die Ausgabe hatte 1280 × 720 Pixel. DLSS, Fensterausgabe und VSync waren aus. Alle drei Profile liefen auf diesem PC. Das Profil Tablet ist kein Test auf einem Mobilgerät.

Die Referenzfahrt speichert je Stelle zuerst beide Kameraansichten. In der Verfolgerkamera folgen acht Bilder zum Aufwärmen und 60 Messbilder mit je einem Simulationsschritt von 1/60 s. Die Bildzeit umfasst Zeichnen, Übertragung und Warten auf die GPU. Die Gesamtzeit beginnt vor der Eingabeberechnung und enthält zusätzlich Fahrphysik, Verkehr und Ampeln. Die Aufnahme der PNGs gehört nicht zur Messung.

**Alle Tabellenwerte sind Median / 95. Perzentil in Millisekunden.** 95 Prozent der Bilder blieben innerhalb der jeweils zweiten Zeit. Die Gesamtzeile wird aus allen 360 Einzelbildern berechnet. Laufzeiten können zwischen Messungen schwanken.

### Hoch · intern 1280 × 720

| Messstelle | Bild vorher | Bild nachher | Gesamt vorher | Gesamt nachher |
| --- | ---: | ---: | ---: | ---: |
| Skodagasse | 2,35 / 3,06 | 3,89 / 4,53 | 2,42 / 3,13 | 3,96 / 4,60 |
| Halt Neubaugasse | 2,41 / 3,11 | 3,68 / 4,30 | 2,42 / 3,12 | 3,68 / 4,31 |
| Linkskurve Schadekgasse | 2,44 / 3,26 | 3,73 / 4,51 | 2,53 / 3,35 | 3,80 / 4,58 |
| Rechtskurve Kaunitzgasse | 2,35 / 3,15 | 3,45 / 4,01 | 2,43 / 3,25 | 3,52 / 4,08 |
| Pilgramgasse | 1,86 / 2,42 | 2,75 / 3,04 | 1,93 / 2,49 | 2,82 / 3,12 |
| Zufahrt Hauptbahnhof | 1,43 / 1,65 | 4,01 / 5,74 | 1,49 / 1,71 | 4,10 / 5,85 |
| Gesamt | 2,32 / 3,06 | 3,71 / 4,65 | 2,37 / 3,12 | 3,76 / 4,73 |

### Mittel · intern 1126 × 634

| Messstelle | Bild vorher | Bild nachher | Gesamt vorher | Gesamt nachher |
| --- | ---: | ---: | ---: | ---: |
| Skodagasse | 1,66 / 2,13 | 3,40 / 4,12 | 1,72 / 2,19 | 3,46 / 4,20 |
| Halt Neubaugasse | 1,68 / 1,98 | 2,69 / 3,01 | 1,68 / 1,98 | 2,70 / 3,02 |
| Linkskurve Schadekgasse | 1,62 / 1,90 | 3,01 / 3,69 | 1,69 / 1,96 | 3,08 / 3,76 |
| Rechtskurve Kaunitzgasse | 1,80 / 2,14 | 3,15 / 4,16 | 1,88 / 2,22 | 3,22 / 4,24 |
| Pilgramgasse | 1,72 / 2,12 | 2,91 / 3,22 | 1,78 / 2,18 | 2,98 / 3,28 |
| Zufahrt Hauptbahnhof | 1,91 / 2,30 | 2,29 / 7,95 | 1,98 / 2,36 | 2,35 / 8,04 |
| Gesamt | 1,73 / 2,16 | 2,99 / 5,17 | 1,80 / 2,22 | 3,05 / 5,25 |

### Tablet · intern 960 × 540

| Messstelle | Bild vorher | Bild nachher | Gesamt vorher | Gesamt nachher |
| --- | ---: | ---: | ---: | ---: |
| Skodagasse | 1,09 / 1,19 | 2,44 / 2,63 | 1,15 / 1,26 | 2,50 / 2,68 |
| Halt Neubaugasse | 1,42 / 2,46 | 2,14 / 2,43 | 1,43 / 2,46 | 2,15 / 2,44 |
| Linkskurve Schadekgasse | 1,15 / 1,38 | 2,36 / 2,52 | 1,20 / 1,45 | 2,42 / 2,60 |
| Rechtskurve Kaunitzgasse | 1,22 / 1,81 | 2,07 / 2,17 | 1,30 / 1,89 | 2,13 / 2,22 |
| Pilgramgasse | 1,60 / 2,33 | 3,44 / 5,33 | 1,68 / 2,39 | 3,52 / 5,41 |
| Zufahrt Hauptbahnhof | 0,90 / 1,29 | 2,48 / 3,77 | 0,96 / 1,36 | 2,55 / 3,83 |
| Gesamt | 1,21 / 1,93 | 2,36 / 3,76 | 1,26 / 2,01 | 2,42 / 3,83 |

### Position der Vergleichsbilder

Die Koordinaten geben Auge und Blickziel in Metern als X, Y, Z an. An fünf Stellen stimmen beide Stände auf zwei Nachkommastellen überein. An der Bahnhofszufahrt gibt es einen Versatz von wenigen Zentimetern. Die Spalte Strecke zeigt die gefahrenen Meter ab Start.

| Szene | Kamera | Strecke | Auge | Blickziel |
| --- | --- | ---: | --- | --- |
| Skodagasse | Cockpit | 52,53 | `[-77.00, 2.06, -1465.05]` | `[-77.62, 1.86, -1464.26]` |
| Skodagasse | Außen | 52,53 | `[-59.75, 7.30, -1483.50]` | `[-73.28, 1.25, -1470.59]` |
| Halt Neubaugasse | Cockpit | 1862,46 | `[66.49, 2.06, 322.66]` | `[66.89, 1.86, 323.58]` |
| Halt Neubaugasse | Außen | 1862,46 | `[55.83, 7.30, 299.60]` | `[63.22, 1.25, 316.82]` |
| Linkskurve Schadekgasse | Cockpit | 1909,19 | `[87.89, 2.06, 364.08]` | `[88.39, 1.86, 364.94]` |
| Linkskurve Schadekgasse | Außen | 1909,19 | `[75.23, 7.30, 342.09]` | `[83.95, 1.25, 358.67]` |
| Rechtskurve Kaunitzgasse | Cockpit | 2183,21 | `[360.08, 2.06, 382.06]` | `[361.05, 1.86, 382.29]` |
| Rechtskurve Kaunitzgasse | Außen | 2183,21 | `[334.89, 7.30, 378.66]` | `[353.43, 1.25, 381.25]` |
| Pilgramgasse | Cockpit | 2828,01 | `[387.91, 2.06, 938.10]` | `[388.82, 1.86, 938.52]` |
| Pilgramgasse | Außen | 2828,01 | `[366.38, 7.30, 925.04]` | `[381.67, 1.25, 935.76]` |
| Zufahrt Hauptbahnhof vorher | Cockpit | 5070,53 | `[1880.66, 2.06, 1739.13]` | `[1881.46, 1.86, 1739.73]` |
| Zufahrt Hauptbahnhof nachher | Cockpit | 5070,52 | `[1880.64, 2.06, 1739.12]` | `[1881.44, 1.86, 1739.72]` |
| Zufahrt Hauptbahnhof vorher | Außen | 5070,53 | `[1861.38, 7.30, 1722.77]` | `[1874.99, 1.25, 1735.61]` |
| Zufahrt Hauptbahnhof nachher | Außen | 5070,52 | `[1861.36, 7.30, 1722.75]` | `[1874.97, 1.25, 1735.60]` |

## Weitere Prüfungen

- Formatierung und Clippy ohne Warnungen, 185 reguläre Rust-Tests, der gesonderte Fenstertest sowie 11 Karten- und 5 Straßenlebenstests bestanden. Die zwei separat ausgeführten Vulkan-Tests erzeugten die Vergleichsbilder und die Haltestellenserie.
- Die Tastaturfahrt verwendet WASD mit automatischen Türen. Die Controllerfahrt verwendet ein virtuelles SDL-Gamepad mit manuellen Türen. Die Prüfungen umfassen auch das Rangieren, die Kurzkarte, die Kurvenprobe, Pause, Neustart sowie Kamera- und Profilwechsel. Die kontrollierten Fahrten ersetzen keine Beurteilung des Fahrgefühls durch Spielende.
- Bei frühem, spätem und ausbleibendem Bremsen hielt der Bus vor der roten Ampel. Die Tests prüfen Punkte, Kombo, Türzustand und Rückwärtsgang sowie die Freigabe nach dem Nachläufer.
- Das Standardpaket startete aus einem anderen Verzeichnis in einem isolierten Netzwerk-Namensraum. Mit [ausgetauschter Bank](assets/PAKET.md) änderte sich die Szene bei der Siebensterngasse. Ausführbare Datei, Referenzpositionen, Endpunktzahl und Kombo blieben gleich. Der Fahrtest mit Verkehr lief auch allein mit `13a.json`, `wien.json`, `linie.json`, `leben/knoten.json` und `leben/verkehr.json`.
- Die Galerie lud lokal alle 144 Bilder. Die Auswahl der Ansichten und der Vergleich per Tastatur wurden im Browser geprüft.

## Frühere Messung mit Metal auf dem M4 Pro

Der Mac-Test vom 18. Dezember 2026 lief auf einem M4 Pro mit 20 GPU-Kernen unter macOS 27.3. Für die Referenzfahrt wurden nacheinander drei Release-Läufe mit `OEFFI_BENCH_SIZE=3456x2234` und dem jeweiligen Wert von `OEFFI_BENCH` ausgeführt. Die Messung umfasst die Simulation, das Zeichnen, die Übermittlung und das Warten auf die GPU. Fenster und VSync sind darin nicht enthalten.

| Variante | Interne 3D-Auflösung | Median | p99 | Maximum | Max. RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| `hoch` mit planaren Spiegelungen | 3456 × 2234 | 6,62 ms | 8,21 ms | 8,55 ms | 581 MiB |
| `rays` mit Hardware-Raytracing | 3456 × 2234 | 8,13 ms | 9,65 ms | 12,00 ms | 912 MiB |
| `metalfx` mit temporaler Rekonstruktion und planaren Spiegelungen | 2592 × 1676 | 11,49 ms | 12,86 ms | 13,83 ms | 621 MiB |

Jede Zeile umfasst 360 Bilder an sechs Stellen. p99 ist die Zeit, die 99 % der gemessenen Bilder höchstens brauchten. Max. RSS stammt aus `/usr/bin/time -l` und beschreibt den maximalen residenten Speicher des Prozesses. Die Zahlen sind keine isolierte Messung des GPU-Speichers.

Alle drei Fahrten endeten mit 18 Halten, 20 gewerteten Kurven, 22.948 Punkten und Kombo 37. In diesem Test brauchte MetalFX trotz kleinerer Eingabe mehr Zeit als die native Ausgabe. Das Profil Hoch beginnt daher mit nativer Auflösung und Raytracing. Die Messung gilt für den getesteten M4 Pro. Für den Basis-M4 und spätere Generationen liegen keine eigenen Messwerte vor.

### Vollbild mit automatischer Qualität

Die Messfahrt mit `--messfahrt` nutzte 3456 × 2168 physische Fensterpixel. Nach jeweils 30 Sekunden Aufwärmzeit wurden die Zeitabstände zwischen den Übergaben an macOS zwei Minuten lang ausgewertet. Das Ziel waren mindestens 99 % belegte 60-Hz-Intervalle und höchstens zwei leere Intervalle in Folge.

| Lauf | Übergaben pro Sekunde | p99 des Abstands | Leere Intervalle | Längste Lücke |
| --- | ---: | ---: | ---: | ---: |
| 1 | 120,00 | 8,82 ms | 0 von 7200 | 0 |
| 2 | 119,99 | 8,74 ms | 0 von 7200 | 0 |
| 3, extern unterbrochen | 96,84 | 12,54 ms | 1340 von 7224 | 858 |

Beide ungestörten Läufe erfüllten das Ziel bei nativer Auflösung mit Hardware-Raytracing. Im dritten Lauf gab es einen manuellen Eingriff. Die Automatik wechselte auf planare Spiegelungen und danach auf MetalFX mit 2592 × 1626 internen Pixeln. Dieser Lauf ist für den Leistungsvergleich nicht aussagekräftig. Die Messung endet an der Übergabe an macOS. Der tatsächliche Anzeigezeitpunkt bleibt ungeprüft.
