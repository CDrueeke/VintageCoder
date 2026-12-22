---
id: systeme
titel: Zielsysteme im Vergleich
reihenfolge: 19
stufe: Einsteiger
zeit: 20 Minuten
siehe_auch: [willkommen, erstes-projekt, debugger, tests, grafik-ueberblick]
referenz: [overview, c128-plus4, vic20, mega65, mega65-hardware, roms, settings]
teil: Teil V: Disketten, Systeme, Hardware
---

# Zielsysteme im Vergleich

**Ziel:** Du erfährst, was die einzelnen Rechner voneinander unterscheidet, und kannst dir das System aussuchen, für das du programmieren willst. Zu jedem System findest du ein Beispielprojekt zum Ausprobieren.

Ein **Zielsystem** ist der Rechner, für den der Build deines Programms läuft. Du wählst es im Dialog **Neues Projekt erstellen** (siehe [Dein erstes Projekt](kapitel:erstes-projekt)) aus, und es steht in der Projektdatei. Die Kopfzeile zeigt es im **Startziel**-Knopf zusammen mit dem Startziel. Mit `.target` im Quelltext legst du es für eine Datei fest (zum Beispiel `.target c64`).

## Das brauchst du

- VintageCoder mit eingerichteten Emulatoren (siehe [Willkommen](kapitel:willkommen)). Für manche Systeme brauchst du außerdem ROM-Dateien (siehe unten und die Hilfe „ROM-Dateien“).
- Etwas Neugier: Alle Systeme hier haben einen 6502-Prozessor oder einen nahen Verwandten, daher ähnelt sich vieles.

## Überblick

| System | Kennung | Prozessor | Grafik | Klang | Emulator in der IDE | Debugger |
|---|---|---|---|---|---|---|
| Commodore 64 | `c64` | 6510 | VIC-II | SID | VICE (x64sc, x64); Denise (nur Starten) | ja, mehrere Haltepunkte (VICE) |
| Commodore 128 | `c128` | 8502 (C128-Modus) | VIC-IIe, VDC | SID | VICE (x128) | ja |
| Plus/4 / C16 (auch C116) | `plus4` | 7501/8501 | TED | TED | VICE (xplus4) | ja |
| VC-20 (VIC-20) | `vic20` | 6502 | VIC-I | VIC-I | VICE (xvic) | ja |
| Atari 800 XL / XE | `atari8` | 6502C (Sally) | ANTIC, GTIA | POKEY | atari800, Altirra | atari800: ein Haltepunkt |
| MEGA65 | `mega65` | 45GS02 | VIC-IV | vier SIDs | Xemu | ein Haltepunkt |

Für alle gilt: Starte den Build mit **F7**, starte das Startprogramm mit **F5**, debugge es mit **F6**. Welcher Emulator startet, steht in den Einstellungen unter **Ziele und Hardware** (Abschnitt **Emulatoren**). Ein Klick auf den **Startziel**-Knopf in der Kopfzeile wählt statt des Standard-Emulators ein anderes Gerät, zum Beispiel eine Ultimate 64.

### Takt, Zeilen, Zyklen

Wer Rasterprogramme schreibt, braucht diese Werte (je Norm, aus den Zieldaten):

| System | Norm | Takt | Zeilen je Bild | Zyklen je Zeile |
|---|---|---|---|---|
| C64 / C128 | PAL | 985 248 Hz | 312 | 63 |
| C64 / C128 | NTSC | 1 022 727 Hz | 263 | 65 |
| Plus/4 | PAL | 886 724 Hz | 312 | 57 |
| VC-20 | PAL | 1 108 405 Hz | 312 | 71 |
| Atari 8-Bit | PAL | 1 773 447 Hz | 312 | 114 |
| Atari 8-Bit | NTSC | 1 789 773 Hz | 262 | 114 |
| MEGA65 | PAL | 40 500 000 Hz | 625 | 810 |

## Commodore 64 (`c64`)

Der Klassiker. Programme starten mit einem kleinen BASIC-Vorspann (`.basicstub`) bei `$0801`.

- **Speicher:** 64 KB RAM. RAM von `$0000` bis `$9FFF`, BASIC-ROM bei `$A000`, freier Bereich `$C000` bis `$CFFF`, E/A bei `$D000` bis `$DFFF`, KERNAL-ROM bei `$E000`. Der Bildschirm liegt standardmäßig bei `$0400`. Die Speicherumschaltung geschieht im Prozessorport `$0001`; die Memory Map zeigt dazu Presets (zum Beispiel „Alles RAM“).
- **Grafik:** VIC-II mit 8 Sprites, Textmodus und Bitmap. In der IDE gibt es dafür den Sprite-, Zeichensatz-, Bildschirm- und Tile-Editor.
- **Klang:** SID, im Tracker mit drei Stimmen.
- **Emulator:** VICE, wahlweise **x64sc** (taktgenau) oder **x64** (schnell).
- **Debugger:** voller Umfang (mehrere Haltepunkte, Datenhaltepunkte, Emulator-Bild, Snapshot).
- **Tests:** Zyklenmessung und Standardadresse der Falle gibt es bisher nur hier; Postfach `$033C`.
- **Echte Hardware:** Die **Ultimate 64 / II+** lässt sich über das Netzwerk anbinden (Starten, Speicher im Debugger ansehen; Postfach-Tests und Zyklenmessung auf der Ultimate 64 über die Kommandozeile). Einrichten und Übungen: [Echte Hardware](kapitel:hardware).
- **Beispiel:** `examples/c64/hello`, `examples/c64/figur` (Sprites), `examples/c64/musik`, `examples/c64/jumprun`, `examples/c64/prallball`, `examples/c64/programmtest`. Maschinencode im BASIC (siehe [BASIC](kapitel:basic)): `examples/c64/asm_block`, `examples/c64/asm_im_basic`.

![Das Beispielprojekt hello im Editor: links in der Seitenleiste der Projektbaum, in der Mitte der Quelltext, oben in der Kopfzeile das Zielsystem C64.](bild:system-vergleich-c64 "Das C64-Beispiel hello: Projektbaum, Quelltext und das Zielsystem in der Kopfzeile.")

## Commodore 128 (`c128`)

Der C128 startet in dieser IDE im **C128-Modus** mit CPU 8502 (derselbe Befehlssatz wie der 6510). Willst du den C64-Modus, nimmst du das Zielsystem `c64`. Den Z80 gibt es nicht.

- **BASIC:** BASIC 7.0 (Dialekt `basic7`); Programme beginnen bei `$1C01`. `.basicstub` erzeugt bei `.org $1c01` den `SYS 7181`.
- **Chips:** VIC-IIe (mit `$D02F` Tastatur und `$D030` 2-MHz-Modus), SID, zwei CIA, die Speichersteuerung MMU (`$D500`, `$FF00`) und der **VDC** für den 80-Spalten-Bildschirm (`$D600`, `$D601`).
- **Grafik und Klang:** Die Profile des C64 (Sprites, Zeichensätze, Bildschirme, Tiles, Tracker) gibt es auch im C128-Projekt. VDC-Grafik und eine MMU-Hilfe im Assembler gibt es noch nicht.
- **Emulator:** VICE **x128**; der Debugger spricht dessen Binär-Monitor. Im Bereich **Debug** (nur in einer Debug-Sitzung) wählst du beim Bild des Emulators über **Bildquelle** zwischen **VIC-II** (40 Spalten) und **VDC** (80 Spalten).
- **Tests:** Postfach bei `$0B00`.
- **Disketten:** D64, D71 und D81.
- **Beispiel:** `examples/c128/hello`, `examples/c128/figur`, `examples/c128/prallball`, `examples/c128/prallball_vdc`.

## Plus/4 / C16 (`plus4`)

- **BASIC:** BASIC 3.5 (Dialekt `basic35`); Programme beginnen bei `$1001`. `.basicstub` erzeugt bei `.org $1001` den `SYS 4109`.
- **Chip:** Der **TED** macht Bild und Ton in einem. Er hat **keine Sprites**, und es gibt keinen SID.
- **Grafik und Klang:** Für Zeichensätze, Bildschirme, Tiles und Songs gibt es Editoren; sie gelten für alle Speichergrößen.
- **Speicher:** Farb-RAM bei `$0800`, Bildschirm bei `$0C00`. Du wählst 16, 32 oder 64 KB unter **Projekt → Einstellungen** im Feld **Speicher** (Vorgabe 64 KB; frei für BASIC: 12277, 28661 oder 60671 Byte). **C16 und C116** sind das Ziel mit 16 KB; sie haben keinen Benutzerport. F5 startet VICE passend zur Wahl. `c16` gilt weiter als Alias für `plus4` mit 16 KB (`.target c16`, `--target c16`, ältere Projekte). Ein Programm, das in 16 KB passt, läuft auch auf dem Plus/4.
- **Emulator:** VICE **xplus4**.
- **Beispiel:** `examples/plus4/hello`, `examples/plus4/figur`, `examples/plus4/musik` (mit 16 KB, laufen auf C16 und Plus/4), `examples/plus4/jumprun`, `examples/plus4/prallball`.

## VC-20 (`vic20`)

In Deutschland hieß der VIC-20 „VC-20“.

- **Chips:** VIC-I (Bild und Ton, Rahmen und Hintergrund in `$900F`), zwei VIA.
- **BASIC:** BASIC V2.
- **Speicherausbau:** Das ist die Besonderheit dieses Systems. Der Ausbau steht in der Projektdatei; im Dialog **Neues Projekt erstellen** (unter **Weitere Einstellungen**, Feld **Speicherausbau**) oder von Hand in der Projektdatei wählst du ihn. Davon hängen BASIC-Anfang, Bildschirm und Farb-RAM ab:

| Ausbau | BASIC ab | Bildschirm | Farb-RAM |
|---|---|---|---|
| Grundgerät (5 KB) | `$1001` | `$1E00` | `$9600` |
| mit 3 KB | `$0401` | `$1E00` | `$9600` |
| 8, 16, 24 oder 35 KB | `$1201` | `$1000` | `$9400` |

  Schreibe dein Programm deshalb mit `.org BASIC_START` statt mit einer festen Adresse, damit es sich dem Ausbau anpasst. Die Systemdatei `#include <vic20/hardware.asm>` liefert `SCREEN_RAM`, `COLOR_RAM` und `BASIC_START`.
- **Grafik und Klang:** Editoren für Zeichensätze (Hires, Multicolor), den Bildschirm (22×23 Zeichen) und Tiles (11×11). Der Tracker hat vier Stimmen. Der Chip hat nur **eine gemeinsame Lautstärke**; Hüllkurven schalten die Stimmen deshalb nur ein oder aus.
- **Steckmodule:** Mit `.cartridge "a0", "NAME"` entsteht ein rohes 8-KB-Abbild (nur ohne Bänke).
- **Emulator:** VICE **xvic**, mit dem passenden `-memory`-Argument.
- **Beispiel:** `examples/vic20/hello`, `examples/vic20/figur`, `examples/vic20/musik`, `examples/vic20/prallball`.

## Atari 800 XL / XE (`atari8`)

Der Atari ist **kein Commodore**: Chips, Speicher und Programmformat sind anders, nur der Prozessor ist verwandt.

- **Chips:** **ANTIC** (Display Lists) und **GTIA** (Farben, Player/Missiles) für das Bild, **POKEY** für den Ton, **PIA** für die Speicherumschaltung.
- **Grafik:** Der ANTIC arbeitet mit einer **Display List**; der Snapshot im Debugger liest sie und die Farb-Schattenregister aus (nur ANTIC-Modus 2 und kein Bitmap). In der IDE gibt es einen Editor für Player/Missiles (PMG), für Zeichensätze, Bildschirme und Tiles. Bei den Atari-Editoren wählst du rechts die Videonorm PAL oder NTSC.
- **Klang:** POKEY, im Tracker.
- **Programmformat:** Ausgabe als **XEX** (Standard), ATR (Diskettenabbild) oder BIN. Anders als beim C64 gibt es keinen BASIC-Vorspann: Du legst den Startpunkt mit `.run start` fest, zum Beispiel `.org $2000` … `.run start`.
- **BASIC:** Atari BASIC oder Turbo BASIC XL. Die Dateien entstehen im SAVE-Format, das du mit `LOAD` oder `RUN` lädst. Turbo BASIC XL startet von einer Diskette, die du selbst bereitstellst (nicht im Lieferumfang); VintageCoder schreibt dein Programm als `AUTORUN.BAS` in eine Kopie davon. Siehe [Turbo BASIC XL starten](kapitel:basic).
- **Modelle:** 800 XL (64 KB), 130 XE (128 KB mit Bankumschaltung über PORTB `$D301`) und 800 (48 KB, anderes Betriebssystem, kein BASIC-ROM).
- **Speicher:** Seite 6 (`$0600` bis `$06FF`) ist für Anwender frei; im Betriebssystem belegen `$00` bis `$7F` die Zeropage (BASIC und OS), `$80` bis `$FF` sind ohne BASIC frei. Beim Atari 800 XL/XE gibt es Bank-Presets in der Memory Map.
- **Betriebssystem:** Für Zeichensätze aus dem ROM brauchst du das Betriebssystem-ROM (siehe Hilfe „ROM-Dateien“).
- **Emulator und Debugger:** **atari800** oder **Altirra**. Zum Debuggen nimmt VintageCoder **Fujisan**, wenn es gefunden wird und das Programm eine `.xex` ist (mehrere Haltepunkte, Anhalten per Knopf, Bild), sonst atari800; atari800 kennt **nur einen** Haltepunkt zugleich, lässt sich nicht per Knopf anhalten (**F8 im Emulatorfenster**) und liefert kein Bild. Datenhaltepunkte gibt es beim Atari nicht.
- **Tests:** Postfach bei `$0600`.
- **Beispiel:** `examples/atari/hello`, `examples/atari/figur`, `examples/atari/musik`, `examples/atari/jumprun`, `examples/atari/prallball`. Maschinencode im BASIC (siehe [BASIC](kapitel:basic)): `examples/atari/asm_block`, `examples/atari/asm_im_basic`.

## MEGA65 (`mega65`)

Ein moderner Nachbau im C65-/C64-Stil mit 40 MHz.

- **CPU:** 45GS02, eine Erweiterung des 65CE02 um 32-Bit-Zeiger und das Q-Register. Neue Befehle sind `ldz`, `phw`, `lbra`, `ldq` und mehr.
- **BASIC:** BASIC 65; Programme beginnen bei `$2001` (`.basicstub` bei `.org $2001`).
- **Grafik:** **VIC-IV** mit bis zu 640 Pixeln breitem Text, Vollfarb-Zeichen mit 256 Farben und breiten Sprites. **Wichtig:** Die erweiterten Register sind nach dem Einschalten **gesperrt**. Du schaltest sie am Programmanfang mit dem Makro `mega65_enable_vic4` frei (schreibt `$47` und `$53` nach `$D02F`).
- **Klang:** **Vier SIDs** (`$D400`, `$D420`, `$D440`, `$D460`), im Tracker 12 Stimmen. Dazu kommt der **PLAY-Tracker** für BASIC-Programme mit `PLAY`-Strings (siehe [PLAY-Tracker](kapitel:play-tracker)).
- **Paletten:** 256 Farben mit je 8 Bit je Kanal (siehe [Paletten](kapitel:paletten)).
- **Format:** PRG, oder als Diskettenabbild **D81**.
- **Emulator:** **Xemu** (`xmega65`). Dafür brauchst du eine MEGA65-ROM-Datei im ROM-Ordner (Einstellungen ▸ **ROMs**); der Name ist egal. Der Start dauert etwa 15 Sekunden.
- **Debugger:** Register, Speicher, Pause/Weiter und Einzelschritt sind möglich, aber nur **ein** Haltepunkt je Sitzung. Xemu hält erst *nach* dem Befehl am Haltepunkt an; der Program Counter steht dann auf dem folgenden Befehl. Datenhaltepunkte gibt es nur als langsame Beobachtung per Einzelschritt. Der Abschnitt **Bildschirm** im Bereich **Debug** zeigt für den MEGA65 kein Bild. Unter **macOS** geht das Debuggen mit Xemu zurzeit nicht: Xemu stürzt ab, sobald es nach dem Anhalten fortgesetzt wird. F5 funktioniert.
- **Echte Hardware:** Ein MEGA65 am Rechner bindest du per USB oder Ethernet an (Einstellungen ▸ **Ziele und Hardware**). Die **Verbindung** steht auf **Automatisch (empfohlen)**: Du trägst die serielle Schnittstelle (USB) ein und/oder schaltest **Ethernet nutzen** ein. Beides ist am Gerät geprüft. Die Disketten-Übertragung ist bisher nur mit einer Zweitkarte probiert (siehe Hilfe „MEGA65 am Gerät“).

> **USB braucht einen JTAG-Adapter.** Für die Anbindung per USB muss im MEGA65 ein JTAG-Adapter verbaut sein (z. B. Trenz TE0790-03). Es gelten die gleichen Voraussetzungen wie bei den offiziellen mega65-tools.

Was über welche Verbindung geht, wie du die Maschine einrichtest und was du dafür brauchst, steht im Kapitel [Echte Hardware](kapitel:hardware).

- **Beispiel:** `examples/mega65/hello`, `examples/mega65/figur`, `examples/mega65/musik`, `examples/mega65/jumprun`, `examples/mega65/prallball`. Maschinencode im BASIC (siehe [BASIC](kapitel:basic)): `examples/mega65/asm_block`, `examples/mega65/asm_im_basic`.

> **Achtung:** Der MEGA65 hat in diesem Kapitel die meisten Stolpersteine: ROM-Datei nötig, VIC-IV muss freigeschaltet werden, nur ein Haltepunkt. Beginne am besten mit `examples/mega65/hello`.

## Schritt für Schritt: Ein Beispiel für jedes System ausprobieren

1. Öffne ein Beispielprojekt aus dem Ordner `examples/` über die Startseite oder **Datei ▸ Projekt öffnen …** (**Cmd/Strg+Umschalt+O**), zum Beispiel `c64/hello`.
2. Drücke **F7** (Build). Im Reiter **Ausgabe** der Ablage unter dem Editor siehst du das Ergebnis, zum Beispiel `hello.asm -> build/hello.prg` mit der Größe in Bytes.
3. Drücke **F5**, um das Programm im Emulator zu starten, oder **F6**, um es zu debuggen.
4. Wiederhole das mit `c128/hello`, `plus4/hello`, `atari/hello`, `mega65/hello` und `vic20/hello`. Der Build dieser Beispiele läuft fehlerfrei.

## Fehlerfälle

| Problem | Ursache und Lösung |
|---|---|
| Der Emulator startet nicht | Pfad prüfen: Einstellungen ▸ **Ziele und Hardware**, Abschnitt **Emulatoren**. Bleibt das Feld leer, sucht die IDE selbst. Unter Linux siehe [Emulatoren unter Linux](kapitel:emulatoren-roms). |
| Beim MEGA65 meldet die IDE eine fehlende ROM | Lege die ROM-Datei in den ROM-Ordner (Einstellungen ▸ **ROMs**, Hilfe „ROM-Dateien“). |
| Das VIC-IV-Register tut nichts | Der VIC-IV ist gesperrt: `mega65_enable_vic4` am Programmanfang aufrufen. |
| Das VC-20-Programm läuft nur auf dem Grundgerät | Eine feste Adresse (`.org $1001`) gilt nur dort. Nimm `.org BASIC_START`. |
| Atari-Programm startet nicht | `.run start` fehlt. |
| Bei Plus/4 gibt es keinen Sprite-Editor | Der TED hat keine Sprites, und es gibt noch keine Profile dafür. |
| Debugger auf dem Atari hält nicht an | atari800 lässt sich nicht per Knopf anhalten: Haltepunkt setzen oder **F8** im Emulatorfenster. |
| Ich habe ein Programm für den C64 und will es auf dem C128 starten | Ändere `.target` auf `c128` (C128-Modus; BASIC und Startadresse unterscheiden sich) oder bleibe bei `c64`. |

## Wie geht es weiter?

- Dein erstes Projekt auf einem anderen System: [Dein erstes Projekt](kapitel:erstes-projekt).
- Die Grafik- und Klangwerkzeuge: [Grafik und Klang im Überblick](kapitel:grafik-ueberblick).
- Nachschlagen: [C128 und Plus/4](hilfe:c128-plus4), [VC-20](hilfe:vic20), [MEGA65](hilfe:mega65), [MEGA65 am Gerät](hilfe:mega65-hardware), [ROM-Dateien](hilfe:roms).
