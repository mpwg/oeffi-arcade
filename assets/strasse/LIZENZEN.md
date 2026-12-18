# Wiener Haltestellen und Straßenraum im Juni 2026

## Modelle und Beschriftung

Die Mitwirkenden an Öffi Arcade haben die folgenden Modelle mit eigenen Maßen, Farben und Materialien für die 13A-Strecke entworfen. Die Modelle und ihre Zuordnung in `szene.json` stehen unter der [GNU Affero General Public License Version 3 oder höher](../../LICENSE). Die Herkunft der Standortdaten ist unten getrennt ausgewiesen.

| Dateien | Einsatz und Bearbeitung |
| --- | --- |
| `haltestelle.mesh`, `halt-01.mesh` bis `halt-18.mesh` | Rote Stelen mit halbrunder blau-weißer Autobustafel, Linienfeld, schematischem Fahrplanaushang und beidseitigen Stationsnamen. Lange Namen laufen über zwei Zeilen. |
| `abfahrt.mesh`, `fahrziel.mesh`, `ankunft.mesh`, `steig-b.mesh`, `steig-g.mesh` | Ziel- und Endstationsanzeigen, bedruckte Tafeln und Steigbuchstaben. Die bernsteinfarbenen Anzeigen sind stilisiert und zeigen keine Echtzeitdaten. |
| `wartehaus.mesh`, `papierkorb.mesh`, `leitfeld.mesh` | Überdachung mit gebogenem Dach, verglaster Rückwand, Sitzplätzen und Werbefläche, orangefarbener Abfallbehälter und taktile Bodenplatten. Die freien Sitzplätze und die Plakatseiten nutzen die bestehenden Modelle `bank.mesh` und `plakat-1.mesh` bis `plakat-4.mesh`. |
| `u4.mesh`, `bahnhof.mesh`, `buecherzelle.mesh` | Der Würfel am Zugang zur U4 verwendet das eigene Modell `u-bahn.mesh` mit neu gesetztem grünem Linienfeld. Hinzu kommen ein Wegweiser zu den Bahnsteigen und ein offener Bücherschrank in einer Telefonzelle. |
| `bauzaun.mesh`, `leitbake.mesh`, `abbruch.mesh`, `abbruchfeld.mesh`, `bagger.mesh`, `ubahn-bau.mesh` | Bauzaun mit Standfüßen und rot-weißer Kennzeichnung, Warnbaken, Bautafeln, Abbruchmaterial und Raupenbagger. |

Die festen Beschriftungen sind mit [Ubuntu Light](https://design.ubuntu.com/font) gesetzt, © 2011 Canonical Ltd., Gestaltung von Dalton Maag Ltd., [Ubuntu Font Licence 1.0](../lizenzen/UFL.txt). Grundlage ist `Ubuntu-Light.ttf` aus `epaint_default_fonts` 0.38.1. Die Konturen der gesetzten Texte wurden für die Darstellung im Spiel verstärkt, vereinfacht und als Dreiecke in die jeweiligen Modelle übernommen. Die Modelle enthalten keinen weiterverwendbaren Schriftsatz.

Form und Farbgebung orientieren sich an der [13A-Haltestelle in der Neubaugasse](https://presse.wien.gv.at/presse/bilder/2024/12/16/wl_weihnachten-jpg), Foto vom 16. Dezember 2024, © Wiener Linien / Julia Allerding, und der [Beschreibung der Wiener Autobustafeln](https://wiev1.orf.at/stories/127026) beim ORF. Die Bilder dienen ausschließlich als Referenz. In diesen Modellen sind weder fremde Bilddateien noch Ausschnitte daraus enthalten.

## Ausstattung der 18 Halte

© [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/). Die Einträge in `standorte.json` verwenden die Bahnsteige der [Relation 2185948 in Richtung Hauptbahnhof](https://www.openstreetmap.org/relation/2185948/history/58). Für die Ausstattung gilt jeweils die am **15. Juni 2026** vorliegende Version des einzelnen Bahnsteigs. Die Links führen zu diesen Fassungen. Die Fahrkurve und ihre eigene Datengrundlage sind in den [Kartenquellen](../QUELLEN.md) beschrieben.

Alle 18 Bahnsteige haben einen kartierten Papierkorb. Acht haben ein Wartehaus mit Sitzgelegenheit, drei weitere eine Bank. Die letzte Spalte nennt zusätzliche kartierte Merkmale.

| Nr. | Bahnsteig | Möblierung | Besonderheiten |
| --- | --- | --- | --- |
| 1 | [Alser Straße, Skodagasse](https://www.openstreetmap.org/way/122605520/history/14) | Wartehaus | |
| 2 | [Laudongasse](https://www.openstreetmap.org/way/122605527/history/11) | Mast | |
| 3 | [Lederergasse](https://www.openstreetmap.org/way/122605524/history/11) | Mast | |
| 4 | [Strozzigasse](https://www.openstreetmap.org/way/122605532/history/14) | Wartehaus | Tastfeld |
| 5 | [Neubaugasse, Burggasse](https://www.openstreetmap.org/way/122605534/history/11) | Mast | |
| 6 | [Siebensterngasse](https://www.openstreetmap.org/way/122605522/history/10) | Mast | Tastfeld |
| 7 | [Neubaugasse](https://www.openstreetmap.org/way/581267413/history/10) | Bank | Steig B |
| 8 | [Haus des Meeres](https://www.openstreetmap.org/way/122605531/history/8) | Bank | |
| 9 | [Esterházygasse](https://www.openstreetmap.org/way/122605521/history/9) | Mast | |
| 10 | [Pilgramgasse](https://www.openstreetmap.org/way/122580890/history/13) | Wartehaus | |
| 11 | [Margaretenplatz/Schönbrunner Straße](https://www.openstreetmap.org/way/122580901/history/11) | Mast | |
| 12 | [Ziegelofengasse](https://www.openstreetmap.org/way/122605519/history/8) | Mast | |
| 13 | [Leibenfrostgasse](https://www.openstreetmap.org/way/122605528/history/9) | Wartehaus | |
| 14 | [Johann-Strauß-Gasse](https://www.openstreetmap.org/way/122640378/history/13) | Wartehaus | Fahrplanaushang |
| 15 | [Rainergasse](https://www.openstreetmap.org/way/122640380/history/13) | Wartehaus | Fahrplanaushang |
| 16 | [Belvederegasse](https://www.openstreetmap.org/way/122640381/history/12) | Wartehaus | Fahrplanaushang |
| 17 | [Kolschitzkygasse](https://www.openstreetmap.org/way/122640382/history/12) | Wartehaus | Tastfeld |
| 18 | [Hauptbahnhof](https://www.openstreetmap.org/way/338005200/history/19) | Bank | Tastfeld, Steig G |

Ausgewertet wurden `shelter`, `bench`, `bin`, `tactile_paving`, `departures_board`, `ref` und `local_ref`. Ein fehlender Eintrag bei `departures_board` lässt die tatsächliche Anzeige offen. Die Wahl der Leuchtfelder an diesen Halten ist eine gestalterische Annahme. Der tatsächliche Zustand im Juni kann vom historischen Kartenstand abweichen.

## Standorte und Baustellen

Die Platzierungen sind an die Straßenbreiten, Gebäudeflächen und freien Wege der Spielkarte angepasst. Datenquelle für diese Geometrie ist Stadt Wien – data.wien.gv.at, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de). Die [Kartenquellen](../QUELLEN.md) beschreiben Zuschnitt und Umrechnung. Für die verlinkten OSM-Standorte gelten die obigen ODbL-Hinweise.

- Die [Bücherzelle am Wanda-Lanzer-Park](https://www.openstreetmap.org/node/9471548018/history/2) steht bei der Leibenfrostgasse. Der Standort ist in lokale Meterkoordinaten umgerechnet. Die Bücherauswahl und die Innenausstattung sind frei gestaltet.
- Gegenüber der ersten Haltestelle zeigen Bauzaun, Schutt und Bagger den Abbruch in der Skodagasse 32–34. Grundlage sind der [Klinikstandort](https://www.openstreetmap.org/node/636138693) und die [Bauinformationen der Privatklinik Confraternität & Goldenes Kreuz](https://www.confraternitaet-goldenes-kreuz.at/de/ueber-uns/klinik-der-zukunft/bauinfo).
- Bei der Pilgramgasse markiert der grüne Linienhinweis den [Zugang zur U4](https://www.openstreetmap.org/node/653143739). Der Zaun an der Rechten Wienzeile gehört zur künftigen U2. Die [Wiener Linien](https://www.wienerlinien.at/u2xu5/stationen/pilgramgasse) beschreiben den Ausbau, der [Umgebungsplan der WKO Wien](https://www.wko.at/wien/verkehr-betriebsstandort/umgebungsplan-u2-u4-pilgramgasse.pdf) zeigt den räumlichen Zusammenhang.

Die Baustellen zeigen typische Arbeiten für die betreffende Phase. Zaunverlauf, Geräte, Aushänge und Wegweiser wurden für das Spiel platziert und sind keine vermessene Bestandsaufnahme.

## Straßenbahngleise und Fahrdrähte

Die Modelle enthalten jeweils zwei Gleise mit Rillen, metallischen Schienenköpfen, zwei Fahrdrähten sowie Querverspannungen mit Isolatoren. Alle Modellteile und Materialien sind eigene Entwürfe der Mitwirkenden an Öffi Arcade unter AGPL-3.0-or-later. Die kartierten Gleisachsen und die Spurweite von 1.435 mm stammen von © [OpenStreetMap-Mitwirkenden](https://www.openstreetmap.org/copyright), [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/).

| Modell | Querstraße | Verwendete OSM-Wege und Fassungen |
| --- | --- | --- |
| `gleise-02.mesh` | Laudongasse | [211294620](https://www.openstreetmap.org/way/211294620/history/8), [211294622](https://www.openstreetmap.org/way/211294622/history/9), [211294623](https://www.openstreetmap.org/way/211294623/history/10), [211294631](https://www.openstreetmap.org/way/211294631/history/9) |
| `gleise-03.mesh` | Josefstädter Straße | [234101661](https://www.openstreetmap.org/way/234101661/history/13), [234103158](https://www.openstreetmap.org/way/234103158/history/20) |
| `gleise-04.mesh` | Lerchenfelder Straße | [146678759](https://www.openstreetmap.org/way/146678759/history/25), [228708557](https://www.openstreetmap.org/way/228708557/history/10) |
| `gleise-14.mesh` | Wiedner Hauptstraße | [210604213](https://www.openstreetmap.org/way/210604213/history/21), [220620255](https://www.openstreetmap.org/way/220620255/history/15), [1104774778](https://www.openstreetmap.org/way/1104774778/history/3) |

Die vier Ausschnitte verwenden die gemeinsamen Knoten des jeweiligen Wegs vom 15. Juni 2026 und des später abgerufenen Kartenstands. Die Punktkoordinaten stammen aus dem späteren Abruf. Entfernte Knoten wurden übersprungen und die Linien dazwischen interpoliert. Die Gleise sind auf jeweils rund 46 Meter vor und nach der Busspur beschnitten und vereinfacht. Die Schienenflächen an der Wiedner Hauptstraße haben außerhalb der Kreuzung im Spiel ein leicht erhöhtes Bett. Höhen, Breiten der Metallprofile, Querdrähte und Isolatoren sind gestalterische Annäherungen. Für die Aufhängungen wurden die Fassaden der [Spielkarte](../QUELLEN.md) herangezogen. Datenquelle: Stadt Wien – data.wien.gv.at, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de).

Die Mitwirkenden von Öffi Arcade haben krone-5 bis krone-8 aus den eigenen Kronen 1 bis 4 durch Änderung von Wuchsform, Asymmetrie und Laubfarben gestaltet. bueschel-0 bis bueschel-3 sind eigene Halmbündel. Die selbst erzeugte kachelbare Textur wiese.png enthält grüne und trockene Halme sowie einzelne Blüten. Alle genannten Dateien werden im Straßenraum für Bäume, Parks und Grünstreifen verwendet und stehen unter AGPL-3.0-or-later.

Für die Rindenstruktur wurde in den eigenen vollständigen Kronen und im Stamm die Materialkennung 18 gesetzt. Urheber und Lizenz bleiben unverändert.
Bei allen acht vollständigen Kronen wurden überzählige Laubflächen ausgedünnt, um Raum für den Unterwuchs im bisherigen Dreiecksbudget zu schaffen.

## Parkränder

Die Mitwirkenden an Öffi Arcade haben `parkbogen.mesh`, `parkhecke.mesh` und `vorgarten.mesh` als eigene Modelle für den Straßenraum angefertigt (AGPL-3.0-or-later). Die Platzierungen orientieren sich an den Grünflächen der [Wiener Spielkarte](../QUELLEN.md). Standort, Länge und Aufbau der einzelnen Elemente sind Annäherungen.

- Am Esterházypark ersetzt eine gebogene Sitzbank aus Holzlatten auf Pflaster mit Grünfugen eine Standardbank. Die Fotos zum [Vorplatz von Carla Lo](https://www.anotherviewture.at/project/esterhzypark-alles-im-fluss-carla-lo/462) dienten als Gestaltungshinweis.
- Die Baumreihe am Wanda-Lanzer-Park erhält einen dunklen Zaun und blühende Sträucher nach dem [Parkfoto der Stadt Wien](https://www.wien.gv.at/freizeit/wanda-lanzer-park).
- Die niedrige Einfassung der schmalen Grünstreifen an der Ziegelofengasse ist frei gestaltet. Die Haltestelle Leibenfrostgasse und der Park liegen in getrennten Straßenabschnitten.

Es wurden keine Fotos als Texturen oder sonstige Bildbestandteile übernommen.
