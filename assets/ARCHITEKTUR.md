# Wiener Fassaden gestalten

[architektur.json](architektur.json) enthält die Gestaltungsvorlagen für die drei Grafikprofile `tablet`, `mittel` und `hoch`. Die Gebäudeumrisse, Höhen, Baujahre und Geschosszahlen kommen aus [13a.json](13a.json) beziehungsweise [wien.json](wien.json). [QUELLEN.md](QUELLEN.md) erläutert die Herkunft. Die benannten Geschäfte sind in [haus/lokale.json](haus/lokale.json) verortet. Auslagen und Fassaden sind stilisiert. Der [Quellennachweis](haus/LIZENZEN.md) erklärt den Datenstand und die Grenzen der Zuordnung.

| Abschnitt | Einstellbare Merkmale |
| --- | --- |
| `facade` | Putz, Dach, Stein, Fensterabstände, Erdgeschosshöhe und Fensterproportionen |
| `flowers` | Kästen, Blätter und Blüten |
| `portal` | Mindestbreite der Hausfront, Platz für den Eingang, Türfarben und Oberlicht |
| `shopfront` | Breite der Auslagen, Materialien, Markisenstreifen und Schriftmaße |
| `display` | Farben der Waren, Regale, Pendelleuchten und Stückzahl pro Regalreihe |
| `shops` | Unbeschriftete Vorlagen für Straßenfronten ohne belegtes Geschäft |

Farben folgen dem Format `#RRGGBB`. Maße mit `_m` stehen in Metern. Bei `_ratio` beziehen sich Höhen auf die Geschosshöhe, Breiten und seitliche Abstände auf die Fensterachse. Die Nennmaße und Geometrien für die einzelnen Teile stehen in [haus/bauteile.json](haus/bauteile.json). Die Fensterbilder sind in [material/atlas.json](material/atlas.json) zugeordnet. Die Proportionen der Zierelemente, Markisenstreifen, Leuchten und Regalfüllungen sind im jeweiligen Mesh festgelegt. Die älteren Einzelmaße und Stückzahlen bleiben in der Stildatei als Vorlagenmaße erhalten und werden auf gültige Werte geprüft. Ändere für eine neue Form auch das betreffende Mesh.

[haus/farben.json](haus/farben.json) ordnet den Farbnummern der Bauteile Pfade in der Stildatei zu. Bei Listen gilt der Index als Startwert für die zyklische Auswahl. Das höchste Byte eines Mesh-Farbwerts bestimmt das Material. `wall_slot` bezeichnet die Wandfarbe. `accent_slot` und `sign_slot` verwenden die Akzentfarbe des aktuellen Ladens.

Die drei eigenen Fenstermodelle in `haus/fenster-*.mesh` haben profilierte Laibungen und gestufte Gesimse. Variante 2 trägt zusätzlich eine Balkonplatte mit Metallgeländer und Messingbesatz. Die Modelle verwenden die Stein- und Metallfarben der Stildatei. In `bauteile.json` legt `window_patterns` für jede Variante eine Folge von Indizes aus `windows` fest. Die Folge wiederholt sich von beiden Seiten zur Mitte. Ohne Folge bleibt die gewählte Variante über die ganze Front gleich.

Die Liste `rooms` variiert die Innenansicht der oberen Fenster zwischen ungestörtem Glas (`null`), Vorhängen, Rollos und geöffneten Fenstern. Die Wahl bleibt bei wiederholten Fahrten gleich. `reveals` enthält die beleuchteten Rückwände der Auslagen.

## Ein Geschäft ändern

[haus/lokale.json](haus/lokale.json) weist jeder betreuten Gebäudekante (`edge`) eine oder mehrere Einheiten (`units`) zu. Bei Eckhäusern kann derselbe Betrieb an mehreren Kanten liegen. Die Kante verläuft von der Straße aus gesehen von links nach rechts. Beide Endpunkte stehen in Metern als `[x,z]` aus der Spielkarte, auf Zentimeter gerundet. Die Reihenfolge der Gebäude in der Karte ist beliebig.

Jede Einheit beginnt am Ende der vorigen. `until` bezeichnet ihren rechten Rand als Anteil an der gesamten Kante. Die letzte Einheit endet bei 1. Ein Eintrag ohne Geschäft steht für einen Hauseingang. Jede Einheit braucht mindestens einen Meter Platz. Dieser Ausschnitt zeigt die Front von Swatch an der Mariahilfer Straße.

```json
{
  "edge": [[81.03,327.32],[92.45,319.9]],
  "units": [{
    "until": 1.0,
    "source": "node/4793224955/history/9",
    "shop": {"name": "Swatch", "display": "watches", "color": "#e6e3de", "awning": false, "lettering": "ink"}
  }]
}
```

Der Eintrag `source` verweist auf die verwendete OSM-Version. Die verfügbaren Auslagen stehen unter `displays` in [haus/bauteile.json](haus/bauteile.json). Dort sind auch die Schriftstile (`lettering`) mit Farbe, Neigung und Laufweite definiert. [haus/buchstaben.json](haus/buchstaben.json) enthält je Zeichen die Breite und eine Liste von Dreiecken in Tausendsteln eines Gevierts. Der Start prüft, ob alle benötigten Zeichen, Schriftstile und Auslagen vorhanden sind.

Ohne Zuordnung wählt das Spiel anhand der Gebäudeposition einen Wohnsockel oder eine unbeschriftete Vorlage aus `shops`. Das Profil `tablet` bewahrt die Beschriftung der belegten Standorte und vereinfacht die Auslagen. Die Profile `mittel` und `hoch` zeigen zusätzlich Waren, Markisen bei ausreichendem Platz und plastische Fassadendetails.

Der Kartenimport ändert die Zuordnungen in `haus/lokale.json` nicht. Nach einem Neuimport prüft `cargo test --bin oeffi-arcade architecture::frontage` auf verwaiste oder mehrdeutige Kanten und kontrolliert die Eckgeschäfte in beiden Karten. Bei geänderten Umrissen die Endpunkte erneut abgleichen.

## Änderungen ohne Neubau ausprobieren

Kopiere [architektur.json](architektur.json) als `entwurf.json` in den Projektordner. Setze dort zum Beispiel `facade.walls` auf `["#d2a463"]` für ockerfarbene Fassaden. Starte den vorhandenen Build mit dem Pfad zu deinem Entwurf.

```sh
./target/release/oeffi-arcade --architektur=entwurf.json --kurve
```

Der folgende Aufruf speichert die Ansicht als PNG, ohne ein Spielfenster zu öffnen.

```sh
./target/release/oeffi-arcade --architektur=entwurf.json --grafik=hoch --capture kurve entwurf.png
```

Das Spiel liest die angegebene Datei einmal beim Start. Starte es nach dem Speichern erneut, um weitere Änderungen zu sehen. Bei fehlenden oder ungültigen Dateien meldet es den Pfad und die Ursache.

Ohne `--architektur` verwendet das Spiel die Datei `architektur.json` aus dem aktiven Asset-Paket. Eine gleichnamige Datei im Arbeitsverzeichnis bleibt unberücksichtigt. Änderungen am Paket sind ab dem nächsten Start sichtbar.

## Die Straßenabschnitte unterscheiden

[haus/viertel.json](haus/viertel.json) enthält für jeden Halt eine Auswahl von Wandfarben, den Anteil der Wohnsockel und die Höhe, ab der ein hoher Baukörper auch bei unbekanntem Baujahr eine moderne Fensterteilung erhält. Bei einem Gebäude entscheidet der räumlich nächste Halt. Die im Import festgestellte moderne Bauweise hat Vorrang. Die Verteilung der Haus- und Geschäftstypen ist gestalterisch gewählt.

Unter `details` steht ein Punkt innerhalb des zugeordneten Baukörpers (`anchor`) sowie der Ursprung des zusätzlichen Modells (`origin` in Metern) und seine Drehung um Y (`yaw` in Grad). Der Test zur Straßenansicht prüft die eindeutige Zuordnung auf der Vollkarte. Die betreuten Motive sind die vorspringenden Fensterachsen in der Neubaugasse 36 und 38, die runden Erker und das Dach der Mariahilfer Straße 68, die Markisen und Gesimse des Café Ritter, die Gliederung der Schadekgasse 2, die [Kinoportale](haus/LIZENZEN.md) von Apollo und Filmcasino und der Hauptbahnhof. Bildquellen und Lücken stehen im [Verzeichnis der Streckenbilder](STRECKENBILDER.md).

## Hauptbahnhof

[hauptbahnhof.mesh](haus/hauptbahnhof.mesh) bündelt den dreidimensionalen Hallenzugang, die Durchfahrt und den Vorplatz. Das Rautendach des Hauptbahnhofs ist im Spiel als Folge von fünf gefalteten Feldern über dem Eingang am Bussteig zu sehen. Unter den verzweigten Stützen hängen der Stationsname und eine fest modellierte Uhr. Durch die offenen Türen sind Leuchten und Anzeigetafeln zu sehen. Die Baumgruppen, der Wartebereich und die Oberleitungen staffeln den Platz in Richtung Gürtel. Der Entwurf verdichtet das Umfeld für die Spielkamera. Die [Quellen und Abweichungen](haus/LIZENZEN.md#hauptbahnhof-und-vorplatz) beschreiben die Herkunft der einzelnen Elemente.

Mit `--capture station-18 bahnhof.png` lässt sich die Ankunft prüfen. Der Integrationstest `terminal_entrance_has_depth_and_keeps_the_approach_free` kontrolliert an der letzten Halteposition den freien Fahrraum sowie Dach und Vorplatz.
