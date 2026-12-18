---
name: oeffi-android-performance
description: Optimiere und prüfe die Android-Grafik von Öffi Arcade mit Rust, wgpu und Vulkan. Verwende den Skill für ruckelnde Fahrten, Sichtweite, GPU-Speicher, Texturen, Stadtgeometrie und reproduzierbare Vergleiche im Emulator oder auf einem freigegebenen Gerät.
---

# Öffi Arcade auf Android optimieren

Vom Repository-Stamm aus arbeiten. Die [Android-Bauanleitung](../../../README.md#android-vorabversion) nennt SDK, NDK, JDK und Rust-Ziel. Zuerst das passende Geräteprotokoll lesen. Es gibt Messwerte für das [Redmi Pad SE](references/redmi-pad-se.md) und das [Amazon Fire KFTRWI](references/fire-kftrwi.md). Prüfe bei neuen Fahrten den aktuellen Stand. Alte Messungen sind Vergleichswerte.

## Woran eine Änderung zu messen ist

- Auf dem Fire KFTRWI gelten 30 FPS (33,33 ms) mit 1024 × 640 bei 100 % und 4× MSAA. Die Automatik passt die Sichtweite an. Beim Redmi Pad SE 23073RPBFG gelten 1088 × 680 mit 1024er Texturen, beim Fire 512er Texturen. Beide verwenden im Tablet-Profil dynamisches LOD. In der Messfahrt auch den Nahmodellradius protokollieren.
- Auf dem Redmi Pad SE sind 45 Bilder pro Sekunde das Ziel. Pro Bild bleiben 22,22 ms. Die aktive Displayfrequenz **während** des Spiels erfassen. Bei 90 Hz passen zwei Displayintervalle pro Bild, bei 60 Hz können 45 FPS ungleichmäßig aussehen. Die Automatik regelt die Last und begrenzt die Ausgabe nicht auf 45 FPS. Siehe [Bildwiederholrate](https://developer.android.com/games/optimize/display-refresh-rate-change) und [Frame Pacing](https://developer.android.com/games/sdk/frame-pacing).
- Das Android-Profil Tablet zeichnet bei 1920 × 1200 die Welt auf den übrigen Geräten in 1280 × 800 und die Bedienung in Bildschirmauflösung. Ohne Schattenkarte und Spiegelungen verwendet es standardmäßig 4× MSAA. Vergleiche FPS nur zusammen mit effektiver Auflösung, Sichtweite, Schatten und Kantenglättung. Gespeicherte Einzelwerte können den Profilwert übersteuern. 100 % bezieht sich auf das aktuelle Profil und bedeutete früher 864 × 540.
- Die Fernsicht hat Vorrang. Auf den beiden Testgeräten zuerst den Detailradius (120, 88, 56 m) und dann die Sichtweite prüfen. Ein fest eingestellter Sichtwert sperrt nur die Fernsicht. Mit der aktuellen Automatik sind 400, 320 und 240 m vorgesehen. Ab drei Vierteln dieser Entfernung blendet die Stadt weich aus. Am unteren Ende bleiben 180 m bis zum Beginn der Ausblendung. 80 und 160 m sind manuelle Optionen. Bei gleicher Szene Wegweiser, Ampeln, Haltesymbole und flimmernde Kanten in beiden Kameras ansehen.

## Die Messfahrt reproduzieren

1. Prüfe mit `adb devices -l` das Ziel. Für einen reinen Emulatortest jeden Aufruf mit der gewählten Emulator-ID adressieren. Keine Aktion auf einem USB- oder WLAN-Tablet. Die folgenden Beispiele gelten für den lokalen ARM64-AVD `OeffiTest` und einen freien Port 5580. Vor dem Start SDK- und AVD-Pfade mit dem vorhandenen Setup abgleichen. Ein bereits laufender AVD braucht keinen zweiten Start.
2. Starte für isolierte Vergleiche eine schreibgeschützte Instanz. Im Projekt wurden diese Befehle mit dem SDK unter `target/` geprüft.

```sh
env ANDROID_HOME="$PWD/target/android-sdk" ANDROID_USER_HOME="$PWD/target/android-user" ANDROID_AVD_HOME="$PWD/target/android-user/avd" target/android-sdk/emulator/emulator -list-avds
env ANDROID_HOME="$PWD/target/android-sdk" ANDROID_USER_HOME="$PWD/target/android-user" ANDROID_AVD_HOME="$PWD/target/android-user/avd" target/android-sdk/emulator/emulator -avd OeffiTest -port 5580 -no-window -no-audio -no-snapshot -read-only -gpu host -memory 4096
```

3. In einem zweiten Terminal auf `sys.boot_completed=1` warten. Bei diesem Hochformat-AVD ergibt die Größe 1200 × 1920 im Spiel 1920 × 1200. Nur die eigene Testinstanz umstellen. Die effektive Größe im Startprotokoll prüfen.

```sh
adb -s emulator-5580 shell getprop sys.boot_completed
adb -s emulator-5580 shell wm size 1200x1920
adb -s emulator-5580 shell wm dismiss-keyguard
env RUSTUP_TOOLCHAIN=stable uv run tools/paket_android.py --messfahrt
adb -s emulator-5580 install -r target/android/oeffi-messfahrt-arm64.apk
adb -s emulator-5580 shell am start -W -S -n xyz.gehri.oeffi_arcade.messfahrt/xyz.gehri.oeffi_arcade.ArcadeActivity
adb -s emulator-5580 shell pidof xyz.gehri.oeffi_arcade.messfahrt
```

4. Die PID gleich nach dem Start ablesen. In `adb -s emulator-5580 logcat --pid=PID -s RustStdoutStderr` die PID ersetzen. Nach der zweiten Zeile mit „Messfahrt“ den Logleser beenden. Alternativ mit der gesicherten PID und `logcat -d` nach dem Lauf einen einmaligen Auszug lesen. Der Auszug wartet nicht auf weitere Bilder. Auf dem M4 Pro dauerte der Lauf rund 22 Sekunden. Abbruch, Fokusverlust oder fehlende zweite Zeile sind keine vollständige Messung. Die App beendet die Fahrt selbst. Bei einem Fehler die letzte Ausgabe sichern und die Ursache beheben. Eine Signaturkollision rechtfertigt kein Löschen fremder App-Daten.
5. Die Mess-App verwendet dieselbe Grafik wie das Spiel, eine feste Besetzung und die Steuerung aus `tests/support/mod.rs`. Sie rendert je 600 Bilder bei der Laudongasse und am Hauptbahnhof. Der Vorlauf und jeweils die ersten 60 Bilder werden ausgeklammert. Pro Abschnitt 540 Übergaben, FPS, p95, Überschreitungen und Sichtweite getrennt berichten. Die Simulation macht einen festen Schritt pro Bild. Diese Fahrt misst weder die Eingabelatenz noch die Erwärmung einer durchgehenden Linienfahrt.
6. Für A/B-Vergleiche denselben AVD, dasselbe Backend, denselben Bildausschnitt und dieselbe Last auf dem Host verwenden. Mehrere Läufe je Variante durchführen. Der [Emulator mit Host-GPU](https://developer.android.com/studio/run/emulator-acceleration) prüft den Vulkan-Pfad und die Darstellung. Rückschlüsse auf Adreno-FPS oder Drosselung erfordern eine Fahrt auf dem Zielgerät.

## Die tatsächliche Ausgabe prüfen

Auf einem gemeinsam genutzten Tablet die laufende App mit `adb -s SERIENNUMMER shell dumpsys SurfaceFlinger --list` suchen. Auf dem Redmi Pad SE enthält `RequestedLayerState{…}` den Namen der ArcadeActivity einschließlich `#` und einer Nummer. Bei jedem Neustart erneut ermitteln. Solange die Fahrt läuft, etwa jede Sekunde `adb -s SERIENNUMMER shell dumpsys SurfaceFlinger --latency 'LAYER'` mit diesem Namen abfragen. Die erste Zeile liefert die Displayperiode in Nanosekunden. In den folgenden Dreierspalten die zweite Spalte für die Ausgabe verwenden. Nullwerte und ausstehende Zeitstempel wie `9223372036854775807` verwerfen. Überlappende Abfragen anhand identischer Zeitstempel zusammenführen. Lücken im Mitschnitt kennzeichnen.

Für 45 FPS zusätzlich zur mittleren Bildrate das langsamste gleitende Fenster aus 45 Bildabständen auswerten. Dazu 45 durch die längste Dauer eines solchen Fensters in Sekunden teilen. Getrennt davon p95 und längsten Einzelabstand angeben. Bei 60 Hz können selbst in einem Fenster mit mehr als 45 FPS einzelne Bilder 33,3 ms stehen bleiben. Ladezeiten und den Schnellvorlauf nur anhand der bekannten Messabschnitte ausklammern.

`src/android_drive.rs` misst den Abstand zwischen Rückgaben von `present`. Für die Ausgabe zusätzlich in einer eigenen, ungeteilten Testinstanz [SurfaceFlinger](https://developer.android.com/games/optimize/vitals/slow-session) verwenden. Das Leeren der Statistik wirkt systemweit. Die normale App starten, aufwärmen und ein zusammenhängendes Fahrstück messen. Den Vorlauf zwischen den beiden Abschnitten der Mess-App keinesfalls als Ruckler zählen.

```sh
adb -s emulator-5580 shell dumpsys SurfaceFlinger --timestats -clear -enable
# Jetzt die Vergleichsstrecke fahren.
adb -s emulator-5580 shell dumpsys SurfaceFlinger --timestats -dump
adb -s emulator-5580 shell dumpsys SurfaceFlinger --timestats -disable
```

Auch bei Abbruch die selbst gestartete Messung beenden. Im Layer der aktiven ArcadeActivity `totalFrames`, `droppedFrames` und `present2present` bzw. `presentToPresent` ansehen. Die gerundeten Histogrammklassen können bei 60 Hz sogar über 60 FPS ergeben. Daher Dauer und Anzahl der Bilder gegenprüfen. Für Engpässe CPU, GPU und Ausgabe mit einem [System-Trace](https://developer.android.com/agi/sys-trace/system-profiler-gui) trennen.

## Den Engpass am Gerät eingrenzen

1. Fahre in einer separaten Messkopie auch durchgehend ab der Laudongasse. Bei 400 m traten die stärksten Einbrüche **zwischen** den beiden kurzen Messfenstern auf. Für den Vergleich in `src/android_drive.rs` im ersten Abschnitt 60 Bilder aufwärmen, die nächsten 7.200 Abstände messen und nach dem ersten Abschnitt beenden. Im Messzweig von `src/android.rs` vor dem Erstellen der Grafik feste Sichtweite, Profil, Auflösung und Effekte setzen. Die normale App behält ihre gespeicherten Werte.
2. Für den Parkstreifen bei Streckenmeter 404 bis 455 ab dem ersten Bild der Laudongasse 3.800 Simulationsschritte ohne Darstellung vorlaufen lassen. Dann 60 Aufwärmbilder und 330 Bildabstände messen. Bei identischen Einstellungen zuerst eine unveränderte Kopie und anschließend die Variante testen. Pro Bild die Zeit für `Play::step`, `get_current_texture`, Bus, `Stories::draw`, `Batch::update`, restliche Befehlsaufzeichnung, HUD, `submit` und `present` getrennt nehmen. Das Datenvolumen ergibt sich aus der Länge der dynamischen Eckpunktliste mal `size_of::<Vertex>()`. Die Zeit in `write_buffer` kann Wartezeiten enthalten und misst keine reine GPU-Laufzeit.
3. Für CPU-Stichproben nur der temporären Mess-App im Manifest innerhalb von `application` das Element `<profileable android:shell="true" />` geben. Unter Android 15 auf dem Redmi Pad SE während des Messfensters etwa `adb -s SERIENNUMMER shell simpleperf record --app xyz.gehri.oeffi_arcade.messfahrt -e cpu-clock:u --duration 3 -f 600 -o /data/local/tmp/oeffi-lauf.data` ausführen. Einen freien Dateinamen wählen. Die Datei per `adb pull` sichern und mit `simpleperf report -i oeffi-lauf.data --sort dso,symbol --symfs SYMBOLE` aus dem NDK auswerten. Im Symbolverzeichnis die ungekürzte `liboeffi_android.so` genau dieses Builds verwenden. Nur die selbst erzeugten Aufzeichnungen entfernen. CPU-Stichproben und verstrichene Zeit pro Bild getrennt bewerten.
4. Die Verbesserung ohne Profiler auf der durchgehenden Fahrt nachmessen. Sichtweite, interne Auflösung, Kameramodus und Profil mitprotokollieren. Auch Fahrzeuge und Personen am Bildrand, bei Drehung und beim Wechsel ins Cockpit ansehen.

### GPU-Zeitstempel auf dem Redmi

Für einen temporären Messbuild zuerst die Unterstützung von `TIMESTAMP_QUERY` und `TIMESTAMP_QUERY_INSIDE_ENCODERS` prüfen. Beide nur im Profiler anfordern. Mit einem QuerySet jeden zehnten Frame vor der Szene, nach der Szene, nach der Skalierung und nach dem HUD markieren. Die vier Werte über einen Auflösungspuffer in einen eigenen Lesepuffer kopieren. Nach Submit asynchron lesen, benachbarte Differenzen mit `queue.get_timestamp_period()` in ns umrechnen und durch eine Million teilen. Keine blockierende GPU-Wartezeit pro Bild einfügen. Beim Zusammenlegen von Durchgängen nur die gemeinsamen Grenzen messen. Je 600 Bilder bei Laudongasse und ab 380 m erfassen. Den zweiten Abschnitt im Bericht als Parkstreifen kennzeichnen. Die ersten 60 Bilder je Abschnitt ausklammern und die Anzahl der gültigen GPU-Stichproben prüfen.

Für den Vergleich über 7.200 Abstände nach der Aufwärmphase den Zeitstempel der letzten Ausgabe gegen die Messdauer prüfen. Nur bei vollständigem Mitschnitt des Endes die letzten 7.201 unterschiedlichen Zeitstempel verwenden. Die 45er-Fenster auch auf dem Fire berichten, damit die Zeitreihen vergleichbar bleiben. Die Budgetgrenze dort beträgt 33,33 ms.

## Optimierung auswählen

- **Viele Zeichenaufrufe bei großer Sichtweite.** In `src/render/visibility.rs` ganze Dreiecke mit ihren tatsächlichen Grenzen prüfen. Nur benachbarte sichtbare Bereiche bündeln und erst dann an Puffergrenzen teilen. Bei der Indizierung müssen Position, Normale, Farbe und UV übereinstimmen. Speicher inklusive Indizes, Zeichenaufrufe und Bildzeiten getrennt zählen. [CPU- und GPU-Optimierung](https://developer.android.com/games/optimize/optimization-tips)
- **Viel Zeit für bewegliche Modelle oder Pufferkopien.** In `src/life/rig.rs` vor dem Transformieren aller Eckpunkte prüfen, welche Modellteile die Kamera überhaupt sieht. Kinder separat prüfen. Die vorhandenen Fernmodelle nach Kameraabstand wählen. Bei Spiegelungen oder dynamischen Schatten können auch Teile außerhalb des Hauptbilds benötigt werden. Eine kleinere 3D-Auflösung senkt die Menge der übertragenen Eckpunkte nicht.
- **Eine zweite Szene kostet zu viel.** Schatten und Spiegelungen einzeln bei gleicher Sichtweite testen. Im Tablet-Profil liegen Kontaktschatten bereits als Geometrie vor. Eine kleinere Schattenkarte spart Rasterarbeit, behält aber den zusätzlichen Geometriedurchgang. Bei Spiegelungen auch den Wechsel des Renderpfads in `passes.rs` und `targets.rs` berücksichtigen.
- **Die Bildrate sinkt mit steigender Auflösung.** Bei gleicher Kamera und Sichtweite die Fragmentarbeit isolieren. Ohne Schattenkarte lassen sich Beleuchtung und viele Farbanteile in `vertex_tablet` berechnen. Bei Fassaden genügt eine gefilterte Fenstertextur mit Wandfarbe. Große Bodendreiecke separat prüfen. Nebel aus der Entfernung ihrer Eckpunkte machte im Versuch die Gehsteige fast weiß. Für solche Flächen in `pixel_tablet` die Entfernung am sichtbaren Punkt berechnen.
- **Linien flimmern bei Bewegung.** Zuerst auf doppelte Flächen prüfen, besonders am Übergang zwischen Geschäft und Obergeschoss in `src/architecture.rs`. MSAA kann zwei deckungsgleiche Flächen nicht voneinander trennen. Bei eng gestaffelten Details in der Ferne die Tiefenpräzision prüfen. Im mobilen Hauptbild gehören umgekehrte Projektion, `Depth32Float`, Löschwert 0, `GreaterEqual` und Himmel bei Tiefe 0 zusammen. Schattenkarte und Spiegelungen getrennt testen. Nur bei verbleibendem Texturflimmern die Mip-Auswahl des betroffenen Materials anpassen.
- **Speicher oder Texturbandbreite.** In `src/render/materials.rs` kleinere gefilterte Stufen hochladen. Manuelle Mip-Zugriffe in `src/city.wgsl` an die neue Stufenzahl anpassen. Laub und Haltemarkierung aus schräger Sicht prüfen. Die Größe des Atlas ist kein Messwert für den gesamten Arbeitsspeicher. [Texturfilterung](https://developer.android.com/games/optimize/textures)
- **Bildrate schwankt.** Die Sichtweite in `src/render/tablet.rs` über Zeitfenster regeln. Einzelne lange Bilder und Pausen ausklammern, langsam wieder erhöhen und die Rückkehr zur vollen Sicht testen. Projektionsgrenze und Nebel gemeinsam verändern. Feste Benutzerwerte respektieren. Bei einer neuen Optimierung immer auch die visuelle Wirkung im normalen APK prüfen.

## Abschluss

```sh
cargo +stable test --locked --bin oeffi-arcade render::visibility -- --include-ignored --nocapture
cargo +stable test --locked --bin oeffi-arcade
cargo +stable clippy --workspace --locked --target aarch64-linux-android --all-targets -- -D warnings
cargo +stable clippy --locked -p oeffi-android --features android-messfahrt --target aarch64-linux-android -- -D warnings
env RUSTUP_TOOLCHAIN=stable uv run tools/paket_android.py
```

Der 400-m-Test prüft die einfache, vollständige und beide adaptiven Varianten der statischen Stadt auf der vollständigen Referenzfahrt. Für den manuellen Test `oeffi-arcade-arm64.apk` verwenden. Lenkrad, Gas, Kamera, Pause, Profilwechsel und gespeicherte Werte prüfen. Nur selbst gestartete Test-Apps und AVDs beenden. Auf dem eigenen AVD etwa `adb -s emulator-5580 emu kill` verwenden und danach prüfen, dass er beendet ist. Temporäre Aufnahmen und Testkopien entfernen. Den Signaturschlüssel und das lokale SDK unter `target/` behalten.
