# Amazon Fire KFTRWI · 18. Dezember 2026

Das USB-Testgerät meldet Amazon KFTRWI (trona), Fire OS 7.3.3.1, Android 9 (API 28), ARM64, MediaTek MT8183, Mali-G72 MP3 und 2,73 GiB für Android sichtbaren Arbeitsspeicher. Das Display bietet im Querformat 1920 × 1200 bei 240 dpi und Multitouch. SurfaceFlinger meldete im Spiel 16.688.919 ns pro Intervall (59,92 Hz).

Der Paketmanager meldet Vulkan 1.0.3, der Treiber über `cmd gpu vkjson` Vulkan 1.0.74 mit `VK_KHR_maintenance1` und `VK_KHR_storage_buffer_storage_class`. Die App startete und zeichnete über Vulkan. Die Manifestgrenze liegt daher bei 1.0. Die Kompatibilität anderer 1.0-Treiber ist offen.

## Messfahrt auf dem 13A

Je zwei Läufe mit Profil Tablet, 100 %, 4× MSAA, Kontaktflächen, ohne Schattenkarte und Spiegelungen. Je Abschnitt 540 Abstände zwischen Bildübergaben nach 60 Aufwärmbildern. Die letzte Spalte zählt Überschreitungen des jeweiligen Budgets. Die beiden Grenzwerte unterscheiden sich, daher für den Vergleich FPS und p95 verwenden.

| Stand | Abschnitt | Sicht in m | FPS | p95 in ms | Über Budget |
| --- | --- | ---: | ---: | ---: | ---: |
| 1280 × 800, 45 FPS | Laudongasse | 240–320 | 31,82 / 33,40 | 42,15 / 38,52 | 539 / 539 |
| 1280 × 800, 45 FPS | Hauptbahnhof | 240 | 40,21 / 39,83 | 33,96 / 37,56 | 314 / 328 |
| 1024 × 640, 30 FPS | Laudongasse | 400 | 49,73 / 50,26 | 22,09 / 22,02 | 1 / 0 |
| 1024 × 640, 30 FPS | Hauptbahnhof | 400 | 57,19 / 57,01 | 19,17 / 19,40 | 0 / 0 |

In zwei SurfaceFlinger-Stichproben bei der Laudongasse lagen die tatsächlichen Ausgaben bei 47,19 bzw. 48,41 FPS (428 bzw. 469 Abstände, p95 jeweils 33,45 ms, längster Abstand 50,10 bzw. 33,87 ms). Das langsamste Fenster über 45 Abstände erreichte 43,45 bzw. 44,16 FPS. Die Stichproben decken die Messfenster nur teilweise ab.

Die interne Pixelzahl sinkt um 36 %. Die Bedienung bleibt in voller Auflösung. Das Ziel von 30 FPS steuert die Sichtweite und begrenzt die Ausgabe nicht. Geräteaktivität im Hintergrund und die gleichzeitig geänderte Sichtweite beeinflussen den Vergleich. Die Kurztests erfassen keine thermische Drosselung über die ganze Linie.
