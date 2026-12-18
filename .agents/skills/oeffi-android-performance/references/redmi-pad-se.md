# Messprotokoll vom 18. Dezember 2026

## Ausgangslage am Redmi Pad SE

Das getestete Xiaomi Redmi Pad SE (23073RPBFG) meldete Android 15, Qualcomm SM6225, Adreno 610, Vulkan 1.1 und 7,51 GiB für Android sichtbaren Arbeitsspeicher. Im Querformat hatte es 1920 × 1200 Pixel. Android meldete vor dem Start 90 Hz, im Spiel während der Stichproben 60 Hz.

Die früheren Geräteläufe nutzten temporäre, instrumentierte APKs, die Bedienung aus `tests/support/mod.rs` und einen festen Simulationsschritt von 1/60 s pro Bild. Ausgewertet wurden jeweils die Abstände am Schleifenanfang für die Bilder 61 bis 600. Der lange Vorlauf zum Hauptbahnhof liegt außerhalb der Messfenster. Jeder Wert beschreibt einen kurzen Lauf. Die Einstellungen und die Messpunkte unterschieden sich teilweise von der späteren Mess-App.

| Variante | Interne Auflösung am Ende | Sichtweite am Ende | Laudongasse FPS / p95 | Hauptbahnhof FPS / p95 |
| --- | --- | --- | --- | --- |
| Alte Automatik mit dynamischem Schatten | 605 × 378 | 400 m | 49,5 / 24,40 ms | 56,7 / 19,67 ms |
| Schattenkarte 768² | 864 × 540 | 160 bzw. 240 m | 38,7 / 28,03 ms | 51,5 / 20,97 ms |
| Schattenkarte 384² | 864 × 540 | 160 m | 42,3 / 25,62 ms | abgebrochen |
| Schatten ganz aus | 864 × 540 | 400 m | 50,6 / 21,72 ms | 58,3 / 20,62 ms |

Bei der Laudongasse verfehlte auch die kleinere Schattenkarte das Ziel von 45 FPS. Ohne Schatten stieg die Sichtweite während der Messung von 240 auf 400 m. Die Sichtweite variierte mit der Last, daher lassen sich die Unterschiede nicht allein der Schattenkarte zuschreiben. Der neue Standard behält die Kontaktflächen von Autos und Personen und spart den dynamischen Schattendurchgang. Eine explizite Schattenwahl bleibt wirksam.

Auf dem Tablet war bei einem weiteren Test eine feste Sichtweite von 80 m bei 605 × 378 aktiv. Vor einer neuen Messung im normalen Spiel unter **Grafik → 3D-Auflösung** und **Details → Sichtweite** die tatsächliche Wahl prüfen. Die separate Mess-App startet immer mit Profilwerten.

## Reproduzierbare Geometrieprüfung auf dem Mac

Der Test `render::visibility::tests::tablet_draw_calls_at_400_metres` vergleicht bei gleicher Stadt und 400 m Sichtweite die an die GPU abgegebene Reihenfolge in 469 Außenansichten der ganzen Linie. Er simuliert die Fahrt auf dem Host und prüft das Android-Raster von 16 m bei einem Seitenverhältnis von 864 zu 540. Er misst die statische Stadt im Hauptdurchgang. HUD, Bus, bewegliche Objekte und weitere Durchgänge gehören nicht zur Zählung.

| Kennzahl | Ausgangswert | Mit Bündelung und Indizes |
| --- | ---: | ---: |
| Zeichenaufrufe der Stadt insgesamt | 139.722 | 13.858 |
| Gespeicherte Eckpunkte | 2.291.421 | 1.691.185 |
| Geometriepuffer einschließlich Indizes und Ausrichtung | 82.491.156 Byte | 65.465.572 Byte |

Nur die Bündelung ergibt 12.698 Aufrufe. Die kleineren 16-Bit-Seiten erhöhen diesen Wert um 1.160 Aufrufe, sparen dafür 20,6 % des ursprünglichen Pufferspeichers. Alle 763.807 Dreiecke bleiben erhalten. Unabhängig davon sinkt die rechnerische Größe des RGBA8-Materialatlas mit zwölf Ebenen und Mip-Kette durch den Einstieg bei 512² statt 1024² von rund 64 auf 16 MiB. Treiberspeicher, Dekodierung und andere Ressourcen kommen hinzu.

## Android-Emulator

ARM64, Android 17 (API 37), AVD OeffiTest mit 4 GiB, Host-GPU Apple M4 Pro über Goldfish GFXStream und Vulkan. Die Ausgabe betrug 1920 × 1200, die Szene 864 × 540. Bei drei Läufen der Mess-App mit indizierter Stadt blieb die gemessene Sichtweite in beiden Abschnitten bei 400 m.

| Abschnitt | FPS pro Lauf | p95 pro Lauf in ms | Bilder über 22,22 ms je 540 |
| --- | --- | --- | --- |
| Laudongasse | 60,00 / 60,00 / 59,99 | 19,52 / 19,44 / 19,51 | 1 / 0 / 0 |
| Hauptbahnhof | 60,00 / 60,00 / 59,98 | 18,21 / 19,04 / 19,32 | 0 / 0 / 0 |

Ein Vergleichslauf mit gebündelter, unindizierter Geometrie erreichte ebenfalls 60 FPS. Der Vorteil der Indizes ist hier der geringere Speicherbedarf. Im Vergleichsbild am Start waren die gelben Richtungspfeile bei 80 m ausgeblendet und bei 240 sowie 400 m sichtbar.

Bei einer separaten kurzen Fahrt mit der normalen App zählte SurfaceFlinger 290 Bilder und 0 verworfene Bilder im Layer der ArcadeActivity. Das ist eine eigene Stichprobe mit manueller Steuerung. Der App-Wechsel pausierte die Fahrt. Nach einem Neustart blieben die Testwerte 85 %, 240 m und niedrige Schatten erhalten. Mit den Profilvorgaben lag die 3D-Auflösung wieder bei 864 × 540.

Die letzte Version mit Kontaktschatten, Indizes und mindestens 240 m automatischer Sichtweite wurde bislang im Emulator geprüft. Für eine Aussage über anhaltende 45 FPS auf der Adreno 610 fehlen Messungen dieser Version auf dem Tablet, auch nach längerer Fahrt bei warmem Gerät.
