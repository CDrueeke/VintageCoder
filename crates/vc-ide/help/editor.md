# Editor

Der Editor hebt Assembler und BASIC farbig hervor. Du findest ihn im Bereich **Code**: links der Projektbaum, in der Mitte die Dateien als Reiter, unten die Ablage mit Problemen, Ausgabe, Suche und Gliederung (siehe [Oberfläche anpassen](help:layout)).

## Vervollständigung
Beim Tippen erscheint, sobald das Wort zwei Zeichen lang ist (ein Punkt zählt mit, etwa in `vic2.`), eine Liste: Befehle, Direktiven, Chip-Register (`vic2.border`), Labels, Konstanten und Makros – auch aus eingebundenen Dateien. **Tab** übernimmt den Eintrag, mit **↑/↓** und **Enter** wählst du einen anderen, **Esc** schließt.

## Beschreibung zum Wort
Der Mauszeiger über einem Wort zeigt die Beschreibung: bei einem Befehl die Adressierungsarten mit Opcode, Bytes und Zyklen, bei Direktiven die Syntax, bei Registern Adresse und Bedeutung. **F1** schlägt das Wort unter dem Cursor (oder den markierten Text) in der Hilfe nach und öffnet das passende Thema.

## Markdown-Dateien
Dateien mit der Endung `.md` oder `.markdown` (Notizen, `README.md`) zeigt der Editor als **Vorschau** (nur zum Lesen); **Markdown: Vorschau / Quelltext umschalten** wechselt zum Quelltext. Schreibhilfen (Fett, Kursiv, Code, Link, Listen, Aufgaben, Zitat, Tabellen) stehen im Menü **Bearbeiten ▸ Markdown**, siehe [Markdown](help:markdown). Neue Notizen legst du über das Kontextmenü des Projektbaums (**Neue Notiz**) oder mit Cmd/Strg+Umschalt+T (eine unbenannte Notiz) an.

## Falten
Pfeile neben den Zeilennummern falten Blöcke (`.macro`, `.if`, `.repeat`, `while`, `for` …); ein Klick klappt zu oder wieder auf. **Alles falten** und **Alles entfalten** klappen alle Abschnitte auf einmal zu oder auf (Befehlspalette und Rechtsklick, ohne Kürzel).

## Weitere Bedienung
- Klick auf die Zeilennummer setzt einen Haltepunkt (rote Kapsel hinter der Nummer), Umschalt-Klick ein Lesezeichen (blauer Balken unter der Nummer); **F9** schaltet den Haltepunkt in der Cursorzeile um. Fehler zeigt eine Wellenlinie unter der Nummer, Warnungen eine Doppellinie. Der Haltepunkt wirkt beim Debuggen, siehe [Haltepunkte](help:breakpoints).
- **F12** (Bearbeiten ▸ Suchen und Ersetzen ▸ Gehe zu Definition) springt zur Definition des Symbols unter dem Cursor, auch in andere Dateien (nur Assembler). Dateien der Systembibliothek (`#include <system/datei>`) öffnen sich schreibgeschützt.
- **Cmd/Strg+.** bietet Korrekturen zu einer Meldung an.
- **Lesezeichen** setzt du mit Cmd/Strg+Alt+K; Cmd/Strg+Alt+J springt zum nächsten, Cmd/Strg+Alt+H zum vorigen.
- **Kommentar umschalten:** Cmd/Strg+Alt+C.
- **Cmd/Strg+S** speichert die Datei, **Cmd/Strg+Alt+S** alle geänderten Dateien.

## Reiter in einem eigenen Fenster
Einen Reiter kannst du aus dem Fenster **herausziehen**: Fasse ihn mit der Maus, ziehe ihn über die Fensterkante hinaus und lass ihn dort los. Solange du außerhalb bist, zeigt der Reiter einen gestrichelten Rahmen mit dem Symbol „herauslösen“, und neben den Reitern steht, was beim Loslassen geschieht („Loslassen: eigenes Fenster“). Loslassen außerhalb schickt den Reiter immer ins **andere Fenster**: aus dem Hauptfenster ins Code-Fenster (es öffnet sich bei Bedarf), aus dem Code-Fenster zurück ins Hauptfenster; der letzte Reiter schließt das Code-Fenster. **Esc** bricht das Ziehen ab, ohne etwas zu ändern. Text, Rückgängig und der Punkt „ungespeichert“ ziehen mit; schreibgeschützte Reiter bleiben. Ohne Maus: **Cmd/Strg+Alt+A** oder der Eintrag „In eigenem Fenster öffnen“ im Kontextmenü des Reiters.

## Dateien ins Projekt ziehen
Dateien aus Finder oder Explorer auf das Fenster ziehen: Eine Fläche „Dateien hier ablegen, um sie zu öffnen“ erscheint. Textdateien aus dem Projekt öffnen gleich; liegt eine Datei außerhalb des Projekts, fragt VintageCoder „Ins Projekt kopieren und öffnen?“ (**Kopieren und öffnen**). Eine Projektdatei (`.vcprj`) öffnet das Projekt, ein Diskettenabbild öffnet im [Disk-Editor](help:disks). Ohne geöffnetes Projekt lassen sich Dateien nicht ablegen.

## Zeile beim Verlassen formatieren
Verlässt du eine **bearbeitete** Zeile (Cursor in eine andere Zeile, Enter, Mausklick), wird sie ausgerichtet. Das gilt für Assembler und BASIC. Rückgängig machst du es wie jede Eingabe mit Cmd/Strg+Z. Abschalten kannst du es unter **Einstellungen ▸ Editor** (**Zeile beim Verlassen formatieren**). Auf Befehl (auch bei abgeschaltetem Verlassen-Formatieren): **Bearbeiten ▸ Formatieren ▸ Zeile formatieren** und **Datei formatieren** (die ganze Datei als ein Undo-Schritt). Bei Auswahl, offener Vervollständigung und in den Editoren wird nie von selbst formatiert.

**Assembler**
- Label (`name:`) steht in Spalte 0, dahinter die Mnemonik in Spalte 8 (bei langen Labels nach einem Leerzeichen); Befehle ohne Label werden auf Spalte 8 eingerückt.
- Mnemonik und bekannte Direktiven werden klein geschrieben (`LDA` → `lda`, `.ORG` → `.org`); Makroaufrufe und andere Namen bleiben unverändert.
- Zwischen Mnemonik und Operand steht ein Leerzeichen, Mehrfachleerzeichen werden zusammengefasst (Strings und Zeichen wie `' '` bleiben).
- Ein Kommentar hinter dem Code beginnt in Spalte 40 (ist der Code länger, nach einem Leerzeichen). Reine Kommentar- und Leerzeilen sowie `{` und `}` ändern nur den rechten Rand. Direktiven ohne Label und Zuweisungen behalten ihre Einrückung.

**BASIC (`.bas`, `.lst`)**
- Ein Leerzeichen hinter der Zeilennummer, Mehrfachleerzeichen außerhalb von Strings zusammengefasst; der Text hinter `REM` bleibt unverändert. Keine Einrückung.

## ToDo-Anmerkungen
Ein Kommentar, der mit einer **Marke** beginnt, wird im Editor eingefärbt und in der Ablage unter **ToDo** aufgelistet. Die Marken sind `TODO`, `FIXME`, `HACK`, `XXX` und `NOTE`; sie müssen großgeschrieben, ein ganzes Wort und der Anfang des Kommentars sein (`; TODO: Ton einbauen`, `REM FIXME falsche Zeile`). Ein „TODO“ mitten im Kommentar zählt nicht.

- **Zwei Farben:** *Aufgabe* (TODO, NOTE) und *Mangel* (FIXME, HACK, XXX). Zusätzlich unterscheidet die Form: Marken sind fett und hinterlegt, FIXME ist gepunktet unterstrichen. Die Farben änderst du unter **Einstellungen ▸ Syntaxfarben**.
- **Liste:** Die Ablage **ToDo** durchsucht das ganze Projekt. Filterknöpfe zeigen eine Marke, **Nur diese Datei** beschränkt auf den aktiven Reiter. Ein Klick springt zur Zeile; Rechtsklick kopiert einen Eintrag. Die Zahl steht am Reiter und in der Statuszeile. ToDo-Anmerkungen erscheinen nicht als Problem.
- **Springen:** **Nächstes ToDo** (Cmd/Strg+Alt+L) und **Voriges ToDo** (Cmd/Strg+Alt+Umschalt+L), Menü **Projekt ▸ ToDo**.
- **ToDo-Datei erzeugen:** schreibt die Liste als Markdown ins Projekt (Voreinstellung `TODO.md`, nach Marke gruppiert, `- [ ] datei.asm:42 – Text`). Ersetzt wird nur der Bereich zwischen den beiden Markierungszeilen `<!-- vintagecoder:todo:anfang -->` und `<!-- vintagecoder:todo:ende -->`; dein Text darum bleibt. Abhaken in der Datei wird beim nächsten Erzeugen überschrieben.
- **Einstellungen:** unter **Einstellungen ▸ Editor**: ToDo ein oder aus, eigene Marken, Dateiname, je Marke eine Datei sowie automatisches Erzeugen beim Speichern oder beim Build (beides standardmäßig aus).

## Zeichenkodierung und Zeilenenden

Gespeichert wird immer **UTF-8 ohne BOM**. VintageCoder erkennt beim Öffnen selbst, wenn eine Datei eine UTF-8-Markierung (BOM) trägt oder als Windows-1252 bzw. ISO-8859-1 geschrieben ist, und zeigt einen kurzen Hinweis; umgeschrieben wird erst beim Speichern. Das Zeilenende (LF oder CRLF) bleibt, wie es ist. Binärdateien und UTF-16 öffnet der Editor nicht als Text.

## Kontextmenü (rechte Maustaste)
**Im Editor** setzt der Rechtsklick den Cursor an die Klickstelle (außer innerhalb einer Auswahl) und bietet: Ausschneiden, Kopieren, Einfügen, Alles auswählen, Gehe zu Definition, Korrigieren, Kommentar umschalten, Gehe zu Zeile, Lesezeichen umschalten, Alles falten und Alles entfalten und Haltepunkt umschalten; in BASIC-Dateien dazu die Umstellung zwischen Zeilennummern und Labels.
**Im Projektbaum** und auf einem **Reiter** gibt es eigene Menüs, siehe [Dateibaum](help:filetree). Das Reitermenü bietet Schließen, Andere schließen, Alle schließen, nach links und rechts verschieben und Pfad kopieren. **Cmd/Strg+Alt+T** teilt den Editor in zwei Hälften.

## Suchen, Ersetzen, Gehe zu Zeile
**Bearbeiten ▸ Suchen und Ersetzen ▸ Suchen …** (Cmd/Strg+F) öffnet über dem Text eine Leiste: Enter springt zum nächsten Treffer, Umschalt+Enter zum vorigen, Esc schließt. **Ersetzen …** (Cmd/Strg+Alt+F) ergänzt ein Ersetzen-Feld. **Gehe zu Zeile …** (Cmd/Strg+L) springt zu einer Zeilennummer. **In Projekt suchen …** (Cmd/Strg+Umschalt+F) sucht in allen Dateien; die Treffer stehen im Reiter **Suche** der Ablage. **Rückgängig** und **Wiederholen** (Cmd/Strg+Z, Cmd/Strg+Umschalt+Z) stehen auch im Menü. **Datei ▸ Startseite** zeigt die zuletzt geöffneten Projekte.
