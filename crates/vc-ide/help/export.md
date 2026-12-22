# Export

Die Editoren für Sprites, Zeichensätze, Paletten, Tiles, Bildschirme und Songs haben den Knopf **Exportieren …** (Menü Datei ▸ Exportieren …, **Cmd/Strg+Umschalt+E**). Er öffnet den Export-Dialog für die Datei, die im Editor offen ist. Einen Streifen mit Ausgabedatei und dem Chip „aktuell“ oder „veraltet“ gibt es in der Oberfläche noch nicht.

![Der Dialog „Exportieren“ über dem Sprite-Editor für graphics/bit.vcsprite. Oben die Formate Assembler, Konstanten, Binär, PRG und BASIC DATA (Assembler gewählt), darunter das Feld Name mit „bit“ und der erzeugte Assembler-Text. Unten stehen die bereiten Dateien, die Auswahl „Ziel im Quelltext“ mit figur.asm und die Knöpfe „Abbrechen“, „Im Emulator testen“, „In Projekt speichern“, „Als Include einfügen“ und „In Quelltext kopieren“.](bild:grafik-exportieren "Der Export-Dialog mit Format, Name, erzeugtem Text und Zielwahl.")

Die exportierten Dateien und die Formate sind frei nutzbar (siehe [Lizenz und Danksagungen](help:license)).

## Der Dialog
- **Format** (Segmentschalter):

| Format | Datei in `build/export/` | Inhalt |
|---|---|---|
| Assembler | `<name>.asm` | Daten als `.byte`-Zeilen mit Labels, dazu Konstanten (Farben, Maße, bei Sprites Anzahl und Modi) |
| Konstanten | `<name>.inc` | `<name>_len` je Teil und, wenn eine Adresse angegeben ist, `<name>_addr` |
| Binär | `<name>.bin` | die Rohdaten, bei mehreren Teilen eine Datei je Teil |
| PRG | `<name>.prg` | die Rohdaten mit Ladeadresse |
| BASIC DATA | `<name>.data.bas` | `DATA`-Zeilen mit Label `@<name>`, einzubinden mit `#include` (siehe [BASIC](help:basic-directives)) |

- **Name:** das Label, das als Präfix der Namen im Export dient.
- **Adresse:** bei *Konstanten* optional, bei *PRG* die Ladeadresse (`$2000`, `0x2000` oder dezimal). Eine ungültige Eingabe wird rot, bei PRG sperrt sie die Aktionen.
- **Dateiliste:** die Dateien, die dieses Format erzeugt, mit ihren Größen.
- **Loader mitliefern:** nur bei BASIC DATA. Statt nur der Daten entsteht ein Programmteil, der sie in den Speicher lädt, den Speicher dafür schützt und sie auf Wunsch anzeigt (siehe [DATA-Loader](help:basic-directives)). Er geht auf dem C64, C128, Plus/4, C16, VC-20, MEGA65 und Atari; welche Medien je System gehen, steht unter [DATA-Loader](help:basic-directives). Wo es keinen Loader gibt, steht an seiner Stelle **Einleseroutine mitliefern**.
- **Einleseroutine mitliefern:** nur bei BASIC DATA und dort, wo es keinen Loader gibt (PET, VC-20-Zeichensatz ab 8 KB, Sprites auf Plus/4, C16 und VC-20, Paletten außer auf dem MEGA65, Maps, Tracker-Songs außer auf dem C64, Tile-Bänke auf PET und VC-20): Die Routine liest die DATA-Zeilen mit POKE ab der **Adresse** in den Speicher (Aufruf mit GOSUB).
  - **Gleich aktivieren:** der Aufruf zeigt das Sprite, den Zeichensatz oder den Bildschirm auch an; sonst lädt er nur.
  - **Speicherplatz:** *Automatisch* oder *Eigene Adresse* (ein Fehler steht unter dem Feld).
  - **Belegung:** Zielbereiche, Schutzgrenze, danach freier Speicher, Platz im Programm, Ladezeit und der Aufruf. Ohne passendes Programm sind die Zahlen als geschätzt gekennzeichnet.
- **Ziel im Quelltext:** der geöffnete Quelltext, in den eingefügt wird (Assembler bei Format Assembler, BASIC bei BASIC DATA).
- **Vorschau:** rechnet den aktuellen Stand der Editor-Datei, auch ungespeicherte Änderungen, in einem temporären Ordner aus; dort entsteht nichts im Projekt. Reiter: *Text* und, außer bei BASIC DATA, *Hex* (die ersten Bytes der ersten Datei). Darunter steht „Bereit: n Dateien, n Byte“ oder, rot, der Fehler.
- Es gibt keine Auswahl eines Assembler-Dialekts (es gibt nur `vcasm`) und keine Komprimierung.

## Aktionen
- **Im Emulator testen:** speichert, exportiert als Assembler, startet den Build des Projekts und das Programm wie F5. Mit Loader entsteht stattdessen das kleine Programm `build/export/loader_test.bas` (Aufruf und Loader), das gebaut und gestartet wird.
- **In Projekt speichern:** speichert die Editor-Datei und schreibt die Dateien des gewählten Formats nach `build/export/`. Der Dialog bleibt offen.
- **Als Include einfügen** (bei Assembler und BASIC DATA): speichert, exportiert und fügt eine `.include`-Zeile in den unter **Ziel im Quelltext** gewählten Quelltext ein. Mit Loader ist es die Zeile `#include "…" loader`, die die Mediendatei selbst einbindet; die Meldung nennt den Aufruf. Kein passender Quelltext offen: Öffne zuerst die Datei, in die eingefügt werden soll.
- **In Quelltext kopieren** (bei Assembler und BASIC DATA): schreibt den Text selbst an die Cursorzeile dieses Quelltexts, ohne Include. Mit Loader kommt er ans **Ende** der Datei, weil er mit `END` beginnt; rufe ihn am Programmanfang mit `GOSUB` auf.

Ohne die Datei zu öffnen: Rechtsklick auf eine Sprite-, Player/Missile-, Zeichensatz-, Bildschirm- oder Palettendatei im Projektbaum ▸ **Mit Loader einfügen …**.

## Automatischer Export
Zum Einbinden in ein Programm brauchst du den Export nicht: `.include "graphics/hero.vcsprite"` wandelt die Datei beim Build selbst um (siehe [Mediendateien einbinden](help:asm-media)). Der Dialog ist der manuelle Weg mit freier Wahl von Format, Name und Adresse. Auf der Kommandozeile: `vcc media export datei --format asm|inc|bin|prg|data`.
