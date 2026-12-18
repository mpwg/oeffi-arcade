# Amazon Fire KFTRWI · 18. Dezember 2026

Das USB-Testgerät meldet Amazon KFTRWI (trona), Fire OS 7.3.3.1, Android 9 (API 28), ARM64, MediaTek MT8183, Mali-G72 MP3 und 2,73 GiB für Android sichtbaren Arbeitsspeicher. Das Display bietet im Querformat 1920 × 1200 bei 240 dpi und Multitouch. SurfaceFlinger meldete im Spiel 16.688.919 ns pro Intervall (59,92 Hz).

Der Paketmanager meldet Vulkan 1.0.3, der Treiber über `cmd gpu vkjson` Vulkan 1.0.74 mit `VK_KHR_maintenance1` und `VK_KHR_storage_buffer_storage_class`. Die App startete und zeichnete über Vulkan. Die Manifestgrenze liegt daher bei 1.0. Die Kompatibilität anderer 1.0-Treiber ist offen.

## Dynamisches LOD und Profiling

Das Tablet-Profil verwendet vollständige Ladenfronten, eine plastische Fensterreihe über den Auslagen und detaillierte Bäume im Nahbereich. Der Radius passt sich der Last an. Fahrzeuge und Personen wechseln bei rund 31 % der im Modell definierten Entfernung auf die Fernstufe. Die Texturen bleiben bei 512 × 512 je Ebene.

Für den Vergleich lief jeweils eine temporär instrumentierte Mess-App. Der zweite Abschnitt begann bei Streckenmeter 380 am Parkstreifen. Sein ursprüngliches Protokolletikett „Hauptbahnhof“ ist in diesem Versuch ungültig. Je 540 Abstände nach 60 Aufwärmbildern, 1024 × 640, 4× MSAA, 400 m Sicht, 120 m Nahmodelle. Beide Varianten verwenden dynamisches LOD. Die erste nutzt drei plastische Fensterreihen und einen Faktor von 2,5 für bewegliche Modelle, die zweite eine Reihe und 3,25.

| Messwert pro Bild | Laudongasse vorher → nachher | Parkstreifen vorher → nachher |
| --- | ---: | ---: |
| Statische Dreiecke im Hauptdurchgang | 71.116 → 55.098 | 92.757 → 79.700 |
| Bewegliche Eckpunkte in MB | 1,94 → 1,68 | 3,95 → 3,43 |
| Simulation in ms | 0,79 → 0,87 | 0,62 → 0,62 |
| Bewegliche Szene ohne Bus in ms | 2,83 → 2,36 | 5,72 → 4,80 |
| Pufferaktualisierung in ms | 1,33 → 1,19 | 1,70 → 1,56 |
| Bildübergabe in ms | 8,80 → 7,81 | 9,11 → 8,83 |
| FPS | 42,45 → 44,55 | 38,96 → 40,94 |
| p95 in ms | 25,52 → 24,39 | 27,48 → 26,16 |

Die Zeitangaben messen verstrichene Zeit einschließlich möglicher Wartezeiten. Die gesamte statische Geometrie einschließlich beider Stufen sank von 3.045.291 auf 2.599.940 Dreiecke. Einzelne PSS-Stichproben am Parkstreifen lagen bei 752.807 bzw. 671.538 KiB. Diese Werte sind keine Spitzenwerte und enthalten nicht zwingend den gesamten GPU-Speicher.

### Kontrolle ohne Profiler

Mit der kompakten Variante erreichte die durchgehende Fahrt ab der Laudongasse nach 60 Aufwärmbildern bei 7.200 Übergaben **41,94 FPS** (p95 25,70 ms, maximal 30,51 ms, keine über 33,33 ms). Sichtweite 400 m, Nahmodelle 120 m durchgehend. SurfaceFlinger erfasste einschließlich eines Teils der Aufwärmphase 7.251 verschiedene Ausgaben. Über die letzten 7.200 Abstände lagen der Mittelwert bei 41,94 FPS, das langsamste 45er-Fenster bei 37,94 FPS, p95 bei 33,46 ms und das Maximum bei 33,91 ms. Im Spiel waren Außenansicht, Cockpit, Pause und der Wechsel von Tablet zu Mittel und zurück funktionsfähig.

## Frühere Messfahrt auf dem 13A ohne dynamisches LOD

Je zwei Läufe mit Profil Tablet, 100 %, 4× MSAA, Kontaktflächen, ohne Schattenkarte und Spiegelungen. Je Abschnitt 540 Abstände zwischen Bildübergaben nach 60 Aufwärmbildern. Die letzte Spalte zählt Überschreitungen des jeweiligen Budgets. Die beiden Grenzwerte unterscheiden sich, daher für den Vergleich FPS und p95 verwenden.

| Stand | Abschnitt | Sicht in m | FPS | p95 in ms | Über Budget |
| --- | --- | ---: | ---: | ---: | ---: |
| 1280 × 800, 45 FPS | Laudongasse | 240–320 | 31,82 / 33,40 | 42,15 / 38,52 | 539 / 539 |
| 1280 × 800, 45 FPS | Hauptbahnhof | 240 | 40,21 / 39,83 | 33,96 / 37,56 | 314 / 328 |
| 1024 × 640, 30 FPS | Laudongasse | 400 | 49,73 / 50,26 | 22,09 / 22,02 | 1 / 0 |
| 1024 × 640, 30 FPS | Hauptbahnhof | 400 | 57,19 / 57,01 | 19,17 / 19,40 | 0 / 0 |

In zwei SurfaceFlinger-Stichproben bei der Laudongasse lagen die tatsächlichen Ausgaben bei 47,19 bzw. 48,41 FPS (428 bzw. 469 Abstände, p95 jeweils 33,45 ms, längster Abstand 50,10 bzw. 33,87 ms). Das langsamste Fenster über 45 Abstände erreichte 43,45 bzw. 44,16 FPS. Die Stichproben decken die Messfenster nur teilweise ab.

Die interne Pixelzahl sinkt um 36 %. Die Bedienung bleibt in voller Auflösung. Das Ziel von 30 FPS steuert die Sichtweite und begrenzt die Ausgabe nicht. Geräteaktivität im Hintergrund und die gleichzeitig geänderte Sichtweite beeinflussen den Vergleich. Die Kurztests erfassen keine thermische Drosselung über die ganze Linie.
