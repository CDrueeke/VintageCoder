---
id: basic
titel: BASIC in der IDE
reihenfolge: 7
stufe: Einsteiger
zeit: 30 Minuten
siehe_auch: [assembler, editor, bauen-starten]
referenz: [basic, basic-labels, basic-names, basic-dialects, basic-directives, basic-tools, turbo-disk]
teil: Teil II: Programmieren
---

# BASIC in der IDE

**Ziel:** Du schreibst ein BASIC-Programm für deinen Retro-Computer, ohne Zeilennummern zu vergeben. Du springst mit Namen statt mit Nummern, benutzt lange Variablennamen, wählst den richtigen BASIC-Dialekt und verwandelst ein BASIC-Programm bei Bedarf in Assembler.

## Das brauchst du

- Ein Projekt mit der Vorlage **BASIC**, siehe [Dein erstes Projekt](kapitel:erstes-projekt), oder eine neue Datei mit der Endung `.bas` in einem bestehenden Projekt (Rechtsklick im Projektbaum oder der Knopf **Neue Datei** über dem Baum, im Dialog „Neue Datei“ die Art **BASIC (.bas)**).
- Ein BASIC-Projekt hat keinen eigenen Dialekt-Zwang: Das BASIC folgt automatisch dem **Zielsystem** deines Projekts.

## Überblick

### BASIC bleibt BASIC

In VintageCoder schreibst du BASIC **im Originaldialekt des Zielsystems**: BASIC V2 auf C64 und VC-20, BASIC 7.0 auf dem C128, BASIC 3.5 auf dem Plus/4, BASIC 65 auf dem MEGA65, Atari BASIC (oder Turbo BASIC XL) auf dem Atari. Es gibt keine eigene Sprache und keine neuen Befehle. Was der Computer versteht, darfst du schreiben, und das Programm aus dem Build ist das, was der Computer selbst aus deinem Text gemacht hätte.

Die Erleichterungen betreffen nur das **Drumherum**:

- Du musst **keine Zeilennummern** vergeben.
- Du springst mit **Namen** statt mit Nummern.
- Du darfst **lange Variablennamen** benutzen.
- Du kannst **Sprites, Zeichensätze und Songs** aus den Editoren als `DATA`-Zeilen einbinden.
- Du wandelst ein Programm per Dialog zwischen Zeilennummern und Labels um und nummerierst neu.

## Schritt für Schritt: Mein erstes BASIC-Programm

1. Öffne in deinem Projekt die BASIC-Datei (bei der Vorlage `main.bas`). Ersetze den Inhalt durch:

```basic
; Mein erstes Programm
print "{clr}hallo welt"
summe = 0
for i = 1 to 10
  summe = summe + i
next i
print "summe ="; summe
@ende:
goto @ende
```

2. Drücke **F5** (Startprogramm starten; ist die BASIC-Datei das Startprogramm des Projekts, wie bei der Vorlage). VintageCoder startet den Build und dann das Programm im Emulator. Auf dem C64 erscheint „HALLO WELT“ und „SUMME = 55“.

Zeile für Zeile:

- `; Mein erstes Programm` ist ein **Kommentar** für dich. Ein Semikolon am Zeilenanfang macht die Zeile zum Kommentar. Sie kommt nicht ins Programm und kostet weder Speicher noch Zeit.
- `print "{clr}hallo welt"` gibt Text aus. In geschweiften Klammern stehen **Steuerzeichen**: `{clr}` löscht den Bildschirm. Klein geschriebener Text erscheint auf dem C64 als Großschrift; das ist die normale Darstellung.
- `summe = 0` weist einer **Variable** (einem benannten Speicherplatz für eine Zahl) den Wert 0 zu.
- `for i = 1 to 10` … `next i` ist eine Zählschleife: `i` läuft von 1 bis 10. Du darfst die Zeilen dazwischen einrücken; der Übersetzer entfernt die Einrückung.
- `print "summe ="; summe` gibt Text und Zahl zusammen aus.
- `@ende:` ist ein **Label**. `goto @ende` springt dorthin; hier springt das Programm auf sich selbst und bleibt stehen, damit die Ausgabe auf dem Bildschirm bleibt.

> **Info:** In den Quelltexten dieses Kapitels sind die Zeilen **ohne Nummer**. Beim Build bekommt jede Zeile automatisch die nächste Nummer (10, 20, 30 …); Kommentarzeilen und leere Zeilen bekommen keine. Das Programm aus dem Build sieht so aus:

```text
10 print "{clr}hallo welt"
20 su = 0
30 for i = 1 to 10
40 su = su + i
50 next i
60 print "summe ="; su
70 goto 70
```

Aus der Variable `summe` ist `su` geworden: Der C64 unterscheidet nur die ersten zwei Zeichen eines Namens, deshalb setzt VintageCoder lange Namen auf Kurznamen um (siehe den Abschnitt „Lange Variablennamen“). Der Text in Anführungszeichen bleibt, wie er ist.

> **Achtung:** Der Übersetzer prüft **keine Syntax**. Er macht aus deinem Text die Befehle des Dialekts, versteht aber die Sätze nicht. Bei einem Tippfehler wie `x = 5 +` läuft der Build ohne Meldung durch und der Computer meldet den Fehler erst beim Ausführen (`?SYNTAX ERROR IN 10`). Probiere dein Programm deshalb immer im Emulator aus.

## Labels statt Zeilennummern

Im klassischen BASIC springst du mit `GOTO 100`. Dann musst du dir Zeilennummern merken und kannst nichts mehr einfügen, ohne Nummern zu ändern. In VintageCoder gibst du der Zielzeile einen **Namen**:

```basic
; Zählt von 1 bis 5, mit Label statt Zeilennummer
print "{clr}"
n = 1
@schleife:
print "zahl"; n
n = n + 1
if n <= 5 then goto @schleife
@ende:
goto @ende
```

- Ein Label beginnt mit `@` und endet in der Definition mit einem **Doppelpunkt** (`@schleife:`). Die Zeile enthält sonst nichts; das Label gilt für die nächste Anweisung.
- `goto @schleife` (und genauso `gosub @name`, `then @name`) springt zum Label.
- Beim Build ersetzt VintageCoder `@schleife` durch die Zeilennummer. Das Programm aus dem Build sieht so aus:

```text
10 print "{clr}"
20 n = 1
30 print "zahl"; n
40 n = n + 1
50 if n <= 5 then goto 30
60 goto 60
```

Welche Zeile ein Label bekommen hat (`@schleife = Zeile 30`), siehst du im Programm aus dem Build; es liegt als Text in `build/<name>.classic.txt`. Willst du doch eine Zeile selbst nummerieren, schreibst du die Nummer wie gewohnt davor; beides lässt sich mischen.

![Der BASIC-Quelltext hello_basic.bas ohne Zeilennummern: oben erklärende Kommentare, die Zeilen #numbering, #longnames und #define, weiter unten das Label @neu.](bild:basic-marken "Labels (@name) im Quelltext; die Zeilennummern vergibt der Build.")

Besitzt du schon ein Programm mit Zeilennummern, oder willst du für eine Weitergabe wieder Nummern haben, wandelst du es um. Wie das geht, steht weiter unten im Abschnitt „Umwandeln: Labels, Nummern, neu nummerieren“.

## Lange Variablennamen

Auf dem C64, VC-20, C128, Plus/4 und MEGA65 unterscheidet das BASIC an einem Variablennamen nur die **ersten zwei Zeichen**. Dort wären `punkte` und `punkt` **dieselbe** Variable, nämlich `PU`. Dieser Fehler ist hinterhältig, weil das Programm läuft und nur falsch rechnet. Dazu kommt: Das BASIC erkennt Befehle mitten im Wort. In `total` steckt `TO`, in `score` steckt `OR`, in `form` steckt `FOR`; das Gerät meldet dann `?SYNTAX ERROR`.

VintageCoder nimmt dir beides ab: Lange, sprechende Namen gelten **von selbst**. Beim Build setzt der Übersetzer sie auf Kurznamen um und achtet darauf, dass keine Namen kollidieren und keine Schlüsselwörter entstehen:

```basic
; Zwei verschiedene Variablen, obwohl sie gleich beginnen
punkte = 10
punkt = 5
print "{clr}punkte ="; punkte
print "punkt ="; punkt
@ende:
goto @ende
```

Beim Build meldet VintageCoder eine Warnung (auf der Seite **Probleme** der Ablage unter dem Editor) und legt die Zuordnung ab:

```text
Lange Namen → Kurznamen:
  punkte                     →  PU         (Zahl)
  punkt                      →  PN         (Zahl)
```

Die Warnung (W313) sagt nur: Die beiden Namen unterscheiden sich erst nach den ersten zwei Zeichen, und VintageCoder hat sie für dich getrennt. Das Programm aus dem Build benutzt `PU` und `PN`. Die Zuordnungstabelle liegt außerdem als Datei im Ordner `build/` (`….vars.txt`).

![Der BASIC-Quelltext punkte.bas mit langen Variablennamen wie zaehler% und punkte; der Kommentar am Anfang erklärt, welche Kurznamen der Build daraus bildet.](bild:basic-langenamen "Lange Namen im Quelltext; beim Build entstehen eindeutige Kurznamen.")

### Wann die Umsetzung gilt

Die Umsetzung gilt automatisch, wenn beides zutrifft:

- Mindestens ein Name ist länger als zwei Zeichen oder enthält `_`.
- Kein Befehl klebt an einem Namen oder einer Zahl.

Klebt irgendwo ein Befehl, wie in `FORI=1TO3` oder `GOTO100`, hält VintageCoder das Programm für klassisches BASIC und lässt **alle** Namen, wie sie sind. Enthält ein solches Programm lange Namen, warnt der Build mit **B169** und nennt die Stelle. Schreibe dann Leerzeichen um die Befehle. Auch Programme mit `TIME` oder `STATUS` gelten als klassisch.

Mit der Zeile `#longnames` erzwingst du die Umsetzung. Umbenannt werden nur Namen, die irgendwo einen Wert bekommen (`name =`, `FOR`, `DIM`, `INPUT`, `READ`, `GET`, `DEF FN`). Ein Name ohne solche Stelle bleibt stehen, und der Build warnt mit **B179**; häufig steckt ein Tippfehler dahinter. Beim **Atari** zählen alle Zeichen eines Namens; dort wird nur der Unterstrich ersetzt. Alle Einzelheiten stehen in der Hilfeseite [Lange Variablennamen](hilfe:basic-names).

## Hex- und Binärzahlen

Zahlen darfst du im Quelltext hexadezimal (`$D020`) und binär (`%00001110`) schreiben: `poke $d020,%00001110`. Beim Build entsteht daraus das, was der Dialekt versteht (`poke 53280,14`); die Schreibweise ändert das Programm nicht. In Zeichenketten und nach `rem` bleibt alles, wie es ist; in `data`-Zeilen werden vollständige Zahlen umgewandelt. `a$` und `a%` sind weiter Variablennamen. Als Sprungziel (`goto $0100`) sind sie nicht erlaubt: nimm ein Label.

Im Editor haben Hex, Binär und Dezimal eigene Farben. Hältst du Alt (Mac: Option) und lässt die Maus kurz über einer Zahl ruhen, zeigt eine Karte alle Schreibweisen und bei Adressen das Chipregister mit Name, Zugriff und Bedeutung der Bits. Steht die Zahl hinter `poke`, zerlegt die Karte auch den Wert in seine Bitfelder. Im Menü **Bearbeiten** findest du außerdem die **Zahlenwerkzeuge** (Umrechnen mit Bit-Editor) und die **Hex-Vorschläge**: Sie listen Dezimaladressen bekannter Register in der offenen BASIC-Datei und schreiben die angekreuzten als `$D020`. Die Hilfeseite [BASIC](hilfe:basic) beschreibt das BASIC im Ganzen.

## Hilfe zu einem Befehl

Ruht die Maus bei gedrückter Alt-/Option-Taste kurz auf einem BASIC-Wort, zeigt eine Karte Schreibweise, Erklärung, Beispiel und die Dialekte, die das Wort kennen. Sie richtet sich nach dem Dialekt der Datei; ein Befehl eines anderen Dialekts wird als solcher benannt. **F1** schlägt das Wort unter dem Cursor in der Hilfe nach.

## Direktiven im BASIC

Eine **Direktive** ist eine Anweisung an den Übersetzer, keine an das Gerät. Sie steht allein in einer Zeile, beginnt mit `#` und hat keine Zeilennummer. Sie kostet weder Speicher noch Laufzeit.

| Zeile | Wirkung |
|---|---|
| `#include "pfad"` | fügt eine Datei oder ein Medium an dieser Stelle ein (siehe unten) |
| `#longnames` | erzwingt die Umsetzung langer Variablennamen (sonst gilt sie von selbst, siehe oben) |
| `#define NAME wert` | ersetzt von da an jedes ganze Wort `NAME` durch `wert` (Konstante ohne Variable, ohne Parameter) |
| `#if SYSTEM_C64` … `#else` … `#endif` | bedingte Übersetzung nach Zielsystem (`SYSTEM_` und die Kennung in Großbuchstaben), nach einem definierten Namen oder mit `!` verneint |
| `#dialect kennung` | wählt den Dialekt dieser Datei |
| `#numbering start=10 step=10` | Start und Schrittweite der Zeilennummern für diese Datei |
| `#asm "datei.asm"` oder `#asm name` … `#endasm` | bindet Maschinencode ein (siehe unten) |

```basic
#define RAHMEN 53280
#if SYSTEM_C64
poke RAHMEN, 2
#endif
```

Nach dem Build steht dort `poke 53280, 2`. Andere `#`-Zeilen kennt der Übersetzer nicht; er behandelt sie als gewöhnliche BASIC-Zeile, und das Gerät meldet beim Ausführen einen Syntaxfehler.

## Umwandeln: Labels, Nummern, neu nummerieren

Ein BASIC-Programm hat entweder Zeilennummern oder Labels, und du kannst jederzeit von einem zum anderen wechseln. Drei Befehle erledigen das, jeweils mit einem Dialog und einer Vorschau:

- **BASIC: In Labels umwandeln …** ersetzt Zeilennummern und die Sprungziele dahinter durch Labels (`@name`). Namen, die du selbst vergeben hast, bleiben erhalten. Neue Namen leitet VintageCoder aus Kommentaren ab und kennzeichnet sie mit einer Markerzeile.
- **BASIC: In Nummern umwandeln …** vergibt Zeilennummern nach Start und Schrittweite und ersetzt die Labels in den Sprungzielen durch Nummern. Die Namen bleiben in Markerzeilen (`;@name`) erhalten, damit du später wieder in Labels umwandeln kannst.
- **BASIC: Neu nummerieren …** vergibt die Zeilennummern neu nach Start und Schrittweite und passt alle Sprungziele an. Markierst du vorher einen Block, wird nur er neu nummeriert.

Du findest die Befehle im Menü **Bearbeiten ▸ Zahlen und BASIC**, im Rechtsklickmenü einer BASIC-Datei und in der Befehlspalette. Sie arbeiten in einer BASIC-Datei des Projekts; in einem unbenannten Reiter meldet VintageCoder „Das geht nur in einer BASIC-Datei des Projekts.“

### Schritt für Schritt: Ein Programm in Nummern umwandeln

1. Öffne die `.bas`-Datei und wähle **Bearbeiten ▸ Zahlen und BASIC ▸ In Nummern umwandeln …**. Der Dialog öffnet sich und rechnet gleich eine Vorschau.
2. Oben steht der **Modus** des Programms: Zeilennummern, Labels, gemischt oder noch unbestimmt. Beim Umwandeln steht darüber eine kurze Erklärung und daneben Start und Schrittweite, zum Beispiel „Start 10, Schrittweite 10“.
3. Bindet das Programm andere BASIC-Dateien ein, gibt es das Kästchen **Eingebundene Dateien mitumwandeln** mit der Zahl der Dateien. Eingebundene Medien zeigt der Dialog nur an („werden nicht verändert“).
4. Bei **Neu nummerieren** stehen unter **Nummerierung und Bereich** die Felder **Start**, **Schrittweite**, **Von** und **Bis**. Start und Schrittweite sind mit den Werten des Projekts oder der Zeile `#numbering` vorbelegt; was du hier eingibst, gilt nur für diesen Lauf und wird nicht gespeichert. Hast du im Editor Zeilen markiert, stehen in **Von** und **Bis** die erste und letzte Zeilennummer des Blocks und in **Start** seine bisherige erste Nummer. Sind **Von** und **Bis** leer, wird das ganze Programm neu nummeriert; nur eines davon reicht nicht. Die neuen Nummern eines Blocks müssen zwischen die Zeile davor und die Zeile danach passen. Passen sie nicht, nennt der Dialog die störende Zeile (B161) und ändert nichts; VintageCoder sortiert keine Zeilen um.
5. Unter **Meldungen** stehen Warnungen und Fehler des Umwandlers mit Code und Zeile. Die **Vorschau** listet jede geänderte Zeile mit alter und neuer Fassung und fasst zusammen: „n Zeilen ändern sich, k neue Labels“, oder „Nichts zu ändern.“
6. Klicke auf **Anwenden**. Die Änderung ist ein einziger Schritt für Rückgängig (Cmd/Strg+Z) in dieser Datei. Mit **Abbrechen** schließt du den Dialog, ohne etwas zu ändern.

![Der Reiter „Code“ mit test.bas und darüber der Dialog „In Nummern umwandeln“. Er erklärt den Vorgang, nennt Modus „Labels“, Start 10 und Schrittweite 10 und zeigt eine Vorschau mit sieben Zeilen, links alt, rechts neu. Unten die Knöpfe „Abbrechen“ und „Anwenden“.](bild:basic-umwandeln-dialog "Der Dialog „In Nummern umwandeln“ mit Vorschau der geänderten Zeilen.")

> **Achtung:** Hat eine eingebundene Datei, die mitumgewandelt wird, ungespeicherte Änderungen, bricht VintageCoder ab und nennt die Datei: Speichere sie zuerst, oder schalte **Eingebundene Dateien mitumwandeln** aus. Eingebundene Dateien schreibt VintageCoder direkt; ihr Rückgängig gilt dann nicht über Reiter hinweg. Ändert sich der Text, während der Dialog offen ist, rechnet er die Vorschau neu.

Start und Schrittweite für den Build stellst du auf der Seite **Einstellungen** im Bereich **Projekt** in der Karte **BASIC** ein (Abschnitt **Zeilennummern**, Knopf **Speichern**). Dort liegen auch **Kompakt-Build**, **REM beim Build weglassen**, die **Syntaxprüfung beim Build** und die **abgeschalteten Meldungen**. Eine Zeile `#numbering start=… step=…` in der Datei geht diesen Werten vor.

**REM beim Build weglassen** (standardmäßig aus) übernimmt REM-Kommentare nicht in das Programm, das der Build erzeugt; der Quelltext bleibt unverändert. `REM` hinter Anweisungen fällt samt Doppelpunkt weg, Zeilen nur mit `REM` entfallen. Ist eine solche Zeile Sprungziel (`GOTO`, `GOSUB`, `THEN`, `RESTORE`, `TRAP` und so weiter), bleibt sie als leeres `REM` stehen, damit kein Sprung ins Leere geht. Berechnet ein Atari- oder Turbo-BASIC-XL-Programm ein Sprungziel (`GOTO X*10`), bleiben alle reinen `REM`-Zeilen als leeres `REM` stehen. Zeichenketten und `DATA` bleiben unverändert. Schalte die Option nicht ein, wenn dein Programm den Text einer `REM`-Zeile liest, zum Beispiel Maschinencode in `REM`-Zeilen. Auf der Kommandozeile heißt sie `--strip-rem`.

## Dialekte: Welches BASIC ist es?

Das Zielsystem des Projekts bestimmt den Dialekt:

| System | Dialekt | Programmstart | Ergebnis |
|---|---|---|---|
| C64 | BASIC V2 | `$0801` | `.prg` |
| VC-20 | BASIC V2 | je nach Speicherausbau | `.prg` |
| C128 | BASIC 7.0 | `$1C01` | `.prg` |
| Plus/4 | BASIC 3.5 | `$1001` | `.prg` |
| MEGA65 | BASIC 65 | `$2001` | `.prg` |
| Atari 8-Bit | Atari BASIC oder Turbo BASIC XL | im SAVE-Format | `.bas` |

Den Dialekt deines Start-Programms wählst du auf der Seite **Einstellungen** im Bereich **Projekt** in der Karte **System und Start**, Feld **Dialekt** (**Automatisch** oder ein Dialekt, der zum Zielsystem passt). Er steht in der Projektdatei (`.vcprj`) im Eintrag `dialect`; ohne Eintrag gilt der Standard des Zielsystems. So sieht die Wahl von Turbo BASIC XL auf dem Atari aus:

```text
{ "targets": ["atari8"], "kind": "basic", "dialect": "turbo_basic_xl", "files": ["balken.tur"] }
```

Für eine einzelne Datei, auch für ein weiteres Programm mit anderem Dialekt, gilt eine Zeile `#dialect <kennung>` am Anfang der Datei.

> **Achtung:** Wählst du den falschen Dialekt, bleibt der Build **ohne Meldung**. Ein Befehl, den der Dialekt nicht kennt, wird einfach als Buchstabenfolge übersetzt, also wie ein Variablenname. Ein Beispiel: Für `GRAPHIC 1,1` läuft der Build im C64-Projekt durch, weil `GRAPHIC` für BASIC V2 kein Befehl ist (andere Dialekte wie BASIC 7.0 kennen ihn). Du merkst es erst im Emulator. Prüfe deshalb, ob der richtige Dialekt eingestellt ist (Bereich **Projekt**, Seite **Einstellungen**, Karte **System und Start**, Feld **Dialekt**).

Einige Regeln, die du dir merken solltest:

- **Groß- und Kleinschreibung:** Befehle und Namen darfst du klein, groß oder gemischt schreiben. In Anführungszeichen zählt sie: Auf dem C64 erscheinen **Kleinbuchstaben als Großschrift**, **Großbuchstaben als Grafikzeichen**. Willst du Großschrift auf dem Bildschirm, schreibe den Text **klein**.
- **Warnung B202:** Bei Großbuchstaben in einer Zeichenkette warnen Editor und Build (C64, C128, VC-20, Plus/4, C16); **Korrigieren** (Cmd/Strg+.) wandelt sie in Kleinbuchstaben um. Schaltet dein Programm selbst auf Klein-/Großschrift um (`{lower}`, `CHR$(14)`, `POKE 53272,23`), entfällt die Warnung. Abschalten kannst du sie wie die anderen Meldungen mit `B202`.
- **Umlaute** wie `ö` und `ß` gibt es im Zeichensatz des C64 nicht. `print "größe"` führt zum Fehler B100: *Zeichen 'ö' hat keine PETSCII-Entsprechung*.
- **Steuerzeichen** schreibst du in geschweiften Klammern: `{clr}`, `{home}`, `{wht}` (weiß), `{down*3}` (dreimal Cursor runter). Auch `{$93}` für ein beliebiges Byte geht. Die Namen unterscheiden sich je System; sie stehen in der Hilfeseite [Dialekte und Zielsysteme](hilfe:basic-dialects).
- **Mehrere Anweisungen** in einer Zeile trennt `:`.
- **Das Fragezeichen** `?` ist die Abkürzung für `print`.

## Turbo BASIC XL starten

Turbo BASIC XL läuft auf dem Atari von einer **Diskette**, die du selbst besitzen musst. Turbo BASIC XL ist kein Bestandteil von VintageCoder und muss vom Anwender beigesteuert werden. Wähle hier eine Diskette aus einer Quelle, die du verwenden darfst. Es gibt keine Telemetrie: Die Diskette wird nirgends hin übertragen und liegt nur lokal.

### Schritt für Schritt: Diskette bereitstellen und starten

1. Öffne ein Projekt mit dem BASIC-Dialekt **Turbo BASIC XL**.
2. Drücke **F5**. Ohne Diskette erscheint über dem Editor das Banner „Dieses Projekt braucht eine Turbo-BASIC-XL-Diskette. Sie gehört nicht zum Lieferumfang.“ Klicke auf **Bereitstellen …**. Dasselbe erreichst du über **Projekt ▸ Turbo-BASIC-Diskette bereitstellen …**, über die Karte **Turbo BASIC XL** auf der Seite **Ausgabe** im Bereich **Projekt** oder über die Befehlspalette.
3. Im Assistenten klickst du bei Schritt **1 · Datei wählen** auf **Datei wählen …** und suchst deine Diskette (ein Diskettenabbild, `.atr`). Arbeite am besten mit einer **Kopie**; das Original bleibt auf jeden Fall unverändert.
4. Schritt **2 · Prüfung** zeigt zum Beispiel „Turbo BASIC XL 1.5 erkannt“ und die freien Sektoren. Sieht die Datei nicht nach Turbo BASIC XL aus, fragt der Assistent „Sieht nicht nach Turbo BASIC XL aus. Trotzdem verwenden?“ Du wählst **Ja, trotzdem verwenden** oder **Nein, andere Datei wählen**.
5. Bei Schritt **3 · Kopieren** entscheidest du über das **Verkleinern**: **Ja, in der Projektkopie verkleinern** oder **Nicht verkleinern**. Auf der Originaldiskette sind nur etwa 12,9 KB frei; verkleinert (nur die Kopie im Projekt, auf `DOS.SYS`, `DUP.SYS`, `AUTORUN.SYS`) sind es etwa 60 KB. Zu große Programme melden beim Nichtverkleinern den Fehler erst beim Build.
6. Klicke auf **Kopieren**. Die Kopie liegt dann in `turbo/`, der Projektbaum markiert sie mit „Diskette (Anwender)“, und `turbo/*.atr` steht in der `.gitignore`. Das Fenster meldet „Fertig“ mit der Zahl der freien Sektoren.
7. Drücke **F5**. Der Build erzeugt `build/<name>.atr` (dein Programm als `AUTORUN.BAS`) und bootet sie im Emulator atari800. Am Programmende zeigt Turbo BASIC XL `READY` und wartet auf Eingaben.

![Der Dialog „Turbo-BASIC-Diskette bereitstellen“ mit einem Hinweis zur Herkunft der Diskette, dem Schritt „1 · Datei wählen“ mit dem Knopf „Datei wählen …“ und den Knöpfen „Abbrechen“ und „Kopieren“.](bild:turbo-diskette-assistent "Der Dialog stellt die Turbo-BASIC-XL-Diskette für das Projekt bereit.")

Die Karte **Turbo BASIC XL** (Bereich **Projekt**, Seite **Ausgabe**) zeigt den Zustand („Diskette bereit“ oder „Diskette fehlt“), die Kopie im Projekt, die freien Sektoren und die Dateien auf der Diskette. Mit den Knöpfen **Ersetzen …**, **Prüfen**, **Verkleinern …** und **Im Disk-Editor öffnen** pflegst du die Kopie. Das Feld **Programmname auf der Diskette** ist ein Name wie `AUTORUN.BAS`; nur diesen Namen startet Turbo BASIC XL von selbst. Unter **Zusatzdateien auf der Diskette** trägst du je Zeile eine Quelle aus dem Projekt ein, optional mit Namen auf der Diskette (`daten/hallo.dat:HALLO.DAT`). **Speichern** übernimmt die Änderungen. Die Statuszeile zeigt „Turbo-Diskette: …“ mit den freien Sektoren.

> **Info:** **Debuggen** ist für Turbo-BASIC-Programme noch nicht möglich; der Befehl meldet das. Mehr, auch zu Platz, Zusatzdateien und Fehlerbildern, steht in der Hilfeseite [Turbo BASIC XL: Diskette](hilfe:turbo-disk).

## Medien aus den Editoren einbinden

Sprites, Zeichensätze, Bildschirme und Songs zeichnest du in den Editoren (siehe [Grafik und Klang im Überblick](kapitel:grafik-ueberblick)). Für BASIC bindest du die **Mediendatei** selbst ein: VintageCoder macht daraus beim Build `DATA`-Zeilen, die du mit `READ` liest.

```
#include "graphics/hero.vcsprite"
```

- Die erzeugten Zeilen beginnen mit einem Label `@name:` (der Name des Mediums). Besteht ein Medium aus mehreren Teilen, hat jeder Teil sein Label.
- Die Zeilen haben keine eigenen Nummern; sie werden an der Stelle der `#include`-Zeile mitnummeriert.
- Ein Medium wird je Programm nur einmal eingebunden; ein zweites `#include` desselben Mediums überspringt VintageCoder ohne Meldung.
- Findet der Übersetzer das Medium nicht oder lässt es sich nicht als `DATA` ausgeben, meldet er **B193**. Ein alter Pfad `build/export/…` läuft weiter, wird aber mit **B194** beanstandet. Wird das Programm samt Daten größer als der freie Speicher, meldet er **B195** (C64: 38911 Byte, VC-20 ohne Erweiterung: 3583 Byte, Plus/4: 60671 Byte).
- Beim Umwandeln (siehe oben) liest VintageCoder eingebundene Medien mit, schreibt sie aber nie zurück.
- Ein `.incbin` gibt es in BASIC nicht; Binärdateien lehnt VintageCoder dort ab.

Ein vollständiges Beispiel mit Sprite steht in der Hilfeseite [Direktiven, Dateien und Assets](hilfe:basic-directives). Wichtig auf dem C64: Das BASIC V2 liest `DATA` **streng der Reihe nach**. Binde die Medien deshalb in der Reihenfolge ein, in der du sie liest. Mehrere Medien zusammen mit `RESTORE @name` meldet VintageCoder auf dem C64 und VC-20 mit **B196**; auf C128, Plus/4, MEGA65 und Atari geht `RESTORE @name`.

### DATA-Loader: ohne eigene Leseschleife

> **Experimentell:** Der DATA-Loader ist neu und noch nicht an Geräten erprobt. Prüfe das Ergebnis im Emulator, bevor du dich darauf verlässt.

Mit dem Zusatz `loader` musst du `READ` und `POKE` nicht selbst schreiben. Der Build hängt ans Programmende ein `END`, den Loader und die `DATA`-Zeilen an:

```
GOSUB @load_hero
PRINT "LOS GEHT'S"
END
#include "graphics/hero.vcsprite" loader
```

`GOSUB @load_<name>` lädt die Daten und zeigt sie an. Mit `noactivate` lädt der Aufruf nur, `GOSUB @show_<name>` zeigt später an; mit `at=$3000` bestimmst du die Adresse selbst. Rufe die Loader **am Programmanfang** auf: Sie halten den Speicher für die Daten frei, bevor Zeichenketten entstehen.

| System | Der Loader lädt |
| --- | --- |
| C64, C128 | Sprites, Zeichensätze, Textbildschirme, Tile-Bänke (C64 auch Tracker-Lieder) |
| Plus/4, C16 | Zeichensätze, Textbildschirme, Tile-Bänke |
| VC-20 | Textbildschirme; Zeichensätze (64 Zeichen) nur ohne Erweiterung oder mit 3 KB |
| MEGA65 | Sprites, Zeichensätze, Textbildschirme (40 Spalten), Paletten, Tile-Bänke, PLAY-Lieder |
| Atari BASIC, Turbo BASIC XL | Zeichensätze, Textbildschirme, ein Player/Missile-Medium, Tile-Bänke |

Bei einer Tile-Bank lädt der Loader den zusammengesetzten Zeichensatz und zeigt den ersten Screen der Bank an. Ein Tracker-Lied auf dem C64 startet er als Rasterinterrupt, BASIC läuft weiter; den Klang hat VintageCoder bisher nicht geprüft. PLAY-Lieder (MEGA65) sind BASIC-Zeilen ohne `DATA`; der Export-Dialog erzeugt dafür keinen Loader.

Ein fertiges Beispiel ist `bit_basic.bas` in den Beispielprojekten **figur** (C64, C128, MEGA65, Atari). Für den PET gibt es keinen Loader. Alle Regeln, Meldungen (**B197** bis **B201**) und die Unterschiede je System stehen in der Hilfeseite [Direktiven, Dateien und Assets](hilfe:basic-directives).

Im Export-Dialog schaltest du im Format **BASIC DATA** mit **Loader mitliefern** den Loader zu; die Karte **Belegung** zeigt dann Ziel, Schutz, den freien Speicher danach, die Größe des Programms, die Ladezeit und den Aufruf.

![Der Export-Dialog für graphics/bit.vcsprite im Format BASIC DATA: Name und Ziel im Quelltext, die Schalter „Loader mitliefern“ und „Gleich aktivieren“ mit dem Hinweis „experimentell“, die Wahl des Speicherplatzes (Automatisch) und die Karte „Belegung“ mit Ziel $3F00-$3FFF, Schutz $3F00, Danach frei 12.650 Byte, Programm +1.146 Byte, Ladezeit etwa 2 s und Aufruf GOSUB @load_bit. Rechts steht der erzeugte BASIC-Text.](bild:export-data-loader "Mit „Loader mitliefern“ zeigt der Export-Dialog die Belegung des Speichers und den Aufruf des Loaders.")

## Maschinencode im BASIC: `#asm`

BASIC ist bequem, aber an manchen Stellen zu langsam: beim Verschieben großer Speicherbereiche, beim Abspielen von Musik oder wenn etwas im Takt des Bildschirms geschehen muss. Mit `#asm` schreibst du genau diesen Teil in Assembler (VCASM), und der Rest bleibt BASIC. VintageCoder übersetzt den Assembler beim Build, legt den Maschinencode an einen passenden Platz und setzt dir die Adressen ins BASIC ein. Du rechnest keine Adresse aus und tippst keine `DATA`-Zahlen ab.

Der Weg ist gedacht für ein Programm, das im Kern BASIC bleibt. Willst du das ganze Programm als Maschinencode, wandelst du es um (nächster Abschnitt).

### Die zwei Formen: Datei oder Block

Den Assembler gibst du auf eine von zwei Arten an. Beide führen zum selben Ergebnis, und du darfst sie in einem Programm mischen.

| Form | Schreibweise | Gedacht für |
|---|---|---|
| **Datei** | `#asm "datei.asm" [with "song.asm"] [as name] [data]` | längere Routinen, die du getrennt pflegst oder in mehreren Programmen benutzt |
| **Block** | `#asm name [data]` … `#endasm` | kurze Routinen, die du beim BASIC sehen willst (Inline-Assembler) |

Die eckigen Klammern heißen „darf fehlen“ und werden nicht mitgetippt.

- **Name:** Buchstaben, Ziffern und Unterstrich, am Anfang keine Ziffer. Groß- und Kleinschreibung spielt keine Rolle, und jeder Name darf nur einmal vorkommen. Ein Block hat immer einen Namen; bei einer Datei vergibst du ihn mit `as`.
- **Anfang des Codes:** Eine Assemblerdatei muss mit `.org asm_base` beginnen. `asm_base` ist die Adresse, die VintageCoder für dieses Programm vergibt. In einem Block setzt der Build diese Zeile selbst davor.
- **`with "song.asm"`** (nur Dateiform) gibt dem Programm eine zweite Quelle mit, zum Beispiel einen Song zu einem Abspielprogramm; auch ein Medium wie `music/tune.vcsong` ist möglich. Die Assemblerdatei bindet sie mit `.include "{song_file}"` ein.
- **`data`** legt fest, dass der Code als `DATA`-Zeilen ins Programm kommt (siehe unten).
- Im Block gelten die Einfärbung, der Formatierer, die Falten und die Karten des Assemblers. Fehler im Block erscheinen schon beim Tippen, mit der Zeilennummer der BASIC-Datei. Die Umwandel- und Nummerierbefehle lassen den Block unverändert.

### Labels aufrufen

Jedes Label des Maschinencodes steht im BASIC als Zahl zur Verfügung. Beim Build ersetzt VintageCoder den Ausdruck durch die Adresse; im fertigen Programm steht also nur die Zahl.

| Im BASIC | Bedeutung |
|---|---|
| `asm.name.label` | Adresse eines Labels im Programm `name` |
| `asm.label` | Adresse eines Labels in einem Programm ohne Namen (kommt ein Label mehrfach vor, gilt das erste) |
| `asm.name.base_addr` | die Adresse, ab der der Code liegt (die zugeteilte oder die deines festen `.org`) |
| `asm.name.base_page` | deren Seite (Adresse geteilt durch 256), für `POKE 106` auf dem Atari |

Ohne Namen entfällt der mittlere Teil (`asm.base_addr`). In Zeichenketten, in `rem` und in `data`-Zeilen wird nichts ersetzt.

Aufgerufen wird die Routine wie jeder Maschinencode: auf Commodore-Systemen mit `SYS asm.name.label`, auf dem Atari mit `X=USR(asm.name.label)`. Für jedes benannte Programm legt der Build außerdem einen **Lader** an. Du rufst ihn mit `GOSUB @asm_name` einmal am Programmanfang auf. Er bringt den Code an seinen Platz; wo der Code schon beim Laden dort liegt, kehrt er sofort zurück.

### Schritt für Schritt: Farben wechseln mit zwei Routinen

Dieses Programm für den C64 lässt Rahmen und Hintergrund durch alle 16 Farben laufen. Zwei kleine Routinen setzen die Farben; das BASIC übergibt den Farbwert mit `POKE` in ein Datenbyte der Routine. Es ist das mitgelieferte Beispiel `examples/c64/asm_block`, hier ohne den erklärenden Kopfkommentar.

1. Lege ein BASIC-Projekt für den C64 an und ersetze den Inhalt von `main.bas` durch:

```basic
#asm rahmen data
; Routine "rahmen": Farbwert aus dem Datenbyte nach $D020
setzen: lda farbe
        sta $D020
        rts
farbe:  .byte 0
#endasm
#asm grund data
; Routine "grund": Farbwert aus dem Datenbyte nach $D021
setzen: lda farbe
        sta $D021
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
GOSUB @asm_grund
@neu:
FOR F = 0 TO 15
  POKE asm.rahmen.farbe, F
  SYS asm.rahmen.setzen
  POKE asm.grund.farbe, 15 - F
  SYS asm.grund.setzen
  FOR W = 1 TO 150 : NEXT W
NEXT F
GOTO @neu
```

2. Drücke **F7** (Build). *Erwartet:* Die Ausgabe nennt für jedes Programm Adresse und Größe: `rahmen` liegt bei `$9F00` (8 Bytes), `grund` direkt dahinter bei `$9F08`.
3. Drücke **F5**. *Erwartet:* Rahmen und Hintergrund wechseln laufend die Farbe.

Das Programm aus dem Build liegt als Text in `build/<name>.classic.txt`. So sieht es aus:

```text
10 gosub 120
20 gosub 210
30 for f = 0 to 15
40 poke 40711, f
50 sys 40704
60 poke 40719, 15 - f
70 sys 40712
80 for w = 1 to 150 : next w
90 next f
100 goto 30
110 end
120 if peek(56)>159 then poke 56,159: poke 52,159: poke 55,0: poke 51,0
130 restore
140 read zs$: if zs$<>"@asm_rahmen" then goto 140
150 read za: if za=0 then restore: return
160 read zn: for zi=0 to zn-1: read zb: poke za+zi,zb: next zi: goto 150
170 data "@asm_rahmen"
180 data 40704,8
190 data 173,7,159,141,32,208,96,0
200 data 0
210 if peek(56)>159 then poke 56,159: poke 52,159: poke 55,0: poke 51,0
220 restore
230 read zs$: if zs$<>"@asm_grund" then goto 230
240 read za: if za=0 then restore: return
250 read zn: for zi=0 to zn-1: read zb: poke za+zi,zb: next zi: goto 240
260 data "@asm_grund"
270 data 40712,8
280 data 173,15,159,141,33,208,96,0
290 data 0
```

| Zeilen | Was dort steht |
|---|---|
| 10 bis 100 | dein BASIC; aus `asm.rahmen.farbe` ist `40711` geworden, aus `asm.rahmen.setzen` die `40704` |
| 110 | ein `END`, das der Build einfügt, damit das Programm nicht in die Lader läuft |
| 120 bis 160 | der Lader von `rahmen`: Er senkt die Obergrenze des BASIC-Speichers unter den Code, sucht seine Daten und schreibt sie in den Speicher |
| 170 bis 200 | der Code von `rahmen`: erst Adresse und Anzahl, dann die Bytes (höchstens 16 je Zeile), am Ende eine `0` |
| 210 bis 290 | dasselbe für `grund` |

### Dieselbe Aufgabe mit Dateien

Das zweite Beispiel, `examples/c64/asm_im_basic`, löst dieselbe Aufgabe mit zwei Assemblerdateien. Die Datei `rahmen.asm` (hier ohne Kopfkommentar) beginnt mit `.org asm_base`:

```asm
.org asm_base

setzen:                  ; vom BASIC mit SYS aufgerufen
        lda farbe
        sta $D020            ; VIC-II: Rahmenfarbe
        rts

farbe:  .byte 0          ; Datenbyte: das BASIC beschreibt es mit POKE asm.rahmen.farbe,wert
```

`grund.asm` sieht genauso aus und schreibt nach `$D021`. Im BASIC ersetzen zwei Zeilen die beiden Blöcke; alles ab `GOSUB @asm_rahmen` bleibt gleich:

```basic
#asm "rahmen.asm" as rahmen
#asm "grund.asm" as grund
```

Dieses Beispiel verzichtet auf `data`. Auf dem C64 liegt der Maschinencode dann unsichtbar **hinter dem BASIC-Text** in der `.prg`-Datei und ist beim Laden sofort an seinem Platz. Beide Lader bestehen nur aus `RETURN`.

### Atari: zuerst `pla`

Auf dem Atari ruft BASIC Maschinencode mit `USR` auf und legt dabei die **Anzahl der Argumente auf den Stack**, auch wenn du keines angibst. Jede so aufgerufene Routine muss diesen Wert zuerst mit `pla` abholen. Fehlt das `pla`, kehrt `rts` an eine falsche Adresse zurück, und der Rechner stürzt ab.

Außerdem schützt du den Code mit `POKE 106` vor dem Bildschirmspeicher, und zwar **vor** `GRAPHICS 0`. So sieht das in `examples/atari/asm_block` aus (die zweite Routine `grund` ist gleich aufgebaut):

```basic
#asm rahmen
; Routine "rahmen": Farbwert aus dem Datenbyte nach $02C8
; pla: BASIC legt die Argumentanzahl auf den Stack, sie muss vor dem rts herunter
setzen: pla
        lda farbe
        sta $02C8
        rts
farbe:  .byte 0
#endasm
```

```basic
; Obergrenze unter den Code setzen (vor GRAPHICS 0)
POKE 106, asm.rahmen.base_page
GRAPHICS 0
GOSUB @asm_rahmen
```

Der Aufruf in der Schleife lautet `X = USR(asm.rahmen.setzen)`. Für `POKE 106` nimmst du die Seite des **ersten** `#asm`-Programms, denn die weiteren liegen dahinter.

### Wo der Code landet: `data` je System

Mehrere Programme legt VintageCoder in der Reihenfolge der `#asm`-Zeilen hintereinander. Wohin, hängt vom Zielsystem ab:

| System | Ohne `data` | Mit `data` | Eigenes festes `.org` |
|---|---|---|---|
| C64 | hinter dem BASIC-Text in der `.prg`-Datei | als `DATA`-Zeilen; der Lader schreibt den Code unter `$A000` an eine Seitengrenze | nur mit `data`: `$0334`–`$03FF`, `$0801`–`$9FFF`, `$C000`–`$CFFF` |
| VC-20, C128, Plus/4, C16 | hinter dem BASIC-Text in der `.prg`-Datei | noch nicht unterstützt (**B177**) | nicht möglich: Der Code beginnt bei `asm_base` |
| MEGA65 | immer als `DATA`-Zeilen, Ziel `$1800` | wie ohne | `$1800`–`$1EFF`, `$8000`–`$BFFF` |
| Atari | immer als `DATA`-Zeilen, unter `$A000` an einer Seitengrenze | wie ohne | `$0600`–`$06FF`, `$4000`–`$9FFF` |

Dazu die Besonderheiten:

- **C64 mit `data`:** Der Code lässt sich später am echten Rechner in den `DATA`-Zeilen ändern. Hat auch nur ein `#asm` das Wort `data`, kommen alle Programme als `DATA`-Zeilen ins Programm. Rufe die Lader ganz am Anfang auf, bevor das Programm Zeichenketten anlegt, denn sie senken die Obergrenze des BASIC-Speichers.
- **MEGA65:** Ab `$1800` sind 1792 Byte frei. Passt dein Code dort nicht hinein, setzt du ein festes `.org` im Bereich `$8000`–`$BFFF`; dieser Bereich ist nur frei, solange der BASIC-Text nicht so weit reicht. Der Lader schaltet auf `BANK 0`, und diese Einstellung bleibt danach bestehen.
- **MEGA65 und Atari:** Die Lader stellen den `DATA`-Zeiger auf ihre eigenen Daten. Liest dein Programm eigene `DATA`-Zeilen, setze danach `RESTORE @label` auf sie.
- **Programm ohne Namen:** Es entsteht kein Lader. Die `DATA`-Zeilen beginnen beim Label `@asm_data`, und dein Programm muss sie selbst einlesen. Gib dem Programm deshalb besser einen Namen.
- **Variablen:** Die Lader benutzen `ZA`, `ZN`, `ZI` und `ZB`, auf dem C64 zusätzlich `ZS$`. Verwende diese Namen nicht selbst.

### Die mitgelieferten Beispiele

Zu C64, MEGA65 und Atari liegt je ein Paar bei. Die englischen Fassungen mit gleichem Code stehen unter `examples/en/`.

| Ordner | Form | Inhalt |
|---|---|---|
| `examples/c64/asm_block`, `examples/mega65/asm_block`, `examples/atari/asm_block` | Block | zwei Routinen im BASIC-Text; auf dem C64 mit `data` |
| `examples/c64/asm_im_basic`, `examples/mega65/asm_im_basic`, `examples/atari/asm_im_basic` | Datei | dieselbe Aufgabe mit `rahmen.asm` und `grund.asm` und `as name` |

### Fehlermeldungen

Der Build prüft, ob der Code im erlaubten Speicher liegt und ob sich Programme überlappen.

| Code | Meldung (gekürzt) | Ursache und Abhilfe |
|---|---|---|
| B114 | `Datei '…' nicht gefunden` | Pfad und Schreibweise prüfen; er gilt relativ zur BASIC-Datei. |
| B114 | `… erzeugt keinen Code` | Die Datei oder der Block enthält keine Befehle und keine Daten. |
| B114 | `Code '…' muss mit .org asm_base beginnen` | Der Code beginnt an anderer Stelle als vergeben. Hinter dem BASIC-Text (Commodore ohne `data`) muss er bei `asm_base` beginnen. |
| E300 | `Label vor .org` oder `Code vor .org` | In der Assemblerdatei fehlt `.org asm_base` am Anfang. |
| B114 | `Der Code (…) liegt nicht im erlaubten RAM des Systems` | Das feste `.org` zeigt in einen belegten Bereich; die Meldung zählt die erlaubten auf. |
| B114 | `Der Code (…) überlappt das Programm '…'` | Zwei Programme beanspruchen dieselben Adressen. |
| B114 | `überlappende Segmente` | Innerhalb eines Programms schreiben zwei `.org`-Abschnitte an dieselbe Stelle. |
| B177 | `Der Name „…“ ist schon vergeben` | Jedes Programm braucht einen eigenen Namen. |
| B177 | `Der Name fehlt oder ist ungültig` oder `ohne #endasm` | Kopfzeile des Blocks prüfen und den Block mit `#endasm` schließen. |
| B177 | `der Maschinencode legt kein Label '…' fest` | Tippfehler in `asm.name.label`, oder der Name des Programms fehlt im Ausdruck. |
| B177 | `data hinter #asm wird für dieses Zielsystem noch nicht unterstützt` | `data` auf VC-20, C128, Plus/4 oder C16 weglassen. |
| B177 | `Der BASIC-Text reicht bis $… und überlappt den Maschinencode` | Auf C64 (mit `data`) und MEGA65: BASIC-Programm verkleinern oder den Code anders legen. Auf dem Atari findet diese Prüfung nicht statt. |
| B177 | `passt nicht unter $A000` | Der Maschinencode ist zu groß für den Platz unter `$A000`. |
| B177 | `#blob heißt jetzt #asm` | Die frühere Schreibweise ersetzen. |
| B173 | `Zeilennummern reichen nicht für die DATA-Zeilen` | Kleinere Schrittweite wählen (siehe `#numbering`). |
| B195 | `es passt nicht in den Speicher` (Warnung) | Programm samt Daten ist größer als der freie BASIC-Speicher. |

Fehler des Assemblers selbst (Codes mit `E`, zum Beispiel E203 für einen Wert außerhalb des Bereichs) erscheinen mit der Zeile der BASIC-Datei oder der Assemblerdatei, in der sie stehen. Mehr zum Nachschlagen steht in der Hilfeseite [Direktiven, Dateien und Assets](hilfe:basic-directives).

## BASIC in Assembler umwandeln

BASIC ist bequem, aber langsam. VintageCoder kann ein BASIC-Programm in lesbaren **Assembler-Quelltext** übersetzen (der Übersetzer heißt `basic2asm`). Das Programm läuft danach nicht mehr im BASIC-Interpreter, sondern als Maschinenprogramm: schneller, und du kannst jede Zeile ansehen und anpassen.

Der Befehl **Datei ▸ BASIC in Assembler umwandeln** steht in der Oberfläche in dieser Version noch nicht zur Verfügung. Du hast zwei andere Wege:

- **Beim Build.** Du trägst in der Projektdatei (`.vcprj`) im Abschnitt `sources` beim Eintrag der BASIC-Datei einen Eintrag `convert` ein. Dann übersetzt VintageCoder die Quelle bei jedem Build zuerst nach Assembler und führt dann den Build des Ergebnisses aus; die `.bas`-Datei bleibt die Quelle:

  ```text
  { "targets": ["c64"], "kind": "basic", "convert": { "target": "c64" }, "files": ["main.bas"] }
  ```

  Ohne weitere Angaben legt der Übersetzer die Datei `<name>_asm.asm` neben der Quelle ab.
- **Auf der Kommandozeile.** `vcc basic2asm programm.bas --target c64 -o programm.asm` erzeugt die Assembler-Datei, für die du dann wie bei jedem Quelltext den Build startest. Alle Schalter stehen in der Hilfeseite [Werkzeuge](hilfe:basic-tools).

Der Konverter wählt die nötige Genauigkeit selbst. Braucht dein Programm nur Ganzzahlen, rechnet es mit 16-Bit-Zahlen (Stufe 1); der Konverter weist darauf hin (Hinweis I110: *Variable A ist im Original eine Fließkommazahl; Stufe 1 rechnet mit 16-Bit-Ganzzahlen*). Das ist ein Hinweis und kein Fehler. Brüche, Dezimalzahlen und Funktionen wie `SIN` führen automatisch zur Fließkomma-Stufe.

> **Info:** Der Konverter übersetzt nicht alles, vor allem keine Befehle, die ein Dialekt zusätzlich hat (zum Beispiel Sprite-Befehle des C128). Er meldet dann einen Fehler.

## Fehlerfälle

- **Der Build meldet nichts, aber das Programm macht Unsinn oder meldet `?SYNTAX ERROR`.** Der Übersetzer prüft keine Syntax. Prüfe Tippfehler und den eingestellten Dialekt.
- **`print "größe"` bricht ab.** Umlaute gibt es im Zeichensatz des C64 nicht; schreibe `groesse`.
- **Die Variable hat den falschen Wert.** Auf dem C64 zählen nur die ersten zwei Zeichen des Namens. Warnt der Build mit **B169**, klebt irgendwo ein Befehl an einem Namen oder einer Zahl: Setze Leerzeichen, dann gelten lange Namen wieder von selbst.
- **Der Text erscheint in Grafikzeichen.** In Anführungszeichen werden **Großbuchstaben** zu Grafikzeichen. Schreibe Text klein.
- **Eine unbekannte `#`-Zeile.** Der Übersetzer kennt nur die Direktiven aus der Tabelle weiter oben. Alles andere (zum Beispiel `#blob`, `#ifdef`) behandelt er als gewöhnliche BASIC-Zeile, und das Gerät meldet beim Ausführen einen Syntaxfehler.
- **Der Dialog „Umwandeln“ weigert sich.** Prüfe, ob der Reiter eine BASIC-Datei des Projekts zeigt und ob eingebundene Dateien ungespeicherte Änderungen haben.
- **Ein Label wird nicht gefunden.** Labels beginnen mit `@` und enden in der Definition mit `:`; beim Sprung steht `@name` ohne Doppelpunkt. Doppelt vergebene Labels meldet der Übersetzer (Fehler B111).
- **Die Zeile ist zu lang.** Eine Zeile darf nach dem Übersetzen höchstens 250 Byte (Commodore) bzw. 255 Byte (Atari) haben; sonst meldet der Build B102.

## Wie geht es weiter?

Als Nächstes lernst du, wie du den [Build startest und das Programm ausführst](kapitel:bauen-starten) und die Meldungen liest. Wenn dich der Weg über Assembler reizt, lies [Assembler (VCASM) für Einsteiger](kapitel:assembler). Zum Nachschlagen: die Hilfeseiten [BASIC](hilfe:basic), [Labels und Zeilennummern](hilfe:basic-labels) und [Lange Variablennamen](hilfe:basic-names).
