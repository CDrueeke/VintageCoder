# Build und Starten

**Die Lauf-Gruppe:** Oben rechts in der Kopfzeile stehen die drei Knöpfe **Build** (F7), **Starten** (F5, der farbige Hauptknopf) und **Debuggen** (F6), jeweils mit Symbol, Name und Kürzel. Ist wenig Platz, verschwinden zuerst die Kürzel (der Tooltip nennt sie weiter), dann die Namen; zuletzt bleibt **Starten** mit einem Menü ▾ für Build und Debuggen. Wann welcher Knopf gesperrt ist, zeigt der Tooltip mit dem Grund; ein Klick oder die Taste nennt ihn als Meldung.
- **Baut:** Während eines Builds steht am ersten Knopf „Baut …“ und alle drei sind gesperrt. Ein Build lässt sich nicht abbrechen.
- **Programm läuft:** **Starten** wird zu **Beenden**; **Debuggen** ist gesperrt („Das Programm läuft. Beende es zuerst.“).
- **Debug-Sitzung:** **Debuggen** wird zu **Beenden**, der Kasten bekommt einen Rahmen in der Akzentfarbe, **Build** und **Starten** sind gesperrt („Eine Debug-Sitzung läuft. Beende sie zuerst.“).
- **Startziel kann nicht debuggen** (zum Beispiel Denise) oder Turbo BASIC XL: **Debuggen** ist gesperrt und nennt den Grund. Im Startziel-Menü tragen solche Ziele die Zeile „kein Debuggen“.

- **Build starten (F7):** mit Diskette alle Programme der Projektdatei in Build-Reihenfolge samt Disketten, ohne Diskette das Startprogramm; hat das Projekt keine Quellen, die aktive Datei. **Alt+Umschalt+F7** („Build der aktiven Datei“) führt nur diesen Build aus; steht ihr Programm auf einer Diskette, läuft auch der Build ihrer übrigen Programme und wird die Diskette neu geschrieben. Ausgabe in `build/`: Programm (`.prg`, `.xex`, `.crt`, `.car`), `.vs` (Labels für VICE), `.lst` (Listing), `.vcdbg` (Debug-Information).
- **Startprogramm starten (F5):** startet den Build und dann das Startprogramm (Bereich **Projekt**, Seite **Einstellungen**, Feld **Start-Programm**), egal welche Datei gerade offen ist. Der Knopf **Starten** in der Kopfzeile (Lauf-Gruppe) tut dasselbe. Mit **Alt+Umschalt+F5** startest du stattdessen die **Datei im aktiven Reiter** („Aktive Datei starten“). Beide starten auf dem Startziel des Zielsystems, siehe unten. Projekte mit Diskette starten von der Startdiskette, siehe „Projekte mit Diskette“ unten.
- **Beenden (Umschalt+F5):** beendet je nach Zustand das laufende Programm oder die Debug-Sitzung („Programm oder Debug-Sitzung beenden“, Menü **Projekt ▸ Debuggen**). In der Kopfzeile ist es der Knopf **Beenden**: er ersetzt **Starten**, solange das Programm läuft, und **Debuggen**, solange eine Debug-Sitzung besteht.
- **Debuggen (F6):** startet den Build des Startprogramms, dann das Programm im Emulator mit einer Debug-Sitzung und öffnet den Hauptbereich **Debug** (siehe [Debugger](help:debugger)). **Alt+Umschalt+F6** debuggt die aktive Datei. Dazu gibt es in der Kopfzeile den Knopf **Debuggen**; im Bereich **Debug** startet auch der Knopf **Debuggen starten** die Sitzung. **Umschalt+F5** beendet sie. Bei Turbo BASIC XL gibt es das Debuggen noch nicht.
- Build und Starten stehen im Menü **Projekt**. Vor dem Build speichert VintageCoder alle offenen Dateien.
- **Startziel:** Der Knopf **Startziel** in der Kopfzeile („C64 · VICE x64sc ▾“) zeigt, wo das Programm läuft. Ein Klick öffnet die Auswahl. Das Startziel wählt nur, *wo* das Programm läuft; das Zielsystem steht in `.target` im Quelltext, sonst im Bereich **Projekt** auf der Seite **Einstellungen**, Karte **System und Start**. Emulator-Pfade und echte Hardware trägst du unter **Einstellungen ▸ Ziele und Hardware** ein, siehe [Einstellungen](help:settings).
- **Denise (C64):** Beim C64 steht im Startziel-Menü zusätzlich **Denise** zur Wahl (nur Starten). Mit Denise lässt sich nicht debuggen: **F6**, der Knopf **Debuggen** und **Debuggen starten** sind dann aus und nennen den Grund; das Startziel-Menü zeigt bei Denise „kein Debuggen“. Wähle zum Debuggen ein anderes Startziel. Siehe [Emulatoren](help:emulators).
- **Sprites, Zeichensätze, Bildschirme und Songs** (`font.vcchar`, `hero.vcsprite` …) bindest du mit der Datei selbst ein, zum Beispiel `.include "graphics/hero.vcsprite"`; beim Build werden sie umgewandelt (Meldung in der Ausgabe: „Medium umgewandelt“).
- **Format:** das Standardformat des Targets (PRG, XEX); steht `.cartridge` im Quelltext, entsteht ein Modul (`.crt` / `.car`).

Auf der Kommandozeile: `vcc asm datei.asm -o ausgabe --target c64 --format prg`.

## Projekte mit Diskette
Hat das Projekt eine Diskette, gehört zum Start die erste (die **Startdiskette**), damit dein Programm weitere Dateien nachladen kann:
- **VICE** (C64, C128, Plus/4, C16, VC-20) startet das Programm von der Diskette, auch wenn es dort nicht an erster Stelle steht. Steht es nicht darauf, wird es direkt in den Speicher geladen und die Diskette liegt in Laufwerk 8.
- **Denise** (nur C64, Zielmenü oder Standard-Emulator) legt die Startdiskette in Laufwerk 8 und startet das Programm (PRG) von dort; ohne PRG meldet Denise das, statt etwas anderes zu starten. Weitere Disketten gehen in die Laufwerke 9 bis 11.
- **atari800** startet das Programm wie ohne Diskette und legt die Startdiskette in D1:. Die ATR aus dem Build hat kein DOS und lässt sich nicht booten; lesen kann ein Programm sie deshalb nur sektorweise (SIO).
- **MEGA65 am Gerät** mit Verbindung **Ethernet** (D81): Die Diskette geht auf die SD-Karte, wird eingehängt, dann startet das Programm. Siehe [MEGA65 am Gerät](help:mega65-hardware).
- **Altirra, Xemu, Ultimate und MEGA65 über USB** bekommen nur das Programm; ein Hinweis sagt das.
- Wurde die Diskette beim Build nicht geschrieben (Fehler, voll, für ein Programm läuft der Build nicht durch), startet nur das Programm.
- **Debuggen (F6)** startet wie bisher das Programm ohne Diskette. Turbo BASIC XL bootet weiter seine eigene Diskette.

## Die Ausgabe
Die Ablage unter dem Editor (**Cmd/Strg+J**) hat die Reiter **Probleme**, **Ausgabe**, **Tests**, **Suche** und **Gliederung**. Beim Build und Starten steht im Reiter **Ausgabe** Zeile für Zeile, was geschehen ist („Fertig: 34 Bytes“ mit dem Pfad des Programms, bei einer Diskette deren Name). Die Statusleiste zeigt „Build läuft …“, danach „Build fertig: N Bytes“ oder „Build: N Fehler“; ein Klick darauf öffnet die Ablage. Die Ausgabe gliedert den Build in Stufen (Zeilen mit „▸“); eine Tabelle mit Dauer und Dateiliste gibt es in der Oberfläche nicht, auf der Kommandozeile zeigt `vcc build` den Ablauf. Die erzeugten Dateien (Listing, Symboltabelle, Speicherbelegung …) liegen in `build/` und lassen sich über die Seitenleiste öffnen.

## Probleme
Treten Fehler auf, wechselt die Ablage zum Reiter **Probleme**; ein Klick auf eine Meldung springt zur Zeile, ein Rechtsklick bietet „Problem: Zur Zeile springen“, „Problem: Meldung kopieren“ und „Alle Probleme kopieren“; **Cmd/Strg+C** auf einer gewählten Meldung kopiert sie als eine Zeile (zum Beispiel `Warnung B169: Text (main.bas, Zeile 3)`). Im Reiter **Ausgabe** bieten die Knöpfe **Kopieren** und **Leeren** (und der Rechtsklick) „Protokoll kopieren“ und „Protokoll leeren (Ausgabe leeren)“. **F8** und **Umschalt+F8** springen zum nächsten und zum vorigen Problem. Schlägt der Build ohne Meldung zu einer Zeile fehl, zeigt der Reiter **Ausgabe** den Grund. Ist die Ablage eingeklappt, blendest du sie mit **Cmd/Strg+J** ein.

## Das Panel Maschine
Das Panel **Maschine** (Bereich Code, **Cmd/Strg+Alt+B**) zeigt System, Startziel und Zustand („bereit“, „Build läuft …“, „läuft“) und darunter den letzten Build: Quelle, Programm, Größe, Start (SYS) und eine Tabelle der Segmente. Zur genauen Belegung siehe [Memory Map](help:memmap). Läuft eine Debug-Sitzung, zeigt es zusätzlich den Abschnitt **Debug-Sitzung** mit PC, A X Y, SP, Flags und, wenn der Emulator eines liefert, sein Bild (Knopf **Bild aktualisieren**).

## Auf der Kommandozeile
Dasselbe geht ohne Oberfläche mit `vcc build` und `vcc asm`; alle Befehle und Optionen stehen unter [Kommandozeile](help:cli).
