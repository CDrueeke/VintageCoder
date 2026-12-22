# Tastenkürzel

Die Liste folgt der Befehlstabelle der Oberfläche: Was hier steht, steht auch im Menü neben dem Befehl und in der Befehlspalette (**Cmd/Strg+K**). Die Kürzel sind fest; Anpassen ist noch nicht möglich.

**Cmd** ist die Befehlstaste des Mac. Unter Windows und Linux nimmst du **Strg**. **Umschalt** ist die Hochstelltaste, **Alt** auf dem Mac die Wahltaste.

Den Befehl BASIC in Assembler umwandeln gibt es in dieser Version noch nicht; Menü und Befehlspalette zeigen ihn nicht. Er ist hier nicht aufgeführt.

## Build, Starten, Tests
| Taste | Wirkung |
|---|---|
| F7 | Build starten |
| F5 | Startprogramm starten (Build zuerst) |
| F6 | Startprogramm debuggen (Build zuerst, öffnet den Bereich **Debug**) |
| Alt+Umschalt+F7 | Build der aktiven Datei |
| Alt+Umschalt+F5 | aktive Datei starten |
| Alt+Umschalt+F6 | aktive Datei debuggen |
| Umschalt+F5 | laufenden Emulator oder die Debug-Sitzung beenden |
| Alt+F8 | Tests ausführen |
| F8 / Umschalt+F8 | nächstes / voriges Problem |
| Cmd/Strg+Umschalt+E | Exportieren … |

Das Startprogramm legst du im Bereich **Projekt** auf der Seite **Einstellungen** (Feld **Start-Programm**) fest.

## Debuggen
Die Befehle stehen im Menü **Projekt ▸ Debuggen**. Die Schritte wirken, wenn eine Debug-Sitzung läuft und das Programm angehalten ist (siehe [Debugger](help:debugger)).

| Taste | Wirkung |
|---|---|
| Alt+F5 | Weiter (bis zum nächsten Haltepunkt); ohne Sitzung startet es eine |
| Alt+F6 | Anhalten |
| F10 (Mac: Cmd+Alt+O) | Schritt über (ein `JSR` läuft durch) |
| F11 (Mac: Cmd+Alt+I) | Schritt hinein (ein `JSR` springt hinein) |
| Umschalt+F11 (Mac: Cmd+Alt+U) | Schritt hinaus (bis zum Rücksprung des Unterprogramms) |
| Umschalt+F5 | Programm oder Debug-Sitzung beenden |
| F9 | Haltepunkt in der Zeile mit dem Cursor umschalten |

Auf dem Mac sind F10, F11 und Umschalt+F11 vom System belegt, deshalb gelten dort die Kürzel in Klammern. Je nach Mac-Einstellung brauchen F-Tasten zusätzlich fn.

**Bis hierher ausführen** (bis zur Cursorzeile) hat kein Kürzel.

## Dateien und Projekte
| Taste | Wirkung |
|---|---|
| Cmd/Strg+Alt+N | Neues Projekt … |
| Cmd/Strg+Umschalt+O | Projekt öffnen … (Projektdatei) |
| Cmd/Strg+Umschalt+W | Projekt schließen |
| Cmd/Strg+Alt+0 | Bereich Projekt |
| Cmd/Strg+Alt+G | Projektstruktur anzeigen (wer bindet wen ein) |
| Cmd/Strg+O | Datei öffnen … |
| Cmd/Strg+N | Neuer Reiter (unbenannt) |
| Cmd/Strg+Umschalt+T | Neue Notiz |
| Cmd/Strg+S | Speichern (auch im Sprite-, Zeichensatz- und Palette-Editor) |
| Cmd/Strg+Alt+S | Alle speichern: Quelltexte und alle Editoren, auch in eigenen Fenstern (F5 speichert Editoren dagegen nicht; aus einem Editorfenster nur dessen Datei) |
| Cmd/Strg+W | Datei schließen |
| Cmd/Strg+Q | VintageCoder beenden |

## Bearbeiten und Suchen
| Taste | Wirkung |
|---|---|
| Cmd/Strg+Z / Cmd/Strg+Umschalt+Z | Rückgängig / Wiederholen (Quelltext, Sprite-, Zeichensatz- und Palette-Editor) |
| Cmd/Strg+F | Suchen … |
| Cmd/Strg+Alt+F | Ersetzen … |
| Cmd/Strg+L | Gehe zu Zeile … |
| Cmd/Strg+Umschalt+F | In Projekt suchen … (öffnet in der Ablage den Reiter **Suche**) |
| F12 | Gehe zu Definition |
| Cmd/Strg+. | Korrigieren (Quick-Fix) |
| Cmd/Strg+Alt+. | Hilfe zum Wort am Cursor |
| Cmd/Strg+Alt+C | Kommentar umschalten |
| Cmd/Strg+Alt+K | Lesezeichen umschalten |
| Cmd/Strg+Alt+J / Cmd/Strg+Alt+H | nächstes / voriges Lesezeichen |
| Cmd/Strg+Alt+L / Cmd/Strg+Alt+Umschalt+L | nächstes / voriges ToDo |
| F9 | Haltepunkt in der Zeile mit dem Cursor umschalten |

Vorschläge beim Tippen erscheinen von selbst (nach dem Tippen, nach „.“ und nach „@“); eine eigene Taste zum Öffnen gibt es nicht, aber den Befehl **Vervollständigung öffnen** in der Befehlspalette. Die Markdown-Befehle im Menü Bearbeiten haben die Kürzel Cmd/Strg+I (Kursiv), Cmd/Strg+E (Code), Cmd/Strg+Umschalt+X (Durchgestrichen) und Cmd/Strg+Umschalt+K (Link einfügen); **Fett** hat kein Kürzel.

## Ansicht und Oberfläche
| Taste | Wirkung |
|---|---|
| Cmd/Strg+K | Befehl oder Datei suchen … (Befehlspalette) |
| Cmd/Strg+B | Seitenleiste ein- oder ausklappen |
| Cmd/Strg+J | Ablage unter dem Editor ein- oder ausklappen |
| Cmd/Strg+Alt+A | In eigenem Fenster öffnen / zurück ins Hauptfenster (Hilfe, Grafik-Editoren, Tracker, Disk-Editor) |
| Cmd/Strg+Alt+B | Panel Maschine ein- oder ausklappen |
| Cmd/Strg+Alt+Z | Zen-Modus: nur Kopfzeile und Arbeitsfläche; noch einmal: zurück |
| Cmd/Strg+Umschalt+Enter | Bereich mit dem Fokus maximieren / wiederherstellen |
| Cmd/Strg+Alt+T | Editor teilen / Teilung aufheben |
| Cmd/Strg+Alt+→ / Cmd/Strg+Alt+← | nächster / vorheriger Reiter |
| Cmd/Strg+Plus / Cmd/Strg+Minus / Cmd/Strg+0 | Oberfläche vergrößern / verkleinern / Originalgröße |
| Cmd/Strg+Komma | Einstellungen |
| F1 | Hilfe zum Wort unter dem Cursor (öffnet die Hilfe) |

Ohne Kürzel, aber im Menü **Ansicht**: Hell/Dunkel umschalten, Hoher Kontrast, Layout zurücksetzen, Editor-Schrift größer und kleiner, Darstellung zurücksetzen, Zeilenumbruch, Zyklen im Editor anzeigen und die Befehle zum Maximieren einzelner Bereiche.

## Einzeltasten in den Editoren
Sobald die Zeichenfläche eines Editors den Fokus hat und kein Textfeld aktiv ist, gelten Einzeltasten (Buchstaben, Ziffern, Plus und Minus). Mit **Cmd**, **Strg** oder **Alt** gedrückt wirken sie nicht.

| Editor | Tasten |
|---|---|
| Sprites und Zeichensätze | D Stift, E Radierer, I Pipette, F Füllen, L Linie, R Rechteck, S Auswahl, X / Y waagerecht / senkrecht spiegeln, 1 bis 4 Pixelwert, G Raster, O Onion Skin (nur Sprites), Pfeiltasten bewegen die Zellmarke (Eingabe oder Leertaste setzt einen Punkt, Entf löscht ihn), Bild auf / Bild ab oder Alt+Pfeil links/rechts voriges / nächstes Bild oder Zeichen, Esc hebt die Auswahl auf, + / − / 0 Zoom (auch Cmd/Strg und Mausrad) |
| Palette | Pfeiltasten wählen ein Farbfeld, Bild auf / Bild ab springen vier Zeilen, Pos1 / Ende zum ersten und letzten Eintrag |

In den Editoren gelten außerdem Cmd/Strg+C, +X, +V und +A. Die Einzeltasten der anderen Editoren stehen unten. Du kannst die Einzeltasten unter **Einstellungen ▸ Tastenkürzel** (Schalter **Einzeltasten der Editoren**) abschalten.

| Editor | Tasten |
|---|---|
| Bildschirm | D Zeichen, T Text, F Füllen, R Rahmen, I Pipette, E Löschen; Pfeiltasten bewegen den Cursor, Eingabe oder Leertaste setzt das Zeichen, Esc schließt die Texteingabe ab bzw. bricht einen Rahmen ab |
| Tiles | Pfeiltasten bewegen die Zellmarke, Eingabe oder Leertaste setzt das gewählte Zeichen, I Pipette |

## Tracker
Die Tasten gelten, wenn die Musterfläche den Fokus hat.

| Taste | Wirkung |
|---|---|
| Pfeiltasten | Cursor bewegen (mit Umschalt: Auswahl) |
| Bild auf / Bild ab | 8 Zeilen hoch / runter |
| Pos1 / Ende | erste / letzte Zeile |
| Leertaste / Umschalt+Leertaste | ganzen Song / nur das Muster abspielen und anhalten |
| Komma / Punkt | Oktave tiefer / höher |
| [ / ] | voriges / nächstes Instrument |
| Cmd/Strg+1 / Cmd/Strg+2 / Cmd/Strg+3 | Modus Noten / Instrumente / Ablauf |
| Klaviertasten Z S X D C V G B H N J M und Q 2 W 3 E R 5 T 6 Y 7 U I | Note eintragen (nach Tastenposition) |
| 1 | Noten-Aus-Zeichen eintragen |
| Entf oder Rücktaste | Zelle leeren |
| Alt+↑ / Alt+↓ | Instrument der Zelle ändern |

## Maus
| Aktion | Wirkung |
|---|---|
| Klick auf die Zeilennummer | Haltepunkt setzen oder löschen |
| Klick auf ▾ oder ▸ am Rand | Bereich falten oder entfalten |
