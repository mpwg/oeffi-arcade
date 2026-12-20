# Linie 98A nach Eßling, Schippanisiedlung

Die Karte führt von der Aspernstraße über die Heustadelgasse und Eßling Schule bis zur Schippanisiedlung. Die 24 Halte und die Streckenachse stammen aus den [GTFS-Fahrplandaten der Wiener Linien](https://www.data.gv.at/datasets/ab4a73b6-1c2d-42e1-b4d9-049e04889cf0) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de). Datenquelle: Wiener Linien – data.wien.gv.at. Der verwendete Fahrweg `23-98A-j27-1.11.H` ist im Fahrplan 7.762 m lang. Die geglättete Fahrlinie im Spiel misst zwischen erstem und letztem Halt rund 7.722 m.

Mit `uv run tools/linie.py 98a` entsteht die Karte aus dem längsten Hinfahrtprofil des [GTFS-Archivs](https://www.wienerlinien.at/ogd_realtime/doku/ogd/gtfs/gtfs.zip) und sechs Ausschnitten der unten beschriebenen Wiener Geodaten. Der Import projiziert die Fahrplanentfernungen auf die Strecke, versetzt die Vorderachse um etwa 1,35 m nach rechts, glättet die Kurven und verbreitert Engstellen für den Gelenkbus. 14 Richtungswechsel zählen für die Wertung. Die Positionen der Haltestellenschilder, Wartebereiche und kurzen Gehwege in `98a-stationen.json` sind aus Fahrweg und Straßenrand abgeleitet. Sie sind nicht vor Ort vermessen.

Für `98a-gruen.json` kommen Wiesen aus der Mehrzweckkarte hinzu. Das Spiel stellt auch größere freie Flächen abseits von Häusern und Fahrbahnen vereinfacht als Wiesen dar. Häuser und Auslagen verwenden die allgemeinen Fassadenvorlagen. Die ortsgebundenen Ampeln, Autos und Fußwege des 13A entfallen auf dieser Karte.

# Karte der Linie 13A in Richtung Hauptbahnhof

Die Vollkarte `13a.json` führt von Alser Straße, Skodagasse zum Hauptbahnhof. Zwischen den 18 Haltepositionen liegen rund 5.173 m. Die Reihenfolge folgt der Richtung Hauptbahnhof im [Fahrplan der Wiener Linien](https://www.wienerlinien.at/documents/11594409/11594672/fahrplan-citybus-13a-alser-stra-e-skodagasse-hauptbahnhof.pdf). Die Kurzkarte `wien.json` enthält den 728 m langen Abschnitt Siebensterngasse – Neubaugasse – Haus des Meeres. Beide Karten reichen über Start und Ziel hinaus, damit der Gelenkbus rangieren kann.

## Wiener Geodaten

Datenquelle: Stadt Wien – data.wien.gv.at  
Die fünf Datensätze sind unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de) veröffentlicht. Für das Spiel wurden sie räumlich zugeschnitten, umgerechnet und vereinfacht.

- Die [Flächen-Mehrzweckkarte](https://www.data.gv.at/datasets/7cf0da04-1f77-4321-929e-78172c74aa0b) liefert Fahrbahnen, Schutzwege, Schwellen, Schienenflächen und Parkstreifen. Die äußeren Ränder der vereinigten Flächen bilden die Bordsteine. Das Spiel behandelt die Parkstreifen als befahrbar.
- Die Umrisse und Höhen der Gebäude stammen aus dem [Baukörpermodell](https://www.data.gv.at/datasets/76c2e577-268f-4a93-bccd-7d5b43b14efd). Die Wandhöhe ergibt sich aus der Oberkante abzüglich Geländehöhe. Baukörper mit Innenhöfen werden in einfache Polygone aufgeteilt.
- Die [Gebäudeinformation Standorte Wien](https://www.data.gv.at/datasets/7a8aae59-71a4-4500-b38b-bdf15c7f627f) liefert Baujahre, Bauperioden und Geschosszahlen. Der Import ordnet Adresspunkte nach ihrer Lage im Gebäude zu. Fehlt ein Punkt im Umriss, wird der Adresscode mit der Bezugsnummer des Baukörpers verglichen. Widersprüchliche und fehlende Werte bleiben offen. Das Merkmal `modern` bezeichnet hier eine Bauzeit nach 1945. Bei niedrigen Anbauten kann die Geschosszahl des Hauptgebäudes abweichen. Für die Neubaugasse 36 und 38 ist jeweils 1912 als Baujahr verzeichnet, mit sechs beziehungsweise fünf Geschossen.
- Aus dem [generalisierten Dachmodell LOD2.1](https://www.data.gv.at/datasets/25b694ad-802b-4f64-bcbc-09897b0dcbf7) kommen die zusätzlichen Dachhöhen. Für die Vollkarte bestimmt der Import die passenden DXF-Blätter über den Blattschnitt `MZKBLATT1000OGD`. Die Kurzkarte verwendet die Blätter 102079, 102080, 103079 und 103080. Die Auswertung sucht innerhalb jedes Baukörpers Dachpunkte mit passender Bezugsnummer und weniger als 12 m Höhe über der Traufe. Ohne passenden Punkt bleibt das Dach flach. Die Dachformen und Fassaden im Spiel sind vereinfacht. Die Straße liegt auf einer Ebene.
- Der [Baumkataster](https://www.data.gv.at/datasets/c91a4635-8b7d-43fe-9b27-d95dec8392a7) liefert 546 Standorte für die Vollkarte mit Höhenklasse, Kronendurchmesserklasse und Stammumfang. Davon werden 513 dargestellt. Auf der Kurzkarte sind es 186 von 199. Ausgelassen sind Bäume zu nahe an Fahrbahn und Kamera. Die Größen sind Näherungen innerhalb der jeweiligen Klassen. Die Baumgeometrie stammt aus austauschbaren Modellen in [strasse/](strasse/README.md). Straßennahe Kronen sind zum Gehsteig verschoben und bei Bedarf verkleinert, um die Fahrbahn und den Blick der Verfolgerkamera freizuhalten.
- Die Flächen-Mehrzweckkarte liefert über `FMZKGRUEN2OGD` auch die Umrisse der Grünflächen, unter anderem im Esterházypark. Auf der Kurzkarte als Rasen dargestellt sind rund 13.050 m² der Kategorien „Grünfläche“ und „Sonstige Grünfläche“.

## Streckenverlauf

© [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die Streckendaten einschließlich Halten, Namen und Kurven basieren auf der [Relation 2185948, Version 61](https://www.openstreetmap.org/relation/2185948/history/61) unter ODbL 1.0. Der Import verbindet die Wege in Fahrtrichtung, rechnet auf das lokale Koordinatensystem um und glättet die Kurven. Die Vorderachse folgt einer anhand der Straßenränder angepassten Fahrlinie. Der handvermessene Abschnitt mit den OSM-Haltepositionen 7843617458, 1369575535 und 257613199 ist in beide Karten eingebettet. An Engstellen ergänzt der Import die Straßenfläche um die Schleppkurve des Gelenkbusses mit 22 cm Spielraum. Die Fahrlinie ist keine GPS-Aufzeichnung.

## Straßendetails

Für die neuen Abschnitte erzeugt der Import 106 Schutzwegabschnitte aus den Flächen der Mehrzweckkarte. 106 Leuchten stehen an berechneten Positionen außerhalb der Fahrbahn. Die schwebenden Pfeile an den Querstraßen und die Ziellinie gehören zum Spiel.

Die [Nachbearbeitung](strasse/querungen.json) ergänzt vier Fußwege aus den OSM-Standorten. Zwei zugehörige, beinahe quadratische Teilflächen bei Pilgramgasse und Belvederegasse bleiben beim Zeichnen aus, weil die längere Rechteckachse dort in eine zweite Richtung zeigt. Auf der Vollkarte ergeben sich mit den neun gemeinsamen Einträgen 117 Abschnitte. Bei schrägen Querungen enthält `traffic_degrees` den Mittelpunkt und die für die Spielkarte angenäherte Fahrtrichtung in Grad von Osten nach Süden, abgeleitet aus Fahrweg und örtlichen Randsteinen. Die beiden Übergänge in der Neubaugasse teilen sich eine Richtung. `omit` und die Winkel verwenden Ortsanker mit 25 cm Suchradius. Nach einem Neuimport meldet das Spiel fehlende oder mehrdeutige Zuordnungen. Die weißen Balken und Zwischenräume sind je einen halben Meter breit. Am schrägen Randstein enden die Balken etwas früher.

Die neun Schutzwege in [strasse/standorte.json](strasse/standorte.json) orientieren sich an den Flächen der Wiener Mehrzweckkarte. Ihre Streifen sind für die Anzeige etwas nach innen versetzt. Die 24 ausgewählten Bankstandorte und die Lage der [südlichen](https://www.openstreetmap.org/node/2703842554) und [nördlichen](https://www.openstreetmap.org/node/1665056740) Zugänge zur U-Bahn-Station Neubaugasse stammen von [OpenStreetMap-Mitwirkenden](https://www.openstreetmap.org/copyright). Auch für diese Standortdaten gilt die [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die Bankausrichtung ist angenähert. Die U-Bahn-Würfel sind auf den Gehsteig vor den Eingängen gerückt. Im ursprünglichen Abschnitt wurden Leuchten und Straßentafeln von Hand gesetzt.

## Daten neu erzeugen

Mit `uv run tools/linie.py` erzeugst du die vollständige Linie und die dazugehörigen Grünflächen in `13a.json` und `13a-gruen.json`. Die Originaldaten umfassen die OSM-Relation und vier überlappende Ausschnitte der Wiener Geodaten. Der Import entfernt doppelte Objekte anhand ihrer Kennung.

Für die separate Kurzkarte erzeugt `uv run tools/import_wien.py` die Grundkarte. Danach erzeugt `uv run tools/import_gruen.py` die zugehörigen Grünflächen und Baummaße in `gruen.json`. Beide Schritte gehören zusammen, weil die Baummaße auf die Reihenfolge der Standorte in `wien.json` verweisen.

Der Import benötigt `curl` und beim ersten Lauf Internetzugang. Die heruntergeladenen Originaldaten liegen in `tools/.cache/`. Die manuell angepasste Fahrlinie ist im Importer gespeichert. Neue Datenstände der Stadt können die Geometrie verändern. Mit `uv run tools/test_wien.py` lassen sich die Schleppkurve und Gebäudebeispiele ohne erneuten Kartendownload prüfen. `cargo test --lib street` prüft die Lage der Grünflächen, Bäume, Schutzwege und Straßeneinrichtungen im Spiel.

Alle Positionen stehen in Metern als `[x, z]`. Vom Ursprung bei Ostwert 1258,772 m und Nordwert 340333,651 m in EPSG:31256 wächst x nach Osten und z nach Süden.
