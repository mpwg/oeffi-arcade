# Linie 13A · Wien im Juni 2026

Öffne [vergleich.html](vergleich.html) lokal im Browser. Am Halt Neubaugasse kannst du den Regler über die neue Stationstafel, die Bank und die Geschäftslokale ziehen. Der [Film](aufnahmen/wien/13A-Wien.mp4) zeigt sechs Ausschnitte der Fahrt in **24 Sekunden**. Aus dem Cockpit siehst du die Fahrt über die beiden Straßenbahngleise nach dem Halt Laudongasse und die Anfahrt zur Pilgramgasse.

| Auswahl | Was du vergleichen kannst |
| --- | --- |
| Bildvergleich | Sechs Stellen vor und nach dem Umbau in den Profilen Hoch, Mittel und Tablet |
| 18 Haltestellen | Vorher und nachher, zwei Besetzungen, automatische und manuelle Türen sowie Anfahrt und Fahrgastwechsel |
| 17 Abschnitte | Zwei Besetzungen in der Mitte jeder Verbindung Richtung Hauptbahnhof |

Alle drei Reihen bieten Außenansicht und Cockpit. Die Haltestellen und Verbindungen sind im Profil Hoch aufgenommen. Der Bus startet bereits in der ersten Haltezone. Bei den übrigen Stationen zeigt die Anfahrt den Bus rund 25 m vor dem Halt. Von den 106 Bildpaaren mit unterschiedlicher Besetzung sind zwei bytegleich, jeweils beim Fahrgastwechsel aus dem Cockpit an der Belvederegasse und am Hauptbahnhof. An jedem Halt und auf jeder Verbindung unterscheiden sich die Besetzungen in mindestens einer Perspektive.

## Messung am 18. Dezember 2026

Auf dem Apple M4 Pro mit Metal stieg bei 1280 × 720 Pixeln der **Median der Bildzeit im Profil Hoch von 2,99 auf 3,30 ms**. In der Linkskurve zur Schadekgasse stieg er von 3,06 auf 4,00 ms. Der Vergleich zwischen `4574559` und dem Grafikstand `a05dbad` erfasst die [Geschäftsfronten](assets/haus/LIZENZEN.md), [Bussteige und Straßenraum](assets/strasse/LIZENZEN.md), [Figuren](assets/leben/LIZENZEN.md) und die übrigen Grafikänderungen gemeinsam. Die automatische Referenzfahrt erreichte in allen Durchläufen **18 Halte, 20 gewertete Kurven, 22.948 Punkte und Kombo 37**.

**Alle Zeiten in Millisekunden einschließlich Simulation.** Pro Einstellung liefen drei Release-Fahrten. An jeder der sechs Messstellen folgen auf acht Aufwärmbilder jeweils 60 Messbilder in der Außenansicht. Die Zeit umfasst Eingabe, Fahrphysik, Verkehr, Zeichnen, Übertragung und Warten auf die GPU. Das Speichern der Bilder liegt außerhalb der Messung. Ausgewertet werden die Zeilen `mit Simulation` im Protokoll.

Jedes Wertepaar zeigt **Median / p95**. In einem Lauf bleiben 95 Prozent der Bilder innerhalb der zweiten Zeit. Für die Gesamtwerte werden alle 360 Messbilder des jeweiligen Laufs gemeinsam ausgewertet. Für jede Kennzahl steht in den Tabellen der Median der drei Laufwerte.

### Ausgabe mit 1280 × 720 Pixeln

| Profil und interne Auflösung | Vorher | Nachher |
| --- | ---: | ---: |
| Hoch · 1280 × 720 | 2,99 / 4,25 | 3,30 / 4,64 |
| Mittel · 1126 × 634 | 2,54 / 3,48 | 2,72 / 3,79 |
| Tablet · 960 × 540 | 1,84 / 2,60 | 2,82 / 5,40 |

| Messstelle nach dem Umbau | Hoch | Mittel | Tablet |
| --- | ---: | ---: | ---: |
| Skodagasse | 2,93 / 3,65 | 2,49 / 3,35 | 2,10 / 2,71 |
| Halt Neubaugasse | 3,55 / 4,62 | 2,90 / 3,72 | 4,22 / 6,16 |
| Linkskurve Schadekgasse | 4,00 / 5,06 | 3,43 / 4,28 | 3,43 / 4,83 |
| Rechtskurve Kaunitzgasse | 3,38 / 4,33 | 2,72 / 4,03 | 3,19 / 6,06 |
| Pilgramgasse | 2,85 / 3,69 | 2,22 / 2,76 | 1,66 / 2,56 |
| Zufahrt Hauptbahnhof | 2,82 / 3,59 | 2,50 / 3,30 | 2,17 / 3,06 |
| **Gesamt** | **3,30 / 4,64** | **2,72 / 3,79** | **2,82 / 5,40** |

Bei **Tablet** schwankten die drei Gesamtmediane zwischen 2,20 und 3,03 ms, die p95-Werte zwischen 3,52 und 8,63 ms. Aus diesen Läufen lässt sich keine verlässliche Rangfolge zwischen Mittel und Tablet ableiten.

### Ausgabe mit 3456 × 2234 Pixeln

Alle drei Varianten verwenden den Grafikstand `a05dbad` und das Profil Hoch. Die ersten beiden berechnen die Szene in Ausgabegröße. MetalFX rekonstruiert sie aus 2592 × 1676 Pixeln und verwendet planare Spiegelungen.

| Messstelle | Planare Spiegelungen | Hardware-Raytracing | MetalFX |
| --- | ---: | ---: | ---: |
| Skodagasse | 7,28 / 8,63 | 9,67 / 10,65 | 12,63 / 14,85 |
| Halt Neubaugasse | 8,17 / 9,59 | 10,09 / 11,15 | 13,34 / 14,66 |
| Linkskurve Schadekgasse | 8,44 / 10,13 | 10,34 / 11,44 | 13,14 / 14,69 |
| Rechtskurve Kaunitzgasse | 7,97 / 8,92 | 9,84 / 10,73 | 12,65 / 13,88 |
| Pilgramgasse | 8,06 / 9,06 | 8,97 / 10,13 | 12,85 / 13,33 |
| Zufahrt Hauptbahnhof | 7,36 / 8,78 | 8,88 / 9,75 | 12,08 / 13,08 |
| **Gesamt** | **8,10 / 9,45** | **9,83 / 11,12** | **12,78 / 14,46** |

Die längsten einzelnen Bildzeiten über alle drei Läufe lagen bei 12,19 ms mit planaren Spiegelungen, 12,48 ms mit Hardware-Raytracing und 18,44 ms mit MetalFX. Diese Spitzenwerte sind jeweils das Maximum aus 1.080 Messbildern.

### Aussagegrenzen und Prüfungen

Die Messung läuft ohne Bildschirmpräsentation und VSync. Nach jedem Bild wartet das Spiel, bis die GPU fertig ist. Die sechs kurzen Ausschnitte erlauben daher keine Aussage über die dauerhaft sichtbare Bildrate auf der gesamten Strecke. Tablet lief ebenfalls auf dem Mac. Für diesen Vergleich fehlen Messungen unter Linux, mit DLSS und auf Mobilgeräten.

Geprüft wurden 219 reguläre Rust-Tests, ein separater Fenstertest, drei GPU-Prüfungen sowie elf Karten- und neun Straßenlebenstests. Acht weitere Tests prüfen den Abgleich der Panoramen mit der Verpixelungstabelle und die Sensorarchive anhand synthetischer Daten. Vier Tests prüfen die Blickrichtungen zu den Fassaden. Im Browser wurden alle 428 Bildpfade einschließlich der 72 Aufnahmen mit manuellen Türen geprüft. Beim Start außerhalb des Projektordners änderte eine andere Farbe des Anker-Geschäfts im Modellpaket das Bild. Mit dem ursprünglichen Paket war die Aufnahme wieder bytegleich.

### Vollbild mit der lokalen Mac-App

Die [App](README.md#bauen-auf-macos) lief außerhalb des Projektordners bei gesperrtem Netzwerk und ohne Lesezugriff auf die Modelle im Quellverzeichnis. Ihre Aufnahme am Hauptbahnhof stimmt bytegenau mit der des Release-Builds überein. Der Aufruf mit `--messfahrt` erfasst im Vollbild pro Abschnitt zwei Minuten nach jeweils 30 Sekunden Aufwärmzeit. Die automatische Qualität meldete am Ende aller drei Abschnitte **3456 × 2168 Pixel nativ mit Hardware-Raytracing**.

| Abschnitt | Übergaben an macOS pro Sekunde | p99 in ms | Leere 60-Hz-Intervalle | Längste Folge leerer Intervalle |
| --- | ---: | ---: | ---: | ---: |
| 1 | 119,83 | 8,75 | 4 von 7.200 | 2 |
| 2 | 120,00 | 8,67 | 0 von 7.200 | 0 |
| 3 | 119,97 | 8,72 | 1 von 7.200 | 1 |

Alle drei Abschnitte erfüllten das Ziel von mindestens 99 % belegten 60-Hz-Intervallen und höchstens zwei leeren Intervallen in Folge. Die Messung endet an der Übergabe an macOS. Wie viele Bilder das Display tatsächlich zeigte, bleibt offen.

## Messung und Bilder lokal wiederholen

Die [Build-Abhängigkeiten](README.md), Git, tar und FFmpeg mit libx264 müssen installiert sein. Der folgende Block für eine POSIX-Shell läuft im Projektordner. Die Messung mit 3456 × 2234 erfordert einen Mac mit Hardware-Raytracing und MetalFX. Für eine Wiederholung auf Vulkan kannst du die Schleife mit `rays` und `metalfx` auslassen.

Die Befehle verwenden für jeden Stand das zugehörige Modellpaket. Sie schreiben die Bilder und den Film in den von Git ausgenommenen Ordner `aufnahmen/wien` und ersetzen dort gleichnamige Aufnahmen. Die Galerie verwendet 72 Profilbilder, 72 Stationsbilder vor dem Umbau, zweimal 106 Bilder für verschiedene Besetzungen und 72 Bilder mit manuellen Türbefehlen.

```sh
# SPDX-License-Identifier: AGPL-3.0-or-later
(
    set -eu
    unset OEFFI_BENCH_CAPTURES OEFFI_STORY OEFFI_MANUAL_DOORS OEFFI_STRETCHES
    bilder="$PWD/aufnahmen/wien"
    arbeit=$(mktemp -d)
    trap 'rm -rf "$arbeit"' EXIT
    export CARGO_TARGET_DIR="$arbeit/target"
    for stand in 4574559 a05dbad 75afb3a; do
        git archive --prefix="$stand/" "$stand" | tar -xf - -C "$arbeit"
    done

    oeffi_aufnahme() {
        quelle="$arbeit/$1"
        pruefung="$2"
        shift 2
        env OEFFI_ASSETS="$quelle/assets" "$@" cargo test --manifest-path "$quelle/Cargo.toml" \
            --release --locked --bin oeffi-arcade "benchmark::$pruefung" -- --ignored --exact --nocapture
    }

    for profil in hoch mittel tablet; do
        for stand in 4574559 a05dbad; do
            reihe=nachher
            if [ "$stand" = 4574559 ]; then reihe=vorher; fi
            oeffi_aufnahme "$stand" reference_drive OEFFI_BENCH="$profil" OEFFI_BENCH_SIZE=1280x720 \
                OEFFI_BENCH_CAPTURES="$bilder/$reihe/$profil"
            for lauf in 2 3; do
                oeffi_aufnahme "$stand" reference_drive OEFFI_BENCH="$profil" OEFFI_BENCH_SIZE=1280x720
            done
        done
    done

    for profil in hoch rays metalfx; do
        for lauf in 1 2 3; do
            oeffi_aufnahme a05dbad reference_drive OEFFI_BENCH="$profil" OEFFI_BENCH_SIZE=3456x2234
        done
    done

    oeffi_aufnahme 4574559 station_captures OEFFI_STATION_CAPTURES="$bilder/vorher/stationen"
    oeffi_aufnahme 75afb3a station_captures OEFFI_STRETCHES=1 OEFFI_STATION_CAPTURES="$bilder/stationen"
    oeffi_aufnahme 75afb3a station_captures OEFFI_STRETCHES=1 OEFFI_STORY=42 OEFFI_STATION_CAPTURES="$bilder/fahrt-42"
    oeffi_aufnahme 75afb3a station_captures OEFFI_MANUAL_DOORS=1 OEFFI_STATION_CAPTURES="$bilder/manuell"

    oeffi_aufnahme 75afb3a neighbourhoods OEFFI_FRAMES="$arbeit/film"
    ffmpeg -y -framerate 30 -i "$arbeit/film/%04d.png" -frames:v 720 -c:v libx264 \
        -preset fast -crf 16 -pix_fmt yuv420p -movflags +faststart "$bilder/13A-Wien.mp4"
)
```

Der Aufnahmestand `75afb3a` ergänzt die manuellen Türen und die Filmsequenz an der Laudongasse. `OEFFI_STORY=42` wählt die zweite Besetzung, sonst gilt 0. `OEFFI_MANUAL_DOORS=1` schaltet auf simulierte Türbefehle um. Beide Optionen lassen sich für `station_captures` und `neighbourhoods` unabhängig kombinieren. Die Nummer der mit `OEFFI_STRETCHES=1` aufgenommenen Streckenbilder bezeichnet den nächsten Halt.

Der stumme Film enthält **720 Bilder bei 30 Bildern pro Sekunde**. Die durchgehende Simulation liefert jeweils vier Sekunden an der Skodagasse, nach der Laudongasse, an der Neubaugasse, bei der Pilgramgasse, bei der Leibenfrostgasse und am Hauptbahnhof. Die Messstellen der Referenzfahrt sind davon unabhängig. Bei Weitergabe gehören die [Quellen und Lizenzen](assets/LIZENZEN.md) dazu.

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

## Ultra auf dem M4 Pro · 18. Dezember 2026

Stand `17932bf`, paketierte App, Metal, Vollbild mit 3456 × 2168 Pixeln. Der WindowServer meldete bei beiden Fahrten `FullscreenGameMode=1`. Jede Zeile umfasst 120 Sekunden nach jeweils 30 Sekunden Aufwärmen. Die Prozentwerte zählen strikt kürzere Intervalle als 16,67 ms. Das Metal-HUD rundet auf Hundertstel Millisekunden. Dadurch sind die Abschnittsgrenzen und Werte knapp über 120 fps Näherungen.

| Kamera | Abschnitt | fps | Unter 16,67 ms | p99 | Maximum | GPU-Median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Außen | 1 | 119,33 | 99,399 % | 8,33 ms | 16,67 ms | 8,02 ms |
| Außen | 2 | 120,05 | 100,000 % | 8,33 ms | 8,34 ms | 7,96 ms |
| Außen | 3 | 119,83 | 99,819 % | 8,33 ms | 16,67 ms | 8,44 ms |
| Cockpit | 1 | 119,35 | 99,420 % | 8,33 ms | 25,00 ms | 7,99 ms |
| Cockpit | 2 | 120,04 | 99,993 % | 8,33 ms | 16,67 ms | 8,34 ms |
| Cockpit | 3 | 120,05 | 100,000 % | 8,33 ms | 8,34 ms | 8,18 ms |

Beide Kameras erreichten in allen Abschnitten über 60 fps und mindestens 99 % kurze Intervalle. Die App zählte während der Fahrt 119,64 bis 120 Positionswechsel pro Sekunde. Die Automatik reduzierte zeitweise die Spiegelungen und die interne Auflösung bis auf 2557 × 1604. Die Stufen 4 und 5 blieben ungenutzt. Bei einem früheren Lauf vor der letzten Anpassung lagen im dritten Cockpitabschnitt nur 89,106 % unter der Grenze. Die Last kann also schwanken. Der Schlusslauf allein belegt keine ursächliche Wirkung der zusätzlichen Notstufe.

### Messung wiederholen

Nach `uv run tools/paket_macos.py` für jede Kamera einzeln ausführen. Für die zweite Fahrt `aussen` durch `cockpit` ersetzen. Die App während der Fahrt im Vordergrund lassen.

```sh
caffeinate -di open -nW --stdout "$PWD/target/aussen.out" --stderr "$PWD/target/aussen.err" \
  --env MTL_HUD_ENABLED=1 --env MTL_HUD_LOG_ENABLED=1 "target/macos/Öffi Arcade.app" \
  --args --messfahrt --grafik=ultra --kamera=aussen
python3 tools/metal_hud.py target/aussen.err
```

### Bildkontrolle

- Beim Abbiegen den Faltenbalg, die gedämpfte Karosserie und das Dach beobachten. Die Lüfterstruktur samt Fugen und Befestigungen nutzt gefilterte Texturen. Der Bewegungstest erfasst auch Schatten und Auflösungswechsel. Einzelne Helligkeitsänderungen bleiben möglich.
- Bei paralleler Kamerafahrt auf die Reflexionen im Lack achten. Die Glanzlichter folgen der Blickrichtung. Gebrauchsspuren am Bus bleiben an der Oberfläche verankert.
- In der Neubaugasse Schaufenster, Fassaden, Autos und Fußgänger vergleichen. In Bewegung auf Felgen, Hunde, Tauben und fliegendes Laub achten.
- Am Haus des Meeres den Sitzbogen und am Wanda-Lanzer-Park den Zaun mit Sträuchern prüfen. Die niedrige Hecke bei der Leibenfrostgasse ist frei gestaltet. Die [Quellen und Bearbeitungen](assets/strasse/LIZENZEN.md) beschreiben die Annäherungen an die Wiener Vorbilder.
