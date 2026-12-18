# Öffi Arcade

## Code und Modelle

Code und Modelle müssen vollständig getrennt sein.

- Lege konkrete 3D-Modelle, ihre Geometrie, Materialien, Texturen und Animationen als eigenständige Daten unter `assets/` ab.
- Halte den Code für Laden, Darstellung, Animation und Spiellogik unabhängig von den konkreten Modellinhalten. Definiere keine Modelle im Quellcode oder in Shadern.
- Ein Modell muss sich austauschen lassen, ohne dafür den Quellcode zu ändern.

## Git

- Teile Änderungen in sinnvolle, in sich abgeschlossene Schritte auf. Erstelle für jeden geprüften Schritt einen eigenen Commit und pushe ihn anschließend.
- Ergänze bei jedem von Codex erstellten Commit den Trailer `Co-authored-by: Codex <codex@openai.com>`.

## Lizenzen

- Das Spiel steht unter der GNU Affero General Public License Version 3 oder einer späteren Version. Verwende in allen eigenen Quelltexten einschließlich Tests, Shadern und Importwerkzeugen einen zum Dateiformat passenden Header mit `SPDX-License-Identifier: AGPL-3.0-or-later`.
- Dokumentiere für alle Assets im Repository Herkunft, Urheber, Lizenz, Bearbeitungen und Verwendung in `assets/LIZENZEN.md` oder einer dort verlinkten Datei. Prüfe vor der Aufnahme fremder Inhalte die Rechte für die konkrete Nutzung und Weitergabe. Erhalte abweichende Lizenzen und erforderliche Namensnennungen.

## Abhängigkeiten

- Verwende die aktuellsten stabilen Versionen der Abhängigkeiten.
