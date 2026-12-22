# BASIC debuggen

> **Experimentell.** Der BASIC-Debugger ist nur für den C64, BASIC V2 und VICE 3.10 unter macOS gebaut und gemessen. Die Bedienung ist noch nicht von Hand geprüft, und andere Systeme oder Versionen sind nicht untersucht. Fehler sind möglich; die Assembler-Ansicht des Debuggers bleibt davon unberührt.

Ein Programm in BASIC V2 für den **C64** kannst du mit **VICE** Anweisung für Anweisung verfolgen: **F6** baut und startet es wie ein Assembler-Programm (siehe [Debugger](help:debugger)). Die BASIC-Ansicht gibt es nur für den C64 mit VICE; bei anderen Zielsystemen und Geräten arbeitet der Debugger auf Maschinenebene und sagt, warum.

## Anhalten und Schreiten
- **Haltepunkte** setzt du wie gewohnt auf eine Quellzeile (Editor oder Debugger, auch während das Programm läuft). Gehalten wird an der ersten Anweisung der Zeile.
- **Hinein** führt eine Anweisung aus, **Über** behandelt ein `GOSUB` als Ganzes, **Raus** läuft bis zum `RETURN` des innersten Unterprogramms.
- Der Schalter **Anweisung | Zeile** bestimmt, ob ein Schritt eine Anweisung oder die ganze Zeile geht.
- Leere Anweisungen (`::`) und die Zeilen eines DATA-Loaders (`#include … loader`) überspringt der Debugger.
- **Anhalten** kann mitten in einer Anweisung landen, etwa beim Warten auf `INPUT`; die Kopfzeile sagt das.
- Läuft eigener Maschinencode (`SYS`, `#asm`), schaltet die Disassembly dazu, und die Schritte gelten Befehlen.

## Bedingungen und Ignorieren
In der Liste **Haltepunkte** legt **+** auch einen Punkt nach **BASIC-Zeile** an; der Stift an einem vorhandenen Punkt ändert ihn. Bedingung und Ignorieren gelten für die laufende Sitzung.

- **Bedingung:** Du schreibst sie wie nach `IF`, zum Beispiel `i>=50 and s>1000` oder `n$="x" and f(2)=i`. Gehalten wird nur, wenn sie zutrifft; leer heißt immer.
- **Ignorieren:** überspringt die ersten N Durchläufe der Zeile. Erst danach wird die Bedingung geprüft.
- **Treffer:** Die Liste zeigt je Punkt **Treffer N**: so oft wurde die Zeile bisher erreicht, übergangene Male mitgezählt. Mit neuer Bedingung oder neuem Ignorieren zählt er neu.
- **Möglich sind:** Zahlen, Strings in `"…"`, Variablen und Feldelemente (auch lange Namen aus `#longnames`), `+ - * / ^`, Vergleiche, `and`, `or`, `not` und die Funktionen `len`, `left$`, `right$`, `mid$`, `asc`, `abs`, `int`, `sgn`, `peek`. `FN`, `TI`, `ST` und die übrigen Funktionen gehen nicht.
- Beim Anlegen wird geprüft: Die Variable muss im Programm vorkommen, Zahl und String dürfen nicht gemischt werden. Gibt es sie beim Halt noch nicht, zählt sie wie im BASIC als 0 oder leer.
- Groß- und Kleinschreibung in Strings zählt nur, wenn dein Programm selbst Großbuchstaben in Strings verwendet.
- Lässt sich die Bedingung beim Halt nicht auswerten (etwa Division durch 0), hält das Programm an und die Meldung steht unter der Liste.
- **Tempo:** Der Emulator hält bei jedem Durchlauf der Zeile an, auch wenn es dann weitergeht. Gemessen sind gut 20 ms je Durchlauf (VICE 3.10, macOS): In einer Schleife mit 1000 Durchläufen dauert das gut 20 Sekunden. Setz solche Punkte nicht in die innerste Schleife. Die Uhr `TI` des C64 läuft während der Halte nicht weiter.

## Was du siehst (nur lesen)
- **Aufrufkette:** die offenen `GOSUB` und `FOR` mit Zeile und Anweisung; ein Klick zeigt die Stelle im Quelltext.
- **Variablen:** Name, Typ und Wert; Felder als Raster, Strings mit Länge und Speicherort. Seit dem vorigen Halt Geändertes trägt einen Punkt. Werte lassen sich nicht ändern.
- **Verlauf:** die Anweisungen der bisherigen Halte, neueste oben.
- **Speicher** und **Stack** wie bei Assembler.

## Grenzen
- Die BASIC-Ansicht ist mit VICE 3.10 unter macOS geprüft, mit anderen Versionen und Systemen nicht gemessen.
- Erkannt wird das BASIC-ROM des C64. Ist es unbekannt, bleibt es bei der Maschinenebene. Passt nur die Stelle des Haltepunkts, werden Variablen und Aufrufkette als Deutung gekennzeichnet.
- Verändert das Programm sich selbst (`NEW`, `LOAD`, eingetippte Zeilen), stimmen die Quellzeilen nicht mehr; der Debugger meldet die Abweichung.
- Programme, die das BASIC-ROM ausblenden, halten in dieser Zeit nicht.
- Beobachten von BASIC-Ausdrücken und Ändern von Variablen gibt es noch nicht.
