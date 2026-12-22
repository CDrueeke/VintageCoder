# Oberfläche anpassen

Das Fenster hat ein **festes Gerüst**: Kopfzeile mit den Hauptbereichen, darunter Arbeitsfläche und Statusleiste. Im Bereich **Code** kommen die Seitenleiste, die Ablage unter dem Editor und das Panel Maschine dazu. Du ziehst die Größen, klappst Bereiche ein, machst einen groß oder blendest alles bis auf die Arbeitsfläche aus.

![Das Hauptfenster im Bereich „Code“. Oben die Kopfzeile mit dem Projektnamen und den Hauptbereichen von „Startseite“ bis „Debug“. Links die Seitenleiste „PROJEKT“ mit dem Dateibaum, in der Mitte der Editor mit jumprun.asm, darunter die Ablage mit dem Reiter „Ausgabe“, rechts das Panel „Maschine“, ganz unten die Statusleiste.](bild:ui-gesamt "Das Hauptfenster im Überblick: Kopfzeile, Seitenleiste, Editor, Ablage, Panel Maschine und Statusleiste.")

| Zone | Inhalt | Ein-/Ausblenden |
|---|---|---|
| Kopfzeile | Knopf für die Seitenleiste, Projektname, die Hauptbereiche (Startseite, Projekt, Code, Grafik, Daten, ggf. Musik und Debug; bei Projekt, Grafik und Daten mit Menü der Unterbereiche), Build, Starten, Beenden, Startziel, Sprache, Farbschema, Befehlspalette | immer da |
| Seitenleiste „Projekt“ | Dateien (Projektbaum) | Cmd/Strg+B |
| Dokumentenfeld | die Datei oder der Editor des gewählten Bereichs; im Bereich Code alle Dateien als Reiter | immer da |
| Ablage unter dem Editor | Probleme, Ausgabe, Tests, Suche, Gliederung | Cmd/Strg+J |
| Panel „Maschine“ | Startziel, Zustand und Ergebnis des letzten Builds | Cmd/Strg+Alt+B |
| Statusleiste | Projekt, Sprache der Datei, Zeilenende, Probleme, Zeile und Spalte, Ergebnis des Builds; rechts der Hinweis „Alle Befehle“ | immer da |

Die Seitenleiste gibt es in **Code**, **Grafik**, **Musik** und **Daten**, Ablage und Panel Maschine nur im Bereich **Code**. Ein Klick im Dateibaum öffnet die Datei im passenden Editor. Du kannst sie auch auf den Editorbereich ziehen; auf eine offene Diskette gezogen, wird sie dort abgelegt, in der Hex-Ansicht als Bytes gezeigt. Ist die Seitenleiste zu, bleibt ein schmaler Streifen mit den Knöpfen für Dateien und Suche.

Mit **Ansicht ▸ Bereiche ▸ Bereich Projekt** (Cmd/Strg+Alt+0) springst du in den Hauptbereich Projekt.

## Zen-Modus
**Cmd/Strg+Alt+Z** blendet Seitenleiste, Ablage, Panel Maschine und Statusleiste aus. Es bleiben Kopfzeile und die Arbeitsfläche. Derselbe Befehl bringt alles zurück.

## Bereiche groß machen
Jeder Bereich hat oben einen Knopf **Bereich maximieren**. Maximieren klappt die anderen zu; **Bereich wiederherstellen** oder ein Doppelklick auf die Kopfzeile der Ablage bringt die Aufteilung zurück. **Cmd/Strg+Umschalt+Enter** schaltet den Bereich mit dem Fokus um. Für jeden Bereich gibt es auch einen eigenen Befehl in **Ansicht ▸ Bereiche** und in der Befehlspalette.

## Größen ändern
Die Trennlinien zwischen den Bereichen lassen sich ziehen oder mit den Pfeiltasten verstellen (Umschalt für große Schritte, Pos1 und Ende für kleinste und größte Größe). Ein Doppelklick stellt die Vorgabe her.

## Schmale Fenster
Wird die Arbeitsfläche sehr schmal, schweben Seitenleiste und Panel über dem Dokument. Die Editoren zeigen dann weniger nebeneinander und ordnen ihre Karten untereinander an.

Auch die Kopfzeile passt sich an: Reicht der Platz nicht (kleines Fenster, großer Zoom), stehen Sprache, Farbschema und Suche im Menü **Weitere Funktionen** (⋯). Bei sehr großem Zoom werden die Hauptbereiche zu **einem** Knopf; sein Menü zeigt alle Bereiche und darunter die Unterseiten des aktuellen.

**Ansicht ▸ Bereiche ▸ Layout zurücksetzen** (Mac-Menü; sonst die Befehlspalette) stellt die Standardgrößen wieder her. Größen und Sichtbarkeit merkt sich VintageCoder selbst; ein maximierter Bereich wird nicht gemerkt.

## Geführte Tour
Die Tour zeigt dir die Oberfläche Schritt für Schritt. Du startest sie im Kasten **Touren** auf der Startseite oder in der Hilfe, im Menü **Hilfe** oder in der Befehlspalette.

| Tour | Inhalt |
|---|---|
| **Schnellübersicht** | 7 Schritte durch das Fenster |
| Bereiche (**Aufbau**, **Projekt**, **Code**, **Grafik**, **Musik**, **Daten**, **Debug**) | je ein paar Schritte zu einem Bereich |
| **Alles** | alle Bereiche nacheinander; **Kapitel überspringen** geht zum nächsten |
| **Neu in …** | nur, was seit der zuletzt gesehenen Version dazugekommen ist; erscheint im Kasten nur, wenn es etwas gibt |

**Geführte Tour: zu dieser Ansicht** startet die Tour zum Bereich, in dem du gerade bist. Die Tour läuft in einem eigenen Übungsprojekt: Speichern, Export, Emulator und Debugger sind dort gesperrt, Build geht. Im Bereich **Debug** siehst du darum feste Beispielwerte. Die Karte sperrt nichts; **Später** (oder Esc in der Karte) merkt den Schritt, **Schließen** beendet. Danach ist alles wieder wie vorher.
