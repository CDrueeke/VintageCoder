---
id: debugger
titel: Der Debugger
reihenfolge: 9
stufe: Fortgeschritten
zeit: 30 Minuten
siehe_auch: [bauen-starten, editor, tests, systeme]
referenz: [debugger, breakpoints, memmap, registers]
teil: Teil III: Prüfen
---

# Der Debugger

**Ziel:** Du lernst, ein Programm im Emulator anzuhalten, Schritt für Schritt auszuführen und dabei zu beobachten, was in den Registern und im Speicher passiert. So findest du Fehler, die man im Quelltext nicht sieht.

Dieses Kapitel gehört zur Stufe „Fortgeschritten“: Es setzt voraus, dass du für ein erstes Assemblerprogramm den Build starten und es ausführen kannst (siehe [Assembler für Einsteiger](kapitel:assembler) und [Build und Starten](kapitel:bauen-starten)). Was ein Register oder ein Flag ist, steht im Glossar am Ende des Anwenderhandbuchs.

Programme in BASIC V2 auf dem C64 zeigt der Debugger in ihrer eigenen Sprache; das steht im Kapitel [BASIC debuggen](kapitel:basic-debugger).

## Das brauchst du

- Ein geöffnetes Projekt, dessen Build fehlerfrei durchläuft.
- Einen Emulator für dein Zielsystem. Für C64, C128, Plus/4 und VC-20 ist das VICE, für den Atari 8-Bit atari800, für den MEGA65 Xemu (zur Einrichtung siehe [Willkommen](kapitel:willkommen) und [Zielsysteme im Vergleich](kapitel:systeme)).
- Das Übungsprogramm unten. Du kannst auch das fertige Beispiel `examples/c64/hello` benutzen; die Schritte sind dieselben.

## Das Übungsprogramm

Lege ein neues C64-Projekt mit dem Namen `farbwechsel` an (siehe [Dein erstes Projekt](kapitel:erstes-projekt)) und ersetze den Inhalt der Quelldatei durch dieses Programm. Es schaltet in einer Endlosschleife die Rahmenfarbe weiter:

```asm
; Rahmenfarbe weiterschalten – kleines Übungsprogramm für Debugger und Tests (C64)
.target c64
.cpu 6510 { illegals = deny }
.const BORDER  = $d020
.const ZAEHLER = $fb            ; Zeropage: wie oft schon weitergeschaltet

.org $0801
.basicstub start

start:  lda #0
        sta ZAEHLER
schleife:
        jsr naechste_farbe
        jmp schleife

; erhöht den Zähler und zeigt dessen unteres Nibble als Rahmenfarbe
naechste_farbe:
        inc ZAEHLER
        lda ZAEHLER
        and #15
        sta BORDER
        rts
```

Das Programm ist absichtlich ohne Rastersynchronisation geschrieben, es läuft also so schnell, wie die CPU kann. Starte den Build mit **F7** (Projekt ▸ Build starten); es entstehen 34 Bytes. Zeilennummern in diesem Kapitel beziehen sich auf genau diesen Quelltext: `inc ZAEHLER` steht in Zeile 18, `sta BORDER` in Zeile 21, `jsr naechste_farbe` in Zeile 13.

> **Kürzel:** **F6** startet die Debug-Sitzung, **F10** führt den nächsten Befehl aus. Auf dem Mac sind F10 und F11 Systemtasten; dort gelten für die Schritte (⌘ ist Cmd, ⌥ ist Alt) **⌘⌥O** (über), **⌘⌥I** (hinein) und **⌘⌥U** (hinaus).

## Überblick: Der Bereich Debug

Der Debugger hat in VintageCoder einen **eigenen Hauptbereich**: **Debug** in der Hauptreihe oben (neben Projekt, Code, Grafik, Musik und Daten). Ohne laufende Sitzung zeigt er die Karte **Keine Debug-Sitzung** mit dem Knopf **Debuggen starten**. Während einer Sitzung steht in der Statusleiste unten ein Eintrag (zum Beispiel „Debug: angehalten bei $0817“); ein Klick darauf bringt dich zurück in den Bereich Debug.

So startest du eine Sitzung:

1. Drücke **F6** (oder wähle **Projekt ▸ Startprogramm debuggen**, oder klicke im Bereich Debug auf **Debuggen starten**).
2. VintageCoder startet den Build des Projekts und dann den Emulator. Das Programm **läuft sofort los** und hält an, sobald es einen Haltepunkt erreicht oder du **Anhalten** drückst. Setze also vorher einen Haltepunkt, wenn du am Anfang stehen bleiben willst.
3. Die Oberfläche wechselt von selbst in den Bereich **Debug**. In der Kopfzeile ersetzt der Knopf **Beenden** (**Umschalt+F5**) jetzt **Starten**: Er beendet die Debug-Sitzung.

Mit **Alt+Umschalt+F6** (Menü **Projekt ▸ Aktive Datei ▸ Aktive Datei debuggen**) debuggst du statt des Startprogramms die Datei, die gerade im Editor aktiv ist. Ist der letzte Build fehlgeschlagen, steht im Bereich Debug der Hinweis „Der letzte Build ist fehlgeschlagen. Erst die Fehler beheben.“ Dann schau in den Reiter **Probleme**.

> **Info:** Kann das gewählte Startziel nicht debuggen (zum Beispiel Denise, Altirra oder ein MEGA65 nur über Ethernet), sind der Knopf **Debuggen** in der Kopfzeile, **F6** und **Debuggen starten** ausgegraut; das Startziel-Menü zeigt solche Ziele mit „kein Debuggen“. Im Bereich Debug steht dann der Grund, etwa „Mit dem Startziel „…“ kannst du nicht debuggen. Wähle in der Kopfzeile ein anderes Startziel.“ VintageCoder startet nie still ein anderes Ziel. Welches Gerät was kann, steht unten in den Tabellen.

![Der Bereich Debug bei angehaltenem Programm. Oben in der Kopfzeile die Lauf-Gruppe: Build und Starten sind blass, Beenden ist rot hervorgehoben. Darunter der Titel „jumprun.asm · Angehalten bei $0AAE“ mit den Knöpfen „Snapshot …“ und „Debuggen beenden“, dann die Debug-Leiste mit Weiter, Anhalten, Beenden, Über, Hinein, Hinaus, Rückblick, den Ansichten Code, Code + Disassembly, Bild und Takte und rechts dem Schalter Namen. Links stehen Aufrufkette, Haltepunkte und Beobachten, in der Mitte der Quelltext hal_c64.asm mit hervorgehobener Zeile 161 und darunter die Ablage mit dem Speicher, rechts die Kästen Bildschirm, Takte und CPU.](bild:debug-ueberblick "Der Bereich Debug mit Lauf-Gruppe, Debug-Leiste, Aufrufkette, Quelltext, Speicher und den Kästen Bildschirm, Takte und CPU.")

### Wie die Ansicht aufgebaut ist

Die Debug-Ansicht hat denselben Rahmen wie die anderen Bereiche von VintageCoder. Von oben nach unten:

- **Kopfzeile:** Name der Ansicht und Zustand der Sitzung („Angehalten bei $0817“, „Läuft“), rechts **Snapshot …**, **Debuggen beenden** und der Knopf **In eigenem Fenster öffnen** (siehe unten). In einem schmalen Fenster weicht **Snapshot …** zuerst in das Menü „⋯“; **Debuggen beenden** bleibt immer sichtbar.
- **Werkzeugleiste:** Gruppen **Lauf** (Weiter, Anhalten, Beenden), **Schritte** (Über, Hinein, Hinaus, Rückblick) und **Ansicht** (**Code**, **Code + Disassembly**, **Bild**, **Takte**). Rechts stehen der Schalter **Namen** („Namen statt Zahlen“) und der Name des Emulators, mit dem die Sitzung läuft. Die wichtigen Knöpfe tragen Symbol und Namen, bei viel Platz auch das Kürzel; wird es eng, verschwinden zuerst die Kürzel, dann die Namen (am längsten bleibt **Weiter**). Gefüllt ist höchstens ein Knopf: **Weiter**, solange das Programm angehalten ist, **Anhalten**, solange es läuft. Fährst du mit der Maus über einen Knopf, erscheint der Name samt Taste. Ist ein Knopf grau, nennt sein Hinweis den Grund.
- **Links:** die **Aufrufkette**, die **Haltepunkte** und das **Beobachten**.
- **In der Mitte:** der **Quelltext** als Hauptansicht, auf Wunsch mit der **Disassembly** daneben. Darunter liegt die **Ablage** mit den Reitern **Speicher** und **Stack** (und, solange der Rückblick an ist, **Verlauf**). Der Pfeil in ihrer Kopfzeile klappt sie zu und auf; bei geringer Fensterhöhe ist sie zunächst zugeklappt.
- **Rechts:** die Seitenspalte mit den Kästen **Bildschirm**, **Takte**, **CPU** (Register, Flags und Stack) und **Chips**, bei Bedarf auch **Zugriffe** und **CPU damals**.
- **Fußzeile:** Stelle und Zustand der Sitzung.

In einem mittelbreiten Fenster steht die linke Spalte hinter einem Knopf in der Kopfzeile, in einem schmalen auch die rechte; was du aufklappst, liegt über der Fläche, und Esc klappt es wieder zu. Das Panel **Maschine** (**Cmd/Strg+Alt+B**) zeigt in einer Sitzung ebenfalls die Register und Flags sowie das Bild des Emulators in klein; die ganze Ansicht hast du im Bereich Debug.

> **Info:** Während der Emulator läuft, zeigen Register, Disassembly und Speicher nichts an: Der Zustand der Maschine ist nur im angehaltenen Zustand lesbar. Du siehst dann den Hinweis „Das Programm läuft. Anhalten zeigt Register, Disassembler und Speicher.“ Eine Ausnahme ist die Ultimate (unten): Sie liefert Speicher auch bei laufendem Programm.

### Was der Emulator kann

Nicht jeder Emulator kann alles. Die Übersicht:

| Emulator | Register | Einzelschritt | Haltepunkte | Datenhaltepunkte |
|---|---|---|---|---|
| VICE (C64, C128, Plus/4, VC-20) | ja | ja | mehrere | ja |
| Fujisan (Atari 8-Bit, nur `.xex`) | ja | ja | mehrere | nein |
| atari800 (Atari 8-Bit) | ja | ja | nur einer zugleich | nein |
| MEGA65 (Xemu oder Hardware über USB) | ja | ja | einer | nur als langsame Schreib-Beobachtung per Einzelschritt |
| Ultimate 64 / II+ (Netzwerk) | nein | nein | nein | nein |

Bei der Ultimate zeigt der Bereich Debug **Speicher**, **Beobachten** (ohne Register) und **Chips** und kann pausieren und fortsetzen; alles andere steht als „Nicht verfügbar“ da, ändern lässt sich der Speicher nicht. Gelesen wird beim Start, nach Eingaben und mit **Aktualisieren**. Das Lesen von `$D01E`, `$D01F`, `$DC0D` und `$DD0D` löscht dort anstehende Meldungen; die Chip-Fenster lassen diese Register aus. Beim Atari wählt der Debugger Fujisan, wenn es gefunden wird (Karte **Fujisan** unter Einstellungen ▸ Ziele und Hardware), sonst atari800. atari800 lässt sich nicht per Knopf anhalten: Dort drückst du **F8 im Emulatorfenster** oder setzt vorher einen Haltepunkt. Kann der Emulator einen Einzelschritt gerade nicht, steht der Grund als Hinweis unter der Werkzeugleiste. Rechts oben in der Werkzeugleiste steht der Name des Emulators, mit dem die Sitzung läuft.

### Was wo geht
Welche Funktion welcher Emulator und welches Gerät bietet. „–“ heißt: gibt es dort nicht.

| Emulator / Gerät | Starten (F5) | Weitere Disketten | Debuggen (F6) | Register, Schritt | Haltepunkte | Datenhaltepunkte | Bild im Bereich Debug |
|---|---|---|---|---|---|---|---|
| VICE (C64, C128, Plus/4, C16, VC-20) | ja | ja | ja | ja | mehrere | ja | ja |
| atari800 | ja | ja | ja | ja | einer | – | – |
| Denise (C64, nur Starten; F6 nimmt VICE) | ja | ja | – | – | – | – | – |
| Fujisan (Debugger für `.xex`) | – | – | ja | ja | mehrere | – | ja |
| Altirra (nur Windows) | ja, nur das Programm | – | – | – | – | – | – |
| Xemu (MEGA65) | ja, nur das Programm | – | ja (nicht unter macOS) | ja | einer | Schreib-Beobachtung, langsam | – |
| MEGA65 am Gerät über USB | ja, nur das Programm | – | ja | ja | einer | Schreib-Beobachtung, langsam | – |
| MEGA65 am Gerät über Ethernet | ja | ja (Startdiskette D81, auf die SD-Karte) | – (nimmt USB, wenn eingetragen) | – | – | – | – |
| Ultimate 64 / II+ (Netzwerk) | ja (`.prg`) | – | nur Speicher, Anhalten, Fortsetzen | – | – | – | – |

Die Zeilen stützen sich auf [Build und Starten](hilfe:build), [Disketten](hilfe:disks), [Debugger](hilfe:debugger) und [MEGA65 am Gerät](hilfe:mega65-hardware). Altirra, Xemu und die Ultimate sind nicht in jeder Kombination am Gerät geprüft; maßgeblich ist, was die Meldung beim Start sagt. Wie du die Geräte einrichtest, steht im Kapitel [Echte Hardware](kapitel:hardware); USB zum MEGA65 braucht einen verbauten JTAG-Adapter (z. B. Trenz TE0790-03).

## Haltepunkte

Ein **Haltepunkt** sagt dem Emulator: „Halte an, bevor du diese Zeile ausführst.“

### Haltepunkt auf eine Zeile

1. Wechsle in den Bereich **Code** und **klicke in den Rand links neben der Zeilennummer** von Zeile 18 (`inc ZAEHLER`). Dort erscheint ein roter Punkt. Oder setze den Cursor in die Zeile und drücke **F9** (Menü **Bearbeiten ▸ Haltepunkt umschalten**).
2. Ein zweiter Klick (oder **F9**) entfernt den Haltepunkt wieder.
3. Drücke **F6**. Das Programm startet und hält an, sobald es Zeile 18 erreicht. In der Kopfzeile steht dann zum Beispiel „Angehalten bei $0817“, in der Fußzeile die Quellzeile.

![Der Editor mit jumprun.asm im Bereich Code: links an Zeile 69 (start: jsr hal_init) ein roter Haltepunkt-Punkt, die Zeile ist hervorgehoben. In der Kopfzeile stehen Build, Starten und Debuggen (F7, F5, F6).](bild:debug-haltepunkt-gutter "Der rote Punkt links neben der Zeilennummer ist ein Haltepunkt.")

> **Info:** Haltepunkte im Editor kannst du schon vor dem Start setzen. VintageCoder ordnet sie über die Zeilenzuordnung des letzten Builds einer Adresse zu. Hast du den Quelltext seit dem Build geändert, starte den Build neu (F7 oder einfach F6, das startet den Build mit).

In der **Quelltext-Ansicht** des Debuggers setzt ein Klick auf die Zeilennummer ebenfalls einen Haltepunkt, in der **Disassembly** der runde Knopf vor einer Zeile (siehe unten). Haltepunkte aus dem Editor und aus dem Debugger sind dieselben: Setzt oder löschst du einen an einer Stelle, ist er an der anderen auch gesetzt oder weg. Das gilt auch, wenn der Editor im Code-Fenster steht (siehe unten, „Der Debugger im eigenen Fenster“).

> **Info:** **Nur in dieser Sitzung:** Gehört die Datei nicht zum Projekt (etwa eine Datei, die du nur zum Nachsehen geöffnet hast), gilt ein Haltepunkt darin nur für die laufende Sitzung. In der Liste steht bei ihm „Nur in dieser Sitzung“, an der Zeilennummer in der Quelltext-Ansicht eine gestrichelte Unterstreichung. VintageCoder merkt ihn nicht: Mit dem Ende der Sitzung ist er weg.

Die Liste **Haltepunkte** links im Bereich Debug zeigt alle Punkte der Sitzung: die Art (Ausführen, Lesen, Schreiben, Zugriff oder Rasterzeile), die Adresse oder den Adressbereich, eine Bedingung (`if …`), darunter, falls eingestellt, **Ignorieren 3** (so viele Treffer werden übergangen) und **Treffer 2** (so oft wurde der Punkt bisher erreicht, übergangene Male mitgezählt; bei **Zugriff** zählen Lesen und Schreiben einzeln, ein `inc` also zweimal). Die Trefferzahl steht nur da, wo sie nachgewiesen stimmt: mit VICE und atari800. Bei Fujisan und beim MEGA65 fehlt sie, ebenso bei einem Punkt, den atari800 (nur ein Ausführungs-Haltepunkt) durch einen neueren verdrängt hat. Änderst du Bedingung oder Ignorieren eines Punkts, zählt er neu. Das **✕** am Zeilenende löscht den Punkt. Haltepunkte aus dem Editor stehen ebenfalls in der Liste, blass und mit dem Zusatz **Editor** und `datei:zeile`. Gibt es keine, steht dort „Keine Haltepunkte. Ein Klick links neben eine Zeile setzt einen.“

### Haltepunkte von Hand anlegen: Adresse, Bedingung, Datenzugriff

Unter der Liste liegt ein kleines Formular für Haltepunkte, die du nicht über eine Quelltextzeile setzen willst:

1. Klicke in der Kopfzeile der Liste auf das Plus (**Haltepunkt anlegen**) und wähle die **Art des Punkts**: **Ausführen**, **Lesen**, **Schreiben**, **Zugriff** oder **Rasterzeile** (siehe unten). Die drei Datenarten sind **Datenhaltepunkte** (der Emulator hält an, wenn auf eine Speicherstelle zugegriffen wird) und nur wählbar, wenn der Emulator das kann: mit VICE, beim MEGA65 nur **Schreiben** (sehr langsam).
2. Gib die **Adresse** ein, zum Beispiel `$D020` oder `0x0400`, oder den Namen eines Symbols aus deinem Programm wie `start`. Zahlen gelten immer als hexadezimal, auch ohne `$`. Heißt ein Symbol wie eine Hexzahl (etwa `add`), gewinnt das Symbol; mit `$add` meinst du die Adresse. Bei einer ungültigen Eingabe nennt eine Meldung Beispiele.
3. Bei Datenhaltepunkten kommt das Feld **Ende (bei Bereich)** dazu. Lässt du es leer, gilt der Punkt für die eine Adresse; sonst für den Bereich von Adresse bis Ende.
4. Bei **Bedingung** schreibst du optional einen Ausdruck, zum Beispiel `a == 5`. Der Punkt hält dann nur an, wenn der Ausdruck stimmt. Die Schreibweise steht unten im Abschnitt „Beobachten“.
5. Bei **Ignorieren** gibst du an, wie viele Treffer übersprungen werden, bevor der Punkt anhält.
6. Klicke auf **Hinzufügen**.

> **Info:** Eine **Schreib-Beobachtung** legst du hier an, im Abschnitt **Haltepunkte** mit der Art **Schreiben**, nicht im Abschnitt **Beobachten** (der zeigt nur Ausdrücke). Beim MEGA65 geht das über USB (Hardware und Xemu): Der Debugger führt das Programm im Einzelschritt aus und hält an dem Befehl an, der den Wert an der Adresse **ändert**; schreibt ein Befehl denselben Wert noch einmal, hält er nicht an. Das ist langsamer als ein Datenhaltepunkt in VICE. Ein Beispiel: Adresse `$D020` (Rahmenfarbe), Art **Schreiben**, **Hinzufügen**, dann **F6**.

![Die linke Spalte des Bereichs Debug: unter Haltepunkte ein bedingter Haltepunkt der Art Ausführen (programmtest.asm:47, start) mit der Bedingung if ($fb) == 9 und „Treffer 0“, darunter das aufgeklappte Formular mit Art, Adresse, Bedingung, Ignorieren und dem Knopf Hinzufügen; darüber die Aufrufkette, darunter Beobachten.](bild:debug-bedingung "Ein bedingter Haltepunkt in der linken Spalte, darunter das Formular.")

Stimmt etwas mit einer Bedingung nicht, zeigt eine rote Meldung unter der Liste den Fehler. Die Ausdrücke selbst kennst du auch aus dem Kapitel [Automatisch testen](kapitel:tests).

### Haltepunkt auf eine Rasterzeile

Mit der Art **Rasterzeile** hält das Programm in einer bestimmten Zeile des Bildes an, zum Beispiel um einen Rasterinterrupt zu prüfen. Du kannst sie über das Formular wählen oder mit dem Befehl **Debuggen: Haltepunkt auf Rasterzeile …** (Befehlspalette, Menü **Projekt ▸ Debuggen**).

1. Wähle die Art **Rasterzeile**. Statt der Adresse erscheinen zwei Zahlenfelder: **Rasterzeile** und, wenn du willst, **Ab Zyklus**. Die Obergrenzen nennt das Formular, sie hängen von der Videonorm ab (bei PAL zum Beispiel Zeile 0 bis 311).
2. Klicke auf **Hinzufügen**. Der Eintrag in der Liste heißt „RASTERZEILE · Zeile 100“ (mit Zyklus: „… ab Zyklus 30“). Es gibt höchstens einen; ein neuer ersetzt den alten.

Der Punkt hält **einmal je Bild**. Er hält aber nicht auf den Takt genau, sondern am ersten Befehl, der in dieser Zeile (bei einem Zyklus: ab diesem Zyklus) läuft, denn VICE prüft die Rasterzeile nur nach jedem Befehl. Das sagt auch das Formular.

> **Wichtig:** Die Rasterzeile ist nur für den **C64 mit VICE (x64sc) ab Version 3.10** gemessen. Mit einem älteren VICE, anderen Rechnern (C128, Plus/4, VC-20) und allen anderen Geräten ist die Art gesperrt; das Formular zeigt statt der Felder einen Hinweis mit dem Grund (bei einem zu alten VICE „Braucht VICE 3.10 oder neuer (gefunden: 3.8).“). Ein VICE 3.9 stürzt bei Bedingungshaltepunkten ab, darum liegt die Grenze bei 3.10. Ist die VICE-Version nicht zu ermitteln, bleibt die Art wählbar, mit einem Hinweis. Gemessen ist das mit VICE 3.10 unter macOS; Linux und Windows sind nicht geprüft.

## Einzelschritt

Ist das Programm angehalten, steuerst du es mit den Knöpfen der Werkzeugleiste oder mit den Tasten. Die Knöpfe tragen Symbol und Namen (in schmalen Fenstern nur das Symbol); fährst du mit der Maus darüber, erscheinen der Name und die Taste. Alle Befehle stehen auch im Menü **Projekt ▸ Debuggen** und in der Befehlspalette (**Cmd/Strg+K**). Sie wirken aus jedem Fenster, auch wenn der Debugger oder der Editor in einem eigenen Fenster steht:

| Name (Knopf und Menü) | Taste | Was passiert |
|---|---|---|
| **Debuggen: Weiter** | Alt+F5 | läuft bis zum nächsten Haltepunkt |
| **Debuggen: Schritt hinein** | F11 (Mac: ⌘⌥I) | führt genau einen Befehl aus; ein `JSR` springt *hinein* in das Unterprogramm |
| **Debuggen: Schritt über** | F10 (Mac: ⌘⌥O) | führt einen Befehl aus; ein `JSR` läuft *ganz durch* und hält dahinter an |
| **Debuggen: Schritt hinaus** | Umschalt+F11 (Mac: ⌘⌥U) | läuft bis zum Rücksprung (`RTS` oder `RTI`) des aktuellen Unterprogramms |
| **Debuggen: Anhalten** | Alt+F6 | hält den laufenden Emulator an (bei atari800: F8 im Emulatorfenster) |
| **Debuggen beenden** | Umschalt+F5 | beendet die Debug-Sitzung |
| **Debuggen: Bis hierher ausführen** | keine | läuft bis zur Zeile, in der im Editor der Cursor steht |
| **Debuggen: Rückblick auf die letzten Befehle** | Cmd/Strg+Alt+R | zeigt die letzten Befehle vor dem Halt (siehe „Rückblick“) |

> **Info:** Schritt über, hinein und hinaus wirken nur, wenn das Programm angehalten ist; sonst sind die Knöpfe grau. **Anhalten** ist nur wählbar, solange das Programm läuft. Auf dem Mac sind F10, F11 und Umschalt+F11 vom System belegt; dort stehen in Menü, Palette und Hinweisen die Kürzel mit Cmd+Alt.

**Probiere es aus.** Entferne vorher alle Haltepunkte und setze einen auf Zeile 13 (`jsr naechste_farbe`), bevor du die Sitzung startest:

1. Drücke **F6**. Das Programm hält in Zeile 13 an.
2. Drücke **F11** (Schritt hinein; auf dem Mac **⌘⌥I**, so auch bei den folgenden Schritten). Du bist *in* `naechste_farbe` gelandet, auf `inc ZAEHLER` (Zeile 18).
3. Drücke noch viermal **F11**: `inc`, `lda`, `and` und `sta` werden ausgeführt, dann steht der Program Counter auf dem `rts`. Beobachte nach jedem Schritt die Register (siehe unten).
4. Drücke **Umschalt+F11** (Schritt hinaus). Das `rts` wird ausgeführt, und das Programm hält hinter dem Aufruf an, in Zeile 14 (`jmp schleife`).
5. Drücke **F10** (Schritt über) zweimal. Jetzt hält der Debugger in Zeile 13 wieder an, dann steht er hinter dem `jsr`. **Schritt über** hat das ganze Unterprogramm in einem Rutsch ausgeführt.

**Schritt hinaus** zählt mit: Aufrufe innerhalb des Unterprogramms werden übersprungen, sonst führt VintageCoder Einzelschritte aus. Nach zehn Sekunden ohne Rücksprung bricht es mit einer Meldung ab. Setze dann einen Haltepunkt direkt am Rücksprung.

> **Tipp:** Willst du nur bis zu einer bestimmten Stelle laufen, ohne einen dauerhaften Haltepunkt zu setzen: Setze im Editor den Cursor in die Zeile und wähle **Projekt ▸ Debuggen ▸ Debuggen: Bis hierher ausführen**. Das ist ein einmaliger Haltepunkt, der nach dem nächsten Halt verschwindet. Steht der Cursor in keiner Quelldatei, kommt der Hinweis „Cursor in eine Quelldatei setzen, dann „Bis hierher ausführen“.“

## Der Quelltext und die Disassembly

Die Hauptansicht in der Mitte ist dein **Quelltext**, nicht der Maschinencode: Du siehst die Datei, in der das Programm gerade steht, mit Zeilennummern und der Färbung des Editors. Mit der Gruppe **Ansicht** in der Werkzeugleiste wählst du, was du siehst:

- **Code:** nur der Quelltext.
- **Code + Disassembly:** der Quelltext mit der Disassembly daneben.
- **Bild** und **Takte** ersetzen die Fläche durch das Bild des Emulators bzw. die Taktzahlen (siehe unten); **Esc** führt zurück.

Hat eine Stelle keinen Quelltext (zum Beispiel im ROM), zeigt die Ansicht die Disassembly allein und sagt es.

Praktisch am Quelltext:

- Die Zeile, an der das Programm steht, ist hervorgehoben und trägt einen Pfeil zwischen Nummer und Code. Der Zeiger ist die Zeile des **nächsten** Befehls, der noch nicht ausgeführt ist.
- Ein Klick auf die **Zeilennummer** setzt einen Haltepunkt (eine rote Kapsel hinter der Nummer), ein zweiter löscht ihn. Ein Klick in die Zeile wählt sie; die Disassembly daneben zeigt dieselbe Stelle.
- **Im Editor öffnen** (über dem Quelltext) springt an dieselbe Zeile im Editor.
- **Werte an der Zeile:** Rechts in der Zeile erscheinen kleine Anzeigen. Nach einem eigenen Schritt zeigt die Zeile, was der Befehl bewirkt hat, zum Beispiel `A = $1B`, `Z = 1` oder bei einem Sprungbefehl `Z=1 → springt`. An der Zeile, an der das Programm steht, zeigt eine gestrichelte **Vorschau**, was der Befehl tun wird: bei einer Verzweigung, ob sie springt oder nicht, bei `sta`, `stx` und `sty` den Wert, der geschrieben wird. Die Vorschau rechnet nur mit Registern und Flags; für Ladebefehle gibt es keine. Ein geänderter Wert ist hervorgehoben. Diese **Schrittwerte** gehören zur Sitzung und enden mit ihr.
- Mit dem Schalter **Namen** („Namen statt Zahlen“) rechts in der Werkzeugleiste zeigt die Disassembly statt Adressen die Namen deiner Labels und Konstanten, wo es sie gibt.

![Die schmale Disassembly als Liste: je Zeile Adresse, Befehl und rechts die Zeile im Quelltext. Die Zeile bei $081B (jmp back, Quellzeile 55) ist hervorgehoben; dazwischen stehen Labels wie back:, irq_handler:, next_color: und clear_text: als Überschriften.](bild:debug-disassembler "Die Disassembly neben dem Quelltext: Adresse, Befehl und Quellzeile; Labels als Überschriften.")

Die **Disassembly** zeigt den **Maschinencode ab dem Program Counter**, so wie die CPU ihn sieht: Haltepunkt-Knopf, Adresse, Bytes, Befehl und rechts die Zahl der Zyklen (ein `+` dahinter heißt: unter Umständen ein Zyklus mehr). Steht die Disassembly neben dem Quelltext (**Code + Disassembly**), ist sie schmal: Dann entfallen Bytes und Zyklen, und rechts steht die Zeile im Quelltext (so wie im Bild unten). Dazu:

- Rechts in der Zeile des PC steht der Link `datei:zeile`; ein Klick springt im Quelltext an diese Zeile.
- Der **runde Knopf** am linken Rand jeder Zeile ist ein Haltepunkt für die Adresse dieser Zeile: Ein Klick setzt ihn (er wird rot), ein zweiter entfernt ihn.
- Stehen Labels aus deinem Quelltext an einer Adresse, siehst du sie vor dem Befehl (`next_color:`).
- Befehle, die gar nicht zum offiziellen Befehlssatz gehören, sind farbig abgesetzt.

### Die Aufrufkette

Links oben in der Liste steht die **Aufrufkette**: die Unterprogramme, in denen das Programm gerade steckt, die oberste Ebene (0) ist die Stelle des Halts. Ein Klick auf eine Ebene zeigt in der Quelltext-Ansicht die Zeile des Aufrufs dort, markiert „kommt hierher zurück“; **Zurück zum PC** kehrt zum Halt zurück. VintageCoder errät die Kette aus den Rücksprungadressen auf dem Stack: Vor dem Ziel muss ein `JSR` stehen. Ein selbst abgelegter Wert (`PHA`) oder eine Sprungtabelle mit `RTS` erscheint deshalb nicht als Aufruf. Hat das Gerät keinen Stackpointer, steht dort „Aufrufkette – nicht verfügbar“.

## Die Register

Der Kasten **CPU** in der rechten Seitenspalte zeigt den Zustand der CPU; ob die Sitzung angehalten ist oder läuft, steht in der Kopfzeile. Solange das Programm läuft, steht dort „Das Programm läuft. Anhalten zeigt Register, Disassembler und Speicher.“

![Der Kasten CPU in der Seitenspalte: PC $081B, A $1B, X $00, Y $00 und SP $F6, darunter die Flag-Leiste n, v, -, b, d, i, z, c mit hervorgehobenen Flags b und i, eine Zeile mit Rohwerten und der Stack von $01F7 bis $01FD.](bild:debug-register "Der Kasten CPU mit Registern, Flags und Stack.")

- **PC**: Adresse des nächsten Befehls (der noch *nicht* ausgeführt ist).
- **A**, **X**, **Y**: die Rechenregister.
- **SP**: der Stackpointer (der Stack liegt auf Seite 1, also ab `$0100`).
- Die **Flags** N V B D I Z C als Leiste aus Kästchen. Ein Flag, das gesetzt ist, ist hervorgehoben. Die Leiste ist reine Anzeige; ein Klick ändert nichts im Emulator.
- Jedes Register steht als Hexwert in einem Feld. Hat sich ein Wert beim letzten Schritt verändert, ist sein Feld hervorgehoben; ein geändertes Flag ist umrandet.
- Bei manchen Emulatoren kommen weitere Werte dazu, zum Beispiel die Rasterposition (bei VICE).

Darunter zeigt der **Stack** die Bytes, die auf dem Stack liegen, jeweils mit ihrer Adresse (unten steht `$01FF`, oben der zuletzt abgelegte Wert). Ist er leer, steht dort „Stack leer“. Ausführlicher ist der Reiter **Stack** in der Ablage (siehe „Der Speicher und der Stack“).

### Die Chips

In der rechten Seitenspalte steht der Kasten **Chips**. Für dein Zielsystem listet er die Bausteine (zum Beispiel der Videochip oder der Soundchip) als Kontrollkästchen. Hakst du einen an, erscheint darunter ein Fenster mit den **Registern dieses Chips**: Adresse, Name und aktueller Wert (`$..`). Fährst du mit der Maus über ein Register, siehst du seine Beschreibung. Die Werte aktualisieren sich bei jedem Halt; während das Programm läuft, stehen die zuletzt gelesenen Werte da. Hat dein Zielsystem keine Chipbeschreibung, steht dort „Für dieses Zielsystem gibt es keine Chipbeschreibung.“

## Der Speicher und der Stack

Unter dem Quelltext liegt die **Ablage** mit den Reitern **Speicher** und **Stack**. Der Pfeil in ihrer Kopfzeile klappt sie zu und auf. Unter 700 Pixeln Fensterhöhe (der Oberflächen-Zoom zählt mit) ist sie zunächst zugeklappt, damit der Quelltext Platz hat; klappst du sie selbst auf oder zu, gilt deine Wahl bis zum Ende des Programms.

Der Reiter **Speicher** zeigt den Arbeitsspeicher des Rechners. Die Kopfzeile nennt die Anfangsadresse. Jede Zeile hat die Adresse, 16 Bytes in Hex und rechts dieselben Bytes als Zeichen.

![Die Ablage unter dem Quelltext mit den Reitern „Speicher“ (gewählt) und „Stack“ und der Adresse $0400, rechts der Schalter „Folgen“, das Feld „Adresse oder Symbol“ und der Knopf „Anzeigen“. Darunter ein Hexdump von 0400 bis 0480 mit 16 Bytes je Zeile, alle 20 (Leerzeichen).](bild:debug-speicher "Die Ablage mit dem Reiter Speicher: je Zeile die Adresse und 16 Bytes in Hex.")

1. Gib im Feld **Adresse oder Symbol** eine Hex-Zahl ein, zum Beispiel `00FB`, oder einen Namen aus deinem Programm (`ZAEHLER`), und drücke Enter (oder klicke auf **Anzeigen**).
2. Führe einen Schritt aus oder drücke **Weiter** bis zum nächsten Halt: Bytes, die sich *seit dem vorherigen Halt* geändert haben, sind farbig und fett. So siehst du auf einen Blick, was dein Programm verändert hat.

Der Schalter **Folgen** lässt den Speicher **den Zugriffen folgen**: Er springt zu der Adresse, die der nächste Befehl liest oder schreibt (darüber steht zum Beispiel „nächster Zugriff: schreibt $D020“), und hebt das Byte hervor. Gibst du selbst eine Adresse ein, schaltet sich **Folgen** aus. Aus den Registern lassen sich Zugriffe berechnen; bei Geräten ohne Register ist **Folgen** gesperrt. Zeigerzugriffe wie `lda ($fb),y` werden über den Zeiger aufgelöst.

Im Kasten **Zugriffe** in der Seitenspalte merkt sich VintageCoder die Speicherzugriffe deiner eigenen Schritte (`R` für lesen, `W` für schreiben, mit Adresse). Sie gehören wie die Werte an den Quelltextzeilen zur Sitzung.

Der Reiter **Stack** zeigt die Bytes auf dem Stack in Abschnitten: Adresse, die Bytes und ihre **Bedeutung**. Liegt dort eine Rücksprungadresse, steht ihr Ziel samt Namen daneben, mit der Angabe „JSR geprüft“ (vor dem Ziel steht ein `JSR`), „Systemstart“ oder „unklar“. Die Deutung ist geraten: Selbst abgelegte Werte und `RTS`-Sprungtabellen erscheinen als „unklar“ und nicht als Aufruf.

Eine Schaltfläche zum Blättern und einen Rechtsklick auf den Zeilen gibt es im Speicher nicht; gib einfach die nächste Adresse ein. Den Inhalt *deiner Programmdatei* (nicht des laufenden Rechners) siehst du weiter unten in der Hex-Ansicht, die Belegung deines Programms aus dem Build in der Speicherkarte.

## Beobachten

Im Abschnitt **Beobachten** legst du **Ausdrücke** an, die VintageCoder bei *jedem* Halt neu ausrechnet. So musst du nicht ständig in den Speicher schauen.

1. Klicke auf das Plus (**Beobachtung anlegen**) und tippe einen Ausdruck in das Feld **Ausdruck, Adresse oder Symbol**, zum Beispiel `a`, `x + 1`, `[$d020]` oder `[ZAEHLER]`.
2. Drücke Enter oder klicke auf **Hinzufügen**.
3. Schritt für Schritt (F11) siehst du, wie sich der Wert ändert. Er steht hexadezimal und dezimal da, zum Beispiel `$05 · 5`.

![Die linke Spalte des Bereichs Debug mit Aufrufkette (eine Ebene: back, programmtest.asm:55), Haltepunkten (noch keine) und Beobachten. Unter Beobachten stehen die Ausdrücke a, x und $d020 mit den Werten „$1B · 27“, „$00 · 0“ und „$F0 · 240“, jeweils mit einem Knopf zum Entfernen; neben der Überschrift steht ein Plus zum Anlegen.](bild:debug-beobachten "Die linke Spalte mit dem Bereich Beobachten: drei Ausdrücke mit ihren Werten in hexadezimaler und dezimaler Schreibweise.")

Ausdrücke kannst du auch vor dem Start der Sitzung anlegen; sie gelten dann beim nächsten Start. Solange nichts zu zeigen ist, steht „…“ dort. In Ausdrücken sind erlaubt:

| Was | Schreibweise |
|---|---|
| Register | `a`, `x`, `y`, `sp`, `pc`, `p` |
| Flags | `fn`, `fv`, `fb`, `fd`, `fi`, `fz`, `fc` |
| Speicher | `[$d020]` oder `peek($d020)`; ein Wort mit `peekw($fffe)` |
| Rasterposition | `lin` (Zeile), `cyc` (Zyklus) |
| Namen aus deinem Programm | zum Beispiel `[ZAEHLER]` (Labels und Konstanten der letzten Übersetzung) |

Operatoren gelten wie in C (`==`, `!=`, `<`, `>`, `&&`, `||`, `&`, `|`). Vergleiche binden stärker als `&` und `|`; im Zweifel setze Klammern, zum Beispiel `(x & 15) == 5 && fc`. Ist ein Ausdruck ungültig, steht an seiner Stelle die Fehlermeldung. Mit dem **✕** neben dem Ausdruck entfernst du ihn.

## Snapshot

Du hast ein Programm, das etwas Schönes auf den Bildschirm bringt, und möchtest daraus einen Zeichensatz oder Sprites in dein Projekt übernehmen? Der **Snapshot** (Knopf **Snapshot …** in der Kopfzeile des Bereichs Debug) liest aus dem angehaltenen Rechner den aktuellen Bildschirm, den Zeichensatz und die aktiven Sprites und legt sie als Dateien im Projekt ab (unter `graphics/snapshot/`). Das geht für den C64 und den Atari 8-Bit.

1. Halte das Programm an der Stelle an, die du festhalten willst (Haltepunkt oder **Anhalten**), und klicke in der Kopfzeile auf **Snapshot …**. Es öffnet sich ein Dialog. Läuft das Programm, steht dort „Der Snapshot geht nur, wenn das Programm angehalten ist.“
2. Klicke auf **Erkennen, was im Speicher liegt**. VintageCoder erkennt aus den Hardware-Registern, wo Bildschirm und Zeichensatz liegen, und zeigt Modus, Bildschirmadresse, Zeichensatz (Adresse, im ROM oder unbekannt, gegebenenfalls „mehrfarbig“) und die Zahl der Sprites an. Hinweise zur Erkennung stehen darunter.
3. Schalte ein, was gespeichert werden soll: **Sprites übernehmen** und **Tiles aus dem Bildschirm bilden**. Liegt der Zeichensatz im ROM, gibt es außerdem **Zeichensatz aus dem ROM holen**.
4. Vergib einen **Namen** (nur Buchstaben, Ziffern, `_` und `-`) und klicke **Als Dateien sichern**.

![Der Dialog „Snapshot“ nach dem Erkennen: Text · VIC-Bank 0 ($0000–$3FFF) · Bildschirm bei $0400, Zeichensatz im ROM, 0 Sprites; die Schalter „Sprites übernehmen“ (an), „Tiles aus dem Bildschirm bilden“ und „Zeichensatz aus dem ROM holen“ (aus), ein Namensfeld mit „momentaufnahme“ und der Knopf „Als Dateien sichern“.](bild:debug-momentaufnahme "Ein Snapshot sichert Bildschirm, Zeichensatz und Sprites aus dem angehaltenen Programm.")

Es entstehen je nach Auswahl ein Bildschirm (`.vcscreen`), ein Zeichensatz (`.vcchar`), Sprites (`.vcsprite`) und ein Tileset (`_tiles.vctiles`). Nicht möglich sind Bitmap-Modi und ANTIC-Modi außer Modus 2.

> **Info:** Eine Vorschau und das Ändern der erkannten Adressen gibt es nicht.

> **Achtung:** Die Standardschriften der Rechner gehören den Herstellern. Checke einen so gespeicherten Zeichensatz nicht in ein öffentliches Repository ein.

## Das Bild des Emulators

Der Kasten **Bildschirm** in der rechten Seitenspalte zeigt das **Bild des Emulators direkt in VintageCoder**, klein neben dem Quelltext. Das geht für VICE-Systeme (C64, C128, Plus/4, VC-20) und beim Atari mit Fujisan, nicht mit atari800, MEGA65 oder Ultimate; dort steht „Kein Bild von diesem Gerät“ (die Ansicht **Bild** ist dann gesperrt). Ein kleineres Einzelbild zeigt auch das Panel **Maschine**.

![Der Kasten Bildschirm der Seitenspalte mit dem Bild des angehaltenen Spiels samt Rasterstrahl-Angabe „Strahl: Zeile 0 · Zyklus 2“, den Knöpfen „Bild aktualisieren“, „Vergrößern“ und „Mehr“ und dem Schalter „Strahl anzeigen“.](bild:live-bild "Der Kasten Bildschirm zeigt das Bild des Emulators neben dem Quelltext.")

- **Bild aktualisieren** holt das Bild sofort. Solange noch keines da ist, steht „Noch kein Bild. „Bild aktualisieren“ holt eines.“ Läuft das Programm, ist das Bild das vom letzten Halt.
- **Vergrößern** (oder in der Werkzeugleiste die Ansicht **Bild**) zeigt das Bild groß in der Mitte; **Esc** oder **Verkleinern** führt zurück.
- **Strahl anzeigen** zeichnet den Rasterstrahl ein, also die Zeile und den Zyklus, an denen der Halt stand. Das geht nur für den C64 mit VICE 3.10 (PAL); sonst steht dort, warum nicht.
- **Mehr** klappt weitere Einstellungen auf:
  - **Bei jedem Halt aktualisieren**: VintageCoder holt das Bild bei jedem Halt (Haltepunkt, Einzelschritt, Pause) selbst. Du siehst also genau den Zustand, in dem die Maschine steht.
  - **Live (Zeitlupe)**: VintageCoder hält die Maschine alle paar Millisekunden kurz an, holt das Bild und setzt fort. Die Maschine läuft dabei mit etwa 40 bis 80 Prozent ihres Tempos und ohne Ton. Zum Spielen ist das nicht gedacht, zum Beobachten von Änderungen reicht es.
  - **Aktuelle Zeile mitlaufen lassen** (vorgegeben an, wirkt nur zusammen mit „Live (Zeitlupe)“): Im selben kurzen Stillstand, in dem VintageCoder das Bild holt, liest es den Program Counter. Die Ansichten **Code** und **Code + Disassembly** markieren die Stelle mit einem **gestrichelten Rahmen**, ohne Balken und ohne Fläche, damit du sie nicht mit einem Halt verwechselst. Es ist eine **Stichprobe je Bild**, keine Verfolgung: Die Markierung springt, zeigt nicht jeden Befehl, und die Register bleiben leer. Liegt die Stelle in einer anderen Datei als der gezeigten, bleibt die Quelle stehen, und die Zeile über dem Quelltext nennt Datei und Zeile; ohne Quelltextzeile, etwa im KERNAL, nennt sie den Program Counter. Das Mitlesen kostet rund 0,2 Millisekunden im Stillstand und bremst die Maschine nicht spürbar zusätzlich. Das geht mit VICE. Bei Geräten, die den Program Counter nicht mit dem Bild liefern, und im BASIC-Debugger ist der Schalter gesperrt; der Grund steht darunter.
  - **Bildquelle**: Gibt es mehrere Quellen (beim C128 **VIC-II** mit 40 Spalten und **VDC** mit 80 Spalten), wählst du sie in einer Auswahlliste.
  - **Text an den Emulator senden** schreibt Text in den Tastaturpuffer des Emulators, zum Beispiel `RUN`. Enter oder **Senden** schickt ihn ab. Mehr als Text wird nicht weitergegeben: Tastatur und Joystick gehen nicht zum Emulator.

![Der Debugger im Zeitlupen-Modus: über dem Quelltext steht „Zeitlupe: Stichprobe, kein Halt“, die Zeile 125 `lda #0` ist mit einem gestrichelten Rahmen markiert. Rechts auf der Karte „Bildschirm“ sind die Schalter „Strahl anzeigen“, „Bei jedem Halt aktualisieren“, „Live (Zeitlupe)“ und „Aktuelle Zeile mitlaufen lassen“ eingeschaltet.](bild:debug-zeitlupe "In der Zeitlupe zeigt ein gestrichelter Rahmen die Zeile, die der Prozessor gerade im Stichprobenblick ausführt.")

In der großen Ansicht zeigt der Kasten **Unter dem Zeiger** (oder **Gewählter Punkt**, wenn du mit Eingabe einen Punkt festhältst), was an dieser Stelle des Bildes liegt: die Zelle (Spalte und Zeile), den Zeichencode, das Farbbyte, die Adresse im Bildschirmspeicher und im Farb-RAM, die Zeichenform, die Betriebsart des Videochips und Sprites, die dort liegen. **Halte an, wenn das jemand ändert** setzt dafür einen Haltepunkt auf die Schreibzugriffe, **Im Speicher zeigen** springt in den Reiter Speicher. Mit der Maus zeigst du, mit den Pfeiltasten wählst du den Bildpunkt. Diese Auskunft gibt es nur für den **C64 mit VICE 3.10 (PAL)** und nur bei angehaltenem Programm; sie deutet den Zustand von jetzt, wechselt dein Programm das Bild mitten im Durchlauf (Raster-Splits, Sprite-Multiplexer), kann die Zuordnung abweichen.

> **Info:** Das Bild als PNG speichern, in die Zwischenablage kopieren oder als Projektbild setzen kann die Oberfläche nicht.

## Zeit: Rückblick und Takte

Beide lesen den **CPU-Verlauf** von VICE: die letzten Befehle mit Registern, Taktzähler und Befehlsbytes. Das gibt es nur mit **VICE ab Version 3.10**; bei einem älteren VICE und bei allen anderen Geräten sind **Rückblick**, die Ansicht **Takte** und der Kasten **Takte** gesperrt und nennen den Grund (bei zu altem VICE steht dort ein Knopf, der zur Einrichtung der Emulatoren führt). Alles andere im Debugger geht dann wie gewohnt. Ist die Version von VICE nicht zu ermitteln, bleiben die Funktionen offen und weisen darauf hin. Der Verlauf wird nur beim Halt gelesen, nie bei laufendem Programm. VICE merkt sich höchstens so viele Befehle, wie seine Einstellung `MonitorChisLines` sagt (Vorgabe 8192); VintageCoder nennt die Größe in der Oberfläche.

### Rückblick

Der Knopf **Rückblick** (Gruppe **Schritte**, **Cmd/Strg+Alt+R**) öffnet in der Ablage den Reiter **Verlauf** mit den letzten Befehlen, neueste oben. Du wählst einen Befehl mit einem Klick, mit den Pfeiltasten (Bild hoch und Bild ab springen um zehn) oder mit dem Schieber; **Pos1** geht zurück zum Halt.

> **Wichtig:** Der Rückblick ist **nur ein Blick zurück**. Register und Befehle sind die von damals, Speicher und Bild sind die von jetzt. Es wird nichts zurückgespult und nichts verändert; das Programm kann nicht rückwärts laufen.

Der Quelltext markiert die Zeile des gewählten Befehls („Rückblick“), der Kasten **CPU damals** in der Seitenspalte zeigt die Register vor dem Befehl und darunter, was der Befehl geändert hat (zum Beispiel `A $80 → $00 · Z 0 → 1`). Liegt der Befehl außerhalb deines Programms (ROM oder KERNAL), gibt es keine Quellzeile. Der Kasten **Bildschirm** heißt im Rückblick „Bildschirm (jetzt)“. **Esc** geht erst zurück zum Jetzt und schließt dann den Rückblick; ein Schritt oder ein neuer Halt beginnt wieder beim Halt. Bei BASIC-Programmen gibt es den Rückblick nicht.

### Takte

Die Ansicht **Takte** (Gruppe **Ansicht**) zeigt, wie viele Takte jede Routine im gelesenen Verlauf verbraucht hat: Befehle, Takte und Rasterzeilen (zu 63 Takten) oben, darunter einen Balken mit den größten Routinen und die Tabelle mit Aufrufen, Takten, Zeilen und Anteil. Ein Klick auf eine Routine springt zum Quelltext. Die Takte eines Befehls zählen zu der Routine, in der er steht; ein Interrupt erscheint deshalb als eigene Zeile. Mit **Takte an der Zeile** stehen die Takte auch im Quelltext an den Zeilen.

Der Kasten **Takte** in der Seitenspalte nennt die Takte **seit dem vorigen Halt** und den Taktzähler. Der letzte Befehl vor dem Halt zählt mit seinen Tabellentakten; Sprünge und Seitenwechsel können 1 bis 2 Takte mehr brauchen. Wie viel des Bildes der Verlauf abdeckt, steht in der Ansicht; VICE merkt sich nur den Puffer.

## Der Debugger im eigenen Fenster

Auf einem zweiten Bildschirm hast du mehr Platz: Der Debugger und der Quelltext können je ein eigenes Fenster bekommen.

- **Debugger-Fenster:** Der Knopf **In eigenem Fenster öffnen** ganz rechts in der Kopfzeile der Debug-Ansicht, **Cmd/Strg+Alt+A** in der Debug-Ansicht oder das Herausziehen des Titels in der Kopfzeile mit der Maus lösen die **ganze Debug-Ansicht** in ein eigenes Fenster. Dort steht an derselben Stelle **Zurück ins Hauptfenster**. Im Hauptfenster steht an ihrer Stelle ein Hinweis „Debugger ist in einem eigenen Fenster“ mit dem Stand der Sitzung und den Knöpfen **Fenster zeigen** und **Zurück ins Hauptfenster**.
- **Code-Fenster:** Mit demselben Knopf rechts in der Reiterleiste des Editors, **Cmd/Strg+Alt+A** oder dem Eintrag im Kontextmenü des Reiters bringst du den aktiven Reiter in ein eigenes Code-Fenster. Jede Textdatei liegt in genau einem der beiden Fenster; eine Datei, die im anderen offen ist, öffnet sich dort.

Zusammen sieht das so aus: Im Code-Fenster setzt du Haltepunkte und schreibst, im Debugger-Fenster daneben steuerst du die Sitzung.

![Das herausgelöste Code-Fenster: ein eigenes Fenster mit dem Reiter jumprun.asm, dem Assembler-Quelltext mit Zeilennummern und Faltpfeilen, einem Knopf oben rechts, der den Code wieder ins Hauptfenster zurückholt, und einer schmalen Fußzeile mit „Zeile 1, Spalte 1 · Assembler · LF · UTF-8 · Keine Probleme“.](bild:code-fenster "Der Code-Editor in einem eigenen Fenster, zum Beispiel auf einem zweiten Bildschirm.")

![Das herausgelöste Debug-Fenster: oben „Angehalten bei $080D“ mit den Knöpfen „Snapshot ...“ und „Debuggen beenden“, darunter die Debug-Leiste mit Weiter, Pause, Stopp, Drüber, Rein, Raus und Zurück. Links stehen Aufrufkette, Haltepunkte und Beobachten (a, x, $d020), in der Mitte der Quelltext mit der markierten Zeile 69 und das Speicherfenster, rechts die Karten Bildschirm, Takte und CPU. Ein Knopf oben rechts bringt das Fenster zurück.](bild:debugger-fenster "Der Debugger in einem eigenen Fenster; das Hauptfenster bleibt für den Editor frei.")

- **Die Sitzung gehört VintageCoder, nicht dem Fenster.** Schließt du das Debugger-Fenster, läuft die Sitzung weiter; die Ansicht kommt mit ihrem Zustand (Ansicht, Beobachtungen, Rückblick) ins Hauptfenster zurück. Das Fenster öffnet nach einem Neustart nicht von selbst wieder.
- **Haltepunkte und Schrittwerte gehören beiden Fenstern gemeinsam.** Ein Haltepunkt, den du im Debugger setzt, erscheint im Code-Fenster oder im Editor und umgekehrt. Auch die Werte an den Quelltextzeilen und die Zugriffe deiner Schritte (die **Schrittwerte**) gehören zur Sitzung: Ein Schritt aus dem Hauptfenster und einer aus dem Debugger-Fenster verhalten sich gleich, und die Werte bleiben stehen, wenn du das Fenster öffnest oder schließt. Ein Eingabefeld dafür gibt es nicht; sie entstehen durch deine Schritte.
- **Schritte wirken aus jedem Fenster.** F6, F10 und die anderen Debug-Tasten gehen immer an die Sitzung; dabei holt sich kein Fenster von selbst nach vorn. Build und Start laufen im Hauptfenster, auch wenn du sie im Code-Fenster auslöst; ist das Debugger-Fenster offen, zeigt sich die Sitzung dort.
- **Das Panel Maschine** im Hauptfenster zeigt dann nur den **Kurzzustand** („Läuft“, „Angehalten bei $0AAE“, bei BASIC „Angehalten in Zeile 120“, „Beendet“ oder „Keine Sitzung“) und den Knopf **Debugger-Fenster zeigen**. Register, Flags und Bild stehen im Debugger-Fenster.
- **F1** öffnet die Hilfe im Hilfefenster, das sich wie die Fenster oben auf einen zweiten Bildschirm legen lässt. Aus dem Code-Fenster öffnet F1 es mit dem Wort unter dem Cursor.

> **Info:** Das Debugger-Fenster ist mindestens 900 × 600 groß; Größe und Lage merkt sich VintageCoder. Bei einem Wechsel oder Schließen des Projekts endet die Sitzung, wie ohne eigenes Fenster.

## Einen Test im Debugger ansehen

Schlägt ein Test fehl, kannst du ihn im Debugger ansehen: Wähle im Panel **Tests** den Test aus und klicke auf **Diesen Test debuggen** (siehe [Automatisch testen](kapitel:tests)). VintageCoder bereitet den Test selbst vor (ohne den Build zu wiederholen) und öffnet eine Sitzung, die am Anfang des Tests angehalten ist. In der Werkzeugleiste steht dann zusätzlich **Test-Sitzung**.

## Die Speicherkarte

Die **Speicherkarte** hat mit dem laufenden Programm nichts zu tun, sie zeigt dir den Speicher *deines Programms aus dem Build*. Du findest sie unter **Daten ▸ Speicher**. Wichtig: Sie arbeitet mit dem Ergebnis des **letzten Builds**. Ohne Build steht dort „Noch kein Build. Die Karte entsteht aus dem letzten Build. Starte erst den Build (F7).“

![Der Bereich Daten mit der Seite Speicher: links die Bereiche (Zeropage, Stack, BASIC, ROM, E/A, frei), in der Mitte eine Matrix aus 16 mal 16 Kästchen, nach Art gefärbt, rechts die Angaben zur gewählten Seite $08 mit Prüfungen und die Auswahl des Prozessorports.](bild:memory-map "Beispielansicht: die Speicherkarte mit 256 Seiten, nach Art gefärbt, und den Angaben zur gewählten Seite.")

- Die **Karte** in der Mitte besteht aus 16 mal 16 Kästchen, jedes steht für eine Seite von 256 Byte. Links neben jeder Reihe steht ihre Anfangsadresse (`$0000`, `$1000` bis `$F000`). Die Farben zeigen den Zweck (zum Beispiel Zeropage, Stack, Bildschirm, Sprites, Zeichensatz, Musik, E/A, ROM, BASIC, frei); ein Balken im Kästchen zeigt, wie viel davon dein Programm belegt.
- **Filter** über der Karte: **Alle**, **Programm**, **RAM**, **ROM**, **E/A**. Alles, was nicht passt, wird blass.
- Mit den **Pfeiltasten** wählst du eine Seite; ein Klick geht auch.
- Links stehen die **Bereiche** (ein Klick springt zur ersten Seite dieser Art) und das **Programm**: wie viele Byte es belegt und wie viel RAM frei ist.
- Rechts zeigt **Seite $…** (die gewählte Seite) Adresse, Art des Speichers, wie viele Bytes dein Programm dort belegt, die Symbole auf der Seite und die Quellzeilen (ein Klick springt in den Editor).
- Unter **Prüfungen** stehen Hinweise mit einem Zeichen für die Schwere (✓ in Ordnung, · Information, ⚠ Warnung, ✗ Fehler): Überlappungen, ob der Stack frei ist, wie viel Zeropage dein Programm belegt.
- Beim C64, C128 und Atari 800 XL/XE schaltet die Bankumschaltung unten rechts die Sicht um (zum Beispiel beim C64 unter **Prozessorport ($0001)** „$37 Standard (BASIC, E/A, KERNAL)“ oder „$30 Alles RAM“). Über der Liste steht das Register mit seiner Adresse.

Das Nachschlagewerk beschreibt alles Weitere: [Memory Map](hilfe:memmap).

## Die Hex-Ansicht

Die **Hex-Ansicht** (**Daten ▸ Hex**) zeigt dir den Inhalt einer Binärdatei deines Projekts Byte für Byte, zum Beispiel ein Programm aus dem Build. Sie ist **nur zum Lesen**; sie verändert nie eine Datei.

![Der Bereich „Daten“ mit der Seite „Hex“. Links die Liste „BINÄRDATEIEN“ mit jumprun.prg gewählt, in der Mitte ein Hexdump der Datei mit Adressen, Bytewerten und Textspalte, darüber „16 Byte“ und „8 Byte“ und unten „Nur lesen“. Rechts die Karten „SUCHE“, „DATEI“ (Name, Größe, Ladeadresse $0801) und „AUSWAHL“.](bild:hex-ansicht "Die Hex-Ansicht zeigt eine Binärdatei Byte für Byte, nur zum Lesen.")

1. Wähle links unter **Binärdateien** eine Datei. Gibt es keine, steht dort „Keine Binärdateien im Projekt.“ Im Dateibaum öffnest du eine Datei auch über den Eintrag **Als Hex ansehen (nur Lesen)**.
2. In der Mitte stehen Adresse (ADR), die Bytes und rechts der Text. Ein Klick auf ein Byte wählt es, mit gedrückter Umschalttaste oder durch Ziehen wählst du mehrere. Auch die Pfeiltasten, Bild auf, Bild ab, Pos1 und Ende wirken.
3. Rechts zeigt **Auswahl** den gewählten Bereich und **Gedeutet als** das erste Byte (dezimal, hexadezimal, binär), das Wort aus zwei Bytes (kleines Byte vorn, wie beim 6502) und den Text. Bei Programmdateien steht außerdem die **Ladeadresse** und zur Auswahl die Speicheradresse, an der das Byte nach dem Laden liegt.
4. Im Feld **Suchen** gibst du Bytes (`$A9 00`) oder Text ein; **Suchen** springt zum nächsten Treffer, oder meldet „Nichts gefunden.“
5. Mit **16 Byte** oder **8 Byte** stellst du ein, wie viele Bytes in einer Zeile stehen. Große Dateien liest die Ansicht seitenweise (4 KB je Seite) und höchstens die ersten 4 MiB; die Pfeilknöpfe neben der Seitenzahl rechts blättern.
6. **Im Standardprogramm öffnen** öffnet die Datei in dem Programm, das dein Betriebssystem dafür vorsieht.

## Der Register-Designer

Hardwareregister haben Bitlagen, die man selten auswendig weiß: Welches Bit von `$D011` schaltet den Bitmap-Modus ein? Der **Register-Designer** (**Daten ▸ Register**) nimmt dir das ab. Du stellst die Bits eines Registers mit Schaltern, Auswahllisten, Reglern und Farbfeldern ein, und daneben entsteht der passende **Assembler- oder BASIC-Code**, den du in den Editor einfügen kannst. Er erzeugt Code, übernimmt konstante Registerzugriffe aus deinem Quelltext und schreibt nichts in ein laufendes Programm. Was in den Registern eines laufenden Programms steht, zeigt der Bereich Debug (siehe oben, [Die Chips](kapitel:debugger)).

![Der Bereich „Daten“ mit der Seite „Register“: links die Registerliste des Chips VIC-II, in der Mitte die Bitkästchen und Felder des gewählten Registers, rechts die Karten „Ausgabe“ mit dem erzeugten Code, „Ziel“ und „Vergleich“.](bild:register-designer "Der Register-Designer erzeugt Code für Hardwareregister.")

Welche Chips du siehst, hängt vom Zielsystem deines Projekts ab:

| Zielsystem | Chips |
|---|---|
| C64, C128 | VIC-II, SID, CIA 1, CIA 2 |
| Atari 800 XL / XE | ANTIC, GTIA, POKEY |
| Plus/4, C16 | TED |
| VC-20 | VIC-I |
| MEGA65 | VIC-II, VIC-IV, SID, CIA 1, CIA 2 |

Für andere Systeme, zum Beispiel den PET, zeigt die Ansicht „Keine Registerdaten für dieses Ziel“.

> **Wichtig:** Die Registerdaten sind mit Datenblättern und Handbüchern abgeglichen, aber nicht jedes Feld ist belegt. Einzelne Angaben bei TED, VIC-I und VIC-IV hat keine Quelle bestätigt. Der Designer kennzeichnet solche Stellen mit der Warnung „Nicht gegen die Quelle geprüft“, ein einzelnes Feld mit der Marke „nicht geprüft“. Prüfe sie vor dem Einsatz am Gerät oder im Emulator.

### Schritt für Schritt: Rahmenfarbe und Bitmap-Modus beim C64

1. Öffne ein C64-Projekt und wechsle zu **Daten ▸ Register**. In der Werkzeugleiste ist der **Chip** VIC-II gewählt.
2. Wähle links in der Liste das Register `border` (`$D020`). Die Liste ist nach Gruppen geordnet; das Suchfeld findet Register nach Name, Adresse oder Text.
3. Wähle im Farbfeld des Registers eine Farbe. Oben stehen Hex-, Dezimal- und Binärwert; rechts im Kasten **Ausgabe** erscheint der Code, zum Beispiel `lda #%00000110` und `sta vic2.border`, darunter die Größe in Bytes und Takten. Ein Punkt hinter dem Namen in der Liste zeigt, dass du das Register geändert hast.
4. Wähle das Register `ctrl1` (`$D011`) und schalte nur das Bit für den Bitmap-Modus ein. Jetzt steht in der Ausgabe `lda vic2.ctrl1`, `ora #%00100000` und `sta vic2.ctrl1`: Der Designer verändert nur dieses Bit und lässt die anderen so, wie sie sind (Schalter **Andere Bits erhalten**).
5. Öffne im Bereich **Code** eine `.asm`-Datei, setze die Schreibmarke in die gewünschte Zeile und kehre zu **Daten ▸ Register** zurück. Im Kasten **Ziel** steht die Datei. Ein Klick auf **In den Editor einfügen** setzt den Code vor die Zeile mit der Schreibmarke. Mit Cmd/Strg+Z nimmst du es im Editor zurück. **Kopieren** legt den Code stattdessen in die Zwischenablage.

### Was du einstellen kannst

- **Nur bestimmte Bits:** Erst ein Bit, das du selbst gesetzt hast, kommt in den Code; die übrigen Bits bleiben unberührt. Gibst du den Wert als Ganzes ein (`$3B`, `0x3B`, `%00111011` oder dezimal), gilt das ganze Byte. **Zurücksetzen** nimmt ein Register aus dem Code, **Alle Register zurücksetzen** (Menü „⋯“) alle.
- **Ausgabeart:** **Assembler** oder **BASIC**. Beim Assembler wählst du die **Variante** (**Einzeln**, **Mit Konstanten**, **Tabelle mit Schleife**, **Routine mit rts**), die Schreibweise der **Zahlen** und ob statt der Hexadresse der **Registername** (`vic2.ctrl1`) im Code steht. In BASIC gibt es **Einzeln**, **Mit Variable**, **Routine mit rts** (ein Unterprogramm für `gosub`) und **Inline-Assembler (#asm)**; der Dialekt folgt dem Zielsystem.
- **Farben und breite Werte:** Beim Atari und beim TED wählst du Farbton und Helligkeit in einer Farbtafel. Werte über mehrere Register, etwa die X-Position eines Sprites, stellst du als **Gesamtwert** ein.
- **Atari:** Der Code schreibt standardmäßig die Schattenregister des Betriebssystems (Schalter **Schatten beschreiben**).
- **MEGA65:** Vor VIC-IV-Registern schreibt der Code die Schlüsselfolge (Schalter **VIC-IV freischalten**).
- **Vorsicht bei Nebenwirkungen:** Register, deren Lesen etwas löscht, liest der Designer nie zurück; er schreibt dann einen Absolutwert (die nicht gewählten Bits bekommen den Standardwert aus den Daten, und ein Hinweis unter dem Code sagt es). Als gesperrt gekennzeichnete Register erzeugt er nicht, bis du **Gesperrte Register erzeugen** einschaltest.
- **Gemerkt:** Ausgabeart, Variante, Zahlenschreibweise, **Kommentare**, **Registernamen**, **Andere Bits erhalten**, **Schatten beschreiben** und **VIC-IV freischalten** bleiben so, wie du sie zuletzt gewählt hast, auch nach einem Neustart und in jedem Projekt. **Gesperrte Register erzeugen** merkt sich VintageCoder nicht. Die eingestellten Registerwerte bleiben, solange VintageCoder läuft und das Projekt offen ist; sie werden nicht im Projekt gespeichert.

### Werte aus dem Quelltext übernehmen

Setze die Schreibmarke auf einen Registerzugriff (oder markiere mehrere Zeilen) und wähle im Kontextmenü **Register aus dem Quelltext im Designer bearbeiten**. Erkannt werden nur Zugriffe mit festen Werten; berechnete Werte meldet der Designer und rät nicht. Steht der Wert als eine Zahl an genau einer Stelle, schreibt **Im Quelltext ersetzen** im Kasten **Vergleich** den neuen Wert dorthin.

### Hover im Editor

Auch im Editor helfen dir die Registerdaten: Fährst du in einer Assembler-Datei mit der Maus über ein Register oder eine Registeradresse, zeigt die Karte die Bitfelder, den Standardwert und die Quelle. Steht direkt vor einem `sta` ein passendes `lda #…`, zerlegt sie den Wert in seine Felder. In BASIC funktioniert das für Adressen hinter `poke`.

Das Nachschlagewerk beschreibt alles Weitere: [Register-Designer](hilfe:registers).

## Das Live-Bild (Ultimate 64)

> **Info:** Ein Live-Bild der Ultimate 64 zeigt die Oberfläche in dieser Version nicht. Auf der Kommandozeile speichert `vcc streams shot --host <Adresse> --out bild.png` ein einzelnes Bild. Starten, Speicher ansehen und Tests über das Netzwerk beschreibt das Kapitel [Echte Hardware](kapitel:hardware).

## Fehlerfälle

| Problem | Ursache und Lösung |
|---|---|
| Nach F6 passiert nichts | Der Build ist fehlgeschlagen: Schau in den Reiter **Probleme**. Oder das Startziel kann nicht debuggen (F6 ist dann grau, im Bereich Debug steht der Grund): Wähle in der Kopfzeile ein anderes Startziel. Oder es läuft schon eine Debug-Sitzung: beende sie mit **Debuggen beenden** (Umschalt+F5). F6 bringt dich sonst in den Bereich Debug zurück. |
| Register, Disassembler und Speicher sind leer | Der Emulator läuft. Drücke **Debuggen: Anhalten** (Alt+F6) oder setze einen Haltepunkt. |
| Der Haltepunkt wird nie getroffen | Die Zeile wird nicht erreicht, oder du hast den Quelltext nach dem Build geändert: Build wiederholen. Bei atari800 gilt: nur ein Haltepunkt gleichzeitig. |
| Der Einzelschritt geht nicht | Der Emulator unterstützt den Schritt in dieser Lage nicht; der Hinweis unter der Werkzeugleiste nennt den Grund. |
| Ein Ausdruck zeigt „unbekannt“ | Prüfe die Schreibweise und die Namen. Die Fehlermeldung steht darunter. Klammere bei `&` und `|`. |
| **Hinaus** bricht nach zehn Sekunden ab | Es gab keinen Rücksprung. Setze einen Haltepunkt auf das `RTS` des Unterprogramms. |
| Die Ansicht Bild ist grau oder zeigt kein Bild | Dein System liefert keines (atari800, MEGA65, Ultimate), oder es wurde noch keines geholt: **Bild aktualisieren**. |
| Rückblick, Takte oder die Art Rasterzeile sind grau | Sie brauchen VICE ab 3.10; bei einem anderen Gerät gibt es sie nicht. Der Hinweis am Knopf nennt den Grund. Die Rasterzeile gibt es zudem nur für den C64. |
| Ein Haltepunkt trägt „Nur in dieser Sitzung“ | Seine Datei gehört nicht zum Projekt. Er gilt bis zum Ende der Sitzung und wird nicht gemerkt. |

## Wie geht es weiter?

- Prüfe dein Programm automatisch statt von Hand: [Automatisch testen](kapitel:tests).
- Alles über die Besonderheiten deines Zielsystems: [Zielsysteme im Vergleich](kapitel:systeme).
- Die Belegung deines Programms und die Hex-Ansicht stehen oben in diesem Kapitel; mehr zu den Bereichen findest du in [Die Oberfläche](kapitel:oberflaeche).
- Alle Tasten auf einen Blick: [Tastenkürzel, FAQ, Fehlersuche](kapitel:kuerzel-faq).
- Zum Nachschlagen: [Debugger](hilfe:debugger), [Haltepunkte](hilfe:breakpoints), [Memory Map](hilfe:memmap), [Register-Designer](hilfe:registers).
