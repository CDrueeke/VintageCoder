# Handprüfung 0.5.0: Debugger nach dem Umbau

Stand 2026-12-19, geschrieben gegen `claude/0.5.0` (Kopf `2f88493f`). Quellen: Handbuch Kapitel 09 „Der Debugger“, Hilfe „Debugger“ und „Haltepunkte“, `crates/vc-i18n/catalog/de/ui.ftl` und `emu.ftl`, Kopfkommentare in `crates/vc-emu/src/cpuverlauf.rs` und `bildgeo.rs`. Noch nichts davon ist von Hand geprüft. Das Debugger-**Fenster** steht in `docs/handpruefung-fenster-herausloesen.md`, der BASIC-Debugger in `docs/handpruefung-basic.md`.

## Vor dem Handtest: welche Instanz

- **Handtest-App:** `<Ablage>/VintageCoder-handtest-050`
- **Start:** `./test.sh 7` (Prüfpunkt 7: Projekt `projekte/jumprun`, C64, öffnet `jumprun.asm`). Für Teil G zusätzlich `./test.sh 8` (Projekt `hello-c128`, C128, öffnet `hello.asm`).
- **Was `<n>` bedeutet:** `test.sh` kennt 1 bis 9; jede Zahl ist ein Projekt mit einer beim Start geöffneten Datei oder Ansicht: 1 `randtest` (`graphics/level.vcscreen`), 2 `hello-m65` (`hello.asm`), 3 `prallball` (Ansicht Disk), 4 `muenzpfad` (`graphics/hg.vctiles`), 5 `muenzpfad` (`graphics/hero_base.vcsprite`), 6 `muenzpfad` (`muenzpfad.asm`), 7 `jumprun` (`jumprun.asm`), 8 `hello-c128` (`hello.asm`), 9 `hello-pet` (`hello.asm`).
- **Vorher beenden:** Läuft schon eine VintageCoder-Instanz, beende sie mit **Cmd+Q**; `test.sh` bricht sonst ab.
- **Stand der Handtest-App:** `start.sh` nennt „Stand 027ff236“, also 104 Commits vor `2f88493f`. Darin fehlen unter anderem die Lauf-Gruppe, die beschriftete Debug-Leiste und der Handbuchstand 0.5.0 (`659b8323`). Rückblick, Takte und Versionssperre (`26d21f27`) sind schon enthalten. Baue die Handtest-App vor dieser Liste neu.
- Die Debug-Sitzung schreibt nichts ins Projekt. Ausnahme: der Snapshot (Teil H) legt Dateien unter `graphics/snapshot/` an. `projekte/jumprun` ist schon eine Kopie; lösche die Dateien danach.

## Voraussetzungen am Emulator

- **VICE `x64sc`, Version 3.10 oder neuer** für alles in Teil D bis G, was „Rückblick“, „Takte“, „Rasterzeile“, „Strahl“ und „Unter dem Zeiger“ heißt. Die Version steht auf der Startseite im Kasten **Toolchain und Hardware**.
- **PAL:** `jumprun` ist PAL. Der Strahl und „Unter dem Zeiger“ sind nur für den C64 mit VICE 3.10 und PAL gemessen (`bildgeo.rs`: gemessen am 2026-12-12, macOS arm64). Gemessen ist nur macOS; Linux und Windows sind nicht geprüft.
- **Nicht benutzen: VICE 3.9.** Er stürzt bei Bedingungshaltepunkten ab; darum liegt die Grenze bei 3.10. Unter Windows stürzen VICE-Versionen vor 3.10 beim Einzelschritt ab (Meldung „… bitte VICE 3.10 oder neuer verwenden“).
- **Ein zweites, älteres VICE (kleiner als 3.10)**, falls vorhanden, für Teil F. Ohne ein solches entfällt Teil F; das gehört dann in den Prüfbericht.
- Der CPU-Verlauf ist nur die letzten Befehle: VICE merkt sich höchstens `MonitorChisLines` Befehle (Vorgabe 8192).

## Teil A: Sitzung starten und Rahmen

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 1 | Bereich **Debug** öffnen, ohne Sitzung | Karte „Keine Debug-Sitzung“ mit dem Knopf **Debuggen starten** | ok (Mac, 2026-12-21) |
| 2 | In **Code** `jumprun.asm`: in den Rand links neben Zeile 69 (`start:  jsr hal_init`) klicken | Roter Punkt; ein zweiter Klick löscht ihn, **F9** schaltet ihn ebenfalls um. Punkt wieder setzen | ok (Mac, 2026-12-21) |
| 3 | **F6** | Build, VICE startet, Bereich **Debug** öffnet. Programm hält an Zeile 69. Kopfzeile „Angehalten bei $…“ (Adresse), Fußzeile nennt die Quellzeile | ok (Mac, 2026-12-21) |
| 4 | Rahmen ansehen | Kopfzeile ② mit Zustand, **Snapshot …**, **Debuggen beenden** und dem Knopf „In eigenem Fenster öffnen“. Darunter die Werkzeugleiste mit den Gruppen **Lauf** (Weiter, Anhalten, Beenden), **Schritte** (Über, Hinein, Hinaus, Rückblick), **Ansicht** (Code, Code + Disassembly, Bild, Takte); rechts der Schalter **Namen** und der Name des Emulators. Links Aufrufkette, Haltepunkte, Beobachten; in der Mitte der Quelltext; rechts die Kästen **Bildschirm**, **Takte**, **CPU**, **Chips** | ok (Mac, 2026-12-21) |
| 5 | Knöpfe der Werkzeugleiste ansehen | Höchstens ein Knopf gefüllt: **Weiter** (angehalten) bzw. **Anhalten** (läuft). Grauer Knopf: Hinweis nennt den Grund | ok (Mac, 2026-12-21) |
| 6 | Fenster auf 900 × 600 ziehen, Zoom 1,0, dann 1,5 (fünf Druck auf **Cmd/Strg+Plus**) | Nichts abgeschnitten; **Snapshot …** weicht zuerst in das Menü „⋯“, **Debuggen beenden** bleibt sichtbar. Ablage bei Fensterhöhe unter 700 px (Zoom eingerechnet) zugeklappt, ihr Auf-Knopf bleibt sichtbar. Der Quelltext behält Platz (mindestens eine Zeile) | ok (Mac, 2026-12-21) |
| 7 | Ablage von Hand auf- und zuklappen, Fenstergröße ändern | Deine Wahl gilt bis zum Ende des Programms | ok (Mac, 2026-12-21) |

## Teil B: Schritte, Register, Speicher, Beobachten

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 8 | Kasten **CPU** ansehen | PC, A, X, Y, SP als Hexwerte; Flag-Leiste N V B D I Z C (gesetzte hervorgehoben, Klick ändert nichts); darunter der Stack. Programm läuft: stattdessen Hinweis „Das Programm läuft …“ | ok (Mac, 2026-12-21) |
| 9 | **F11** (Mac: ⌘⌥I, Schritt hinein) | Hält in `hal_init`; im Kasten **CPU** ist, was sich geändert hat, hervorgehoben (geändertes Flag umrandet). In der Quellzeile erscheint rechts, was der Befehl bewirkt hat (z. B. `A = $…`) und an der Zeile des PC eine gestrichelte Vorschau | ok (Mac, 2026-12-21) |
| 10 | **Umschalt+F11** (Mac: ⌘⌥U) | Läuft bis zum Rücksprung; hält hinter dem Aufruf in Zeile 70 | ok (Mac, 2026-12-21) |
| 11 | **F10** (Mac: ⌘⌥O) auf Zeile 70 | Führt den Befehl aus und hält in Zeile 71 | ok (Mac, 2026-12-21) |
| 12 | Ansicht **Code + Disassembly** | Disassembly neben dem Quelltext: Adresse, Befehl, rechts die Quellzeile; Labels als Überschriften. Runder Knopf links setzt einen Haltepunkt auf die Adresse; zweiter Klick entfernt ihn | ok (Mac, 2026-12-21) |
| 13 | Schalter **Namen** | Die Disassembly zeigt statt Adressen die Namen deiner Labels und Konstanten, wo es sie gibt | ok (Mac, 2026-12-21) |
| 14 | Aufrufkette (links oben) nach F11 in ein Unterprogramm | Ebene 0 ist der Halt; Klick auf eine höhere Ebene zeigt die Aufrufzeile, markiert „kommt hierher zurück“; **Zurück zum PC** kehrt zurück | ok (Mac, 2026-12-21) |
| 15 | Ablage, Reiter **Speicher**: Adresse `0400` eingeben, Enter | Hexdump ab $0400, 16 Bytes je Zeile, rechts als Zeichen. Nach einem Schritt sind geänderte Bytes farbig und fett | ok (Mac, 2026-12-21) |
| 16 | Schalter **Folgen** einschalten, dann Schritt | Springt zur Adresse, die der nächste Befehl liest oder schreibt; darüber „nächster Zugriff: …“. Eigene Adresse eingeben schaltet **Folgen** aus | ok (Mac, 2026-12-21) |
| 17 | Reiter **Stack** | Bytes mit Adresse und Bedeutung; Rücksprungadressen mit Ziel und „JSR geprüft“, „Systemstart“ oder „unklar“ | ok (Mac, 2026-12-21) |
| 18 | Linke Spalte, **Beobachten**: Plus (**Beobachtung anlegen**), Ausdrücke `a`, `x + 1`, `[$d020]`, Hinzufügen/Enter | Werte als `$05 · 5` (hex · dezimal); ändern sich nach jedem Schritt; **✕** entfernt | ok (Mac, 2026-12-21) |
| 19 | Ungültigen Ausdruck eingeben (z. B. `a +`) | An seiner Stelle steht die Fehlermeldung | ok (Mac, 2026-12-21) |
| 20 | Kasten **Chips**: Kontrollkästchen VIC-II anhaken | Fenster mit Registern des Chips (Adresse, Name, Wert); Maus über ein Register zeigt die Beschreibung | ok (Mac, 2026-12-21) |

## Teil C: Haltepunkte, Bedingungen, Ignorieren, Rasterzeile

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 21 | Liste **Haltepunkte** ansehen | Der Haltepunkt aus Schritt 2 steht darin (Art, Adresse). Haltepunkte aus dem Editor erscheinen blass mit dem Zusatz **Editor** | ok (Mac, 2026-12-21) |
| 22 | Plus in der Kopfzeile der Liste (**Haltepunkt anlegen**) | Formular mit Art (Ausführen, Lesen, Schreiben, Zugriff, Rasterzeile), Adresse, Bedingung, Ignorieren, **Hinzufügen** | ok (Mac, 2026-12-21) |
| 23 | Art **Ausführen**, Adresse `irq` (Name aus `hal_c64.asm`), **Hinzufügen**, dann **Weiter** (Alt+F5) | Eintrag in der Liste; das Programm hält am Rasterinterrupt `irq`. Namen aus dem Programm gehen als Adresse; eine Zahl wird immer hexadezimal gelesen | ok (Mac, 2026-12-21) |
| 24 | Haltepunkt aus 23 löschen (**✕**), neu anlegen mit Bedingung `fi == 1` | Eintrag trägt `if fi == 1`. Hält am Interrupt (abgeleitet: beim Eintritt in den Interrupt ist das I-Flag gesetzt; nicht gemessen) | ok (Mac, 2026-12-21) |
| 25 | Wieder löschen, neu mit Bedingung `fi == 0` | Hält **nicht** an (das Programm läuft weiter, Kopfzeile „Läuft“); mit **Anhalten** (Alt+F6) anhalten | ok (Mac, 2026-12-21) |
| 26 | Bedingung falsch schreiben (z. B. `a ==`) | Rote Meldung unter der Liste; die Ausdrucksschreibweise steht im Handbuch unter „Beobachten“ | ok (Mac, 2026-12-21) |
| 27 | Neuer Haltepunkt auf `irq`, **Ignorieren** 3 | Liste zeigt „Ignorieren 3“ und „Treffer n“; beim ersten Halt steht „Treffer 4“ (die übergangenen Male zählen mit; abgeleitet aus dem Handbuch) | ok (Mac, 2026-12-21) |
| 28 | Bedingung oder Ignorieren des Punkts ändern | Die Trefferzahl zählt neu | ok (Mac, 2026-12-21) |
| 29 | Art **Rasterzeile**: Rasterzeile 119, **Hinzufügen** (alternativ Befehlspalette: „Debuggen: Haltepunkt auf Rasterzeile …“) | Statt der Adresse zwei Zahlenfelder **Rasterzeile (0–311)** (PAL) und **Ab Zyklus (optional, 0–62)**; Eintrag „Zeile 119“; es gibt höchstens einen, ein neuer ersetzt den alten | ok (Mac, 2026-12-21) |
| 30 | **Weiter** | Hält einmal je Bild am **ersten Befehl, der in dieser Zeile läuft** (nicht auf den Takt genau). Das sagt auch der Hinweis im Formular. Beobachten `lin` zeigt Zeile 119 oder knapp darüber (der Halt kommt am ersten Befehl nach der Zeile, nicht taktgenau; abgeleitet) | ok (Mac, 2026-12-21) |
| 31 | Rasterzeile mit Zyklus: „Ab Zyklus“ 30 | Eintrag „Zeile 119 ab Zyklus 30“ | ok (Mac, 2026-12-21) |
| 32 | Ungültige Rasterzeile (z. B. 400) oder leer | „Rasterzeile: eine ganze Zahl von 0 bis 311.“ bzw. „Gib eine Rasterzeile an.“ | ok (Mac, 2026-12-21) |
| 33 | Datenhaltepunkt: Art **Schreiben**, Adresse `$D020`, **Hinzufügen**, **Weiter** | Hält, wenn auf `$D020` geschrieben wird (VICE ja). Mit **Ende (bei Bereich)** gilt er für einen Bereich | ok (Mac, 2026-12-21) |
| 34 | **Debuggen: Bis hierher ausführen** (Menü **Projekt** ▸ **Debuggen**): Cursor im Editor in eine Zeile | Einmaliger Haltepunkt, nach dem Halt verschwunden. Ohne Cursor in einer Quelldatei: Hinweis „Cursor in eine Quelldatei setzen …“ | ok (Mac, 2026-12-21) |

## Teil D: Rückblick und Takte (VICE ab 3.10)

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 35 | Angehalten: **Rückblick** (Knopf in Gruppe **Schritte**, **Cmd/Strg+Alt+R**) | In der Ablage öffnet der Reiter **Verlauf** mit den letzten Befehlen, neueste oben; die Größe des Puffers wird genannt | ok (Mac, 2026-12-21) |
| 36 | Befehle wählen: Klick, Pfeil auf/ab, Bild hoch/ab (zehn), Schieber, **Pos1** | Quelltext markiert die Zeile des Befehls („Rückblick“); Kasten **CPU damals** zeigt die Register vor dem Befehl und was er änderte (z. B. `A $80 → $00 · Z 0 → 1`) | ok (Mac, 2026-12-21) |
| 37 | Während im Rückblick: Kasten **Bildschirm**, Reiter **Speicher**, Kasten **CPU** | **Bildschirm** heißt „Bildschirm (jetzt)“; Speicher und Bild sind von jetzt, nichts wird zurückgespult; Kasten **CPU** (Halt) unverändert | ok (Mac, 2026-12-21) |
| 38 | Befehl außerhalb des Programms (KERNAL/ROM) wählen | Keine Quellzeile | ok (Mac, 2026-12-21) |
| 39 | **Esc** einmal, noch einmal; danach ein Schritt | Erstes Esc zurück zum Jetzt, zweites schließt den Rückblick; ein Schritt oder neuer Halt beginnt wieder beim Halt | ok (Mac, 2026-12-21) |
| 40 | Ansicht **Takte** | Befehle, Takte, Rasterzeilen (je 63 Takte) oben; Balken mit den größten Routinen; Tabelle (Aufrufe, Takte, Zeilen, Anteil). Klick auf eine Routine springt zum Quelltext. Der Interrupt erscheint als eigene Zeile. **Esc** führt zurück | ok (Mac, 2026-12-21) |
| 41 | Schalter **Takte an der Zeile** | Takte stehen im Quelltext an den Zeilen | ok (Mac, 2026-12-21) |
| 42 | Kasten **Takte** (Seitenspalte), nach einem Schritt | Takte seit dem vorigen Halt und der Taktzähler; Sprünge und Seitenwechsel können 1 bis 2 Takte mehr brauchen | ok (Mac, 2026-12-21) |
| 43 | Rückblick und Takte bei **laufendem** Programm | Der Verlauf wird nur beim Halt gelesen; es erscheint kein Verlauf aus der Laufzeit | ok (Mac, 2026-12-21) |

## Teil E: Bild des Emulators und Strahl

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 44 | Kasten **Bildschirm** (angehalten) | Bild des Emulators. Noch kein Bild: „Noch kein Bild. „Bild aktualisieren“ holt eines.“ **Bild aktualisieren** holt es sofort | ok (Mac, 2026-12-21) |
| 45 | Schalter **Strahl anzeigen** | Eingezeichnet: Zeile und Zyklus des Halts („Strahl: Zeile … · Zyklus …“). Unter der Linie steht noch das vorige Bild (abgedunkelt); die Zeile des Strahls selbst ist noch nicht gezeichnet. Nur C64, VICE 3.10, PAL; sonst steht dort, warum nicht („Der Strahl wird nur für VICE 3.10 mit PAL eingezeichnet.“) | ok (Mac, 2026-12-21) |
| 46 | **Vergrößern** oder Ansicht **Bild** | Großes Bild in der Mitte; **Esc** oder **Verkleinern** führt zurück | ok (Mac, 2026-12-21) |
| 47 | In der großen Ansicht Maus über einen Bildpunkt; dann Pfeiltasten und Eingabe | Kasten **Unter dem Zeiger** (bzw. **Gewählter Punkt**): Zelle (Spalte, Zeile), Zeichencode, Farbbyte, Adressen in Bildschirmspeicher und Farb-RAM, Zeichenform, Betriebsart, Sprites. Nur angehalten | ok (Mac, 2026-12-21) |
| 48 | **Halte an, wenn das jemand ändert** und **Im Speicher zeigen** | Setzt einen Haltepunkt auf Schreibzugriffe bzw. springt in den Reiter **Speicher** | ok (Mac, 2026-12-21) |
| 49 | **Mehr**: **Bei jedem Halt aktualisieren** | Das Bild wird bei jedem Halt (Haltepunkt, Schritt, Pause) geholt | ok (Mac, 2026-12-21) |
| 50 | **Mehr**: **Live (Zeitlupe)** kurz ein-, dann ausschalten | Maschine läuft mit etwa 40 bis 80 Prozent Tempo und ohne Ton; nicht zum Spielen gedacht | ok (Mac, 2026-12-21) |
| 51 | **Mehr**: **Text an den Emulator senden**: `RUN`, Enter oder **Senden** | Text kommt im Tastaturpuffer des Emulators an; Tastatur und Joystick werden nicht weitergegeben | ok (Mac, 2026-12-21) |

## Teil F: Versionssperre (nur mit VICE kleiner als 3.10)

Voraussetzung: im Startziel (Einstellungen ▸ Ziele und Hardware) ein VICE älter als 3.10 gewählt. Fehlt es, überspringen und im Bericht vermerken.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 52 | **F6** mit dem alten VICE, angehalten | Debuggen läuft, aber **Rückblick**, die Ansicht **Takte** und der Kasten **Takte** sind gesperrt und nennen den Grund; ein Knopf **Emulatoren einrichten** führt zur Einrichtung. Meldung: „Dieses VICE kennt den CPU-Verlauf nicht. Er braucht VICE 3.10 oder neuer …“ | übersprungen (kein VICE kleiner 3.10) |
| 53 | Formular Art **Rasterzeile** | Statt der Felder ein Hinweis „Rasterzeile – nicht verfügbar“ mit Grund, z. B. „Braucht VICE 3.10 oder neuer (gefunden: 3.8).“ | übersprungen (kein VICE kleiner 3.10) |
| 54 | Strahl, „Unter dem Zeiger“ | Strahl: nur für VICE 3.10 mit PAL; „Was liegt dort?“ nur C64 mit VICE 3.10 | übersprungen (kein VICE kleiner 3.10) |
| 55 | Alles übrige (Schritte, Register, Speicher, Haltepunkte, Beobachten) | Geht wie gewohnt | übersprungen (kein VICE kleiner 3.10) |
| 56 | VICE-Version nicht ermittelbar (falls herstellbar) | Funktionen bleiben offen und weisen darauf hin | übersprungen (kein VICE kleiner 3.10) |

## Teil G: Andere Systeme (`./test.sh 8`, C128)

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 57 | Haltepunkt in `hello.asm`, **F6** | Debuggen mit VICE (`x128`); Register, Schritte, Speicher | ok (Mac, 2026-12-21) |
| 58 | Formular Art **Rasterzeile** | Gesperrt: „Haltepunkte auf Rasterzeilen gibt es nur für den C64 mit VICE (x64sc); nur dort sind sie gemessen.“ | ok (Mac, 2026-12-21) |
| 59 | Kasten **Bildschirm**: **Mehr** ▸ **Bildquelle** | Auswahl **VIC-II** (40 Spalten) und **VDC** (80 Spalten) | ok (Mac, 2026-12-21) |
| 60 | Rückblick und Takte | Laut Handbuch mit VICE ab 3.10 verfügbar, sonst gesperrt mit Grund. Beobachtung notieren (siehe „Nicht belegt“) | ok (Mac, 2026-12-21) |

## Teil H: Snapshot

Dieser Teil schreibt Dateien unter `graphics/snapshot/` im Projekt `jumprun` der Handtest-App.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 61 | Läuft das Programm: **Snapshot …** | Dialog mit „Der Snapshot geht nur, wenn das Programm angehalten ist.“ | ok (Mac, 2026-12-21) |
| 62 | Anhalten (Haltepunkt oder **Anhalten**), **Snapshot …** | Dialog öffnet | ok (Mac, 2026-12-21) |
| 63 | **Erkennen, was im Speicher liegt** | Modus, Bildschirmadresse, Zeichensatz (Adresse, ROM oder unbekannt, ggf. „mehrfarbig“), Zahl der Sprites, Hinweise darunter | ok (Mac, 2026-12-21) |
| 64 | Schalter **Sprites übernehmen**, **Tiles aus dem Bildschirm bilden**; liegt der Zeichensatz im ROM auch **Zeichensatz aus dem ROM holen** | Je nach Wahl entstehen Bildschirm (`.vcscreen`), Zeichensatz (`.vcchar`), Sprites (`.vcsprite`), Tileset (`_tiles.vctiles`) | ok (Mac, 2026-12-21) |
| 65 | Name `momentaufnahme` (nur Buchstaben, Ziffern, `_`, `-`), **Als Dateien sichern** | „Snapshot gespeichert: …“; Dateien liegen in `graphics/snapshot/`. Danach löschen | ok (Mac, 2026-12-21) |
| 66 | Bitmap-Modus erkennen (nicht in `jumprun`; nur wenn vorhanden) | Nicht möglich; Bitmap- und ANTIC-Modi (außer Modus 2) werden nicht gesichert | übersprungen (kein Bitmap-Modus in jumprun) |

## Teil I: Zeitlupe, aktuelle Zeile mitlaufen lassen (dev#158)

Mit VICE (x64sc), Projekt `jumprun`, Sitzung mit **F6** gestartet. Die Ansichten **Code** und **Code + Disassembly** stehen in der Werkzeugleiste.

| Nr | Schritt | Erwartet | Ist |
|---|---|---|---|
| 67 | Kasten **Bildschirm** ▸ **Mehr**, ohne „Live (Zeitlupe)“ | Neben „Live (Zeitlupe)“ steht der Schalter **Aktuelle Zeile mitlaufen lassen**, **an**, aber gesperrt; darunter „Gilt nur mit „Live (Zeitlupe)““ | ok (Mac, 2026-12-21) |
| 68 | **Live (Zeitlupe)** einschalten, Haltepunkte entfernen, **Weiter**, Ansicht **Code** | Die Maschine läuft; eine Zeile trägt einen **gestrichelten Rahmen** (ohne Balken links, ohne Pfeil, ohne Fläche); über dem Quelltext steht „Zeitlupe: Stichprobe, kein Halt“; die Marke springt von Bild zu Bild und flackert nicht | ok (Mac, 2026-12-21) |
| 69 | Ansicht **Code + Disassembly** | Im Disassembly trägt die erste Zeile (der Program Counter der Stichprobe) einen gestrichelten Rahmen; 18 Zeilen ab dort; Register bleiben leer | ok (Mac, 2026-12-21) |
| 70 | Marke mit einem echten Halt vergleichen: **Anhalten** | Die Stichprobe ist sofort weg; der Halt zeigt seine Zeile mit Balken und Pfeil, Register und Disassembly | ok (Mac, 2026-12-21) |
| 71 | **Weiter**, Schalter **Aktuelle Zeile mitlaufen lassen** ausschalten | Die Marke verschwindet, das Bild läuft weiter; Einschalten bringt sie zurück | ok (Mac, 2026-12-21) |
| 72 | Program Counter außerhalb des Quelltexts (ein Programm, das im KERNAL wartet, z. B. direkt nach dem Start) | Keine Zeile markiert; der Text nennt „Zeitlupe: $xxxx ohne Quelltextzeile“ | ok (Mac, 2026-12-21) |
| 73 | Tempo: Zeitlupe mit und ohne Schalter jeweils 10 Sekunden laufen lassen, Eindruck des Tempos vergleichen | Kein spürbarer Unterschied (gemessen: Stichprobe rund 0,2 ms im Stillstand) | ok (Mac, 2026-12-21) |
| 74 | BASIC-Projekt (`#basic`, C64), Debuggen, **Live (Zeitlupe)** | Der Schalter **Aktuelle Zeile mitlaufen lassen** ist gesperrt, Grund: Im BASIC-Debugger gibt es diese Zeile nicht | ok (Mac, 2026-12-21) |
| 75 | Dark, Hell, Hoher Kontrast | Die gestrichelte Marke ist in allen drei Darstellungen gut zu sehen | ok (Mac, 2026-12-21) |

## Nicht belegt, bitte klären

- **„`data`-Messwerte“ aus dem Auftrag:** Welche Datei damit gemeint ist, ist nicht klar. Als Messbelege habe ich die Kopfkommentare in `crates/vc-emu/src/cpuverlauf.rs` (Befehl 0x86, ab VICE 3.10) und `bildgeo.rs` (Strahl, PAL x64sc 3.10) benutzt. `docs/messwerte-e0.md` betrifft nur die Oberfläche (Rundlauf, Start), nicht VICE.
- **Schritt 24, 27, 30:** Ergebnis aus dem Handbuch abgeleitet (I-Flag beim Interrupt-Eintritt, Trefferzählung mit Ignorieren, Zeile bei Rasterhalt), nicht gemessen. Weicht das Verhalten ab, ist zu klären, ob Soll oder Doku falsch ist.
- **Rückblick und Takte auf dem C128 (Schritt 60):** Das Handbuch sagt „VICE ab 3.10“, die Messung (`cpuverlauf.rs`) nennt nur 3.10 allgemein. Ob es für `x128` gemessen ist, steht nirgends.
- **Datenhaltepunkt Lesen und Zugriff:** Das Handbuch beschreibt sie als „mit VICE ja“; ein Prüfschritt mit erwartetem Halt (z. B. Lesen von `$D012`) ist nirgends belegt.
- **Tastatur auf dem Mac:** F10 und F11 sind vom System belegt; Menü, Palette und Hinweise zeigen dort ⌘⌥O, ⌘⌥I, ⌘⌥U. Ob ⌘⌥R für den Rückblick (laut Handbuch **Cmd/Strg+Alt+R**) mit einer Systembelegung kollidiert, ist nicht beschrieben.
- **Windows und Linux:** Alle Rasterwerte sind nur am Mac gemessen.
- **MEGA65 und Atari im Debugger:** In dieser Liste nicht geprüft (kein Gerät; Tests am echten MEGA65 nur auf ausdrückliches Wort). Xemu: Debuggen nicht unter macOS (Handbuch).
