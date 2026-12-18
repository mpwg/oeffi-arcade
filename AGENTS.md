# Öffi Arcade

## Code und Modelle

Code und Modelle müssen vollständig getrennt sein.

- Lege konkrete 3D-Modelle, ihre Geometrie, Materialien, Texturen und Animationen als eigenständige Daten unter `assets/` ab.
- Halte den Code für Laden, Darstellung, Animation und Spiellogik unabhängig von den konkreten Modellinhalten. Definiere keine Modelle im Quellcode oder in Shadern.
- Ein Modell muss sich austauschen lassen, ohne dafür den Quellcode zu ändern.

## Git

- Teile Änderungen in sinnvolle, in sich abgeschlossene Schritte auf. Erstelle für jeden geprüften Schritt einen eigenen Commit und pushe ihn anschließend.
- Ergänze bei jedem von Codex erstellten Commit den Trailer `Co-authored-by: Codex <codex@openai.com>`.
