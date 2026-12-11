# Disk-Editor

Der Disk-Editor öffnet Diskettenimages der Formate **D64**, **D71**, **D81** und **ATR** (Atari: DOS 2.0S, DOS 2.5, MyDOS). Du findest ihn im Hauptbereich **Daten**, zweite Reihe **Disk**. Er läuft auch ohne Projekt; nur zum Übernehmen von Dateien ins Projekt muss eines offen sein.

Öffnen:
- Klick auf das Image im Projektbaum,
- Knopf **Diskette öffnen …** im Disk-Editor,
- das Image aus Finder oder Explorer auf das Fenster ziehen,
- die Befehlspalette (Cmd/Strg+K) mit dem Befehl **Diskette öffnen …**.

Ein leeres Image legst du mit **Neue Diskette …** an (Format D64, D71, D81 oder ATR, dazu Name und Kennung; bei ATR stattdessen die Wahl des DOS: **DOS 2.0S** als Vorgabe, **DOS 2.5 (erweiterte Dichte)** oder **MyDOS** mit 720 bis 65535 Sektoren). Es ist immer nur ein Image offen.

## Bedienung
Links die Karte **Diskette** (Format, Belegung, Aktionen), in der Mitte **Verzeichnis** und **Belegungskarte**, rechts der **Sektor**.
- **Speichern** schreibt das Image, **Speichern unter …** speichert eine Kopie unter neuem Namen. **Dateien ablegen …** legt Dateien auf die Diskette (nicht bei einer Diskette ohne Dateisystem). Du kannst eine Datei auch aus dem Projektbaum auf den Disk-Editor ziehen. Cmd/Strg+S speichert ebenfalls. Nicht gespeicherte Änderungen („Image ungespeichert“) gehen beim Schließen verloren; **Diskette schließen** fragt vorher nach.
- **Datei löschen:** die Zeile wählen und **Datei löschen** drücken (oder die Taste Entf). Die Blöcke werden frei; **Rückgängig** holt die Datei zurück, in der Abbilddatei wirkt es erst beim Speichern. Geschützte Dateien (Schloss) und MyDOS-Ordner mit Inhalt bleiben stehen.
- **Verzeichnis:** die Dateien mit Namen (PETSCII bei Commodore, ATASCII bei Atari), Typ, Blöcken, Größe und Start. Ein Schloss zeigt eine geschützte Datei, **Autostart** die Startdatei.
- **Prüfen** prüft BAM bzw. VTOC, Verzeichnis und Dateiketten; das Ergebnis steht im **Prüfbericht**.
- **Belegungskarte:** eine Zeile je Spur, ein Kästchen je Sektor. Die Farben bedeuten Gewählte Datei, Belegt, Verzeichnis und Kopf/BAM; Sektoren mit Fehlern sind rot. **Kette zeigen** färbt alle Sektoren der gewählten Datei. Ein Klick oder die Pfeiltasten wählen den Sektor.
- **Sektor** (Karte rechts): zeigt die Bytes des gewählten Sektors in Hex und als Zeichen; Zeigerbytes sind hervorgehoben. **Folgen ▶** springt zum Folgesektor („Kettenende“ am Ende), **Zurück** geht den Weg zurück.
- **Im Emulator einlegen** startet den Standard-Emulator des Systems mit dieser Diskette (Laufwerk 8 bei Commodore, D1: bei Atari). Das Image muss vorher gespeichert sein; sonst ist der Knopf gesperrt.

## Dateien ins Projekt übernehmen
Mit dem Häkchen je Datei (Spalte **Vormerken**) wird sie vorgemerkt; **Alle**, **Keine**, **Programme** und **BASIC** wählen mehrere auf einmal. Danach erscheint links das Feld **Übernahme**. **Ins Projekt übernehmen** schreibt die Dateien in den **Zielordner im Projekt**; er muss innerhalb des Projekts liegen. Optionen:
- **BASIC als Quelltext:** das tokenisierte Programm wird in lesbaren, nummerierten Text zurückübersetzt.
- **Originaldatei behalten:** zusätzlich die unveränderte Datei.
- **Auch als Assembler:** Maschinenprogramme als Quelltext. Das ist rein mechanisch, Daten erscheinen als Befehle und müssen von Hand geprüft werden.

## Formate
| Format | System | Aufbau |
|---|---|---|
| D64 | C64, 1541 | 35 Spuren, 683 Sektoren |
| D71 | C64/C128, 1571 | 70 Spuren (2 Seiten), 1366 Sektoren |
| D81 | C64/C128/MEGA65, 1581 | 80 Spuren zu 40 Sektoren, 3200 Sektoren |
| ATR | Atari, DOS 2.0S | 720 Sektoren zu 128 Byte |
| ATR | Atari, DOS 2.5 (erweiterte Dichte) | 1040 Sektoren zu 128 Byte |
| ATR | Atari, MyDOS | 720 bis 65535 Sektoren, ab 720 mit 256 Byte, mit Unterordnern |

Atari-Disketten mit DOS 2.0S, DOS 2.5 und MyDOS lassen sich lesen, beschreiben und umordnen; **Dateien ablegen …** legt ins Hauptverzeichnis. Ein Abbild mit Schreibschutz-Kennzeichen im ATR-Kopf bleibt unverändert.

Ein Projekt kann sein Image beim Bauen schreiben lassen: Abschnitt `disk` der Projektdatei (Format, Name, Ausgabedatei, Programme), im Dialog „Neues Projekt“ unter **Diskette** wählbar. Inhalt und Reihenfolge stellst du im Bereich **Projekt**, Seite **Ausgabe**, in der Karte **Disketten** ein: gebaute Programme und Projektdateien, je mit dem Namen auf der Diskette. Dateien aus den Editoren (Zeichensatz, Sprites, Bildschirm, Kacheln, Palette, Song) werden beim Bauen als **Binärdatei mit Ladeadresse** geschrieben (Spalte **Ladeadresse**, je Teil ein Eintrag); ohne Adresse kommt die Datei unverändert mit.

## Mehrere Disketten je Projekt
Jede Diskette hat in der Karte **Disketten** einen Reiter (Name, Format, Marke **Startdiskette** an der ersten). **+ Diskette** legt eine zusätzliche an, mit eigenem Format, Diskettennamen, eigener Abbilddatei und eigener Liste. Beim Bauen werden alle geschrieben.
- **Als Startdiskette** tauscht die gezeigte Diskette mit der ersten; jede behält ihre Abbilddatei.
- **Belegung** zeigt, wie voll das Abbild des letzten Baus ist; die Spalte **Blöcke** (Atari: **Sektoren**), was jeder Eintrag belegt („–“, solange ein Programm noch nicht gebaut ist). Passt etwas nicht oder fehlt eine Datei, steht der Hinweis bei der betroffenen Diskette.
- Dieselbe Datei darf auf mehrere Disketten, auch unter anderem Namen.
- Die **Reihenfolge** der Einträge änderst du mit **↑**/**↓** oder durch Ziehen am Griff **⠿** vor der Nummer; eine Linie zeigt, wo der Eintrag landet, **Esc** bricht ab.
- Die erste Diskette ist die **Startdiskette**: Sie meint der Platzhalter `{disk}`.
- **Beim Start einlegen** (bei jeder weiteren Diskette): **nicht** (Vorgabe) oder Laufwerk 9, 10, 11 (Atari: D2:, D3:, D4:). Die Startdiskette gehört auch ohne diese Wahl zum Start (siehe [Bauen und Starten](help:build)). Jedes Laufwerk darf nur einmal vergeben sein.
  - **VICE** (C64, C128, Plus/4, C16, VC-20): alle Laufwerke mit passendem Laufwerkstyp (D64: 1541, D71: 1571, D81: 1581). In Laufwerk 8 liegt die Startdiskette.
  - **atari800:** Die Laufwerke werden ohne Lücke gefüllt; D3: gibt es nur, wenn auch D2: belegt ist.
  - **Altirra, Xemu (MEGA65) und echte Geräte** legen weitere Disketten nicht ein; die Ausgabe sagt das beim Start. Dasselbe gilt für den Start im Debugger.
- Ohne eigene Angabe heißen die Abbilder `build/<Ordner>.<format>`, `build/<Ordner>-2.<format>`, `build/<Ordner>-3.<format>`. Das Feld **Abbilddatei** ändert das; die Endung muss zum Format passen. Außerhalb von `build/` nimmt das Feld keine schon vorhandene Datei an.
- Zwei Disketten mit derselben Abbilddatei sind ein Fehler, auch wenn sich nur Groß- und Kleinschreibung unterscheiden. Dasselbe gilt für eine Abbilddatei, die zu den Eingaben des Projekts gehört.
- Fehlt für eine Diskette etwas oder passt es nicht darauf, wird kein Abbild geschrieben; die vorhandenen bleiben, wie sie sind.
- **Diskette entfernen** nimmt eine Diskette aus dem Projekt (die gebaute Datei bleibt liegen). Entfernst du die erste, rückt die nächste nach. Disketten ohne eigene Abbilddatei bekommen dabei die Vorgabe ihres neuen Platzes.
- In der Projektdatei steht die erste Diskette weiter unter `disk`, alle weiteren unter `disks`. VintageCoder bis 0.3.x schreibt nur die erste und lässt `disks` beim Speichern stehen.

## Kommandozeile
`vcc disk <format> -o ausgabe --add datei[:NAME[:TYP]]` erzeugt ein Image (`d64`, `d71`, `d81`, `atr [--boot prog.xex]`). Bei `d64`, `d71` und `d81` legt `:TYP` den Dateityp fest: `PRG` (Standard), `SEQ` oder `USR` (zum Beispiel `--add daten.txt:KONFIG:SEQ`); `REL` wird nicht angelegt. Das Directory-Listing zeigt den Typ, die Projektdatei und der Disk-Editor legen weiter PRG an. Bei ATR wählt `--format sd|ed|mydos|mydos:SEKTOREN` das Dateisystem, `--mkdir NAME` legt bei MyDOS einen Ordner an, Namen dürfen dann `ORDNER/NAME.EXT` heißen. `vcc disk atr -o neu.atr --base alt.atr` ändert eine Kopie, das Ausgangsabbild bleibt unverändert. `vcc disk list x.d64` zeigt das Verzeichnis und prüft die BAM, `vcc disk extract x.d64 NAME -o datei` holt eine Datei zurück. Die Images sind mit `c1541` gegengeprüft.
