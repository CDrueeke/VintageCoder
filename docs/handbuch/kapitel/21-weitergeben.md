---
id: weitergeben
titel: Projekt weitergeben
reihenfolge: 21
stufe: Fortgeschritten
zeit: 20 Minuten
siehe_auch: [projekte, bauen-starten, disketten, lizenz]
referenz: [overview, cli, license]
teil: Teil V: Disketten, Systeme, Hardware
---

# Projekt weitergeben

**Ziel:** Du gibst ein Projekt so weiter, dass der Empfänger es öffnen und den Build starten kann, und prüfst vorher, was in der Datei steht.

## Das brauchst du

- ein Projekt, dessen Build durchläuft (siehe [Projekte und Dateien](kapitel:projekte)),
- für die Kommandozeilenübung das Werkzeug `vcc` (siehe [Installation und Ersteinrichtung](kapitel:installation)).

## Überblick

| Was du weitergeben willst | Weg |
|---|---|
| das ganze Projekt als eine Datei | **VintageCoder-Paket** (`.vcpack`), dieses Kapitel |
| eine zweite Fassung zum Ausprobieren auf deinem Rechner | **Projekt kopieren …** (siehe [Projekte und Dateien](kapitel:projekte)) |
| nur das fertige Programm | die Datei im Ordner `build/`, zum Beispiel die `.prg` |
| eine Diskette | das Disk-Image im Ordner `build/` (siehe [Disketten](kapitel:disketten)) |

Ein **VintageCoder-Paket** ist eine einzige Datei (ZIP) mit Quelltext, Medien, Projektdatei, Angaben und Prüfsummen. Es wird nichts gesendet; du gibst die Datei selbst weiter.

Die drei Wege zum Paket: der Menüpunkt **Datei ▸ Als Paket sichern …**, der Knopf **Als Paket sichern …** im Hauptbereich **Projekt** auf der Seite **Export** und `vcc pack` auf der Kommandozeile.

## Schritt für Schritt: Ein Paket sichern

1. Wähle **Datei ▸ Als Paket sichern …**.
2. Wähle die **Voreinstellung** (Tabelle unten) und trage bei Bedarf **Beschreibung** und **Lizenz** ein.
3. Prüfe **Umfang** und **Dateien**. **ROMs mitnehmen** ist an, wenn das Projekt ROMs enthält.
4. Lies die **Prüfliste** (zum Beispiel absolute Pfade, Netzadressen, Zugangsdaten). Warnungen musst du bestätigen, Fehler verhindern das Speichern.
5. Klicke auf **Paket speichern …**. Eine vorhandene Datei wird nicht ersetzt, und das Paket kann nicht im Projektordner selbst liegen.

| Voreinstellung | Build-Ergebnisse | Disk-Images außerhalb von `build/` | Gedacht für |
|---|---|---|---|
| **Weitergabe** | nein | nein | andere sollen weiterarbeiten |
| **Fehlerbericht** | ja | nein | du beschreibst im Feld **Was geht schief?** das Problem; der Text liegt als `BERICHT.md` bei |
| **Archiv** | ja | ja | den Stand aufheben |

Nie im Paket sind Kopien von Standardzeichensätzen, versteckte Dateien und deine Einstellungen. Das Startziel wird entfernt, damit keine Angaben zu deinen Geräten mitgehen.

> **Achtung:** ROM-Dateien unter `roms/` im Projekt sind enthalten, solange du **ROMs mitnehmen** nicht ausschaltest. Ob du sie weitergeben darfst, klärst du selbst. Die Suche der **Prüfliste** ist ein Netz, kein Beweis: Sie ersetzt keine eigene Durchsicht.

## Eingebundene Dateien von außerhalb

Bindet das Projekt Dateien ein, die außerhalb des Projektordners liegen (`.include`, `#include`, `.incbin`), kommen sie unter `extern/` mit. Jede steht in **Dateien** und in der **Prüfliste**, mit der Stelle, die sie einbindet. ROMs, Kopien von Standardzeichensätzen, versteckte und ausführbare Dateien werden von außerhalb nie mitgenommen. Absolute Pfade und Verknüpfungen verhindern das Speichern. Wie weit außerhalb eine Datei liegt, ist nicht begrenzt.

Damit die Einbindungen auch beim Empfänger passen, stehen die Namen der Ordner zwischen dem gemeinsamen Ordner und dem Projekt im Paket. Liegt eine Datei sehr weit außerhalb, kann darunter dein Benutzername sein; in diesem Fall meldet die **Prüfliste** das eigens. Beim Entpacken bleibt die Ordnerstruktur erhalten: Das Projekt liegt dann in einem Unterordner des neuen Ordners und behält seinen Namen.

## Schritt für Schritt: Ein Paket öffnen

1. Wähle **Datei ▸ Paket öffnen …**, die Karte **Paket öffnen** auf der Startseite oder ziehe die Datei auf das Fenster. Nach der Installation genügt auch ein Doppelklick auf die `.vcpack`-Datei.
2. VintageCoder zeigt Angaben und Inhalt, bevor etwas entpackt wird. Lies beides, vor allem bei Paketen von Fremden.
3. Prüfe den **Zielordner (neu, wird angelegt)**. Ist der Name belegt, wird ein freier vorgeschlagen; Ordner, Projektname und Projektdatei erhalten ihn.
4. Klicke auf **Entpacken und öffnen**. Beim Öffnen werden keine Dateien ausgeführt.

> **Merke:** Ansehen kommt vor Entpacken; überschrieben wird nie etwas.

## Übung: Ein Beispiel verpacken und wieder auspacken

1. Kopiere auf der Startseite das Beispiel `hello` für den C64 und öffne ein Terminal in dem Ordner, in dem die Kopie liegt. Sie heißt hier `hello`.
2. Sieh nach, was hineinkäme, ohne etwas zu schreiben:

```
vcc pack hello --check-only
```

*Erwartet:* Eine Dateiliste mit Quelltext und Projektdatei und die Zeile „Warnungen: 0 · Fehler: 0“.

3. Schreibe das Paket und sieh es an:

```
vcc pack hello -o hallo.vcpack
vcc pack --list hallo.vcpack
```

*Erwartet:* „Paket gespeichert“, danach Name, Zielsystem, Version, Datum, Kennung und die Dateiliste.

4. Entpacke in einen neuen Ordner und starte dort den Build:

```
vcc unpack hallo.vcpack hallo-zurueck
vcc build hallo-zurueck
```

*Erwartet:* Nach der Rückfrage entsteht der Ordner, und der Build gelingt.

5. Führe den Befehl aus Schritt 3 noch einmal aus. *Erwartet:* Er bricht ab, weil `hallo.vcpack` schon existiert. Überschrieben wird nie etwas.

Alle Schalter erklärt `vcc help pack` und `vcc help unpack`. Mit `--preset report` oder `--preset archive` wählst du die Voreinstellungen aus der Tabelle, `--no-roms` lässt die ROMs weg, `--yes` bestätigt Warnungen in Skripten.

## Rechte an den Dateien

Was du mit VintageCoder baust, gehört dir, und die aus den Editoren exportierten Dateien darfst du frei verwenden. Die Angabe **Lizenz** im Paket ist deine Mitteilung an den Empfänger. Einzelheiten: [Lizenz und Danksagungen](kapitel:lizenz).

## Fehlerfälle

| Meldung (Anfang) | Abhilfe |
|---|---|
| „Die Prüfliste enthält Fehler; es wurde kein Paket geschrieben.“ | die genannten Stellen beheben, zum Beispiel absolute Pfade oder Verknüpfungen |
| „Die Warnungen der Prüfliste müssen erst bestätigt werden.“ | Warnungen lesen und bestätigen |
| „Das Paket kann nicht im Projektordner selbst gespeichert werden.“ | einen Ort außerhalb des Projekts wählen |
| „… gibt es schon; es wird nichts überschrieben.“ | anderen Dateinamen wählen |
| „Das ist kein VintageCoder-Paket.“ | prüfen, ob die richtige Datei gewählt ist |
| „Die Prüfsumme von „…“ stimmt nicht.“ | die Datei wurde verändert oder beschädigt; neu anfordern |
| „Dieses Paket hat das Format … und stammt aus einer neueren Version.“ | VintageCoder aktualisieren |
| „Das Paket enthält eine ausführbare Datei …“ | das Paket wird abgelehnt; beim Absender nachfragen |

## Wie geht es weiter?

- Projekte verwalten: [Projekte und Dateien](kapitel:projekte)
- Nachschlagen: [Das Projekt im Überblick](hilfe:overview), [Kommandozeile](hilfe:cli), [Lizenz](hilfe:license)
