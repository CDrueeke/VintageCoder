# Glossar für Einsteiger

Kurze Erklärungen der Begriffe, die im Handbuch vorkommen. Alphabetisch, in einfachen Worten.

## A

**Ablage** – der Bereich unter dem Editor mit den Reitern Probleme, Ausgabe, Tests, Suche und Gliederung (Cmd/Strg+J). → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**Adresse** – Jede der 65536 Speicherzellen eines 8-Bit-Computers hat eine Nummer, die Adresse. Man schreibt sie meist hexadezimal, zum Beispiel `$d020`.

**Akkumulator (A)** – das wichtigste Arbeitsregister des 6502-Prozessors. Fast alle Rechnungen und Kopiervorgänge laufen über A.

**Assembler** – ein Programm, das lesbare Kürzel wie `lda #2` in Maschinencode übersetzt. Auch die Sprache selbst heißt so. Der Assembler von VintageCoder heißt **VCASM** (`vcasm`).

**Asset** – Alles, was nicht Programmtext ist: Sprite, Zeichensatz, Bildschirm, Tileset, Palette, Song. Liegt als kleine Textdatei im Projekt. → [Grafik und Klang im Überblick](kapitel:grafik-ueberblick)

**ATASCII** – der Zeichencode der Atari-8-Bit-Computer, Gegenstück zu PETSCII beim Commodore.

**ATR** – Dateiformat für Diskettenabbilder der Atari-8-Bit-Computer. → [Disketten](kapitel:disketten)

**AUTORUN** – Name einer Datei, die der Atari (`AUTORUN.SYS`) oder Turbo BASIC XL (`AUTORUN.BAS`) nach dem Start einer Diskette selbst lädt und ausführt. VintageCoder schreibt dein Turbo-BASIC-Programm als `AUTORUN.BAS` auf die Diskette. → [Turbo BASIC XL starten](kapitel:basic)

## B

**BAM / VTOC** – Verwaltungstabelle einer Diskette, die merkt, welche Sektoren belegt sind (Commodore: BAM, Atari: VTOC).

**BASIC-Stub** – eine winzige BASIC-Zeile wie `10 SYS 2061` am Anfang eines Maschinenprogramms. Sie ruft das Maschinenprogramm auf, damit man es mit `RUN` starten kann. Im Assembler erzeugt sie die Direktive `.basicstub`.

**Build** – aus dem Quelltext das fertige Programm für das Zielsystem erzeugen (Taste F7). Der Fachbegriff „kompilieren“ oder „assemblieren“ meint dasselbe.

**Befehlspalette** – ein Suchfenster (Cmd/Strg+K), das Befehle, Dateien, zuletzt geöffnete Projekte und die Bereiche der Navigation findet. → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**Bildschirmcode** – die Zahlen, die der Bildschirmspeicher von C64 und Verwandten erwartet. Sie unterscheiden sich von PETSCII. Im Assembler wandelt `.screencode` Text in Bildschirmcodes um.

**Byte** – ein Speicherplatz für eine Zahl von 0 bis 255 (acht Bit).

## C

**Carry** (deutsch: Übertrag) – das Flag C des Prozessors. Es nimmt den Übertrag von Addition und Schieben auf; vor `adc` löscht man es mit `clc`, vor `sbc` setzt man es mit `sec`.

## D

**Debugger** – ein Werkzeug, mit dem man ein laufendes Programm anhält, Schritt für Schritt verfolgt und seine Register und seinen Speicher ansieht.

**Dialekt** (BASIC) – die Ausprägung des BASIC, die ein Computer hat: BASIC V2 (C64, VC-20), BASIC 7.0 (C128), BASIC 3.5 (Plus/4), BASIC 65 (MEGA65), Atari BASIC oder Turbo BASIC XL.

**Direktive** – eine Anweisung an den Assembler (oder den BASIC-Übersetzer), keine an den Prozessor. Im Assembler beginnt sie mit einem Punkt (`.org`), im BASIC mit `#` (`#include`).

**Diskettenabbild (D64, D71, D81, ATR)** – Datei, die den Inhalt einer Diskette Sektor für Sektor enthält. → [Disketten](kapitel:disketten)

**Display List** (deutsch: Anzeigeliste) – die Befehlsliste, aus der der Grafikchip ANTIC des Atari das Bild Zeile für Zeile aufbaut.

**DOS 2** – das Dateisystem der Atari-Disketten (Atari DOS 2, auch Turbo-BASIC-XL-Diskette). VintageCoder liest und schreibt es im ATR-Abbild.

## E

**Editor** – ein Werkzeug in VintageCoder für eine Art von Datei: Code-Editor, Sprite-Editor, Zeichensatz-Editor, Tile-Editor, Bildschirm-Editor, Palette-Editor, Disk-Editor und Tracker. Jeder Editor gehört zu einem Hauptbereich. → [Grafik und Klang im Überblick](kapitel:grafik-ueberblick)

**Eigenschaft** (Tile) – ein frei benanntes Merkmal eines Tiles, zum Beispiel „solide“; dein Programm kann es abfragen. → [Bildschirm und Tiles](kapitel:bildschirm-kacheln)

**Emulator** – ein Programm, das einen alten Computer auf dem heutigen Rechner nachbildet. VintageCoder startet dein Programm in einem Emulator wie VICE (Commodore), atari800 oder Altirra (Atari) und Xemu (MEGA65).

## F

**Farb-RAM** – der Speicherbereich, der beim C64 die Farbe jeder Zelle des Textbildschirms enthält (ab `$D800`). → [Bildschirm und Tiles](kapitel:bildschirm-kacheln)

**Frame** – Ein Einzelbild eines Sprites; mehrere Frames hintereinander ergeben eine Animation.

## H

**Hauptbereich** – einer der sieben Bereiche, die in der Kopfzeile nebeneinander stehen: Startseite, Projekt, Code, Grafik, Musik, Daten und Debug. Bei Projekt, Grafik und Daten zeigt der aktive Knopf seinen Unterbereich („Grafik · Sprites ▾“); ein Klick darauf öffnet ein Menü mit den Unterbereichen. → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**Hexadezimal** – eine Schreibweise von Zahlen zur Basis 16 mit den Ziffern 0 bis 9 und a bis f. In Quelltexten steht ein `$` davor: `$ff` ist 255. Binär schreibt man mit `%`: `%1010` ist 10.

**Hires / Multicolor** – Zwei Zeichenarten bei Zeichensätzen und Sprites: *Hires* hat feine Punkte mit einer Farbe, *Multicolor* hat doppelt breite Punkte, aber vier Farbwerte je Punkt. → [Zeichensatz-Editor](kapitel:zeichensatz), [Sprite- und PMG-Editor](kapitel:sprites)

## I

**IDE** – *Integrated Development Environment*, Entwicklungsumgebung: Editor, Übersetzer, Debugger und weitere Werkzeuge in einem Programm. VintageCoder ist eine IDE.

**Include** – das Einbinden einer anderen Datei in den Quelltext. Im Assembler mit `.include "datei.asm"` oder `#include <pfad>` für die Systembibliothek.

**Instrument / Hüllkurve (ADSR)** – Klangfarbe eines Tons; die Hüllkurve beschreibt den Lautstärkeverlauf: Attack (Anstieg), Decay (Abfall), Sustain (Haltepegel), Release (Ausklingen).

**Interleave** – der Abstand, mit dem aufeinanderfolgende Sektoren einer Datei auf der Diskette liegen; er bestimmt die Ladezeit. → [Disketten](kapitel:disketten)

**Interrupt** (deutsch: Unterbrechung) – der Prozessor unterbricht das laufende Programm, führt eine eigene Routine aus und macht dann an der alten Stelle weiter. Auslöser sind zum Beispiel der Grafikchip oder ein Zeitgeber.

**Interrupt Disable** (deutsch: Interruptsperre) – das Flag I des Prozessors. `sei` setzt es und sperrt damit den IRQ, `cli` gibt ihn wieder frei.

## K

**KERNAL** – das Betriebssystem der Commodore-Computer, fest im ROM. Es bietet Routinen wie `CHROUT` (ein Zeichen ausgeben), die man mit `jsr` aufruft.

**Kette** (Diskette) – eine Datei besteht aus Sektoren; jeder Sektor verrät, wo der nächste liegt. → [Disketten](kapitel:disketten)

**Kommentar** – Text im Quelltext, den der Übersetzer überliest. Im Assembler beginnt er mit `;` (oder `//`), im BASIC am Zeilenanfang mit `;`.

**Konfigurationsassistent** – der geführte Dialog zur Einrichtung von VintageCoder (Systeme, Emulatoren, ROMs, Hardware, Design, Projektordner). Er öffnet sich beim ersten Start von selbst, zeigt vor dem Schreiben eine Änderungsliste und lässt sich über das Menü **Hilfe** wieder aufrufen. → [Installation und Ersteinrichtung](kapitel:installation)

## L

**Label** (deutsch: Sprungmarke) – ein Name für eine Stelle im Programm. Im Assembler steht er für eine Adresse und endet mit einem Doppelpunkt (`start:`), lokale Labels beginnen mit einem Punkt (`.loop:`). Im BASIC ersetzt er eine Zeilennummer: `@schleife:` und `goto @schleife`.

**Listing** – die Datei `.lst`, die zu jeder Zeile des Quelltexts die Adresse und die erzeugten Bytes zeigt.

## M

**Makro** – eine benannte Abkürzung für mehrere Zeilen. Der Assembler setzt bei jedem Aufruf den Text des Makros ein. Ein Makro ist kein Unterprogramm.

**Maschinencode** – die Zahlen, die der Prozessor ausführt. Ein Assembler erzeugt sie aus deinem Quelltext.

**Modul (Cartridge) / Bank** – Steckmodul mit ROM, das beim Einschalten startet; Bänke sind umschaltbare Teile des Moduls, die an derselben Adresse erscheinen.

**Muster (Pattern) / Reihenfolge (Order)** – Ein Muster ist eine Tabelle mit fester Zeilenzahl; die Reihenfolge bestimmt, in welcher Abfolge die Muster gespielt werden.

## N

**Nibble** (deutsch: Halbbyte) – vier Bit, also genau eine Hexadezimalziffer. Ein Byte besteht aus zwei Nibbles.

## O

**Onion Skin** – (englisch, wird nicht übersetzt) Anzeige des vorigen Frames als blasser Schatten unter dem aktuellen, damit man Bewegungen sauber zeichnet.

**Opcode** – die Zahl, die einen Prozessorbefehl bezeichnet. Das Listing zeigt sie vor dem Operanden: bei `a9 02` ist `a9` der Opcode von `lda #`.

**Overflow** (deutsch: Überlauf) – das Flag V des Prozessors. Es zeigt, dass ein Ergebnis beim Rechnen mit Vorzeichen nicht mehr in ein Byte passt.

## P

**Palette** – Tabelle, die Farbnummern Farben zuordnet. Der MEGA65 hat 256 frei änderbare Einträge. → [Paletten](kapitel:paletten)

**Panel Maschine** – das Panel rechts im Hauptbereich Code: Ziel, Zustand und Ergebnis des letzten Builds, in einer Debug-Sitzung auch Register, Flags und das Bild des Emulators (Cmd/Strg+Alt+B). → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**PETSCII** – der Zeichencode der Commodore-Computer (Buchstaben, Grafikzeichen, Steuerzeichen wie „Bildschirm löschen“).

**Pixelwert** – die „Farbe“, die ein Bildpunkt als Nummer trägt (zum Beispiel 0 = durchsichtig); welche echte Farbe dahintersteckt, bestimmt ein Register oder die Palette. → [Sprite-Editor](kapitel:sprites)

**PLAY** – BASIC-65-Befehl des MEGA65, der eine Zeichenkette aus Noten abspielt. → [PLAY-Tracker](kapitel:play-tracker)

**PMG (Player/Missile-Grafik)** – Die Sprites des Atari: vier Player (8 Punkte breit) und vier Missiles. → [Sprite- und PMG-Editor](kapitel:sprites)

**Profil** – legt fest, welches System und welche Art von Datei ein Zeichensatz, Sprite oder Bildschirm ist (zum Beispiel `c64.char.hires`). → [Zeichensatz-Editor](kapitel:zeichensatz)

**Program Counter** (deutsch: Programmzähler) – das Register PC mit der Adresse des nächsten Befehls.

**Projekt** – ein Ordner mit einer Projektdatei (`.vcprj`), deinen Quelltexten und den Programmen aus dem Build.

**Projekt-Bereich** – der Hauptbereich **Projekt** (Cmd/Strg+Alt+0) mit den Unterbereichen Übersicht, Einstellungen, Ausgabe und Export. Hier stellst du ein, was für das ganze Projekt gilt. → [Projekte und Dateien](kapitel:projekte)

## Q, R

**Quelltext** – die Textdatei, die du schreibst (`.asm` für Assembler, `.bas` für BASIC).

**Raster-Interrupt** – Interrupt, den der Grafikchip in einer bestimmten Bildschirmzeile auslöst; ideal, um eine Spielroutine genau einmal je Bild aufzurufen.

**Register** – eine winzige Speicherzelle im Prozessor (A, X, Y) oder in einem Chip (zum Beispiel das Register der Rahmenfarbe bei `$d020`).

**Restzelle** – eine Zelle des Bildschirms, die nicht in das Tile-Raster passt. → [Bildschirm und Tiles](kapitel:bildschirm-kacheln)

**ROM** – fest eingebauter Speicher eines Computers mit Betriebssystem, BASIC und Zeichensatz. VintageCoder liefert keine Original-ROMs mit; du legst deine eigenen Abbilder bereit.

## S

**Segment** – Zusammenhängender Block erzeugter Bytes an fester Adresse; `.segment` gibt ihm Namen und erlaubten Bereich (Fehler E301 bei Verletzung).

**Seitenleiste** – die Spalte links in den Hauptbereichen Code, Grafik, Musik und Daten mit dem Dateibaum des Projekts (Cmd/Strg+B). → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**Sektor** – ein Stück einer Diskette (meist 256 Byte); Spur und Sektor geben seine Lage an. → [Disketten](kapitel:disketten)

**SID / POKEY** – Klangchips des C64 (3 Stimmen) bzw. Atari (4 Stimmen).

**Snapshot** (deutsch: Momentaufnahme) – Im Bereich Debug liest er aus dem angehaltenen Rechner Bildschirm, Zeichensatz und Sprites und legt sie als Dateien ab.

**Sprite-Zeiger** – Ein Byte (beim C64 `$07F8`+n), das dem Grafikchip sagt, in welchem 64-Byte-Block die Daten eines Sprites liegen (Adresse geteilt durch 64).

**Startprogramm** – das Programm eines Projekts, das F5 startet. Du legst es im Projekt-Bereich fest (Unterbereich **Einstellungen**, Feld **Start-Programm**).

**Steuerzeichen** – ein Zeichen, das etwas bewirkt statt etwas anzuzeigen, zum Beispiel „Bildschirm löschen“. In Quelltexten schreibt man sie in geschweiften Klammern: `{clr}`.

**Stimme (Kanal)** – eine Tonspur, die ein Klangchip gleichzeitig spielen kann. → [Tracker](kapitel:tracker)

## T

**Takt** (Tracker) – die Zahl der Bilder je Zeile; bestimmt das Tempo. → [Tracker](kapitel:tracker)

**Target** – siehe *Zielsystem*. In der Projektdatei und im Quelltext (`.target c64`) steht die Kennung des Zielsystems.

**Tile / Tileset / Map** – Ein Tile ist ein Baustein aus mehreren Zeichen (z. B. 2×2). Ein Tileset sammelt Tiles, eine Map (Screen-Bank) sagt, welches Tile wo steht. → [Bildschirm- und Tile-Editor](kapitel:bildschirm-kacheln)

**Tracker** – Musikprogramm, in dem Noten in Tabellen stehen: Spalten sind Stimmen, Zeilen sind Zeitschritte. → [Der Tracker](kapitel:tracker)

## V

**VC-Standard** – die eigenen Zeichensätze von VintageCoder (frei unter CC0, weitergebbar), die ohne ROM an die Stelle der Original-Schrift treten. → [Zeichensatz-Editor](kapitel:zeichensatz)

**Videonorm (PAL/NTSC)** – Fernsehnorm mit 50 bzw. 60 Bildern pro Sekunde; bestimmt Farbaussehen (Atari) und Tempo von Musik.

## Z

**Zeichensatz** – die Tabelle, die jedem Bildschirmcode ein Bildpunktmuster (meist 8×8 Punkte) zuordnet. → [Zeichensatz-Editor](kapitel:zeichensatz)

**Zelle** – ein Platz auf dem Textbildschirm (ein Zeichen groß); im Tracker ein Eintrag aus Note und Instrument. → [Bildschirm und Tiles](kapitel:bildschirm-kacheln)

**Zen-Modus** – blendet Seitenleiste, Ablage, Panel und Statusleiste aus, damit nur der Editor bleibt (Cmd/Strg+Alt+Z). → [Die Oberfläche im Überblick](kapitel:oberflaeche)

**Zeropage** – die ersten 256 Bytes des Speichers (Adressen `$00` bis `$ff`). Der Prozessor erreicht sie mit kürzeren und schnelleren Befehlen.

**Zielsystem** – der alte Computer, für den du programmierst: C64, C128, Plus/4 / C16, VC-20, Atari 800 XL/XE oder MEGA65.

**Zielzeichensatz** – Der Zeichensatz, der beim Export aus allen benutzten Zeichen aller Tiles entsteht.
