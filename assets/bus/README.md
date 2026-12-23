# Gelenkbus und Fahrerplatz

Das [App-Symbol](oeffi-arcade.svg) ist eine eigene Vektorzeichnung der Mitwirkenden an Öffi Arcade unter AGPL-3.0-or-later. Busfront, Reflexe und die Ziffern und Buchstaben der Zielanzeige sind von Hand gezeichnet. Der macOS-Paketbau erzeugt daraus die Größen des Finder-Symbols.

Die Teile mit dem optionalen Feld `line` erscheinen nur auf der angegebenen Linie. Die Mitwirkenden an Öffi Arcade haben die vorhandenen 13A-Anzeigen aus Vorderwagen, Nachläufer und Soloaufbau herausgelöst und für den 98A und 88B eigene Rasterzeichen gestaltet. Beide Bustypen verwenden dieselben sechs Dateien `anzeige-13a-*.mesh`, `anzeige-98a-*.mesh` und `anzeige-88b-*.mesh` für Front, Seite und Heck (AGPL-3.0-or-later).

Die Meshes stammen aus dem bisherigen 13A-Modell von Öffi Arcade. Alle Teile einschließlich der Anzeigeschriften, Materialien und Lichtzustände liegen im Paket. Die Normalen der Rundungen an Karosserie, Rädern und Lenkrad sind geglättet. Zum Austausch genügt ein kompatibles Paket mit einer neuen Datei `bus/modell.json` und den darin referenzierten Meshes. Alle Pfade sind relativ zum Stamm des Asset-Pakets.

## Koordinaten und Anschlüsse

Einheiten sind Meter und Radiant. X zeigt nach rechts, Y nach oben, die Fahrtrichtung ist −Z. `eye` und der Anschluss `front` beziehen sich auf die Mitte der Vorderachse auf Straßenniveau. `rear` verwendet den Gelenkpunkt und die Ausrichtung des Nachläufers. `middle_axle` und `rear_axle` sind die entsprechenden Achsmitten auf Straßenniveau.

Die Maße unter `dimensions` müssen zur Fahrphysik passen. Die Türmitten sind als Abstände in Fahrtrichtung angegeben. Die ersten beiden beziehen sich auf die Vorderachse, die übrigen aufs Gelenk. Ein Anschluss wie `{"door": 0}` liegt an der rechten Außenwand auf Höhe der Straßenoberfläche. `offset` versetzt in lokalen Koordinaten den Drehpunkt eines Bauteils gegenüber seinem Anschluss.

Der Faltenbalg verwendet Z als Gewicht von 0 am Vorderwagen bis 1 am Nachläufer. X und Y bleiben in Metern. Die Enden werden auf die beiden Anschlussebenen im Abstand `bellows_half` zum Gelenk abgebildet. Der Mittelrahmen bei 0,5 dreht sich um den halben Gelenkwinkel. Die beiden Hälften interpolieren jeweils bis zu diesem Rahmen. Die Flächennormalen folgen der Verformung.

## Animation

`view` wählt `outside`, `cockpit` oder `both`. Mit `show_if` reagiert ein Teil auf `brake`, `reverse` oder `doors_open`. Der Zustand `active` legt fest, wann es sichtbar ist.

Eine Drehung verwendet die normierte Achse `axis`. Der Winkel ist das Produkt aus `ratio` und dem optional durch `limit` nach oben begrenzten Eingabewert. Bei mehreren Drehungen steht die übergeordnete zuerst, etwa die Lenkung vor der Rollbewegung.

| Eingabe | Größe |
| --- | --- |
| `steer` | Lenkwunsch von −1 bis +1 |
| `steer_angle` | Tatsächlicher Einschlag der Vorderachse in Radiant |
| `travel` | Zurückgelegte Strecke in Metern mit Vorzeichen |
| `kph` | Betrag der Geschwindigkeit in km/h |
| `door` | Öffnungsgrad von 0 bis 1 |

`speed_display` platziert die zehn Ziffernmodelle von 0 bis 9 um `center`. `step` verschiebt zur nächsten Ziffer. Beide Vektoren verwenden das Koordinatensystem des Vorderwagens.

## Dach

Die beiden eigenen Auflagen `dach-vorn.mesh` und `dach-hinten.mesh` folgen den jeweiligen Wagenteilen. Sie ergänzen Fugen, Verschlüsse, Rinnen und dezente Ablaufspuren an den Klimageräten. Die Modelle orientieren sich an der vorhandenen Geometrie, ohne fahrzeugspezifische Vermessung. Die Fahreransicht lädt keine sichtbaren Dachflächen.

## Solobus

Die Mitwirkenden von Öffi Arcade haben `solo.json`, `solo-aufbau.mesh`, `solo-zierleisten.mesh` und `solo-kontakt.mesh` aus dem eigenen Gelenkbus für die spielbare 12-Meter-Variante abgeleitet (AGPL-3.0-or-later). Vorderwagen und Heck wurden gekürzt und zu einem starren Aufbau mit eigenem Bodenschatten verbunden. Fahrerplatz, Türflügel, Räder, vordere Klimahaube und Lichtzustände stammen aus demselben Paket. Die Außenansicht ist eine freie Gestaltung.

Beim Solobus entfällt `bellows`. Alle drei Türanschlüsse beziehen sich auf die Vorderachse. Der Anschluss `middle_axle` trägt die zweite und letzte Achse. `hitch` gibt das Ende der starren Karosserie an. Die Maße für Faltenbalg und Nachläufer sind null.

Für beide Wagenformen haben die Mitwirkenden die deckungsgleichen dunklen Flächen der früheren Dachluken entfernt. Die hintere Luke des Solobusses ist mit erhabenem Rahmen und getönter Scheibe neu modelliert (AGPL-3.0-or-later).
