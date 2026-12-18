# Menschen und kleine Begegnungen beim 13A

## Eigene Figuren und Animationen

Die Mitwirkenden an Öffi Arcade haben die nachstehenden Modelle und Bewegungen auf Basis der [eigenen bisherigen Figuren](QUELLEN.md) erstellt. Sie stehen unter [AGPL-3.0-or-later](../../LICENSE). Sämtliche Personen, Reiseziele und Begegnungen sind erfunden.

| Datei | Entstehung und Einsatz |
| --- | --- |
| `menschen.json` | 24 Kombinationen von Körpergröße, Kleidung, Haut- und Haarfarbe. Die Gesten für Winken, Blickkontakt, Lesen, Telefon, Vorbeugen und Gespräche bewegen Kopf, Oberkörper, Arme und Hände an ihren Gelenken. |
| `mensch/shirt*.mesh`, `kurzarm-*.mesh`, `unterarm-*.mesh`, `bein-*.mesh`, `oberschenkel-*.mesh` im selben Ordner | Überarbeitete eigene Jacke ohne Verschluss, kurze Ärmel, getrennte Unterarme mit beweglichen Ellbogen, eine schmalere Hüftpartie und eine eigene Farbzuweisung für lange und kurze Hosen. |
| `mensch/kappe*.mesh`, `sonnenhut*.mesh` | Selbst modellierte Schirmkappe mit Aufnäher und Sommerhut mit Band. |
| `mensch/tasche*.mesh`, `umhaengetasche*.mesh`, `koffer*.mesh`, `telefon.mesh`, `buch.mesh` | Selbst modellierte Einkaufstasche, Umhängetasche, Rollkoffer mit Gepäckanhänger, Telefon und aufgeschlagenes Taschenbuch. |
| `baustelle/helm*.mesh`, `baustelle/warnweste*.mesh`, `baustelle/jausenbox*.mesh` | Eigene Modelle für den Bauarbeiter an der Skodagasse. Schutzhelm mit Schirm und Stegen, orange Weste mit Reflexstreifen und zweifarbige Jausenbox mit Henkel. |
| `begegnungen.json` | Eigene Bearbeitung der Geh- und Winkbewegungen aus `menschen.json`. Die rechte Hand trägt die Box, die linke grüßt den 13A. Das Modell nutzt die vorhandenen Körperteile und deren vereinfachte Fernfassungen. |

Die Teile mit `-fern.mesh` sind auf wenige Dreiecke reduzierte Fassungen für größere Entfernungen. Der Austausch der Modelle und Gelenkbewegungen erfolgt über `menschen.json`.

## Ortsbezug und Wegdaten

Für `wege.json` und `alltag.json` gelten die [Quellen und Lizenzen der Spielkarte](QUELLEN.md#lage-und-fahrtrichtung). Die von OpenStreetMap abgeleiteten Ortsdaten stehen unter [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright). Hinzu kommen die in der Spielkarte aufbereiteten Flächen und Gebäude der Stadt Wien – data.wien.gv.at, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de).

- `wege.json` ergänzt neben bestehenden Gehwegen parallel versetzte Wege für Begleitpersonen, Blickziele an Fassaden und weitere Wege am Hauptbahnhof. Die Zuordnung zu Schaufenstern und der Reiseanlass sind gestalterische Annahmen.
- `alltag.json` enthält vom Warteplatz ausgehende Wege, die Auswahl möglicher Szenen je Halt und eine frei platzierte Person vor dem [offenen Bücherschrank](https://www.openstreetmap.org/node/9471548018). Die Ziele wurden an die begehbaren Flächen im Spiel angepasst.
- Der Weg in `begegnungen.json` ist für die Eröffnungsszene frei gewählt. Er verläuft auf dem Gehsteig zwischen Fahrbahn und Bauzaun. Für den Ortsbezug gelten dieselben Quellen und Lizenzen wie für `wege.json`.

Die Positionen sind in Metern im lokalen Koordinatensystem angegeben. Die räumlichen Prüfungen in `tools/test_leben.py` vergleichen die Wege mit Straßenflächen und Gebäudeumrissen der Vollkarte.

## Nahdetails im Profil Ultra

Die Mitwirkenden an Öffi Arcade haben `auto/{limousine,kompakt,kombi,shuttle}-nah.mesh` und `auto/rad-0-nah.mesh` bis `auto/rad-3-nah.mesh` passend zu ihren Fahrzeugen selbst modelliert. `fahrzeuge.json` ergänzt die bestehenden Varianten um klarlackierte Karosserien, Leuchten, Kühlergitter, Zierleisten, Türgriffe, Dachaufbauten und mitrotierende Speichen. Alle Ergänzungen stehen unter AGPL-3.0-or-later.

Die Mitwirkenden an Öffi Arcade haben die Nahmodelle `mensch/kopf-nah.mesh`, `bein-links-nah.mesh`, `bein-rechts-nah.mesh`, `bart.mesh`, `locken.mesh`, `bob.mesh`, `hemd.mesh`, `tuch.mesh` und `daypack.mesh` selbst gestaltet (AGPL-3.0-or-later). `menschen.json` ordnet diese Ergänzungen den animierten Kopf-, Bein- und Rumpfgruppen der vorhandenen Personen zu.

Die Mitwirkenden an Öffi Arcade haben aus den eigenen Körpermodellen Hundeohren und Taubenkopf herausgelöst und in hund.json und taube.json animiert. Fell-, Halsband- und Gefiederfarben, hund/gesicht, taube/augen und taube/federn-0 und -1 sind eigene Ergänzungen für Tiere entlang der Strecke (AGPL-3.0-or-later). Die Bewegungsquelle ground blendet das Picken beim Abheben aus.
