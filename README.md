# Öffi Arcade

Fahre mit dem 12-Meter-Solobus oder dem 18-Meter-Gelenkbus auf der Wiener Linie **13A Richtung Hauptbahnhof**. Vom Start **Alser Straße, Skodagasse** bis zum **Hauptbahnhof** fährst du rund 5,17 km mit **18 Haltestellen und 20 gewerteten Kurven**. Du hast keinen Zeitdruck.

Drücke **P**, **Esc** oder die Menütaste am Controller oder tippe auf das Pause-Symbol. Unter **Fahrt** wählst du direkt den Bus und die Strecke. **Neu starten** beginnt die gewählte Linie an der ersten Haltestelle. **Weiter** setzt deine bisherige Fahrt fort.

Der **98A** fährt von **Aspernstraße** nach **Eßling, Schippanisiedlung**. Auf rund **7,73 km** bedienst du **24 Haltestellen** und fährst durch **14 gewertete Kurven**. Mit **1** übst du von Aspern, Oberdorfstraße bis Heustadelgasse/Schule. Mit **2** startest du die ganze Linie. Am Desktop kannst du mit `--98a` direkt einsteigen. Die Fahrgäste wechseln an den Halten. Auf kartierten Parkflächen stehen Autos. Vier Ampeln regeln die Fahrt und die Fußgängerquerungen. Auf 15 Abschnitten kommt dir Autoverkehr entgegen.

Der **88B** fährt von **Seestadt** über die Kirschenallee und Eßling Schule nach **Eßling, Wegmayersiedlung**. Die Strecke hat **12 Haltestellen und 7 gewertete Kurven** auf **4,38 km**. Mit **1** übst du von Lannesstraße bis Kirschenallee, mit **2** fährst du die ganze Linie. Am Desktop startest du direkt mit `--88b`. [Straßenbilder und Kartendaten](assets/QUELLEN.md) zeigen, woran sich die Gestaltung orientiert.

Für die **Rückfahrt** wählst du unter **Fahrt** den **88B mit Ziel Seestadt** und startest neu. Von **Eßling, Wegmayersiedlung** geht es über Bambergergasse, Mühlhäufelgasse und Seefeldergasse zur U2. Auf **4,82 km** gibt es **13 Haltestellen und 6 gewertete Kurven**. Mit **1** übst du von Kirschenallee bis Lannesstraße, mit **2** startest du wieder in der Wegmayersiedlung. Am Desktop startet `--88b-r` direkt die [Rückfahrt](assets/QUELLEN.md#linie-88b-nach-seestadt).

**Wien im Juni 2026.** An der Skodagasse grüßt dich ein Bauarbeiter mit der Jausenbox in der Hand. Nach dem Halt Laudongasse querst du die Straßenbahngleise. In der Neubaugasse hältst du am Steig B zwischen den Auslagen von Turek und Anker. Hinter der Mariahilfer Straße erkennst du das Café Ritter an den roten Markisen. Am Hauptbahnhof steigen die Reisenden mit ihren Koffern am Steig G vor der verglasten Halle aus. Zum direkten Einstieg in die Einkaufsstraße drückst du **1**.

## Bauen auf macOS

Unterstützt werden Macs mit Apple Silicon ab M4. Der arm64-Build verwendet automatisch Metal. Die Command Line Tools, Rust mit Cargo und SDL3 über pkg-config reichen aus. Die Rust-Anbindung in `crates/apple-gpu` nutzt die Systemframeworks Metal und MetalFX über `objc2`. Der Metal-Shader wird zur Laufzeit kompiliert. Der Build braucht weder ein vollständiges Xcode noch einen separat installierten Metal-Compiler. Mit Homebrew und Rust genügen die folgenden Schritte.

```sh
brew install sdl3 pkgconf
cargo build --release --locked
cargo test --release --locked --test fenster -- --ignored --nocapture
```

Der Fenstertest fährt kurz, wechselt die Kamera und prüft das Grafikmenü. Die normale Ausgabe beim Start nennt GPU und Backend. Auf den übrigen Zielplattformen bleibt Vulkan aktiv.

Für eine per Doppelklick startbare App baust du das lokale Paket mit Python ab 3.11 oder mit `uv`.

```sh
uv run tools/paket_macos.py
open "target/macos/Öffi Arcade.app"
```

Du kannst die App als Ganzes verschieben. Sie enthält eine Kopie der mit Homebrew installierten SDL3-Bibliothek, das Modellpaket, den Quelltext und die Lizenzen. Die App ist lokal ad hoc signiert und hat keine Apple-Notarisierung. Beim erneuten Bauen wird die erzeugte App in `target/macos/` ersetzt. Lege eigene Modellvarianten [außerhalb der App](assets/PAKET.md) ab.

## Android-Vorabversion

Die Test-App startet den 13A im Querformat mit der ganzen Strecke. Sie ist für **ARM64-Geräte ab Android 9 (API 28) mit wgpu-kompatiblem Vulkan-Treiber und Multitouch** ausgelegt. Das Profil **Tablet** ist voreingestellt. Die App lädt die Daten offline aus dem APK und speichert `grafik.json` im privaten Dateiverzeichnis. Ton und Controller über SDL3 gibt es bisher nur am Desktop.

Im Android-Profil **Tablet** zeichnet das Spiel die Stadt bei 1920 × 1200 Bildschirmpixeln normalerweise in 1280 × 800. Auf dem [Redmi Pad SE 23073RPBFG](.agents/skills/oeffi-android-performance/references/redmi-pad-se.md) verwendet es 1088 × 680 mit höher aufgelösten Texturen. Auf dem [Amazon Fire KFTRWI](.agents/skills/oeffi-android-performance/references/fire-kftrwi.md) sind es 1024 × 640. Dort funktioniert auch der getestete Vulkan-1.0-Treiber. Ohne dynamische Schatten und Spiegelungen glättet es die Kanten standardmäßig mit 4× MSAA. Tacho, Karte, Lenkrad und Beschriftungen der Bedienoberfläche bleiben in Bildschirmauflösung.

Auf beiden Testgeräten wechseln Häuser und Bäume je nach Kameraabstand zwischen zwei Detailstufen (LOD). In der Nähe erscheinen unter anderem plastische Fensterrahmen, Auslagen, Markisen und durchbrochene Baumkronen. Auf dem Fire ist die erste Fensterreihe über den Geschäften plastisch, auf dem Redmi sind es bis zu drei. Unter Last sinkt der Radius für Nahmodelle von 120 über 88 auf 56 m. Die Sichtweite bleibt dabei zunächst erhalten. Eine manuell gewählte Sichtweite bleibt fest.

Die Automatik zielt auf dem KFTRWI auf 30 FPS und sonst auf 45 FPS und hält die 3D-Auflösung konstant. Bei anhaltender Last sinkt die Sichtweite weich von 400 über 320 auf mindestens 240 m. Nach stabilen Messfenstern steigt sie wieder. Bei 240 m Sichtweite beginnt die Ausblendung nach 180 m.

Unter **Details → Schatten → Profil** bleiben die Kontaktschatten von Personen und Autos erhalten. **Niedrig** aktiviert zusätzlich die dynamische Schattenkarte. Bereits gespeicherte feste Einstellungen gelten weiter. Für die Automatik **Grafik → 3D-Auflösung → Auto** und **Details → Sichtweite → Profil** wählen.

- **Fahren** geht mit beiden Daumen. Drehe links das Lenkrad mit dem Daumen und halte rechts Gas oder Bremse. Eine Vierteldrehung entspricht dem vollen Einschlag. Beim Loslassen zentriert sich das Lenkrad. Du kannst direkt von einem Pedal zum anderen gleiten. Halte die Bremse im Stand zum Rückwärtsfahren.
- **Umsehen** geht durch Ziehen im Fahrbild. **Kamera** wechselt zwischen Cockpit und Außenansicht. Tippe auf **Türen auto**, um auf Handbetrieb umzuschalten. Dann erscheint die Taste **Türen**.
- **Pause** rechts oben öffnet die Optionen. Nach einem App-Wechsel kannst du mit **Weiterfahren** fortsetzen, solange Android die laufende Fahrt im Speicher behält. Nach der Auswertung stehen **Kurve üben** und **Ganze Fahrt** zur Wahl.

### Test-APK bauen

Du brauchst Rust über rustup, Python ab 3.11 oder `uv`, ein JDK ab 17 mit `javac` und `keytool` im Suchpfad sowie die [Android-Befehlszeilenwerkzeuge](https://developer.android.com/studio#command-tools). Setze `ANDROID_HOME` auf das SDK. Ohne diese Variable verwendet das Paketwerkzeug `target/android-sdk`. Das App-Symbol wird auf macOS mit `sips`, auf Linux x86-64 mit `rsvg-convert` gerastert.

```sh
rustup target add --toolchain stable aarch64-linux-android
android sdk install platforms/android-37.2 build-tools/37.0.0 platform-tools ndk/30.0.16248370
env RUSTUP_TOOLCHAIN=stable uv run tools/paket_android.py
```

[Das Paketwerkzeug](tools/paket_android.py) baut die Rust-Bibliothek und die kleine Java-Klasse für das Vollbild. Es prüft die Einstiegspunkte, die [Ausrichtung auf 16 KiB](https://developer.android.com/guide/practices/page-sizes), die Signatur und alle mitgelieferten Asset-Dateien. Das APK enthält die [Modelle und Lizenzen](assets/LIZENZEN.md) unter `assets/` und den zugehörigen Quelltext unter `quelltext/`.

Das Ergebnis ist `target/android/oeffi-arcade-arm64.apk`. Der lokale Testschlüssel in `target/android/debug.keystore` ist ausschließlich für Entwicklungsgeräte gedacht. `cargo clean` entfernt auch diesen Schlüssel und ein unter `target/` abgelegtes SDK. Für ein Update einer bestehenden Installation brauchst du denselben Schlüssel.

Mit einem ausgewählten Gerät oder ARM64-Emulator und `adb` aus den Platform-Tools im Suchpfad kannst du die App installieren und starten.

```sh
adb install -r target/android/oeffi-arcade-arm64.apk
adb shell am start -W -n xyz.gehri.oeffi_arcade/.ArcadeActivity
adb logcat -s RustStdoutStderr
```

### Android prüfen

```sh
cargo +stable clippy --workspace --locked --target aarch64-linux-android --all-targets -- -D warnings
cargo test --locked --bin oeffi-arcade hud::touch
```

Die Touch-Tests laufen auf dem Entwicklungsrechner. Für die Funktionsprüfung im Emulator oder am Gerät wechsle beim Fahren ins Cockpit, ändere die 3D-Auflösung, gehe zum Startbildschirm und kehre ins Spiel zurück. Prüfe, ob die Fahrt pausiert ist und nach **Weiterfahren** kein Pedal gedrückt bleibt. Beende die App über das Menü und starte sie erneut. Die Auflösung soll erhalten bleiben und die Fahrt wieder an der Skodagasse beginnen.

### Automatische Android-Messfahrt

`env RUSTUP_TOOLCHAIN=stable uv run tools/paket_android.py --messfahrt` erzeugt `target/android/oeffi-messfahrt-arm64.apk`. Die App **Öffi Messfahrt** hat eine eigene Paket-ID und fährt mit Profilvorgaben. Sie lässt die spielbare App und deren Einstellungen unangetastet.

Die Messfahrt prüft zwei Abschnitte des 13A bei der Laudongasse und am Hauptbahnhof. Die Simulation läuft dazwischen im Schnellvorlauf. Pro Abschnitt werden nach 60 Aufwärmbildern 540 Abstände zwischen Bildübergaben ausgewertet. Das Protokoll enthält 3D-Auflösung, Sichtweite, bei dynamischem LOD den Bereich der Nahmodellradien, FPS, das 95. Perzentil der Bildzeiten und die Zahl der Überschreitungen des gerätespezifischen Zeitbudgets (33,33 bzw. 22,22 ms). Die Werte beschreiben die Übergabe an Android. Die Ausgabe auf dem Display ist separat zu messen.

Der [Skill zur Android-Optimierung](.agents/skills/oeffi-android-performance/SKILL.md) beschreibt den Lauf auf einem ausgewählten Emulator, die Messung der sichtbaren Stadtgeometrie und den Vergleich auf echter Hardware.

## Losfahren unter Linux und macOS

Im Projektordner startet der vorhandene Build mit

```sh
./target/release/oeffi-arcade
```

Die Fahrgäste steigen an der Skodagasse ein. Warte, bis die Türen geschlossen sind. Gib dann mit **RT** oder **W** Gas. Folge der türkisen Linie auf der Karte. Schwebende gelbe Pfeile und eine Bodenlinie markieren gesperrte Abzweigungen. Am Hauptbahnhof zeigt das Karomuster das Ziel.

Oben links siehst du den nächsten Halt und deine Position in der Haltestellenfolge. Die Minikarte dreht sich mit dem Bus. Nach rund 55 Metern kommt die erste Linkskurve. Bremse rechtzeitig ab, damit auch das Heck die Kurve schafft.

Für die erste Kurvenprobe drückst du **Steuerkreuz links** oder **1**. Du startest direkt an der Neubaugasse und fährst bis zum Haus des Meeres. Mit **Steuerkreuz rechts** oder **2** startest du wieder die ganze Linie. Probiere etwa 13 km/h für die Linkskurve in die Schadekgasse. Hole vor der Rechtskurve in die Kaunitzgasse etwas nach links aus, damit der Nachläufer am Gehsteig vorbeikommt.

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
| Optionen und Weiterfahren | Menü | P oder Esc, Pause-Symbol rechts oben |
| Grafikprofil während der Fahrt wechseln | LB | F3 |
| Im Menü zwischen Fahrt, Grafik, Details und Steuerung wechseln | RB | Tab |
| Menü bedienen | Steuerkreuz und A | Pfeiltasten und Eingabe, Maus oder Touch |
| Zurück | B | Esc |
| Aktuelle Fahrt neu starten | Ansicht | R oder Eingabe |
| Kurve üben ab Neubaugasse | Steuerkreuz links | 1 |
| Ganze Runde ab Alser Straße, Skodagasse | Steuerkreuz rechts | 2 |
| Ton ein- und ausschalten | | M |
| Spiel beenden | Im Menü „Beenden“ bestätigen | Im Menü „Beenden“ bestätigen |

Die **Menütaste** trägt drei Striche, die **Ansichtstaste** zwei überlappende Rechtecke. Beim Trennen des aktiven Controllers pausiert das Spiel. Verbinde ihn wieder und drücke die Menütaste zum Weiterfahren. Du kannst auch mit P auf der Tastatur fortsetzen.

## Ampeln und Straßenleben

Der 13A fordert bei der Annäherung Grün an. Wer schon auf dem Schutzweg oder in der Kreuzung ist, darf noch queren. Bei Rot ergänzt der **Bremsassistent** deine Bremsung bis zum Stillstand vor der Linie. Punkte und Kombo bleiben erhalten. Am Ampelstopp öffnet der Bus keine Türen und legt bei gehaltener Bremse auch nach längerer Wartezeit nicht von selbst den Rückwärtsgang ein. Sobald Grün kommt, kannst du weiterfahren. Der Querverkehr wartet, bis auch der Nachläufer durch ist.

Auf der Vollkarte gibt es 23 geregelte Querungen, davon 14 mit kreuzenden Fahrzeugen. In neun geeigneten Abschnitten fahren Autos und Kleinbusse in oder gegen die Fahrtrichtung. Die 250 parkenden Fahrzeuge stehen abseits der Fahrlinie. Auf den Gehsteigen gehen Menschen teils mit Hund, an den Halten steigen Fahrgäste zu. Tauben fliegen auf, wenn du näher kommst.

Bei jeder neuen Fahrt ändert sich, wer zusammen unterwegs ist, eine Auslage anschaut, noch zum Bus eilt oder am Steig abgeholt wird. Wer einsteigt, behält beim Aussteigen Kleidung und Gepäck. In der Leibenfrostgasse liest jemand bei der Bücherzelle. Ein Kamerawechsel oder eine Pause lässt die Szene weiterbestehen. Die [117 Schutzwegabschnitte](assets/QUELLEN.md) berücksichtigen die örtliche Fahrtrichtung und den Verlauf der Randsteine.

## Halten und Punkte sammeln

- Fahre in die **gelbe Fläche** mit dem H auf der Straße. Sobald sie **grün** wird, kannst du anhalten. Die Vorderachse zählt. Das Heck darf noch aus der Zone ragen. Der Spielraum beträgt 10 Meter vor und hinter dem Haltepunkt sowie 3,2 Meter zu beiden Seiten. Die Markierung ist auf Asphalt und Granit sichtbar.
- Zu weit gefahren? Halte **LT**, **S** oder **↓** beim Bremsen weiter gedrückt. Nach einer halben Sekunde im Stand fährt der Bus rückwärts. Lass die Taste los, wenn die Zone wieder grün ist. Der Bus bremst dann selbst. Mit RT oder W fährst du wieder vorwärts. Bis 30 Meter hinter einer Zwischenhaltestelle kannst du noch zurücksetzen. Danach gilt der Halt als verpasst. Für die Endstation musst du anhalten.
- Während des Fahrgastwechsels bleibt der Bus stehen. Löse danach die Bremse, bevor du rückwärts rangierst. Falls du lieber von Hand schaltest, wähle mit **X** oder **Q** den Gang R. Gib dann mit RT oder W Gas. Drücke erneut X oder Q für den Vorwärtsgang.
- Standardmäßig öffnen und schließen die Türen automatisch. Im manuellen Betrieb drückst du zum Öffnen A oder die Leertaste. Drücke erst bei der Anzeige „Türen schließen“ erneut.
- Nach dem Start bringt jeder weitere Halt je nach Genauigkeit 75 bis 200 Punkte. Eine saubere Kurve bringt 150 Punkte, sobald auch das Heck durch ist.
- Für jede weitere gelungene Aktion in der Kombo steigt der Bonus um 25 Punkte. Ein Kontakt oder ein verpasster Halt unterbricht die Serie. Die Auswertung erscheint nach dem letzten Fahrgastwechsel am Hauptbahnhof oder am Ende der Kurvenprobe.

## Bus wählen

Über **Fahrt** wählst du den Bus per Klick, Touch oder mit den Pfeiltasten. Die Außenkamera zeigt die Auswahl an der Starthaltestelle.

- **Solobus** mit 12 Metern, zwei Achsen und drei Türen. Das kurze Heck bleibt beim Rangieren in einer Linie mit dem Vorderwagen.
- **Gelenkbus** mit 18 Metern, drei Achsen und vier Türen. Beim Abbiegen folgt der Nachläufer einer engeren Spur. Dieser Bus ist bei der ersten Fahrt vorausgewählt.

Die Auswahl bleibt gespeichert. Nach dem Losfahren gilt ein Wechsel erst für die nächste Fahrt. Du kannst direkt im Menü mit dem gewählten Bus neu starten oder mit dem bisherigen Bus weiterfahren. Für den direkten Start gibt es auch `--bus=solo` und `--bus=gelenk`.

### Fahrhilfen

Unter **Fahrt** kannst du beide Hilfen einzeln einschalten. Sie sind anfangs aus, werden gespeichert und wirken schon beim Weiterfahren.

- Die **Lenkhilfe** folgt der Fahrlinie, solange du selbst nicht lenkst. Lass die Lenktaste oder den Stick los, damit sie wieder übernimmt.
- Die **Bremshilfe** nimmt vor Kurven Gas weg und bremst an Haltestellen bis zum Stillstand. Du kannst stärker bremsen. Für die Abfahrt musst du selbst Gas geben oder es gedrückt halten. Im manuellen Türmodus bedienst du die Türen weiterhin selbst.

Beim Rückwärtsfahren sind beide Hilfen inaktiv. Der Bremsassistent an roten Ampeln bleibt unabhängig von der Auswahl aktiv. Die Bremshilfe erkennt keine Hindernisse.

## Grafik und Bildrate

Öffne das Pausenmenü und wähle **Grafik** mit **RB**, **Tab** oder per Tipp. Während die Fahrt pausiert, bleibt die Straße als Live-Vorschau sichtbar. Mit **Y** oder **C** kannst du auch im Menü die Kamera wechseln. Jede Änderung wirkt sofort.

- **Steuerkreuz hoch und runter** wählt die Zeile, links und rechts ändern den Wert. **A** schaltet weiter oder bestätigt eine Schaltfläche. **B** fährt weiter. Am PC funktionieren dafür auch Pfeiltasten, Eingabe und Esc.
- **LB** oder **F3** wechselt direkt beim Fahren zwischen Tablet, Mittel, Hoch und auf dem Mac auch Ultra. Das Spiel blendet das neue Profil und die 3D-Auflösung kurz ein. Beim ersten Wechsel zur anderen Stadtgeometrie kann es kurz ruckeln.
- **3D-Auflösung** bietet Auto und feste Werte von 100 %, 85 % oder 70 % der Profilmaße. Die Anzeige im Menü zeigt die tatsächlich berechneten Pixel und die aktuelle Bildrate. **Bildrate anzeigen** blendet die FPS auch während der Fahrt ein.
- **NVIDIA DLSS** aktiviert bei verfügbarer Hardware und passendem Build das Profil Hoch. Die feste Auflösung lässt sich wieder wählen, sobald DLSS aus ist. Ein Wechsel zu Mittel oder Tablet schaltet DLSS ab.

### Einzelne Grafikdetails ändern

Drücke im Pausenmenü zweimal **RB** oder **Tab**, um **Details** zu öffnen. Pro Zeile zeigt die rechte Seite den wirksamen Wert oder den Bereich der Automatik. Mit **Profil** folgt die Einstellung wieder dem gewählten Grafikprofil. Eine eigene Auswahl bleibt auch bei einem Profilwechsel mit LB oder F3 erhalten.

| Einstellung | Eigene Werte | Wirkung |
| --- | --- | --- |
| Schatten | Aus, Niedrig, Mittel, Hoch | Die Schattenkarte hat 768, 1280 oder 2048 Pixel pro Seite. Aus deaktiviert auch Kontaktschatten. |
| Spiegelungen | Aus, 25 %, 50 %, 100 % | Breite und Höhe der Spiegelung auf nassem Asphalt beziehen sich auf die interne 3D-Auflösung. |
| Kantenglättung | Aus, 4× MSAA | Bei aktivem DLSS übernimmt dieses die Kantenglättung. Die MSAA-Auswahl bleibt für danach gespeichert. |
| Sichtweite | 80, 160, 240 oder 400 m | Die Stadt blendet vor der gewählten Entfernung weich aus. Die Fahrstrecke und die Haltestellen bleiben gleich. |

Für flüssigeres Fahren mit detaillierten Fassaden kannst du beispielsweise **Hoch** wählen, die Spiegelungen auf **25 %** stellen und die Sichtweite auf **160 m** verkürzen. **Details zurücksetzen** stellt alle Detailzeilen auf **Profil**. Die Auswahl im Reiter Grafik bleibt dabei erhalten.

### Profile und Speicherung

Beim ersten Start wählt das Spiel ein Profil anhand der Grafikkarte. Änderungen speichert es unter `$XDG_CONFIG_HOME/oeffi-arcade/grafik.json`, normalerweise in `~/.config/oeffi-arcade/grafik.json`. Ein Start mit `--grafik` oder `--dlss` überschreibt die Auswahl für die Sitzung. Die Datei ändert sich erst bei einer manuellen Grafikänderung. Bildaufnahmen und automatische Probefahrten verwenden eigene Einstellungen.

| Startoption | Automatische Auswahl | Darstellung der Stadt |
| --- | --- | --- |
| `--grafik=ultra` | Apple M4 Pro unter macOS | Native Auflösung als Ausgangspunkt, 8× anisotrope Filterung, 3072er-Schattenkarte, zusätzliche Oberflächen- und Busdetails sowie Partikel |
| `--grafik=hoch` | Sonst Apple Silicon ab M4 oder separate Grafikkarte | Auf dem Mac bis zur Fensterauflösung in physischen Pixeln, sonst bis 1920 × 1080, vierfache Kantenglättung, dynamische Spiegelungen, Kontaktschatten und Lichtschein |
| `--grafik=mittel` | Integrierte Grafik | 88 % der Fenstermaße, höchstens 1600 × 900, detaillierte Fassaden, kleinere Schattenkarte |
| `--grafik=tablet` | Übrige Geräte und Android | 75 % der Fenstermaße, höchstens 1280 × 800 auf Android und 960 × 540 am Desktop, je nach Gerät vereinfachte oder entfernungsabhängige Gebäude und Bäume, einfachere Schatten |

Alle Profile verwenden dieselbe Strecke und dieselben Haltezonen. Tacho, Text und Karte bleiben in Fensterauflösung.

### Ultra und Spielmodus auf dem Mac

Die paketierte App startet im Vollbild, damit macOS den [Spielmodus](https://developer.apple.com/videos/play/wwdc2025/209/) aktivieren kann. Eine gespeicherte Profilwahl bleibt erhalten. Für eine Fahrt mit Ultra starte die App über den Finder und wähle **Optionen → Grafik → Ultra** oder verwende für eine einzelne Sitzung

```sh
open -n "target/macos/Öffi Arcade.app" --args --grafik=ultra
```

Mit `--fenster` startest du im Fenster. Die automatische Messfahrt bleibt im Vollbild.

Unter **Details** kannst du zusätzlich **Shaderdetails** (Materialrelief, Fenstertiefe und bewegtes Laub), **Partikel** (Blätter im Fahrtwind) und **Modelldetails** (Lüftungsgitter, Leuchten und Scheibenwischer) einzeln ein- und ausschalten. Der markierte Knopf zeigt deinen Wunschwert, rechts steht der aktive Wert.

In Ultra hat flüssige Bewegung Vorrang. Bei Last sinkt zuerst die Auflösung der Spiegelungen, danach die interne 3D-Auflösung. Bei Bedarf entfallen vorübergehend auch einzelne Effekte. Die Auswahl ist eine Obergrenze, auch bei einer festen Auflösung. Die Automatik verändert die gespeicherten Werte nicht und stellt die Qualität nach stabilen Abschnitten stufenweise wieder her. Eine ausgeschaltete Option bleibt aus.

### Metal im Profil Hoch auf Apple Silicon

Im Profil **Hoch** startet die 3D-Szene auf dem Mac mit der vollen Fensterauflösung in physischen Pixeln. Unter **Optionen → Grafik** zeigt die Zeile **Apple Metal** die gerade verwendeten Spiegelungen und die Kantenglättung an.

- **Hardware-Raytracing** berechnet die Spiegelungen auf der nassen Straße. Die Stadt wird einmal für die Strahlensuche aufbereitet. Bei beweglichen Objekten wird die Geometrie pro Bild aktualisiert. Wenn der Metal-Pass nicht verfügbar ist, übernimmt die bisherige gespiegelte Kamera.
- **Auto** zielt auf mindestens 60 FPS. Bei fünf oder mehr Bildabständen über 20 ms innerhalb von 90 Bildern schaltet das Spiel zuerst auf die gespiegelte Kamera um. Bei weiterer Überlastung folgen 75 %, 70 % und 50 % pro Achse. Bei 75 % nutzt es MetalFX Temporal, sofern verfügbar und keine eigene Kantenglättung gewählt ist. Die anderen Stufen verwenden die gewählte Kantenglättung.
- Die Automatik hebt die Qualität wieder an, wenn mindestens fünf Messfenster mit höchstens einem langsamen Bild pro Fenster und Renderzeiten unter 11 ms in den Stichproben vergangen sind. Nach wiederholtem Absenken wartet sie länger.
- Feste Auflösungen bleiben fest. Du kannst die Spiegelungen unter **Details** separat ausschalten.

Außerhalb von **Hoch** und **Ultra** auf macOS und **Tablet** auf Android senkt das Spiel im Modus **Auto** bei anhaltend langsamen Bildern die interne Auflösung zuerst auf 85 %, dann auf 70 % der ursprünglichen Breite und Höhe. Es beurteilt jeweils 90 Bilder und berücksichtigt die Bildwiederholrate bis 60 Hz. Bei einer Änderung der Fenstergröße beginnt die Messung von vorn.

Auf diesem PC kannst du das Tablet-Profil in der ersten Kurve ausprobieren.

```sh
./target/release/oeffi-arcade --grafik=tablet --kurve
```

Mit dem optionalen DLSS-Build schaltet `--dlss` im Profil Hoch auf **DLSS Super Resolution Quality** um. DLSS bestimmt dabei die interne Auflösung und ersetzt die vierfache Kantenglättung. Die Konsole bestätigt die Aktivierung beim Start mit `DLSS Quality`. Werkseitig bleibt DLSS aus, weil der Standardpfad hier bei 1920 × 1080 kürzere Bildzeiten hatte.

## Technik und Daten

Das Spiel verwendet Rust, winit und wgpu mit Metal unter macOS und Vulkan auf den anderen Zielplattformen. SDL3 übernimmt auf dem Desktop Controller und Ton, egui die Anzeige. Android verarbeitet die Ereignisse der NativeActivity direkt über die von winit bereitgestellte Android-Anbindung. Fahrmodell, Gelenk, Spielregeln, Stadtgeometrie und Shader sind Teil des Projekts. Der Compiler verbietet `unsafe` im Spiel. Die separate Metal-Anbindung `apple-gpu` nutzt `unsafe`. In `crates/android` ist nur das Exportattribut des Android-Einstiegs davon ausgenommen. Das [lokale Paket](assets/PAKET.md) enthält Karten, Modelle, Animationen, Beleuchtung und Texturen. Für die Fahrt ist keine Internetverbindung erforderlich.

Die Karten verwenden Wiener Straßenflächen, Gebäudeumrisse, Höhen und Baumstandorte. Der Verlauf des 13A stammt aus OpenStreetMap, die Verläufe von 98A und 88B aus den [Fahrplandaten der Wiener Linien](assets/QUELLEN.md). Die Straßen liegen auf einer Ebene. Eigene 3D-Bauteile und einzelne markante Häuser orientieren sich an [Wiener Fotovorlagen](assets/STRECKENBILDER.md). Die Fenster der Schadekgasse 2 und die Materialien für Asphalt, Granit und Putz verwenden [Fototexturen](assets/LIZENZEN.md). Gebäudedetails, Auslagen, der Bahnhofsvorplatz und die [Verkehrsabläufe](assets/leben/QUELLEN.md) sind für das Spiel vereinfacht.

Die [Ausstattung der Bussteige](assets/strasse/LIZENZEN.md) und die [285 beschrifteten Geschäftsfronten](assets/haus/LIZENZEN.md) orientieren sich an den bis zum 15. Juni 2026 vorliegenden Karteneinträgen. Die Namen stammen aus 283 OSM-Objekten. Welche Lokale damals tatsächlich geöffnet waren, ist nur teilweise belegt. Fehlende Ansichten wurden rekonstruiert, unbelegte Fronten bleiben unbeschriftet. Der neue Spielstand benötigt das **Modellpaket in Version 2**. Wer `OEFFI_ASSETS` verwendet, aktualisiert diesen Ordner ebenfalls.

Die Strecke, Haltestellen und Baukörper stehen in [13a.json](assets/13a.json), Grünflächen und Baummaße in [13a-gruen.json](assets/13a-gruen.json). Für die bisherige 728 m lange Runde ab Siebensterngasse gibt es die Startoption `--kurz`. [architektur.json](assets/architektur.json) legt unter anderem Fensterproportionen, Putzfarben, Portale und Auslagen fest. Mit `--architektur` kannst du [eigene Fassadenvorlagen](assets/ARCHITEKTUR.md) beim Start laden und nach einer Änderung ohne Neubau ausprobieren.

```sh
./target/release/oeffi-arcade --architektur=assets/architektur.json --kurve
```

Datenquelle: Stadt Wien – data.wien.gv.at ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de)). © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright) (ODbL 1.0). Die [Quellendokumentation](assets/QUELLEN.md) erläutert Datensätze, Anpassungen und Kartenimport.

## Bauen und prüfen

Unter Linux brauchst du aktuelles Rust mit Cargo, pkg-config, SDL3 mit Entwicklungsdateien und einen Desktop mit Vulkan-Treiber. Auf dem Mac gelten die [macOS-Bauanleitung](#bauen-auf-macos) und die dort genannten Abhängigkeiten auch für den Pakettest. Lokal getestet mit Rust 1.100.1 und SDL 3.4.22.

```sh
cargo run --release --locked
cargo run --release --locked -- --kurve
cargo run --release --locked -- --manuell
```

In VS Code findest du diese drei Startvarianten unter **Terminal → Task ausführen**. Suche dort nach **Öffi Arcade**.

Die Optionen für Kurvenprobe und manuelle Türen lassen sich kombinieren. Zum Spielen außerhalb des Projektordners kopierst du den Standardbuild mit dem vollständigen Paket, dem zugehörigen Quelltext und den Lizenzangaben in einen gemeinsamen Ordner.

```sh
cargo build --release --locked
mkdir -p target/paket/.cargo target/paket/tools
cp -r target/release/oeffi-arcade assets LICENSE README.md VERGLEICH.md vergleich.html Cargo.toml Cargo.lock src crates tests target/paket/
cp .cargo/config.toml target/paket/.cargo/
cp tools/*.py target/paket/tools/
./target/paket/oeffi-arcade
```

Die folgenden Prüfungen laufen im Projektordner. Die Bildtests verwenden auf dem Mac Metal und auf Linux Vulkan. Der gesonderte Fenstertest öffnet kurz das Spiel und beendet es nach der Probefahrt.

```sh
cargo fmt --all --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo test --locked --test fenster -- --ignored
uv run tools/test_wien.py
uv run tools/test_leben.py
uv run tools/test_panoramen.py
uv run tools/test_fassadenblicke.py
```

Der Tastaturtest fährt mit WASD und automatischen Türen bis zum Hauptbahnhof. Der Xbox-Test steuert über ein virtuelles SDL-Gamepad alle 18 Haltestellen mit manuellen Türen an. Er prüft auch den Wechsel zwischen Geräten, das Trennen und Wiederverbinden sowie die Eingaben beim Fensterwechsel. Für vier PNG-Aufnahmen aus dieser Fahrt kannst du ein Zielverzeichnis angeben.

```sh
mkdir -p aufnahmen
OEFFI_CAPTURE_DIR=aufnahmen cargo test --locked --bin oeffi-arcade xbox_drives
```

### DLSS auf einem Linux-PC mit RTX-Grafik

Der normale Build braucht kein NVIDIA-SDK. Das optionale Feature für Linux auf x86-64 nutzt [dlss_wgpu](https://github.com/bevyengine/dlss_wgpu/tree/v6.0.1). Das SDK und die Laufzeitbibliothek sind vom Git-Repository ausgenommen. Ein entsprechend gebautes Programm startet mit

```sh
./target/release/oeffi-arcade --dlss
```

Zum Einrichten auf einem weiteren Rechner zuerst die [NVIDIA-Lizenz](https://github.com/NVIDIA/DLSS/blob/v310.9.1/LICENSE.txt) prüfen. Die folgenden Schritte setzen die Zustimmung zur Lizenz, Git LFS und libclang voraus. Die Pfade in [.cargo/config.toml](.cargo/config.toml) lassen sich mit `DLSS_SDK` und `VULKAN_SDK` überschreiben. Ein `cargo clean` entfernt auch die lokalen SDKs unter `target/`.

```sh
git clone --depth 1 --branch v310.9.1 https://github.com/NVIDIA/DLSS.git target/sdk/DLSS
git clone --depth 1 --branch v1.4.328 https://github.com/KhronosGroup/Vulkan-Headers.git target/sdk/vulkan
cargo build --release --locked --features dlss
cp target/sdk/DLSS/lib/Linux_x86_64/rel/libnvidia-ngx-dlss.so.310.9.1 target/release/
```

### Bildzeiten vergleichen

Die [Vergleichsfahrt auf der gesamten Linie](VERGLEICH.md) enthält Messwerte für alle drei Profile und erklärt, wie du die [lokale Bildergalerie](vergleich.html) und den [Film](aufnahmen/wien/13A-Wien.mp4) erzeugst. Die Galerie zeigt sechs Vorher-Nachher-Vergleiche, alle 18 Haltestellen und 17 Abschnitte aus beiden Kameras. Neben zwei Besetzungen lassen sich an jedem Halt beide Türmodi vergleichen.

Die Referenzfahrt misst nach dem Aufwärmen je 60 Bilder an sechs Stellen zwischen Skodagasse und Hauptbahnhof. Sie gibt die Bildzeit für Zeichnen, Übermittlung und Warten auf die GPU sowie zusätzlich die Gesamtzeit mit Fahrphysik, Verkehr und Ampeln aus. Fensterausgabe und VSync sind ausgenommen. Für `OEFFI_BENCH` stehen `hoch`, `mittel` und `tablet` zur Wahl. Auf macOS kommen `rays` für Hardware-Raytracing und `metalfx` für temporale Rekonstruktion aus 75 % je Achse hinzu. Auf Linux steht mit `--features dlss` auch `dlss` zur Wahl.

```sh
OEFFI_BENCH=hoch OEFFI_BENCH_SIZE=1280x720 OEFFI_BENCH_CAPTURES=aufnahmen/wien/nachher/hoch cargo test --release --locked --bin oeffi-arcade benchmark::reference_drive -- --ignored --exact --nocapture
OEFFI_STRETCHES=1 OEFFI_STATION_CAPTURES=aufnahmen/wien/stationen cargo test --release --locked --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
OEFFI_MANUAL_DOORS=1 OEFFI_STATION_CAPTURES=aufnahmen/wien/manuell cargo test --release --locked --bin oeffi-arcade benchmark::station_captures -- --ignored --exact --nocapture
OEFFI_FRAMES=aufnahmen/wien/film cargo test --release --locked --bin oeffi-arcade benchmark::neighbourhoods -- --ignored --exact --nocapture
```

Für die Messung im Vollbild startet `./target/release/oeffi-arcade --messfahrt` eine stumme automatische Fahrt. Sie läuft in drei Abschnitten zu je 30 Sekunden Aufwärmzeit und zwei Minuten Messzeit. Die Ausgabe zählt die Übergaben an die Fensterverwaltung und leere 60-Hz-Intervalle. Wann das Display die Bilder tatsächlich anzeigt, bleibt dabei offen. Das Programm beendet sich nach dem dritten Abschnitt und speichert keine geänderten Optionen.

## Lizenz

Öffi Arcade steht unter der [GNU Affero General Public License Version 3 oder höher](LICENSE) (`AGPL-3.0-or-later`). Für Modelle, Fotos, Texturen und Karten beachte die [Asset-Lizenzen und Urheberangaben](assets/LIZENZEN.md).
