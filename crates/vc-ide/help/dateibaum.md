# Dateibaum: Marken und Farben

Jede Datei im Baum trägt hinter dem Namen eine **Marke** aus drei bis vier Buchstaben. Sie zeigt die Gruppe der Datei und steht immer als Text da, nie nur als Farbe.

| Marke | Gruppe |
|---|---|
| ASM | Assembler-Quelltext |
| BAS | BASIC-Quelltext |
| TRK, PLAY | Musik (Tracker, PLAY-Song) |
| SPR, CHR | Sprites, Zeichensätze |
| SCR, MAP, PAL | Bildschirme, Tilesets, Paletten |
| NOT | Notizen (Markdown) |
| (ohne Marke), TXT, BIN | Sonstige Dateien, Text, Binärdaten |

**Quelldateien** (Assembler und BASIC, auch Include-Dateien) zeigen statt dieser Marke ihren Zustand im Projekt, mit einem Symbol vor dem Namen und einer Marke rechts:

| Marke | Bedeutung |
|---|---|
| ★ START | Start-Programm: wird gebaut und mit F5 gestartet |
| ▶ PRG | Programm des Projekts: wird mitgebaut |
| ↳ INC | eingebunden: kein Programm, ein Programm holt die Datei per `#include` |
| ○ AUS | nicht aktiv: kein Programm und nirgends eingebunden (Name gedämpft). Rechtsklick ▸ **Als Programm aufnehmen** |

„Eingebunden“ berechnet VintageCoder aus den `#include`-Zeilen der Programme (auch verschachtelt); Systembibliotheken in `<…>`, `.incbin` und Pfade aus Makros zählen nicht. Mit dem Schalter **Nur aktive** unter dem Filterfeld blendest du die Dateien mit AUS aus.

Weitere Zeichen im Baum:

- **Diskette (Anwender):** Die Turbo-BASIC-XL-Diskette, die dir gehört, trägt diese Marke. Der Hinweis dazu: nicht einchecken, sie darf nicht jeder weitergeben.
- **Ordner** haben einen Pfeil zum Auf- und Zuklappen; die aufgeklappten Ordner merkt sich VintageCoder je Projekt.
- Die **gewählte Datei** ist hervorgehoben. Ein Punkt am Reiter im Dokumentenfeld zeigt ungespeicherte Änderungen.

## Bedienung
- **Klick** öffnet eine Datei; ein Diskettenabbild (`.d64`, `.d71`, `.d81`, `.atr`) öffnet im Disk-Editor.
- **Pfeiltasten** wechseln die Zeile, Rechts und Links klappen Ordner auf und zu, Enter öffnet. **F2** benennt um, **Entf** löscht (in den Papierkorb).
- **Rechtsklick** (oder die Menütaste) öffnet das Kontextmenü: Öffnen, Neue Datei, Neue Notiz, Neuer Ordner, Umbenennen, Löschen, Als Include einfügen, Als Programm aufnehmen (macht eine Quelldatei zum Programm des Projekts), Als Start-Programm, Pfad kopieren, Im Ordner zeigen; auf freier Fläche außerdem Alle zuklappen, Neu einlesen und Verschieben rückgängig.
- **Ziehen** verschiebt eine Datei oder einen Ordner in einen anderen Ordner; die Pfade in den Quelltexten werden angepasst.
- Die Knöpfe über dem Baum: Dateien filtern, Neue Datei, Neuer Ordner, Projekt schließen.

## Projektstruktur
Im Bereich Projekt auf der Seite **Projektstruktur** (Cmd/Strg+Alt+G) siehst du, welche Programme welche Dateien einbinden: als aufklappbare Liste oder als Graph mit Pfeilen. Ein Klick wählt eine Datei, Doppelklick oder Enter öffnet sie. **Vergrößern** gibt der Struktur den ganzen Bereich; Esc kehrt zurück. Im Graph zoomst du mit Plus und Minus oder dem Mausrad, verschiebst mit den Pfeiltasten oder durch Ziehen, 0 passt ein. Im Kontextmenü des Baums zeigt **In Projektstruktur zeigen** die Datei dort an.

Zusätzlich zu den Marken des Baums gibt es **◆ MED** (Medium wie Sprite oder Bildschirm), **✕ FEHLT** (die Datei gibt es nicht) und **↻ ZYKLUS** (die Dateien binden sich gegenseitig ein).

Grenzen: Erfasst sind nur Include-Anweisungen im Quelltext mit Pfad in Anführungszeichen. Nicht erfasst sind `.incbin`, Systembibliotheken in spitzen Klammern sowie Pfade aus Makros und Bedingungen.
