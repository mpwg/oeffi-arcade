# Modelle und Karte austauschen

Das Spiel, die Bildaufnahme und die Referenzfahrt laden dasselbe lokale Paket. In [paket.json](paket.json) steht die Formatversion `2`. Das Paket für Wien im Juni enthält nun auch die Abläufe an den Haltestellen. Ältere Pakete sind unvollständig. Bitte Spiel und Modellpaket gemeinsam aktualisieren. Unter Linux und macOS gilt zuerst der Ordner aus `OEFFI_ASSETS`, dann der Ordner `assets` neben dem Programm. Fehlen beide, lädt das Spiel innerhalb der macOS-App den Ordner `Contents/Resources/assets`. Bei einem direkten Start des Cargo-Builds greift es auf den Asset-Ordner des Projekts zurück. Das gewählte Paket bleibt bis zum Neustart aktiv. Fehlende Dateien werden im gewählten Ordner gemeldet. Modellpfade sind relativ zum Paketstamm, ohne übergeordnete Verzeichnisse.

Auf Android öffnet das Spiel die Dateien über den AssetManager direkt im APK. Für ein anderes Modellpaket ersetze die Dateien in `assets/` und [baue das APK erneut](../README.md#test-apk-bauen). Quelltextänderungen sind dafür nicht nötig. `OEFFI_ASSETS` gilt nur auf dem Desktop.

## Eine Bank ohne Neubau ersetzen

Aus dem Projektordner mit vorhandenem Release lässt sich eine zweite Fassung in einem eigenen Ordner anlegen.

```sh
variante=$(mktemp -d)
cp -r assets/. "$variante/"
cp assets/strasse/bank-kompakt.mesh "$variante/strasse/bank.mesh"
./target/release/oeffi-arcade --grafik=hoch --capture station-6 original.png
OEFFI_ASSETS="$variante" ./target/release/oeffi-arcade --grafik=hoch --capture station-6 variante.png
```

Die Bank bei der Siebensterngasse ändert sich, die Kamera bleibt gleich. Mit `OEFFI_ASSETS="$variante" ./target/release/oeffi-arcade` kannst du damit die Strecke fahren. Für die Weitergabe eines eigenen Pakets aktualisiere die [Lizenzangaben](LIZENZEN.md).

## Aufbau

| Bestandteil | Dateien und Zuständigkeit |
| --- | --- |
| [Karte](QUELLEN.md) | `13a.json` und `13a-gruen.json` beschreiben den 13A. Für den 98A gehören `98a.json`, `98a-gruen.json`, `98a-parken.json`, `98a-knoten.json`, `98a-verkehr.json` und `98a-stationen.json` zusammen. Der 88B verwendet dieselben sechs Dateinamen mit `88b` als Präfix. `wien.json` und `gruen.json` enthalten die Kurzkarte. `linie.json` enthält weitere Streckendaten. |
| [Busse](bus/README.md) | `bus/modell.json` (Gelenkbus) und `bus/solo.json` (Solobus) verbinden die Meshes mit Achsen, Gelenk, Türöffnungen und Fahrerplatz. Die Anschlussmaße müssen zum Fahrmodell passen. |
| [Gebäude](ARCHITEKTUR.md) | `architektur.json`, `haus/bauteile.json`, `farben.json`, `schrift.json`, `viertel.json`, `lokale.json` und `buchstaben.json` bestimmen Vorlagen, Bauteile, Farbzuordnung, Beschriftung, Quartiere und einzelne Häuser. |
| [Straße](strasse/README.md) | `strasse/szene.json` ordnet Modelle zu. Standorte, zusätzliche Schutzwege und Straßeneinbauten sind getrennt davon gespeichert. |
| [Verkehr und Figuren](leben/QUELLEN.md) | `leben/knoten.json` und `leben/verkehr.json` regeln Kreuzungen und Spuren. `leben/alltag.json` legt Begegnungen und Ziele an den Halten fest. Das optionale Feld `encounters` verweist auf zusätzliche [Figuren mit eigenen Wegen und Gesten](leben/begegnungen.json). Fehlt das Feld, entfallen diese Szenen. Die übrigen Dateien beschreiben Gehwege, Modelle, Aussehen und Animation. Die Fahrt lässt sich allein mit den drei Streckendateien und den beiden Verkehrsdaten prüfen. |
| [Materialien](LIZENZEN.md) | `material/atlas.json` bestimmt die neun Farb- und Maskenschichten. Die ersten drei Einträge können mit `normal` und `arm` je zwei zusätzliche RGB-JPEGs für Neigung, Umgebungsverdeckung und Rauheit angeben. Ohne das Paar bleibt die Oberfläche eben. Das Spiel erzeugt daraus drei linear gefilterte Schichten. `relief` in der Lichtdatei steuert ihre Stärke zwischen 0 und 1 für Asphalt, Granit und Putz. Die vier Eckpunkte unter `uv` bezeichnen Pixelpositionen im Originalfoto im Uhrzeigersinn ab links oben. `rect` legt das Zielrechteck im Bereich 0 bis 1 fest. Beim Laden entstehen Texturen mit 1024 × 1024 Pixeln und kleinere Stufen für die Ferne. `material/licht.json` legt Licht und Materialwerte fest. |

## Binärformat der Modelle

Eine `.mesh`-Datei besteht aus Dreiecken ohne Dateikopf oder Indexliste. Je drei aufeinanderfolgende Eckpunkte bilden ein Dreieck. Ein Eckpunkt hat 36 Byte in Little Endian. Alle Gleitkommazahlen müssen endlich sein. Auf der Karte zeigt X nach Osten, Y nach oben und Z nach Süden. Die lokalen Achsen der Bauteile stehen in den jeweiligen Beschreibungen.

| Byteversatz | Typ | Bedeutung |
| ---: | --- | --- |
| 0 | 3 × f32 | Position in Metern |
| 12 | 3 × f32 | Flächennormale oder geglättete Normale |
| 24 | u32 | Höchstes Byte als Materialnummer, darunter sRGB in der Reihenfolge R, G, B von hoch nach niedrig |
| 28 | 2 × f32 | Texturkoordinaten U und V |
