---
id: projekte
titel: Projekte und Dateien
reihenfolge: 4
stufe: Einsteiger
zeit: 20 Minuten
siehe_auch: [oberflaeche, editor, bauen-starten]
referenz: [overview, editor, wizard, layout]
teil: Teil I: Einstieg
---

# Projekte und Dateien

**Ziel:** Du verstehst, was ein VintageCoder-Projekt ist und wie der Dateibaum aufgebaut ist. Du legst ein neues Projekt an, öffnest Beispiele, legst Dateien und Ordner an, benennst sie um, ziehst fremde Dateien ins Projekt, stellst im Hauptbereich **Projekt** Startprogramm und weitere Programme ein, benennst ein Projekt um und kopierst ein ganzes Projekt.

## Das brauchst du

- Ein geöffnetes Projekt, zum Beispiel das aus [Dein erstes Projekt](kapitel:erstes-projekt). Für Übungen mit mehreren Dateien eignet sich auch ein Beispiel: Auf der Startseite öffnet **Beispiel öffnen** eine Liste aller mitgelieferten Beispiele; **Öffnen** legt dir dabei eine eigene Arbeitskopie an (siehe den Abschnitt „Beispiele öffnen sich als Kopie“).

## Überblick

### Was ist ein Projekt?

Ein **Projekt** ist ein Ordner auf deiner Festplatte. Der wichtigste Inhalt ist die **Projektdatei** mit der Endung `.vcprj`. In ihr steht, für welches Zielsystem du programmierst, welche Quelltexte zum Projekt gehören, welcher davon das **Startprogramm** ist und ob eine Diskette erzeugt werden soll. Daneben liegen deine Quelltexte, Grafiken und Songs. Beim Build entsteht ein Unterordner `build/` mit den fertigen Programmen.

Ein Projekt ist **in sich geschlossen**. Du kannst den ganzen Ordner verschieben, kopieren oder in ein Git-Repository stecken, und alles funktioniert weiter. Alle Pfade in der Projektdatei gelten **relativ** zum Projektordner. Im Projektbaum (Seitenleiste) erscheint die Projektdatei nicht; ihre Angaben änderst du im Bereich **Projekt** auf der Seite **Einstellungen** (Cmd/Strg+Alt+0).

Typisch sieht ein frisches Projekt aus dem Assistenten so aus (hier für den C64 mit der Assembler-Vorlage):

```
hallo/
  hallo.vcprj          die Projektdatei
  main.asm             dein Quelltext
  build/               entsteht beim Build (Programm, Listing, …)
```

> **Info:** Der Dialog **Neues Projekt** legt Projekte immer flach an. Zusätzliche Ordner gibt es auf der Kommandozeile mit `vcc new … --structure <id>` (`vcc new --list` nennt die Strukturen).

## Die Startseite

Ist kein Projekt offen, zeigt VintageCoder den Hauptbereich **Startseite**. Du erreichst sie auch jederzeit über **Datei ▸ Startseite** (das schließt das aktuelle Projekt; bei Ungespeichertem fragt VintageCoder vorher).

![Die Startseite ohne offenes Projekt: der Titel VintageCoder, die Karten Neues Projekt, Projekt öffnen, Beispiel öffnen und Paket öffnen, der Link Projektdatei (.vcprj) wählen, der Abschnitt Zuletzt geöffnete Projekte (noch leer), rechts daneben die Karte „TOUREN“ mit der Schnellübersicht und den Filtern Alles, Aufbau, Projekt, Code, Grafik, Musik, Daten und Debug, darunter die Beispielprojekte mit Filtern je System und Karten mit Öffnen und Kopieren.](bild:willkommen-seite "Die Startseite erscheint, solange kein Projekt offen ist.")

Auf der Seite stehen:

- die Knöpfe **Neues Projekt**, **Projekt öffnen**, **Projektdatei (.vcprj) wählen …**, **Beispiel öffnen** und **Paket öffnen**,
- die Liste **Zuletzt geöffnete Projekte**. Jede Zeile zeigt das System, den Namen, den gekürzten Pfad und wann du das Projekt zuletzt geöffnet hast. Der Stern heftet ein Projekt an (angeheftete stehen oben), das Menü **…** bietet **Öffnen**, **Kopieren …**, **Im Ordner zeigen** und **Aus der Liste entfernen**. Fehlt der Ordner eines Projekts, steht „Ordner fehlt“ dabei,
- die **Beispielprojekte**: eine Auswahl empfohlener Beispiele, jeweils mit **Öffnen** (legt eine Kopie in deinem Ordner an und öffnet sie) und **Kopieren …** (legt die Kopie an einem Ort deiner Wahl an). **Alle Beispiele …** öffnet einen Dialog mit Suchfeld, in dem die Beispiele nach Zielsystem geordnet stehen.

Rechts stehen die erkannten Emulatoren („bereit“ oder „nicht gefunden“) und eine **Schnellreferenz** mit den wichtigsten Tastenkürzeln.

> **Tipp:** Du kannst jedes Beispiel gefahrlos ausprobieren, ändern und den Build starten: **Öffnen** arbeitet immer in einer eigenen Kopie, auch wenn die Beispiele im Programmordner schreibgeschützt sind.

## Schritt für Schritt: Ein neues Projekt anlegen

1. Wähle **Datei ▸ Neues Projekt …** (**Cmd/Strg+Alt+N**) oder klicke auf der Startseite auf **Neues Projekt**. Es öffnet sich der Dialog **Neues Projekt erstellen**. Du brauchst nur vier Angaben.
2. **Zielsystem:** Wähle den Rechner, für den du programmierst.
3. **Sprache und Vorlage:** Wähle **Assembler** oder **BASIC** und eine Vorlage. Hat das System bei BASIC mehrere Dialekte, wählst du hier auch den **BASIC-Dialekt**.
4. **Name** (Buchstaben, auch Umlaute und ß, Ziffern, `_` und `-`) und **Ort** (mit **Wählen …**). Darunter steht, welche Dateien entstehen.
5. Wenn du willst, klappe **Weitere Einstellungen** auf: **Videonorm**, **Diskette**, beim VC-20 der **Speicherausbau**, **Emulator**, **README.md** und **Git-Repository**. Ohne diese Angaben gelten die Vorgaben, die in der Zeile genannt sind. Den Zeichensatz des Projekts legt VintageCoder selbst an (dein ROM als Verweis, sonst der eigene Satz, siehe [Zeichensätze](kapitel:zeichensatz)).
6. Klicke unten auf **Projekt erstellen und öffnen**. *Erwartet:* VintageCoder legt das Projekt flach an (alle Dateien der Vorlage im Projektordner) und öffnet es im Hauptbereich **Code**.

![Der Dialog „Neues Projekt erstellen“ mit den vier Abschnitten Zielsystem, Sprache und Vorlage, Name und Ort, der eingeklappten Zeile Weitere Einstellungen und dem Dateibaum. Unten das Ziel und die Knöpfe „Abbrechen“ und „Projekt erstellen und öffnen“.](bild:neues-projekt-dialog "Der Dialog „Neues Projekt erstellen“.")

## Der Dateibaum

Der **Dateibaum** steht in der Seitenleiste (Überschrift „Projekt“) der Hauptbereiche **Code**, **Grafik**, **Musik** und **Daten**. Er zeigt die Ordner und Dateien des Projekts so, wie sie auf der Platte liegen. Bei manchen Dateien steht hinter dem Namen eine Marke, die ihre Art nennt. Die Seitenleiste blendest du mit **Cmd/Strg+B** ein und aus. Eine Datei aus dem Baum kannst du auch auf den Editorbereich ziehen: Sie öffnet sich im passenden Editor. Auf eine offene Diskette gezogen, wird sie dort abgelegt, in der Hex-Ansicht als Bytes gezeigt.

![Die Seitenleiste im Bereich Code mit dem Projektbaum: die Ordner graphics, lib (aufgeklappt) und music, darunter die Dateien, jumprun.asm ist hervorgehoben; oben die Knöpfe der Seitenleiste.](bild:projektbaum "Der Projektbaum in der Seitenleiste.")

Ein Klick auf eine Datei öffnet sie als Reiter im Editor, ein Klick auf einen Ordner klappt ihn auf oder zu. Mit den Pfeiltasten, **→**, **←**, **Enter**, **F2** (umbenennen) und **Entf** (löschen) bedienst du den Baum auch ohne Maus. Ziehst du eine Datei oder einen Ordner auf einen anderen Ordner im Baum, wird sie dorthin verschoben; ziehst du sie auf die freie Fläche, kommt sie in den Projektordner.

Oben in der Seitenleiste stehen fünf Knöpfe: **Dateien filtern** (blendet ein Suchfeld ein, das den Baum nach Namen filtert), **Neue Datei**, **Neuer Ordner**, **Projekt schließen** und **Bereich maximieren**.

Welche Datei zum Projekt gehört und welche das Startprogramm ist, steht nicht im Baum, sondern im Hauptbereich **Projekt** (siehe unten).

Beim Öffnen eines Projekts zeigt VintageCoder den Bereich **Code** und darin eine Quelldatei: zuerst das Start-Programm, sonst die Quelldatei, die du im Projekt zuletzt geöffnet hattest, sonst die erste Quelldatei des Projekts. Ist die Sitzung des Projekts so eingestellt, dass beim Öffnen die zuletzt offenen Reiter zurückkommen, gelten diese. Ein Projekt ohne Quelldatei bleibt leer.

## Schritt für Schritt: Eine neue Datei anlegen

1. Klicke in der Seitenleiste auf **Neue Datei**. Der Ordner, in dem die Datei entsteht, ist der angeklickte Ordner oder der Ordner der zuletzt angeklickten Datei; sonst der Projektordner. (Dasselbe erreichst du mit Rechtsklick auf einen Ordner oder die freie Fläche ▸ **Neue Datei**, mit **Datei ▸ Neue Datei …** oder über die Befehlspalette.)
2. Es öffnet sich der Dialog **Neue Datei**. Wähle bei **Art** den Typ: **Assembler (.asm)**, **BASIC (.bas)**, **Text (.txt)**, **Notiz (.md)** oder **Ohne Endung**.
3. Tippe bei **Name (Pfad relativ zum gewählten Ordner)** den Namen, zum Beispiel `hilfsroutinen`. Ohne Endung hängt VintageCoder die Endung der Art an. Mit `/` im Namen legst du Unterordner mit an.
4. Klicke auf **Anlegen**. Existiert die Datei schon, meldet der Dialog das.

> **Tipp:** **Cmd/Strg+N** öffnet dagegen einen **unbenannten Reiter**, in dem du sofort schreibst; den Namen vergibst du beim Speichern (Cmd/Strg+S). **Cmd/Strg+Umschalt+T** öffnet eine Notiz. Grafik-Dateien (Sprites, Zeichensätze, Paletten) legst du in ihren Hauptbereichen an (**Grafik**).

### Einen Ordner und eine Notiz anlegen

Klicke einen Ordner im Baum mit der rechten Maustaste an: **Neuer Ordner** legt einen Unterordner an, **Neue Datei** eine Datei in diesem Ordner, **Neue Notiz** eine Notiz (Markdown). Ein Rechtsklick auf die freie Fläche bietet dieselben Einträge im Projektordner. Im Dialog **Neuer Ordner** tippst du den Namen; mit `/` im Namen entstehen mehrere Ordner auf einmal, zum Beispiel `res/bin/fonts`.

## Schritt für Schritt: Umbenennen und Löschen

Klicke eine Datei im Dateibaum mit der **rechten Maustaste** an. Das Kontextmenü bietet:

- **Öffnen**
- **Neue Datei**, **Neue Notiz**, **Neuer Ordner**
- **Umbenennen**, **Löschen**
- **Als Programm aufnehmen** und **Als Start-Programm** (nur bei Quelldateien `.asm`, `.s`, `.bas`, `.tur`, `.sbas` und `.lst`, siehe „Das Startprogramm ändern“ weiter unten)
- **Pfad kopieren** und **Im Ordner zeigen** (öffnet den Ordner im Dateimanager deines Systems)

Auf der freien Fläche bietet das Kontextmenü zusätzlich **Alle zuklappen**, **Neu einlesen** (wenn du Dateien außerhalb von VintageCoder angelegt hast) und **Verschieben rückgängig**.

Quelldateien zeigen im Baum, ob sie aktiv sind: ein Symbol vor dem Namen und ein Kürzel rechts, die auch ohne Farbe lesbar sind. **★ START** ist das Start-Programm, **▶ PRG** ein weiteres Programm des Projekts, **↳ INC** eine Datei, die ein Programm per `#include` einbindet, und **○ AUS** (gedämpft) eine Datei, die weder Programm noch eingebunden ist. Der Tooltip erklärt den Zustand. Welche Dateien eingebunden sind, berechnet VintageCoder aus den `#include`-Zeilen der Programme (auch verschachtelt); `.incbin`, Systembibliotheken und Pfade aus Makros zählen nicht. Mit dem Schalter **Nur aktive** unter dem Filterfeld (Lupe über dem Baum) blendest du die Dateien mit **AUS** aus.

**Umbenennen:**

1. Wähle **Umbenennen** (oder drücke **F2**). Der Dialog zeigt den alten Namen.
2. Tippe den neuen Namen. Gibt es ihn schon, meldet der Dialog das.
3. Klicke auf **Umbenennen**. VintageCoder führt die Projektdatei nach und passt `.include`- und `.incbin`-Pfade in den Quelltexten an. Wie viele Pfade geändert wurden, meldet es kurz.

> **Achtung:** Umbenennen und Verschieben geht erst, wenn alle geänderten Dateien gespeichert sind; VintageCoder sagt dir das. Kontrolliere nach dem Umbenennen trotzdem die `.include`- und `.incbin`-Zeilen. **Verschieben rückgängig** nimmt das letzte Verschieben im Baum zurück.

**Löschen:** **Löschen** (oder **Entf**) fragt nach und legt die Datei in den **Papierkorb**. Auf Systemen ohne Papierkorb warnt der Dialog, dass die Datei endgültig gelöscht wird.

## Schritt für Schritt: Dateien von außen ins Projekt holen

Du hast eine Grafik, einen Zeichensatz oder einen fertigen Quelltext aus einem anderen Ordner? Ziehe die Datei einfach auf das VintageCoder-Fenster.

1. Ziehe die Datei(en) aus dem Finder oder Explorer auf das Fenster. Legst du eine Projektdatei (`.vcprj`) oder einen Projektordner ab, öffnet VintageCoder stattdessen dieses Projekt. Dateien, die schon im Projekt liegen, werden einfach geöffnet. Ein Diskettenabbild öffnet im Disk-Editor.
2. Liegt eine Datei außerhalb des Projekts, fragt VintageCoder: **Ins Projekt kopieren und öffnen?** Die Dateien stehen darunter.
3. Klicke auf **Kopieren und öffnen**. VintageCoder **kopiert** die Dateien ins Projekt (nichts wird überschrieben) und öffnet sie; deine Originale bleiben, wo sie sind. So bleibt das Projekt in sich geschlossen.

Ohne offenes Projekt lässt sich eine einzelne Datei nicht ablegen; öffne zuerst ein Projekt.

Wie man eine abgelegte Binärdatei im Assembler benutzt, zeigt das Beispiel in der Hilfeseite [Editor](hilfe:editor), Abschnitt „Dateien ins Projekt ziehen“: Eine Zeichensatzdatei `font.bin` legst du in den Ordner `data` ab und bindest sie im Quelltext mit `.incbin "../data/font.bin"` ein.

> **Achtung:** Pfade in `.include` und `.incbin` gelten immer **relativ zur Quelldatei**. Verschiebst du eine eingebundene Datei im Baum oder benennst du sie um, passt VintageCoder die Pfade an. Änderst du Dateien außerhalb von VintageCoder, musst du die Zeilen selbst korrigieren, sonst zeigen die Pfade ins Leere.

## Beispiele öffnen sich als Kopie

Die mitgelieferten Beispiele liegen im Programmordner (Linux `/usr/share/vintagecoder/examples`, macOS im Programmpaket, Windows unter „Programme“) und sind dort meist schreibgeschützt. Deshalb legt **Öffnen** bei einem Beispiel still eine **Arbeitskopie** in deinem Projektordner an und öffnet diese: `<Projektordner>/Beispiele/<System>/<Name>`, mit dem Standard-Projektordner zum Beispiel `~/VintageCoder/Beispiele/c64/jumprun` (Windows: `Dokumente\VintageCoder\Beispiele\c64\jumprun`). Das gilt für die Startseite, den Dialog **Beispiel öffnen**, **Projekt öffnen**, das Ablegen auf das Fenster und die Kommandozeile, und ebenso für Beispiele aus Erweiterungen. Beim ersten Mal meldet VintageCoder einmal: „Beispiel in deinen Ordner kopiert: …“.

- Gibt es die Kopie schon, öffnet VintageCoder genau diese. Deine Änderungen bleiben; nichts wird überschrieben (auch nicht von einer neuen Programmversion).
- **Projekt ▸ Beispiel zurücksetzen …** (auch in der Befehlspalette) gilt nur in einer solchen Kopie. Nach einer Rückfrage sichert VintageCoder deine Kopie als `<Name>.sicherung-<Datum>` im selben Ordner und legt das Original neu an.
- Lässt sich der Ordner nicht anlegen (nicht beschreibbar, voll), öffnet VintageCoder das Original und weist beim Build auf den Schreibschutz hin; dann hilft **Kopieren …** mit einem Ort deiner Wahl.

## Schritt für Schritt: Ein ganzes Projekt kopieren

Eine Kopie brauchst du, wenn du eine Variante ausprobieren willst, ohne das Original anzufassen, oder wenn du ein Projekt oder Beispiel als Ausgangspunkt für ein neues nehmen möchtest.

1. Öffne das Projekt, das du kopieren willst, oder wähle auf der Startseite bei einem Projekt oder Beispiel **Kopieren …**. VintageCoder speichert beim Kopieren eines offenen Projekts alle offenen Dateien, damit die Kopie den aktuellen Stand hat.
2. Wähle **Datei ▸ Projekt kopieren …** (oder im Hauptbereich **Projekt** den Unterbereich **Export** ▸ **Projekt kopieren …**).
3. Gib den **Namen der Kopie** ein. Vorgeschlagen wird „`<Name>` Kopie“. Der Name wird zugleich Ordnername und Name der Projektdatei, deshalb sind Zeichen wie `/ \ : * ? " < > |` nicht erlaubt.
4. Wähle mit **Wählen …** den **Speicherort**. Vorgeschlagen wird der Ordner, in dem auch das Original liegt.
5. Entscheide, was mitkopiert wird. Standardmäßig bleiben der Build-Ordner `build/` (die Build-Ergebnisse lassen sich neu erzeugen) und der Ordner `.git/` (die Versionsgeschichte; die Kopie beginnt als neues Projekt) zurück. Mit **Build-Ordner (build/) mitkopieren** und **Versionsgeschichte (.git/) mitkopieren** nimmst du sie mit. Im Dialog steht, wie viele Dateien und wie viel Platz es sind.
6. Klicke auf **Kopieren**. Mit dem Häkchen **Danach die Kopie öffnen** wechselt VintageCoder gleich in die Kopie.

Die Kopie ist ein eigenständiges Projekt mit eigenem Namen; alle übrigen Einstellungen bleiben gleich. Das Original bleibt unverändert. Ist das Ziel schon belegt, oder läge es im Quellordner, kopiert VintageCoder nichts und sagt dir, warum. Symbolische Verknüpfungen im Projektordner werden nicht kopiert.

## Textdateien: Zeichenkodierung und Zeilenenden

Textdateien im Projekt (Quelltexte, Notizen) speichert VintageCoder als **UTF-8 ohne BOM**; neue Dateien bekommen **LF** als Zeilenende. Öffnest du eine Datei, die anders aufgebaut ist, erkennt VintageCoder das selbst und zeigt einen kurzen Hinweis:

- **UTF-8-Markierung (BOM)**: Die Markierung am Dateianfang wird beim Speichern nicht mehr geschrieben.
- **Als Windows-1252 gelesen**: Dateien, die kein gültiges UTF-8 sind (zum Beispiel ältere Texte mit Umlauten, auch ISO-8859-1), werden so gelesen und beim Speichern als UTF-8 abgelegt.

Die Datei auf der Platte ändert sich erst, wenn du speicherst. Windows-Zeilenenden (CRLF) bleiben erhalten; umschalten kannst du sie selbst (siehe [Der Code-Editor](kapitel:editor)). Binärdateien und UTF-16 öffnet der Editor nicht als Text. Assembler und BASIC-Übersetzer verarbeiten Quelltexte mit BOM oder CRLF im Build ebenfalls fehlerfrei.

## Der Hauptbereich Projekt

Alles, was für **dieses** Projekt gilt, findest du im Hauptbereich **Projekt**. Du erreichst ihn mit dem Knopf **Projekt** in der Kopfzeile, mit **Cmd/Strg+Alt+0** oder über **Ansicht ▸ Bereiche ▸ Bereich Projekt**. Der Knopf zeigt den gewählten Unterbereich; ein Klick darauf öffnet ein Menü mit den vier Unterbereichen: **Übersicht**, **Einstellungen**, **Ausgabe** und **Export**. Ohne offenes Projekt bittet die Seite dich, zuerst eines zu öffnen.

![Die Übersicht des Projekts: eine Karte mit Projektname, System, den Knöpfen „Build“ und „Starten“, Ort, Start-Programm und Emulator, darunter die Karte „Letzter Build erfolgreich“ mit der Tabelle der erzeugten Dateien.](bild:projekt-uebersicht "Die Übersicht des Projekts mit dem letzten Build.")

Änderungen werden **sofort geprüft und gespeichert**; einen Speichern-Knopf gibt es dafür nicht. Wird ein Wert abgelehnt, meldet die Seite es.

### Übersicht

Die Übersicht zeigt das Projekt auf einen Blick und hat bis zu drei Karten:

| Karte | Inhalt |
|---|---|
| Projektkarte | Name, System und Variante, die Knöpfe **Build** und **Starten**, Beschreibung, Ort, Start-Programm (mit ★) und Emulator |
| **Letzter Build** | das Ergebnis des letzten Builds und eine Tabelle der erzeugten Dateien mit Größe und Zeit |
| **Hinweise** | erscheint nur, wenn etwas nicht stimmt, zum Beispiel eine fehlende Datei oder ein Problem der Projektdatei; die Knöpfe an jeder Zeile führen zur **Ausgabe** oder zu den **Einstellungen** |

### Einstellungen

Die Karte **Projekt** hat **Name**, **Beschreibung** und **Start-Programm** (das Programm, das **F5** startet; „Automatisch“ heißt: das erste Programm). Die Karte **System und Start** zeigt das **Zielsystem**; es wird beim Anlegen festgelegt und ist hier nur Anzeige. Dort stehen außerdem **Videonorm**, **Emulator**, **Startziel (F5)** und bei BASIC-Projekten der **Dialekt**. Bei BASIC-Projekten kommt die Karte **BASIC** mit **Start** und **Schrittweite** der Zeilennummern, **Kompakt-Build**, **REM beim Build weglassen** und **Syntaxprüfung beim Build** dazu.

Unter **Weitere Programme** stehen die übrigen Programme des Projekts in der **Build-Reihenfolge**. Der Build erzeugt sie mit, wenn das Projekt eine Diskette hat (oder mit `vcc build`). Mit **+ Programm hinzufügen …** wählst du eine Datei aus dem Projekt, mit den Pfeilen änderst du die Reihenfolge, und du kannst eine Datei wieder herausnehmen (die Datei selbst bleibt erhalten). Eine Datei nimmst du auch im Dateibaum auf: Rechtsklick ▸ **Als Programm aufnehmen**.

**Jede Datei der Liste ist ein eigenes Programm.** Sie werden nicht zu einem Programm zusammengefügt. Teile eines Programms bindest du mit `#include "datei"` ein (Pfad relativ zur einbindenden Datei); solche Teile gehören nicht in die Liste.

Die Karte **ROMs im Projekt** zeigt ROM-Dateien unter `roms/<system>/` mit Rolle, Revision und Prüfsumme. **ROM-Dateien ins Projekt kopieren …** übernimmt nur Dateien, die als ROM des Zielsystems erkannt werden, und trägt `roms/` in die `.gitignore` ein; **Entfernen** löscht nach Rückfrage die Kopie im Projekt. Diese ROMs haben beim Start Vorrang vor dem ROM-Verzeichnis (siehe [ROM-Dateien](hilfe:roms)).

Die Karte **Editoren** hat für jeden Editor eine Checkbox: Sprite-Editor, Zeichensatz, Tile- und Map-Editor, Bildschirm, Palette, Tracker, Disk, Hex und Speicher. Wer nur programmiert, wählt alle ab und sieht dann nur den Code-Editor mit den Bereichen Projekt, Debug, Einstellungen und Hilfe, die immer sichtbar bleiben. Ein abgewählter Editor fehlt in der Navigation, in der Befehlspalette, bei den Tastenkürzeln und in den Themen der Hilfe. Öffnest du eine Datei seines Typs (zum Beispiel ein `.vcsprite`), erscheint sie als Text im Code-Editor, und eine Meldung nennt den Grund. Schaltest du den Bereich ab, in dem du gerade arbeitest, wechselt VintageCoder zu Code. Die Wahl gilt je Projekt und steht in der Projektdatei (Feld `editors_off`); die Dateien selbst bleiben unverändert, und Projekte ohne dieses Feld zeigen wie bisher alle Editoren.

**Erweitert** ist eingeklappt. Dort stehen die Behandlung illegaler Opcodes, **Sitzung wiederherstellen** (beim Öffnen die zuletzt offenen Reiter) und **Projektbild verwenden (projektbild.png)** für die Startseite. Hat ein älteres Projekt mehrere Zielsysteme, verwaltest du sie ebenfalls hier; neue Projekte haben ein Zielsystem, und weitere lassen sich nicht hinzufügen.

### Das Projekt umbenennen

Ändere im Feld **Name** den Namen und bestätige. VintageCoder fragt nach und benennt dann **Ordner und Projektdatei** mit um. Erlaubt sind Buchstaben (auch Umlaute und ß), Ziffern, `-` und `_`, höchstens 48 Zeichen. Ein vorhandener Ordner oder eine vorhandene Datei wird nie überschrieben. Vorher speichert VintageCoder die offenen Dateien; während eines Builds oder einer Debug-Sitzung geht es nicht. Alte Build-Ergebnisse behalten ihre Namen.

### Ausgabe

Die Seite **Ausgabe** zeigt, was beim Build entsteht, und legt fest, was auf die Disketten kommt. Mehr zum Build selbst steht im Kapitel [Build und Starten](kapitel:bauen-starten).

Die Karte **Erzeugte Dateien** listet Programme, Diskettenabbilder und die Textdateien, die der Build zum Nachlesen schreibt, mit **Art**, **Datei**, **Größe** und **Zeit**: Listing, Symbole (auch die Adressdatei für VICE), Speicherbelegung, Labels, Variablen und Quelltext. **Öffnen** zeigt eine Textdatei **nur lesend** im Code-Editor; dort kannst du suchen und kopieren. Der nächste Build schreibt die Datei neu, ein offener Reiter zeigt dann den neuen Stand. Das Ordnersymbol (**Im Ordner zeigen**) öffnet den Ordner im Dateimanager; es steht bei jeder Textdatei, beim ersten Programm und bei jedem Diskettenabbild.

Die Karte **Disketten** legt fest, welche Disk-Images beim Build entstehen und was darauf steht. Einrichten, Inhaltsliste, mehrere Disketten und der Disk-Editor stehen im Kapitel [Disketten](kapitel:disketten).

Gehört zum Projekt eine Turbo-BASIC-XL-Diskette (Atari), steht auf der Seite außerdem die Karte **Turbo BASIC XL** mit den Knöpfen **Bereitstellen …**, **Prüfen**, **Verkleinern …** und **Im Disk-Editor öffnen**. Wie du Abbilder öffnest und bearbeitest, steht im Kapitel [Disketten](kapitel:disketten).

### Export

Hier sicherst du das Projekt als Paket (**Als Paket sichern …**), öffnest ein Paket (**Paket öffnen …**) oder kopierst das Projekt (**Projekt kopieren …**, Ablauf siehe oben). Was dabei mitgeht und wie du ein Paket prüfst, steht im Kapitel [Projekt weitergeben](kapitel:weitergeben). Der Export von Grafik, Zeichensätzen und Musik liegt im jeweiligen Editor (Knopf **Export …**).

### Schritt für Schritt: Das Startprogramm ändern

1. Öffne den Hauptbereich **Projekt** und wähle **Einstellungen**.
2. Wähle beim Feld **Start-Programm** die Datei aus der Liste. *Erwartet:* F5 startet jetzt diese Datei.

Fehlt die Datei in der Liste, ist sie noch kein Programm des Projekts (eine neu angelegte Datei ist es nicht). Klicke sie im Dateibaum mit der rechten Maustaste an und wähle **Als Programm aufnehmen**; sie erscheint dann in der Liste und unter **Weitere Programme**. Mit **Als Start-Programm** nimmst du sie auf und setzt sie in einem Schritt als Start-Programm. Bei einer Datei, die schon ein Programm ist, bietet das Menü nur **Als Start-Programm** an; beim Start-Programm selbst steht dort ausgegraut **Ist das Start-Programm**. Beide Befehle findest du auch in der Befehlspalette (**Cmd/Strg+K**). Include-Dateien (`.inc`) und Notizen bieten den Eintrag nicht an.

## Fehlerfälle

- **Die Datei erscheint nicht im Dateibaum.** Hast du sie außerhalb von VintageCoder angelegt, wähle Rechtsklick auf die freie Fläche ▸ **Neu einlesen**.
- **Meine neue Datei fehlt in der Auswahl „Start-Programm“.** Sie ist noch kein Programm des Projekts. Nimm sie im Dateibaum per Rechtsklick ▸ **Als Programm aufnehmen** auf. Unter der Auswahl steht dazu ein Hinweis, solange es im Projekt Quelldateien gibt, die noch keine Programme sind.
- **F5 startet die falsche Datei.** Das Startprogramm steht im Hauptbereich **Projekt**, Unterbereich **Einstellungen** (Feld **Start-Programm**).
- **Nach dem Umbenennen findet der Assembler eine Datei nicht mehr.** Prüfe die `.include`- und `.incbin`-Zeilen; haben sich Dateien außerhalb von VintageCoder geändert, musst du sie von Hand korrigieren.
- **Die Übersicht meldet „Datei fehlt“.** Die Projektdatei verweist auf eine Datei, die nicht mehr auf der Platte liegt. Lege sie wieder an oder nimm sie in den Einstellungen oder von der Diskette heraus.
- **Umbenennen oder Verschieben geht nicht.** Speichere zuerst alle geänderten Dateien (**Cmd/Strg+Alt+S**).

## Wie geht es weiter?

Jetzt weißt du, wo alles liegt. Im nächsten Kapitel geht es darum, wie du Text im [Code-Editor](kapitel:editor) bequem bearbeitest. Danach lernst du [Assembler](kapitel:assembler) und [BASIC](kapitel:basic) kennen.
