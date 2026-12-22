# VintageCoder: Überblick

VintageCoder ist eine Entwicklungsumgebung für 6502-Systeme: **C64**, **C128**, **C16** und **Plus/4**, **VC-20**, **Atari 8-Bit** und **MEGA65**, mit eigenem Assembler, BASIC, Emulator-Anbindung und Editoren für Grafik und Klang.

## Der schnelle Einstieg
1. Auf der **Startseite** (Bereich **Code**, solange kein Projekt offen ist) ein Projekt aus der Liste **Zuletzt geöffnete Projekte** öffnen, **Projekt öffnen** oder **Beispiel öffnen** wählen (Liste aus dem Ordner `examples/`) oder mit **Neues Projekt** den Dialog **Neues Projekt erstellen** öffnen (siehe [Startseite, Konfigurationsassistent und neues Projekt](help:wizard)). Danach zeigt der Projektbaum, was das Projekt enthält; die [Projekt-Übersicht](help:overview) fasst den Zustand zusammen.
2. Beim Öffnen zeigt der Code gleich eine Quelldatei: das Start-Programm, sonst die zuletzt geöffnete, sonst die erste Quelldatei des Projekts. Weitere Dateien öffnest du im Projektbaum.
3. **F7** startet den Build, **F5** startet den Build und dann das Startprogramm auf dem Startziel (Emulator, siehe [Einstellungen](help:settings)). **F6** startet das Programm mit einer Debug-Sitzung im Bereich **Debug** (siehe [Debugger](help:debugger)).
4. **Cmd/Strg+K** öffnet die Befehlspalette: Sie findet alle Befehle und Dateien des Projekts.

## Wo finde ich was?
- Mit dem Handbuch lernen: [Stichwortverzeichnis](kapitel:stichwoerter) (alle Kapitel nach Fragen und Begriffen)
- Quelltext schreiben: [Editor](help:editor), [Assembler](help:assembler), [BASIC](help:basic)
- Build und starten: [Build und Starten](help:build)
- Fehler suchen: [Debugger](help:debugger), [Haltepunkte](help:breakpoints), [Memory Map](help:memmap), [Tests](help:tests)
- Grafik und Klang: [Sprites, Zeichensätze und Songs](help:graphics), [Export](help:export), [Tracker](help:tracker), [Hüllkurve](help:envelope)
- Module und Disketten: [Segmente, Bänke, Module](help:cartridges), [Disk-Editor](help:disks)
- Zielsysteme: [MEGA65](help:mega65), [C128 und Plus/4](help:c128-plus4), [VC-20](help:vic20)
- Echte Hardware: [MEGA65 am Gerät](help:mega65-hardware)
- Emulatoren und ROMs: [Emulatoren](help:emulators), [ROM-Dateien](help:roms), [Linux](help:linux)
- Fehler melden: [Feedback senden](help:feedback)
- Neue Version suchen: [Nach Updates suchen](help:updates)
- Weitere Themen: [Pfadfelder](help:paths), [Markdown](help:markdown), [Zahlenwerkzeuge](help:numbers), [BASIC in Assembler](help:basic2asm), [Konfiguration sichern](help:config)
- Bedienung: [Einstellungen](help:settings), [Takt in der Statusleiste](help:clock), [Projekt-Übersicht](help:overview), [Tastenkürzel](help:shortcuts), [Oberfläche anpassen](help:layout), [Dateibaum](help:filetree)

**Build starten:** F7 startet den Build des Projekts (mit Diskette alle Programme laut Projektdatei), F5 startet das Startprogramm; mit **Alt+Umschalt+F7** und **Alt+Umschalt+F5** gilt die aktive Datei. Quellen, Startprogramm und Zielsysteme siehst und änderst du im Hauptbereich **Projekt** (Cmd/Strg+Alt+0).
