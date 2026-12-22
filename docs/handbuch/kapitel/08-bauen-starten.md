---
id: bauen-starten
titel: Build und Starten
reihenfolge: 8
stufe: Einsteiger
zeit: 25 Minuten
siehe_auch: [erstes-projekt, assembler, basic, debugger]
referenz: [build, settings, mega65-hardware, memmap, turbo-disk]
teil: Teil II: Programmieren
---

# Build und Starten

**Ziel:** Du weißt genau, was beim Build passiert, wo du das Ergebnis und die Meldungen findest und wie du ein Programm im Emulator startest. Du liest die Ausgabe und behebst Fehler mit dem Reiter „Probleme“.

## Das brauchst du

- Ein Projekt mit einem Quelltext, zum Beispiel das aus [Dein erstes Projekt](kapitel:erstes-projekt).
- Einen Emulator, den VintageCoder gefunden hat. Die Startseite zeigt ihn im Kasten **Toolchain und Hardware** als „bereit“ (siehe [Installation und Ersteinrichtung](kapitel:installation)).

## Überblick

Vom Quelltext zum laufenden Programm führen zwei Schritte: **Build** übersetzt, **Starten** führt das Ergebnis im Emulator oder auf dem Gerät aus. Dieses Kapitel zeigt die Befehle, die Meldungen des Builds, das Beheben von Fehlern und den Start im Emulator.

## Build und Starten

Es gibt drei Wege vom Quelltext zum laufenden Programm. In der Kopfzeile steht die **Lauf-Gruppe** mit den drei Knöpfen **Build**, **Starten** und **Debuggen**; dieselben Befehle stehen im Menü **Projekt**, **Debuggen** außerdem im Bereich **Debug**:

| Aktion | Taste | Was passiert |
|---|---|---|
| **Build** | **F7** | Mit Diskette: Build aller Programme der Projektdatei in Build-Reihenfolge, dazu werden die Disketten geschrieben. Ohne Diskette: Build des Start-Programms. |
| **Starten** | **F5** | startet den Build des **Start-Programms** und dann das Programm auf dem Startziel im Emulator. Es ist egal, welche Datei gerade aktiv ist. Der Knopf **Starten** in der Kopfzeile tut dasselbe. |
| **Debuggen** | **F6** | startet den Build des Start-Programms, dann das Programm im Emulator mit einer **Debug-Sitzung** und öffnet den Bereich **Debug**. Dort kannst du anhalten, Schritt für Schritt gehen und Register und Speicher ansehen (siehe [Der Debugger](kapitel:debugger)). |
| **Beenden** | **Umschalt+F5** | beendet den laufenden Emulator oder die Debug-Sitzung (im Menü **Projekt** ▸ **Debuggen**: „Debuggen beenden“). In der Kopfzeile ersetzt der Knopf **Beenden** den Knopf **Starten**, solange das Programm läuft, und den Knopf **Debuggen**, solange die Debug-Sitzung besteht. |

Mit **Alt+Umschalt** (**Alt+Umschalt+F7**, **Alt+Umschalt+F5**, **Alt+Umschalt+F6**) gilt die **aktive Datei** (die im Editor geöffnete) statt des Start-Programms. Im Menü **Projekt** heißen die Einträge „Build starten“, „Startprogramm starten“, „Startprogramm debuggen“ sowie im Untermenü **Aktive Datei** „Build der aktiven Datei“, „Aktive Datei starten“ und „Aktive Datei debuggen“. Auf dem Mac steht Alt für die Wahltaste. Vor jedem Build speichert VintageCoder alle offenen Dateien.

**Build der aktiven Datei** führt nur den Build dieser Datei aus. Steht ihr Programm auf einer Diskette, läuft auch der Build der anderen Programme dieser Diskette, und die Diskette wird neu geschrieben; ein Fehler in einem unbeteiligten Programm stört dann nicht.

> **Info:** Du startest das Debuggen mit dem Knopf **Debuggen** in der Kopfzeile, mit **F6**, über das Menü **Projekt** oder im Bereich **Debug** mit dem Knopf **Debuggen starten**. Schlägt der letzte Build fehl, startet es nicht: Behebe zuerst die Fehler.

> **Info:** Ein Knopf der Lauf-Gruppe, der gerade nicht geht, ist grau, und sein Tooltip nennt den Grund; ein Klick oder die Taste zeigt ihn auch als Meldung. Während eines Builds steht an **Build** „Baut …“ (ein Build lässt sich nicht abbrechen). Läuft das Programm, ist **Debuggen** gesperrt; besteht eine Debug-Sitzung, sind **Build** und **Starten** gesperrt, bis du sie mit **Beenden** (Umschalt+F5) beendest. Ziele, mit denen sich nicht debuggen lässt, tragen im Startziel-Menü die Zeile „kein Debuggen“.

![Ausschnitt der Kopfzeile: die Lauf-Gruppe mit den Knöpfen Build (F7), Starten (F5) und Debuggen (F6) und rechts daneben das Zielfeld C64.](bild:bauen-knopf "Build, Starten und Debuggen in der Kopfzeile.")

Während ein Build läuft, ist das Symbol **Build** gesperrt, und die Statusleiste zeigt „Build läuft …“. Danach steht dort „Build fertig: N Bytes“ (bei Fehlern „Build: N Fehler“). Die Ergebnisse liegen im Ordner `build/` deines Projekts:

| Datei | Inhalt |
|---|---|
| `….prg` (Atari: `.xex`, Module: `.crt`, `.car`) | das fertige Programm |
| `.lst` | das **Listing**: Adresse, Bytes und Quelltext nebeneinander |
| `.vs` | die Labels für den Emulator (VICE) |
| `.vcdbg` | Debug-Information |

Für Assembler-Quellen kommen weitere Dateien hinzu (zum Beispiel `.sym.txt` mit der Symboltabelle und `.map.txt` mit der Speicherbelegung), siehe die Hinweise zu den Zwischendateien in der Ausgabe.

### Der Bereich „Projekt“, Seite „Ausgabe“

Der Bereich **Projekt** (**Cmd/Strg+Alt+0**) hat eine Seite **Ausgabe**. Sie zeigt den **letzten Build** dieser Sitzung („Build um …, ohne Fehler“ oder die Zahl der Fehler), hat die Knöpfe **Build** und **Starten** und listet die **erzeugten Dateien** mit **Im Ordner zeigen**. Emulator und Startziel stehen auf der Seite **Einstellungen**.

Das **Start-Programm** legst du auf der Seite **Einstellungen** im Feld **Start-Programm** fest. Ohne Angabe gilt das erste Programm.

### Das Panel „Maschine“

Rechts im Bereich **Code** zeigt das Panel **Maschine** (ein- und ausblenden mit **Cmd/Strg+Alt+B**) das **System**, das **Startziel** und den **Zustand** („bereit“, „Build läuft …“, „läuft“). Darunter steht der **letzte Build**: Quelle, Programm, Größe, Start (SYS) und eine Tabelle der Segmente mit Adresse von, bis und Länge. Die Knöpfe **Build**, **Starten** und **Beenden** im Panel tun dasselbe wie die Kopfzeile. Läuft eine Debug-Sitzung, zeigt das Panel zusätzlich den Abschnitt **Debug-Sitzung** mit PC, A X Y, SP und den Flags. Liefert der Emulator ein Bild, steht es dort mit dem Knopf **Bild aktualisieren**. Alle Einzelheiten stehen im Bereich **Debug**.

![Das Panel „Maschine“ mit System Commodore 64, Startziel VICE x64sc (taktgenau) und Zustand „bereit“, den Knöpfen „Build“, „Starten“ und „Beenden“. Unter „Letzter Build“ stehen Quelle jumprun.asm, Programm build/jumprun.prg, Größe 16.605 Bytes und eine Tabelle mit vier Segmenten.](bild:panel-maschine "Das Panel „Maschine“ mit dem letzten Build und seinen Segmenten.")

## Die Ausgabe lesen

Die **Ablage** unter dem Editor hat die Reiter **Probleme**, **Ausgabe**, **Tests**, **Suche** und **Gliederung**. Im Reiter **Ausgabe** steht Zeile für Zeile, was beim Build und Starten passiert ist.

1. Starte den Build deines Projekts mit **F7**.
2. Öffne die Ablage mit **Cmd/Strg+J** und wähle den Reiter **Ausgabe**. Oder klicke in der Statusleiste auf „Build fertig: N Bytes“: Das öffnet die Ablage direkt auf der Ausgabe.
3. Bei Erfolg steht dort zum Beispiel „Fertig: 34 Bytes in …“ mit dem Pfad des Programms. Hat dein Projekt eine Diskette, kommt eine Zeile mit deren Namen und Größe dazu.
4. Die erzeugten Dateien öffnest du über die Seitenleiste. Ordner wie `build/` sind dort sichtbar. Zum Beispiel das **Listing** (`.lst`) zeigt dir, was aus deinen Zeilen geworden ist.

Die Knöpfe **Kopieren** und **Leeren** im Reiter und das Kontextmenü (Rechtsklick) kopieren die Ausgabe oder leeren sie. Dieselben Befehle stehen im Menü **Projekt** als „Protokoll kopieren“ und „Protokoll leeren (Ausgabe leeren)“. Zeilen mit einer Dateiangabe springen bei einem Klick zur Stelle im Editor.

> **Info:** Die Ausgabe gliedert den Build in Stufen (Zeilen mit „▸“). Eine Tabelle mit Dauer und Dateiliste gibt es in der Oberfläche nicht. Auf der Kommandozeile zeigt `vcc build` den Ablauf.

Bei Fehlern steht in der Ausgabe eine Zeile je Meldung, und ein Hinweis nennt „Build fehlgeschlagen“ mit der Zahl der Fehler.

![Die Ablage unter dem Editor, Reiter Ausgabe, mit den Knöpfen Kopieren und Leeren und dem Protokoll eines Builds: Warnungen, Ausgabe schreiben, Zwischendateien und zuletzt „Fertig: 16.605 Bytes in build/jumprun.prg“.](bild:ausgabe-panel "Der Reiter Ausgabe meldet Build, Starten und Debuggen.")

## Schritt für Schritt: Fehler beheben mit dem Reiter „Probleme“

1. Starte den Build deines Programms. Treten Fehler auf, wechselt die Ablage von selbst zum Reiter **Probleme**.
2. Jede Zeile nennt den Schweregrad (**Fehler**, **Warnung**, **Hinweis**), einen Code wie `E202`, die Meldung und die Stelle. Die Meldungen des Builds stehen unter „Build-Ergebnis“, die Meldungen der Sprachdienste nach Dateien geordnet darunter.
3. Ein **Klick** auf die Meldung springt im Editor zur Zeile. Ein **Rechtsklick** auf eine Meldung bietet „Problem: Zur Zeile springen“, „Problem: Meldung kopieren“ und „Alle Probleme kopieren“.
4. Behebe den Fehler und starte den Build erneut. Die Statusleiste zählt die Meldungen der Datei im Reiter („Keine Probleme“ oder die Zahl der Fehler und Warnungen). Ein Klick darauf öffnet den Reiter **Probleme**. Im Editor springst du mit **F8** und **Umschalt+F8** zum nächsten und zum vorigen Problem.

![Der Reiter Code mit der Datei jumprun.asm und dem geöffneten Fach unter dem Editor, Reiter „Probleme“ aktiv (daneben Ausgabe, Tests, Suche, Gliederung). Es steht dort „Projekt: 2 Meldungen in 2 Dateien, davon 0 Fehler“ und zwei Hinweise zu lib/core.asm und lib/music.inc über automatisch verlängerte Sprünge.](bild:probleme-panel "Das Fach unter dem Editor mit dem Reiter „Probleme“ (hier nur Hinweise, keine Fehler).")

Schlägt der Build fehl, ohne dass eine Meldung zu einer Zeile gehört (zum Beispiel weil die Projektdatei fehlerhaft ist), zeigt der Reiter **Ausgabe** den Grund.

## Starten im Emulator

Mit **F5** startest du den Build und dann das Start-Programm. Die Kopfzeile zeigt, wohin:

1. Schau auf das Feld **Startziel** in der Kopfzeile, zum Beispiel „C64 · VICE x64sc“. Links steht das Zielsystem, rechts das Startziel.
2. Ein Klick auf das Feld öffnet eine Auswahl der möglichen Startziele. Das Häkchen steht vor der aktuellen Wahl.
3. Drücke **F5**. Das Fenster des Emulators öffnet sich. Dein Programm wird automatisch geladen und gestartet.

Hat dein Projekt eine **Diskette** (siehe [Disketten](kapitel:disketten)), startet VICE das Programm von der ersten (der Startdiskette). So kann dein Programm weitere Dateien nachladen. atari800 legt sie in D1: und startet das Programm direkt. Was andere Emulatoren und echte Geräte bekommen, steht auf der Hilfeseite [Build und Starten](hilfe:build) und im Kapitel [Echte Hardware](kapitel:hardware).

Beim C64 bietet die Auswahl der Startziele zusätzlich **Denise** an, einen weiteren Emulator zum **Starten**. Denise braucht, bis das Programm läuft, einige Sekunden bis rund eine halbe Minute, von einer Diskette länger; bis dahin zeigt sein Fenster nur den BASIC-Anfangsbildschirm. Die Videonorm (PAL oder NTSC) nimmt Denise aus dem Projekt. Mit Denise lässt sich nicht debuggen: **F6** und **Debuggen starten** sind dann aus und nennen den Grund. Wähle zum Debuggen ein anderes Startziel, zum Beispiel VICE.

> **Verweis:** Statt im Emulator auf dem Gerät: [Echte Hardware](kapitel:hardware).

![Ausschnitt der Kopfzeile mit dem geöffneten Zielmenü des Commodore 64: gewählt ist „VICE x64sc (taktgenau)“, darunter steht der Eintrag „Denise – kein Debuggen“.](bild:ziel-menue-denise "Im Zielmenü wählst du den Emulator; Denise startet das Programm, kann es aber nicht debuggen.")

**Turbo BASIC XL (Atari):** F5 erzeugt hier im Build eine Diskette (`build/<name>.atr`) aus deiner bereitgestellten Turbo-Diskette und bootet sie im Emulator. Fehlt die Diskette, erscheint über dem Editor ein Banner mit dem Knopf **Bereitstellen …**. Siehe [Turbo BASIC XL starten](kapitel:basic) und die Hilfeseite [Turbo BASIC XL: Diskette](hilfe:turbo-disk). Turbo-BASIC-Programme lassen sich noch nicht schrittweise debuggen; F6 meldet das.

> **Tipp:** Das Startziel wählt nur, *wo* das Programm läuft. Für welches Zielsystem der Build läuft, steht im Quelltext (`.target`) bzw. in den Projekt-Einstellungen (Bereich **Projekt**, Seite **Einstellungen**).

> **Info:** Emulator-Pfade, Startparameter für den Emulator und echte Hardware (Ultimate 64 / II+, MEGA65) trägst du unter **Einstellungen ▸ Ziele und Hardware** ein (Karten **Emulatoren** und **Echte Hardware**; Menü **Ansicht ▸ Einstellungen** oder **Cmd/Strg+Komma**). Zur Hardware siehe das Kapitel [Echte Hardware](kapitel:hardware) und die Hilfeseiten [MEGA65 am Gerät](hilfe:mega65-hardware) und [Einstellungen](hilfe:settings). Beim MEGA65 gilt: Programme starten geht über **USB** und über **Ethernet**, Debuggen nur über USB, Disketten nur über Ethernet. USB braucht einen im MEGA65 verbauten JTAG-Adapter (z. B. Trenz TE0790-03).

## Fehlerfälle

- **F5 startet nichts.** Prüfe das Feld **Startziel** in der Kopfzeile und den Emulator auf der Startseite (Kasten **Toolchain und Hardware**: „nicht gefunden“ heißt, er fehlt). Die Meldung steht im Reiter **Ausgabe**.
- **Nach dem Build sehe ich nichts.** Die Ablage ist eingeklappt. Blende sie mit **Cmd/Strg+J** ein. Bei Fehlern wechselt sie von selbst zum Reiter **Probleme**.
- **Fehler, aber keine Zeile im Editor markiert.** Schau in den Reiter **Ausgabe**, dort steht der Grund.
- **Es startet das falsche Programm.** **F5** und der Knopf **Starten** starten das **Start-Programm** (Seite **Einstellungen** im Bereich **Projekt**). **Alt+Umschalt+F5** startet die aktive Datei. Das Start-Programm änderst du dort im Feld **Start-Programm**.
- **Das Programm läuft, aber der Emulator zeigt „READY.“.** Bei Assembler-Programmen mit `.basicstub` tippst du im Emulator `RUN`, falls der Autostart das Programm nicht gestartet hat.
- **Am MEGA65 mit den Open ROMs zeigt der Emulator nur „READY.“.** Die Open ROMs führen BASIC-Programme (ab `$2001`, ohne SYS-Zeile) nicht aus; das betrifft alle BASIC-Beispiele, auch solche mit `#asm`. Nimm für BASIC-Programme am MEGA65 das Original-ROM (Einstellungen ▸ ROMs). VintageCoder weist beim Start darauf hin. Assembler-Programme mit `.basicstub` sind nicht betroffen.
- **F6 startet keine Debug-Sitzung.** Der letzte Build ist fehlgeschlagen, oder es läuft schon eine Sitzung (erst mit **Umschalt+F5** beenden). Bei Turbo BASIC XL gibt es das Debuggen noch nicht.
- **Zwei Emulator-Fenster.** Schließe das alte Fenster oder klicke auf **Beenden**, bevor du erneut startest.

## Wie geht es weiter?

Das Kapitel [Der Debugger](kapitel:debugger) zeigt, wie du ein laufendes Programm anhältst und untersuchst. Das Kapitel [Automatisch testen](kapitel:tests) zeigt, wie VintageCoder dein Programm prüft. Zum Nachschlagen: die Hilfeseiten [Build und Starten](hilfe:build) und [Einstellungen](hilfe:settings).
