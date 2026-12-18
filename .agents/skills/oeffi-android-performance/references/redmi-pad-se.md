# Messprotokoll vom 18. Dezember 2026

## Dynamische Detailstufen auf dem Redmi Pad SE

Empfohlen für 23073RPBFG sind **Tablet, Auto, 4× MSAA, Sichtweite Auto, Schatten und Spiegelungen auf Profil**. Die Welt wird bei 1920 × 1200 in 1088 × 680 berechnet. Der Atlas behält 1024 × 1024 pro Ebene. Bewegliche Modelle wechseln bei halber im Asset angegebener Entfernung auf die Fernstufe. Bei Häusern und Bäumen zählt der Abstand zur gemeinsamen Hülle beider Modelle.

In der Laudongasse bewältigte die frühere einfache Stadt bei 1280 × 800 im kurzen Test 53,10 FPS. Mit voller Geometrie bei gleicher Auflösung sank die Sicht auf 240–343 m und die Rate auf 46,27 FPS. Selbst 1152 × 720 mit allen Details erschien in den kurzen Abschnitten mit 51,66 bzw. 59,62 FPS ausreichend. Der längere Test widerlegte das.

### Durchgehende Außenansicht ab der Laudongasse

Jeweils 60 Aufwärmbilder und 7.200 Abstände bis etwa Streckenmeter 745, mit 4× MSAA, Kontaktflächen und ohne dynamische Schattenkarte oder Spiegelungen. Der Bildschirm lief bei 60 Hz. Die letzten beiden Spalten stammen aus der zweiten Zeitstempelspalte des SurfaceFlinger-Layers. Das Minimum umfasst 45 aufeinanderfolgende Abstände.

| Stadt | Auflösung | Sicht in m | Übergaben FPS | p95 in ms | Über 22,22 ms | Display FPS | Minimum FPS |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Voll | 1152 × 720 | 320–400 | 46,49 | 23,72 | 1944 | 46,49 | 42,09 |
| Voll | 1088 × 680 | 400 | 49,21 | 22,35 | 415 | 49,21 | 42,75 |
| LOD, erster Lauf | 1088 × 680 | 400 | 52,86 | 20,77 | 47 | 52,87 | 47,25 |
| LOD, Wiederholung | 1088 × 680 | 400 | 52,78 | 20,86 | 60 | 52,78 | 47,25 |

In beiden LOD-Läufen betrug p95 am Display 33,42 ms, der längste Abstand 33,65 ms. Der wiederholte Lauf protokollierte 88–120 m Detailradius. Bei den kurzen Standardfahrten mit LOD ergaben sich bei 400 m für die Laudongasse 52,31 FPS (p95 21,18 ms, 2 Überschreitungen), am Hauptbahnhof 59,88 FPS (18,89 ms, 0). Aus diesen Stichproben lässt sich keine Garantie für die gesamte Linie ableiten.

### Fahrgastwechsel direkt nach dem Start

Die lange Messfahrt beginnt erst ab fünf Metern Fahrt und erfasst den ersten Fahrgastwechsel nicht. Bei der normalen App mit gespeicherten 100 %, 400 m fest, Schatten aus, 4× MSAA und eingeblendetem Zähler standen kurz 27 FPS auf dem HUD. Der Zähler mittelt über etwa eine halbe Sekunde. Bei zwei weiteren Starts ohne Aufwärmphase erfasste SurfaceFlinger 343 bzw. 364 Abstände mit 46,45 bzw. 47,47 FPS im Mittel. Die jeweils ersten 45 Abstände lagen bei 42,09 bzw. 43,44 FPS. Damit ist das 45-FPS-Ziel unmittelbar beim Start nicht durchgehend erreicht.

Eine separate interaktive Testkopie startete den Detailradius versuchsweise bei 56 statt 120 m und ließ ihn mit 30 m/s wachsen. Die ersten 45 Abstände ergaben zweimal 44,16 FPS, die langsamsten Fenster 44,16 bzw. 42,09 FPS. Die Besetzung interaktiver Fahrten variiert. Der Versuch ergab keine verlässliche Verbesserung und wurde verworfen. Für weitere Untersuchungen den ersten Halt mit fester Besetzung getrennt von der Fahrt messen.

### GPU- und CPU-Profil mit dynamischem LOD

Ein temporärer Messbuild protokollierte Wandzeiten sowie GPU-Zeitstempel in jedem zehnten Bild. Je Abschnitt 540 Abstände nach 60 Aufwärmbildern und 54 GPU-Stichproben. Der zweite Abschnitt startete am Parkstreifen bei Streckenmeter 380. Die Tabelle bezieht sich auf diesen Ort, obwohl der Testbuild dafür noch „Hauptbahnhof“ ausgab.

| Pro Bild | Laudongasse | Parkstreifen |
| --- | ---: | ---: |
| Simulation, Mittel in ms | 0,51 | 0,36 |
| Bus, Mittel in ms | 3,02 | 2,19 |
| Übrige bewegliche Szene, Mittel in ms | 2,42 | 3,89 |
| Dynamische Daten in MB | 2,16 | 4,48 |
| Pufferaktualisierung, Mittel in ms | 0,96 | 1,76 |
| HUD-Aufzeichnung, Mittel in ms | 2,01 | 1,34 |
| Submit / Present, Mittel in ms | 2,71 / 6,46 | 2,15 / 6,15 |
| 3D-Pass auf GPU, Median in ms | 15,06 | 12,77 |
| Skalierung auf GPU, Median in ms | 1,18 | 1,19 |
| HUD auf GPU, Median in ms | 1,95 | 1,78 |

CPU und GPU arbeiten parallel. Wartezeiten in Submit und Present dürfen nicht zur GPU-Zeit addiert werden. 4× anisotrope Filterung für den ganzen Atlas erhöhte den GPU-Median des 3D-Passes auf 16,96 bzw. 13,97 ms. Die Laudongasse fiel von 52,48 auf 48,45 FPS, mit 44 statt einer Überschreitung und zeitweise nur 56 m Nahmodellen. Der Parkstreifen fiel von 52,82 auf 50,78 FPS. Auch 2× Filterung verkürzte den Radius bereits an der Laudongasse auf 56 m. Die höhere Reichweite der detaillierten Modelle gab den Ausschlag für trilineare Filterung.

| Variante | GPU 3D in ms, Laudongasse / Parkstreifen | FPS, Laudongasse / Parkstreifen | Nahmodellradius Laudongasse in m |
| --- | ---: | ---: | ---: |
| Trilinear | 15,06 / 12,77 | 52,48 / 52,82 | 88–111 |
| 2× anisotrop | 15,61 / 13,14 | 50,63 / 51,93 | 56–110 |
| 4× anisotrop | 16,96 / 13,97 | 48,45 / 50,78 | 56–109 |
| Skalierung und HUD in einem Pass, trilinear | 14,99 / 12,55 | 52,49 / 53,89 | 56–110 |

Der gemeinsame Pass brauchte im Median 3,22 bzw. 3,09 ms. Die beiden getrennten Durchgänge lagen zusammen bei rund 3,13 bzw. 2,97 ms (Summe der Einzelmediane). Das Zusammenlegen brachte keine belastbare Ersparnis. Die Messungen erfassen die automatische Detailwahl mit. Die Varianten zeichneten daher nicht immer gleich viele Dreiecke. Für ein isoliertes GPU-Profil in Zukunft zusätzlich den Detailradius fixieren. Die Profilinstrumentierung und Versuchsvarianten sind nicht im normalen APK enthalten.

Der statische Geometrietest mit beiden Modellstufen belegte einschließlich Indizes 257.005.880 Byte statt 65.466.040 Byte für die einfache Stadt. Pro Bild wird je Objekt nur eine Stufe gezeichnet. Dieser Speicheraufwand ist bei einer Übertragung auf weitere Geräte zu prüfen.

## Frühere Messungen mit einfacher Stadt

Vor dem dynamischen LOD war die Empfehlung **Tablet, 100 % 3D-Auflösung, 400 m, Schatten und Spiegelungen aus, Kantenglättung auf Profil**. Damit sind [1280 × 800 und 4× MSAA](#scharfe-kanten-bei-400-m) aktiv. Die ältere [durchgehende Vergleichsfahrt](#durchgehende-vergleichsfahrt-bis-streckenmeter-745) erreichte mit 864 × 540 ohne MSAA im Mittel 59,57 FPS. Die früheren Kurztests allein erfassten den [Engpass bei den Fahrzeugen](#profiling-im-dichten-verkehr) nicht.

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

## Feste 400 m auf dem Redmi Pad SE

Stand `7465019`, Adreno 610, Vulkan, 1920 × 1200 bei 60 Hz. Für diese Vergleiche lief die Mess-App in einer separaten Testkopie. Vor der Grafikinitialisierung war `play.menu.settings.details.distance` auf `Some(super::render::Distance::M400)` gesetzt. Beide Abschnitte meldeten durchgehend 400 m. Die Automatik durfte die Sichtweite nicht verkürzen. Spiegelungen waren aus. Die Zeile mit 960 × 600 verwendet eine versuchsweise erhöhte Auflösungsgrenze und ist im Tablet-Menü nicht wählbar.

Jede Zelle enthält **mittlere FPS / niedrigste FPS über 45 aufeinanderfolgende Abstände / p95 in ms / Anzahl über 22,22 ms**. Die Mess-App erfasste je 540 Abstände nach 60 Aufwärmbildern. Das langsamste Fenster wurde vor dem Sortieren der Bildzeiten berechnet.

| Tablet-Einstellung | Laudongasse | Hauptbahnhof |
| --- | --- | --- |
| 605 × 378, Schatten aus | 59,83 / 59,37 / 18,18 / 0 | 58,34 / 52,66 / 19,85 / 16 |
| 864 × 540, Kontaktschatten, Lauf 1 | 50,92 / 47,36 / 22,74 / 31 | 57,52 / 50,81 / 21,95 / 26 |
| 864 × 540, Kontaktschatten, Lauf 2 | 51,40 / 48,01 / 21,55 / 7 | 59,75 / 58,46 / 18,15 / 1 |
| 864 × 540, Kontaktschatten, 4× MSAA | 46,09 / 42,18 / 23,98 / 208 | 54,23 / 52,16 / 22,27 / 28 |
| 960 × 600, Kontaktschatten | 46,10 / 42,51 / 23,86 / 209 | 57,62 / 54,50 / 21,22 / 8 |

Bei groben Bildkanten zuerst die gespeicherte 3D-Auflösung prüfen. Auf diesem Gerät waren vor der Umstellung 70 % aktiv. Der Wechsel auf 100 % im Profil Tablet erhöht die Zahl der Pixel in der 3D-Szene von 228.690 auf 466.560. Mit vierfacher Kantenglättung und mit der höheren Testauflösung fiel die Bildrate in der Laudongasse jeweils kurz unter 45 FPS. Die Ausgabe des ersten Laufs mit Kontaktschatten zeigte laut SurfaceFlinger in der Laudongasse bei 94 von 539 beobachteten Abständen mehr als 22,22 ms. Die längsten lagen bei rund 33,5 ms.

## Profiling im dichten Verkehr

Die beiden kurzen Abschnitte übersehen den Parkstreifen zwischen Streckenmeter 404 und 455. Bei Bild 4.000 der Referenzfahrt ergab eine Zählung auf dem Mac rund 112.500 Dreiecke für Verkehr und Personen, zusätzlich zum Bus und zu rund 55.300 Dreiecken der statischen Stadt. Auf dem Tablet brachte der Wechsel von 864 × 540 auf 734 × 459 bei Streckenmeter 126 bis 177 praktisch keine Entlastung (32,86 bzw. 32,66 FPS).

Am Parkstreifen wurden nach 3.800 Schritten Vorlauf und 60 Aufwärmbildern 330 Abstände gemessen. Die Messkopien verwendeten 864 × 540, feste 400 m, die Außenkamera und keine Schatten, Spiegelungen oder Kantenglättung. Simpleperf erfasste in der Ausgangsversion 1.175 CPU-Stichproben der Mess-App. 51,83 % entfielen auf die Transformation und Färbung der Modellteile in `Model::place_tinted` aus `Part::draw`, 18,81 % auf eine Speicherkopierroutine. Die getrennten Zeitmessungen lieferten folgende Mittelwerte pro Bild.

| Größe | Vorher, `7465019` | Mit Kameraprüfung und Fernmodellen, `bea3387` |
| --- | ---: | ---: |
| Dynamische Eckpunkte inklusive Bus, MB pro Bild | 13,00 | 4,27 |
| Aufbau von Verkehr und Personen | 9,95 ms | 3,52 ms |
| Dynamischen Grafikpuffer befüllen | 20,74 ms | 1,50 ms |
| Befehle übergeben (`submit`) | 5,21 ms | 1,88 ms |
| Mittlere Bildrate | 25,58 FPS | 59,77 FPS |

Die Zeit für das Befüllen des Puffers ist die auf dem CPU-Thread verstrichene Zeit einschließlich möglicher Wartezeit. Im selben Abschnitt brachten die Sichtprüfung allein 32,13 FPS und ein früherer Detailwechsel allein 34,89 FPS. Letzterer verwendete testweise die doppelte Entfernung vom Bus. Die endgültige Fassung prüft die Grenzen jedes animierten Modellteils nach der Transformation und verwendet für die Detailwahl die 2,5-fache Entfernung von der Kamera. Bei den aktuellen Modellen wechseln Autos dadurch ab 19,2 m und viele Personenteile ab 16,8 m zur einfacheren Geometrie. Das ändert weder die Verkehrsberechnung noch die 400 m Stadtansicht. Die Optimierung greift im Android-Profil Tablet ohne Spiegelungen und dynamische Schattenkarte.

## Durchgehende Vergleichsfahrt bis Streckenmeter 745

Pro Lauf wurden nach 60 Aufwärmbildern 7.200 Abstände ohne Schnellvorlauf gemessen. Die Einstellungen entsprachen dem Profiling. Im dritten Lauf kam vierfache Kantenglättung hinzu. Die FPS-Anzeige war eingeschaltet. Die Werte stammen aus der Mess-App ohne laufenden CPU-Profiler.

| Variante | Mittlere FPS | Langsamstes Fenster mit 45 Abständen | p95 | Über 22,22 ms |
| --- | ---: | ---: | ---: | ---: |
| Vorher | 38,43 | 24,32 FPS | 38,00 ms | 4.418 |
| Optimiert | 59,57 | 51,21 FPS | 19,35 ms | 4 |
| Optimiert mit 4× MSAA | 55,70 | 43,26 FPS | 20,36 ms | 101 |

SurfaceFlinger bestätigte bei 60 Hz für 7.174 beobachtete Abstände der optimierten Fahrt im Mittel 59,57 FPS und mindestens 50,82 FPS über 45 Abstände. 34 Abstände dauerten zwei Displayintervalle, die restlichen eines. Im Ausgangslauf lag das Minimum bei 24,27 FPS. Mit 4× MSAA lag es bei 43,44 FPS. Der thermische Status betrug an Anfang und Ende aller drei Läufe 0. Die Fahrt deckt einen Teil der Linie ab. Eine vollständige Linienfahrt und längere Erwärmung sind separat zu prüfen.

Die abschließende kurze Messfahrt mit 400 m, 864 × 540 und deaktivierten Schatten, Spiegelungen und MSAA ergab bei jeweils 540 Abständen folgende Werte.

| Abschnitt | Mittlere FPS | Langsamstes Fenster mit 45 Abständen | p95 | Über 22,22 ms |
| --- | ---: | ---: | ---: | ---: |
| Laudongasse | 57,07 | 52,99 FPS | 19,15 ms | 0 |
| Hauptbahnhof | 59,86 | 59,32 FPS | 19,15 ms | 1 |

Im installierten Spiel blieben 100 % der Tablet-Auflösung und 400 m nach dem Update erhalten. In einer separaten Cockpit-Stichprobe beim Anfahren erfasste SurfaceFlinger 221 Abstände in 4,26 s mit durchschnittlich 51,88 FPS und mindestens 48,10 FPS über 45 Abstände. Die längere Vergleichsfahrt lief in der Außenansicht.

## Scharfe Kanten bei 400 m

Der Vergleich geht vom Stand `cc941ba` aus. Die Korrekturen der Ladenfronten stehen in `d319b97` und der neue Android-Renderpfad in `941437b`.

Bei 1152 × 720 ohne MSAA schaffte der bisherige Shader in der Laudongasse nur 37,14 FPS über 250 Abstände. Auf dem Adreno 610 brachte es mehr, die Beleuchtung ohne Schattenkarte an den Eckpunkten auszuwerten und pro Fassade eine Textur einzusparen. Die Straßentexturen und das Haltesymbol blieben erhalten. Im ersten Versuch berechnete der Shader auch den Nebel am Boden an den Eckpunkten. Bei sehr großen Dreiecken erschienen dadurch selbst nahe Gehsteige weiß. Die Entfernung am Boden wird deshalb pro Fragment ermittelt.

Mit 4× MSAA erreichte ein früher Versuch bei 1440 × 900 in 270 Abständen 41,45 FPS. Nach der Korrektur der Gehsteige ergaben 280 Abstände bei 1280 × 800 im Mittel 48,20 FPS und bei 1216 × 760 im Mittel 51,84 FPS. Für die längere Prüfung blieb es bei 1280 × 800. Am Übergang von der Ladenfront zum Obergeschoss überschnitten sich zwei Wände um 10 cm. Die leichte Stadtgeometrie schließt dort jetzt bündig ab. Die umgekehrte Tiefenprojektion trennt zudem eng benachbarte Flächen in der Ferne.

Die abschließende Fahrt mit den korrigierten Fassaden verwendete 1280 × 800, 4× MSAA, 400 m fest, Schatten und Spiegelungen aus. In der Außenansicht blieb die Sichtweite bis Streckenmeter 745 bei 400 m. Die Mess-App erfasste nach 60 Aufwärmbildern 7.200 Abstände zwischen Übergaben. Das Display lief mit 60 Hz. Die 92 überlappenden Abfragen bei SurfaceFlinger erfassten nach Abzug der Aufwärmphase 7.147 Bildabstände. Der thermische Status betrug vor und nach der Messung 0.

| Messpunkt | Mittlere FPS | Langsamstes Fenster mit 45 Abständen | p95 | Längster Abstand |
| --- | ---: | ---: | ---: | ---: |
| Übergabe ans System | 54,87 | 48,05 FPS | 20,11 ms | 26,96 ms |
| Ausgabe am Display | 54,88 | 48,10 FPS | 33,42 ms | 33,63 ms |

31 Übergaben dauerten länger als 22,22 ms. Auf dem Display belegten 648 Bilder zwei Intervalle und 6.499 eines. Keines der 7.103 erfassten gleitenden Fenster fiel unter 45 FPS. Diese Prüfung umfasst rund 130 Sekunden mit dichtem Verkehr. Eine längere Fahrt mit erwärmtem Gerät und die restliche Linie bleiben separat zu prüfen.

Im Cockpit mit denselben Einstellungen ergaben die beiden kürzeren Abschnitte jeweils 540 gemessene Übergaben nach 60 Aufwärmbildern. Die Zeit für den Vorlauf zum Hauptbahnhof blieb ausgeklammert.

| Abschnitt | Mittlere FPS | Langsamstes Fenster mit 45 Abständen | p95 | Über 22,22 ms |
| --- | ---: | ---: | ---: | ---: |
| Laudongasse | 57,82 | 50,11 FPS | 20,71 ms | 12 |
| Hauptbahnhof | 59,28 | 56,02 FPS | 19,47 ms | 3 |

Im regulären Spiel zeigte der Zähler beim ersten Fahrgastwechsel nach der Installation kurz 41 FPS. Nach dem Wechsel meldete SurfaceFlinger für 263 Abstände 46,85 FPS, im langsamsten Fenster 45,65 FPS. Nach einem Neustart ergaben alle 500 erfassten Abstände am ersten Halt einschließlich Fahrgastwechsel 47,21 FPS, im langsamsten Fenster 45,65 FPS. Diese Messung hatte keine separate Aufwärmphase. Den einmaligen Ausschlag konnte ich dabei nicht reproduzieren. Beim Wechsel der Kamera, Schattenkarte, Spiegelung und Kantenglättung blieb das Spiel bedienbar. Nach dem Neustart waren 1280 × 800, 4× MSAA und 400 m weiterhin aktiv.
