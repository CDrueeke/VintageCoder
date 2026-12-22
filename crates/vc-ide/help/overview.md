# Projekt-Übersicht

Den Zustand deines Projekts siehst du an mehreren Stellen: im Bereich **Projekt**, im Projektbaum, im Panel **Maschine**, in der Speicherkarte (**Daten ▸ Speicher**) und in der Ablage unter dem Editor.

## Seite „Übersicht“ im Bereich Projekt
Der Hauptbereich **Projekt** (Cmd/Strg+Alt+0) hat die Seiten **Übersicht**, **Einstellungen**, **Ausgabe** und **Export** im Menü des Knopfs in der Kopfzeile. Die Seite **Übersicht** zeigt Name, Ort, Zielsystem, Start-Programm, Emulator und den letzten Build; unter **Hinweise** stehen fehlende Dateien und Probleme der Projektdatei.

- **Einstellungen:** Name, Beschreibung, Start-Programm, Videonorm, **Speicher** (VC-20 und Plus/4 / C16), Emulator und Startziel, bei BASIC-Projekten die Karte **BASIC**, die Liste **Weitere Programme** (jede Datei ein eigenes Programm; Teile eines Programms mit `#include` einbinden; eine neue Datei nimmst du im Projektbaum per Rechtsklick ▸ **Als Programm aufnehmen** auf), die Karte **ROMs im Projekt** (siehe [ROM-Dateien](help:roms)) die Karte **Editoren** (Checkboxen: abgewählte Editoren sind in diesem Projekt ausgeblendet; Code, Projekt, Debug, Einstellungen und Hilfe bleiben immer) und eingeklappt **Erweitert** (illegale Opcodes, Sitzung wiederherstellen, Projektbild, bei alten Projekten mehrere Ziele). Das Zielsystem ist nur Anzeige.
- **Umbenennen:** Eine Änderung am Feld **Name** benennt nach Rückfrage Ordner und Projektdatei um; Vorhandenes wird nie überschrieben.
- **Ausgabe:** letzter Build, erzeugte Dateien mit **Im Ordner zeigen** und die **Diskette** mit ihrer Inhaltsliste.
- **Export:** **Als Paket sichern**, **Paket öffnen** und **Projekt kopieren**.

## Projektpaket (.vcpack)
Ein VintageCoder-Paket ist eine Datei (ZIP) mit Quelltext, Medien, Projektdatei, Angaben und Prüfsummen. Es wird nichts gesendet.

**Sichern** (**Datei ▸ Als Paket sichern …** oder die Seite **Export**):

- Voreinstellungen **Weitergabe** (ohne Build-Ergebnisse und Disketten-Abbilder), **Fehlerbericht** (mit Build-Ergebnissen und dem Feld „Was geht schief?“, beigelegt als `BERICHT.md`) und **Archiv** (mit Build-Ergebnissen und Disketten-Abbildern, bei gleichem Inhalt gleiche Datei).
- **ROMs mitnehmen** ist an, wenn unter `roms/` im Projekt Dateien liegen; der Schalter nimmt sie heraus.
- Nie im Paket: versteckte Dateien wie `.git`, Kopien der Standardzeichensätze, Einstellungen. Das Startziel wird aus der Projektdatei entfernt.
- Die **Prüfliste** nennt unter anderem absolute Pfade, Adressen im lokalen Netz, Zugangsdaten und Einbindungen von außerhalb. Warnungen bestätigst du, Fehler verhindern das Speichern. Die Suche ist ein Netz, kein Beweis.
- Eingebundene Dateien von außerhalb des Projektordners kommen unter `extern/` mit und stehen in Dateiliste und Prüfliste. ROMs, Kopien von Standardzeichensätzen, versteckte und ausführbare Dateien werden von außerhalb nie mitgenommen.
- Eine vorhandene Datei wird nicht ersetzt.

**Öffnen** (**Datei ▸ Paket öffnen …**, Startseite, Seite **Export**, die Datei auf das Fenster ziehen oder nach der Installation doppelklicken): VintageCoder prüft das Paket und zeigt Angaben und Inhalt, bevor etwas entpackt wird. Entpackt wird immer in einen neuen Ordner; ist der Name belegt, wird ein freier vorgeschlagen. Ordner, Projektname und Projektdatei erhalten diesen Namen; enthält das Paket Dateien unter `extern/`, bleibt die Ordnerstruktur erhalten und das Projekt behält seinen Namen in einem Unterordner. Beim Öffnen werden keine Dateien ausgeführt. Ein Paket mit unzulässigen Einträgen (etwa Pfade nach außerhalb, Verknüpfungen, falsche Prüfsummen) wird ganz abgelehnt.

## Projektbaum
Die Seitenleiste **Projekt** (Bereiche Code, Grafik, Musik, Daten) zeigt alle Dateien mit Art-Marke (siehe [Dateibaum](help:filetree)). Ein Knopf mit Lupe filtert die Dateien nach Namen.

## Speicher
Das rechte Panel **Maschine** (Cmd/Strg+Alt+B) zeigt unter **Letzter Build** nach dem Build, wo dein Programm im Speicher liegt: Quelle, Programm, Größe, Start (SYS) und eine Tabelle der Segmente (zur genauen Belegung siehe [Memory Map](help:memmap)). Vorher steht dort „Noch kein Build. Starte ihn mit F7.“ Während einer Debug-Sitzung zeigt das Panel außerdem Register, Flags und, wo der Emulator es liefert, das Bild der Maschine. Die **grafische Speicherkarte** findest du im Hauptbereich **Daten** unter **Speicher**; sie zeigt den Adressraum als Raster aus 256 Seiten und das Programm aus dem letzten Build darin (siehe [Memory Map](help:memmap)).

## Letzter Build
Die Ablage unter dem Editor (Cmd/Strg+J) zeigt im Reiter **Ausgabe**, was beim Build und Starten geschehen ist, und im Reiter **Probleme** die Fehler und Warnungen mit Datei und Zeile. Die Statusleiste nennt das Ergebnis („Build fertig: … Bytes“ oder „Build: … Fehler“). Siehe [Build und Starten](help:build).

## Ziel und Verbindung
- Der Knopf **Startziel** in der Kopfzeile (zum Beispiel „C64 · VICE x64sc“) zeigt, wohin F5 startet. Ein Klick öffnet die Auswahl.
- Auf der Startseite zeigt der Kasten **Toolchain und Hardware**, welche Emulatoren gefunden wurden („bereit“ oder „nicht gefunden“).
- Die allgemeine Wahl von Emulator und Startziel steht in den Einstellungen, siehe [Einstellungen](help:settings). Die Seite **Einstellungen** im Bereich Projekt zeigt das Zielsystem des Projekts mit seiner Variante (zum Beispiel PAL oder NTSC).

## Editoren
Neue Dateien legst du mit dem Knopf **Neue Datei** über dem Projektbaum an (Art Assembler, BASIC, Text oder Notiz). Sprites, Zeichensätze, Tiles, Bildschirme und Paletten bearbeitest du im Bereich **Grafik**, Songs im Bereich **Musik** (Tracker), Disketten im Bereich **Daten** (Neue Diskette im Disk-Editor). Das Debuggen hat den Bereich **Debug**. Siehe [Sprites, Zeichensätze, Songs](help:graphics) und [Disk-Editor](help:disks).

**Starten** (F5) und **Build** (F7) stehen oben in der Kopfzeile, siehe [Build und Starten](help:build).
