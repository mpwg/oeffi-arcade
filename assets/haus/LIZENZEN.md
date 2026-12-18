# Ladenlokale und Fassadendetails

## Standorte und Geschäftsnamen

Die bearbeitete Datenbank [lokale.json](lokale.json) wird hier vollständig und maschinenlesbar unter der [Open Database Licence 1.0](https://opendatacommons.org/licenses/odbl/1-0/) weitergegeben. Sie ist getrennt von den 3D-Modellen austauschbar.

- © [OpenStreetMap-Mitwirkende](https://www.openstreetmap.org/copyright). Geschäftsnamen und Standorte stammen aus räumlich begrenzten Abfragen der [OSM-API](https://api.openstreetmap.org/api/0.6/). Zu jedem benannten Geschäft nennt `source` den Objektpfad mit Version, beispielsweise [Anker, Neubaugasse](https://www.openstreetmap.org/node/1460955715/history/12). Die vollständige URL ergibt sich aus `https://www.openstreetmap.org/` und dem Pfad.
- Datenquelle: Stadt Wien – data.wien.gv.at. Die Kanten sind ein Auszug aus den umgerechneten und vereinfachten Gebäudeumrissen der [Spielkarte](../QUELLEN.md) aus dem [Baukörpermodell der Stadt Wien](https://www.data.gv.at/datasets/76c2e577-268f-4a93-bccd-7d5b43b14efd) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de).

Für die Richtung Hauptbahnhof wurden benannte Betriebe nahe der Strecke ausgewählt, ihre Positionen in das lokale Koordinatensystem übertragen und sichtbaren Gebäudeabschnitten zugeordnet. Die verwendeten OSM-Versionen datieren spätestens vom 15. Juni 2026, 12 Uhr UTC. Ausgangspunkt war ein späterer Kartenausschnitt mit Rückgriff auf die Versionsgeschichte. Seither gelöschte oder verlegte Einträge können fehlen, inzwischen geschlossene Lokale können enthalten sein. Ein Versionsdatum belegt keine tatsächliche Öffnung. Manche Namen sind gekürzt, Schreibweisen und Großschreibung teils angepasst.

Die Straße, die Seite des Hauses und die Reihenfolge der Geschäfte geben Anhaltspunkte für die Gestaltung. Ladenbreiten, Hauseingänge, Schriften, Farben, Waren und Beleuchtung sind künstlerische Annäherungen von Öffi Arcade. Firmennamen dienen der örtlichen Zuordnung. Es wurden keine Logos, Werbegrafiken, Fotos oder Panoramen in die Modelle übernommen.

Zur örtlichen Kontrolle einzelner Einträge dienten die Angaben von [Anker](https://www.ankerbrot.at/news/308/DEIN-ANKER-in-der-Neubaugasse-ist-wieder-da), [Turek](https://turek.at/kontakt), [Mariahilfer Straße](https://mariahilferstrasse.at/wp-content/uploads/2026/02/Gutscheinliste_februar_2026.pdf), [Café Ritter](https://www.harryholzer.at/), [Schaumstoffhaus](https://www.schaumstoffhaus.at/schaumstoff) und [Apollo](https://www.imax.com/theatre/cineplexx-apollo-vienna-imax). Bildhinweise zu den Eckhäusern enthält das [Verzeichnis der Streckenbilder](../STRECKENBILDER.md).

Die ergänzenden Modelle orientieren sich an folgenden Ansichten. Die Aufnahmen dienten ausschließlich zur Sichtprüfung von Proportionen, Materialien und Farben. Die geometrischen Formen wurden für das Spiel neu entworfen. Die Ankerpunkte und Ausrichtungen in [viertel.json](viertel.json) sind aus den oben genannten Gebäudeumrissen abgeleitet.

| Modell | Verwendete Merkmale | Ansichtsquelle |
| --- | --- | --- |
| `ritter.mesh` | Rote Rundmarkisen, dunkle Profile und gegliederte Eckfassade | [Mariahilferstr. 73](https://commons.wikimedia.org/wiki/File:Mariahilferstr._73,_Vienna.jpg), MrPanyGoff, 2012, [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) |
| `apollo.mesh` | Geschwungenes rot-weißes Vordach, hochformatige Schauflächen und Risalite | [Apollo-Theater Wien](https://commons.wikimedia.org/wiki/File:Apollo-Theater_Wien_001.jpg), DALIBRI, 2012, [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) |
| `filmcasino.mesh` | Schmales Vordach und Lichtleisten am Portal | [Margaretenstraße 78](https://commons.wikimedia.org/wiki/File:Margaretenstrasse_78.jpg), Wolfgang glock, 2024, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) |

## Hauptbahnhof und Vorplatz

Das Modell [hauptbahnhof.mesh](hauptbahnhof.mesh) enthält einen eigenen Entwurf von Öffi Arcade unter AGPL-3.0-or-later. Die ursprüngliche Durchfahrt, die entfernten Hochhäuser und der eigene Bausatz für Bänke und Pflanztröge wurden weiterverwendet. Neu entworfen sind die verglaste Zugangshalle mit gefaltetem Dach, Lichtbändern, Uhr und Automaten sowie Wartebereich, Beleuchtung und Fahrleitungsanlage am Vorplatz. Die Schriftzüge sind mit [Ubuntu derivative Auslage](#schrift-für-die-geschäftsschilder) gesetzt.

Die [Ansicht des Busbahnhofs](https://commons.wikimedia.org/wiki/File:Wien_Hbf._Busbahnhof.JPG) von FrontOffice (2014, [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/)) und die [Nachtansicht vom Südtiroler Platz](https://commons.wikimedia.org/wiki/File:Hauptbahnhof_Wien_at_Südtiroler_Platz_2022-08-09_03.jpg) von Leonhard Lenz (2022, [CC0](https://creativecommons.org/publicdomain/zero/1.0/)) dienten zur visuellen Orientierung. Es wurden keine Bildinhalte übernommen. Der im Spiel sichtbare Zugang fasst Motive aus verschiedenen Teilen des Bahnhofs zusammen. Sein Standort, die fünf Faltungen, die Möblierung und die Baumgruppen bilden keinen vermessenen Bestand ab.

Datenquelle: Stadt Wien – data.wien.gv.at. Die beiden dargestellten Straßenbahngleise orientieren sich an den schmalen Schienenflächen der [Flächen-Mehrzweckkarte](https://www.data.gv.at/datasets/7cf0da04-1f77-4321-929e-78172c74aa0b) unter [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.de). Für das Modell wurden die bereits umgerechneten Flächen der [Spielkarte](../QUELLEN.md) in kurzen Abständen geschnitten, Mittellinien abgeleitet und die Bögen vereinfacht. Mastpositionen und Fahrdrähte sind angenähert.

## Schrift für die Geschäftsschilder

**Ubuntu derivative Auslage** in [buchstaben.json](buchstaben.json). Copyright 2011 Canonical Ltd. Gestaltung der Originalschrift durch Dalton Maag Ltd. Quelle ist `Ubuntu-Light.ttf` aus [epaint_default_fonts 0.38.1](https://docs.rs/epaint_default_fonts/0.38.1/epaint_default_fonts/). Öffi Arcade hat eine Auswahl der Zeichen in Polygone umgewandelt, die Konturen leicht verstärkt und vereinfacht, den Zeichenabstand vergrößert und die Flächen für die Darstellung als Dreiecke zerlegt. Für diese geänderte Schrift gilt ausschließlich die mitgelieferte [Ubuntu Font Licence 1.0](../lizenzen/UFL.txt).

## Eigene Gestaltung

Die [Fassadenbauteile](bauteile.json), ihre Farbzuordnung und alle `.mesh`-Modelle in diesem Verzeichnis sind eigene Arbeiten von Öffi Arcade unter AGPL-3.0-or-later. Dazu gehören die vertieften Auslagen mit warmen Laibungen und Oberlichtern, Gebäckregale, Kaffeehaustische, Kleiderständer und Uhren sowie die geöffneten Fenster, Rollos und Vorhänge. Das vorhandene eigene Hausportal wurde mit einem beleuchteten Oberlicht, einem Klingelbrett und einem Briefschlitz ergänzt. Sie werden an den Hausfronten der beiden Spielkarten eingesetzt. Zu den Gebäudeankern und den übrigen Paketbestandteilen siehe [Lizenzen des Spiels](../LIZENZEN.md).

## Einzelportale und Obergeschosse

Die Mitwirkenden von Öffi Arcade haben papier, brot, turek, uhrenhaus, salon, tee und boards als eigene Meshes für sieben Wiener Geschäftslokale modelliert. stock-0 und stock-1 erweitern das eigene Grundfenster um Giebel und Läden. Modelle und Gestaltung in bauteile.json stehen unter AGPL-3.0-or-later. Die Standortzuordnung folgt den oben genannten OSM-Einträgen, die Farbangaben in lokale.json wurden angepasst. Orientierung für die Farbgebung boten [Mastnak im Kurier](https://kurier.at/chronik/wien/wiener-traditionsgeschaeft-mastnak-und-der-elefant-im-papierladen/401812456) und [Blue Tomato in Mein Kaufstadt Wien](https://meinkaufstadt.wien/unternehmen/674dddb0245cc39864daae7e/blue-tomato). Waren, Einteilung und Maße sind frei gestaltet.
