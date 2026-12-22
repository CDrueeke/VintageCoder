---
id: assembler
titel: Assembler (VCASM) für Einsteiger
reihenfolge: 6
stufe: Einsteiger
zeit: 40 Minuten
siehe_auch: [editor, basic, bauen-starten, debugger]
referenz: [assembler, asm-cpu-basics, asm-directives, asm-macros, asm-library, asm-op-6502, asm-index]
teil: Teil II: Programmieren
---

# Assembler (VCASM) für Einsteiger

**Ziel:** Du schreibst dein erstes eigenes Maschinenprogramm. Du verstehst, aus welchen Teilen eine Assembler-Zeile besteht, benutzt Labels, Konstanten, Datentabellen, ein Makro und die Systembibliothek und kannst eine Fehlermeldung des Assemblers lesen.

## Das brauchst du

- Ein C64-Projekt mit Assembler-Vorlage (siehe [Dein erstes Projekt](kapitel:erstes-projekt)). Du ersetzt den Inhalt von `main.asm` nach und nach durch die Beispiele in diesem Kapitel.
- Keine Vorkenntnisse im Assembler. Du brauchst nur die Bereitschaft, ein paar Dinge über den Prozessor zu lernen. Sie stehen im nächsten Abschnitt.

## Überblick

### Was ist ein Assembler?

Ein Prozessor versteht nur Zahlen. Ein **Maschinenprogramm** ist eine lange Folge solcher Zahlen. Weil niemand Zahlenreihen tippen möchte, schreibt man **Assembler**: lesbare Kürzel wie `lda #2`, die der **Assembler** (das Übersetzerprogramm) in die Zahlen verwandelt. VintageCoder hat dafür einen eigenen Assembler namens **VCASM**. Er beherrscht die 6502-Familie: den 6510 des C64, den 8502 des C128, den 7501 des Plus/4, den „Sally“ des Atari und den 45GS02 des MEGA65.

Drei Dinge musst du über den Prozessor wissen:

- **Register:** Der Prozessor hat nur wenige eigene Merkzellen mit je einem Byte (Zahl von 0 bis 255). Die drei wichtigsten heißen **A** (Akkumulator, das Arbeitsregister), **X** und **Y** (Indexregister, gern als Zähler benutzt).
- **Speicher:** Der Rechner hat 65536 Speicherzellen (Bytes), jede mit einer **Adresse**. Adressen schreibt man **hexadezimal** (Zahlen zur Basis 16, Ziffern 0–9 und a–f) mit einem `$` davor: `$d020` ist die Adresse der Rahmenfarbe des C64. Ein `$` vor einer Zahl heißt also „hexadezimal“, `%` bedeutet binär, nichts davor bedeutet dezimal.
- **Chips:** Bild, Ton und Eingabe steuerst du, indem du Zahlen an bestimmte Adressen schreibst. Das Grundmuster ist: `lda #zahl` (Zahl in A laden), dann `sta adresse` (A an die Adresse speichern).

## Mein erstes Programm

Im Kapitel [Dein erstes Projekt](kapitel:erstes-projekt) hast du einen Build gestartet, der ein Programm erzeugt, das den Rahmen rot färbt. Jetzt erweitern wir es um einen Gruß auf dem Bildschirm.

So sieht `main.asm` aus der Vorlage aus, bevor du ihren Inhalt ersetzt:

![Der Quelltext main.asm eines neuen Projekts im Editor, links in der Seitenleiste der Projektbaum.](bild:asm-erstes-programm "main.asm aus der Vorlage, vor dem Ersetzen.")

1. Öffne `main.asm` und ersetze den Inhalt durch:

```asm
; Mein erstes Programm: roter Rahmen und ein Gruß auf dem Bildschirm
.target c64
.basicstub start            ; BASIC-Zeile "10 SYS 2061", damit RUN das Programm startet

start:  lda #2              ; 2 = Farbe Rot
        sta $d020           ; Rahmenfarbe setzen
        ldx #0
loop:   lda text,x          ; ein Zeichen holen ...
        sta $0400,x         ; ... und in den Bildschirmspeicher schreiben
        inx
        cpx #5              ; fünf Zeichen kopiert?
        bne loop            ; nein: weiter
        rts                 ; zurück zu BASIC

text:   .screencode "hallo"     ; Text als Bildschirmcodes
```

2. Drücke **F5** (Startprogramm starten; bei der Vorlage ist `main.asm` das Startprogramm). Der Emulator startet, der Rahmen wird rot, und oben links steht „HALLO“.

Zeile für Zeile:

| Zeile | Bedeutung |
|---|---|
| `; …` | **Kommentar** bis zum Zeilenende. Der Assembler ignoriert ihn. Auch `//` geht. |
| `.target c64` | Dieses Programm ist für den C64. Die IDE erkennt daran das Zielsystem. |
| `.basicstub start` | legt die BASIC-Zeile `10 SYS 2061` an. Der C64 führt sie bei `RUN` aus und springt dadurch zu `start`. Der Stub beginnt automatisch an der BASIC-Startadresse `$0801`. |
| `start:` | ein **Label**: ein Name für die Adresse an dieser Stelle. |
| `lda #2` | lade die Zahl 2 in A. Das `#` heißt: „die Zahl selbst“, nicht „den Inhalt der Adresse 2“. |
| `sta $d020` | speichere A an Adresse `$d020`, dem Register der Rahmenfarbe. |
| `ldx #0` | lade 0 in X. |
| `lda text,x` | lade das Byte an der Adresse `text + X`. |
| `sta $0400,x` | schreibe es an `$0400 + X`. Dort beginnt der Bildschirmspeicher. |
| `inx` | erhöhe X um 1. |
| `cpx #5` | vergleiche X mit 5. |
| `bne loop` | wenn X ungleich 5 ist, springe zurück zu `loop`. |
| `rts` | beende das Programm und kehre zu BASIC zurück. |
| `.screencode "hallo"` | legt die fünf Buchstaben als **Bildschirmcodes** ab. Das sind die Zahlen, die der Bildschirmspeicher erwartet. |

> **Info:** `.screencode` und `.petscii` wandeln Text in die passenden Zeichencodes um. Der Bildschirm des C64 kennt andere Codes als die Tastatur (PETSCII). Näheres steht in der Hilfeseite [Texte und Zeichensätze](hilfe:asm-text).

### Das Listing lesen

Beim Build entstehen im Ordner `build/` mehrere Dateien. Interessant ist das **Listing** (`.lst`): links die Adresse, dann die erzeugten Bytes, rechts dein Text.

```
080d  a9 02             5  start:  lda #2
080f  8d 20 d0          6          sta $d020
0812  a2 00             7          ldx #0
0814  bd 20 08          8  loop:   lda text,x
```

Du siehst, dass `lda #2` zu den zwei Bytes `a9 02` wurde. `sta $d020` wurde zu `8d 20 d0`: der Befehl `8d`, danach die Adresse mit dem niedrigen Byte zuerst. Und `text` wurde durch die Adresse `$0820` ersetzt, die der Assembler selbst ausgerechnet hat. Wie du das Listing im Editor öffnest, steht im Kapitel [Build und Starten](kapitel:bauen-starten).

## Aufbau einer Zeile

Eine Zeile besteht aus höchstens vier Teilen: **Label**, **Befehl** (oder **Direktive**), **Operand** und **Kommentar**.

```asm
.target c64
.basicstub start

start:  lda #$00        ; Label mit Doppelpunkt
        sta vic2.border ; Chip-Register als Namen
.loop:  dex             ; lokales Label gilt bis zum nächsten globalen
        bne .loop
        rts
```

- **Label:** ein Name mit **Doppelpunkt** am Zeilenanfang. Ohne Doppelpunkt hält der Assembler das Wort für einen Befehl und meldet einen Fehler.
- **Befehl:** ein Kürzel des Prozessors (`lda`, `sta`, `jmp` …). Groß- oder Kleinschreibung ist egal.
- **Direktive:** beginnt mit einem Punkt und ist eine Anweisung **an den Assembler**, kein Befehl für den Prozessor (zum Beispiel `.target`, `.org`, `.byte`).
- **Kommentar:** `;` oder `//` bis zum Zeilenende.
- Auf einer Zeile steht nur **ein** Befehl.
- Chip-Register stehen als `chip.register` zur Verfügung, zum Beispiel `vic2.border` statt `$d020`. Hältst du Alt (Mac: Option) und lässt die Maus kurz über dem Wort ruhen, erscheint die Beschreibung (siehe [Der Code-Editor](kapitel:editor)).

### Labels

Ein Label ist ein Name für eine Adresse. Statt `jmp $c012` schreibst du `jmp start`.

- Ein **globales** Label (`start:`) gibt es nur einmal im Programm.
- Ein **lokales** Label beginnt mit einem Punkt (`.loop:`) und gehört zum letzten globalen Label davor. So darf jede Routine ihre eigene `.loop` haben, ohne dass sie sich in die Quere kommen.
- **Anonyme** Labels sind ein einzelnes `-` oder `+` am Zeilenanfang. Im Operanden springt `-` zum vorigen `-`, `+` zum nächsten `+`:

```asm
.target c64
.basicstub start

start:  ldx #3
-       dex
        bne -               ; zurück zum "-" darüber
        rts
```

Welche Art nimmst du? Anonyme Labels für Sprünge über zwei, drei Zeilen. Lokale Labels für Schleifen innerhalb einer Routine. Globale Labels für Einsprungpunkte, die von anderswo angesprungen werden.

## Adressierung kurz erklärt

Beim Operanden kommt es auf die Schreibweise an:

| Schreibweise | Name | Bedeutung |
|---|---|---|
| `#$12` | unmittelbar | die Zahl selbst |
| `$12` | Zeropage | Adresse in den ersten 256 Bytes (kürzer und schneller) |
| `$1234` | absolut | beliebige 16-Bit-Adresse |
| `$1234,x` und `$1234,y` | indiziert | Adresse plus Register X oder Y |

Weitere Arten stehen im Spickzettel der Hilfe [Assembler](hilfe:assembler). Du brauchst sie erst später.

## Konstanten und Datentabellen

Mit `.const` gibst du einer Zahl einen Namen. So steht die Bedeutung im Quelltext und nicht nur die Zahl:

```asm
; Rahmen und Hintergrund färben
.target c64
.basicstub start

.const FARBE = 6            ; Konstante: 6 = Blau

start:  lda #FARBE
        sta vic2.border     ; Chip-Register als Name
        sta $d021           ; dieselbe Wirkung, aber mit Adresse
        rts
```

Mit `.byte` legst du eine **Tabelle** fester Zahlen im Programm ab. Dieses Programm holt vier Farben nacheinander aus einer Tabelle und färbt den Rahmen damit:

```asm
; Rahmenfarbe nacheinander aus einer Tabelle holen (nur das letzte Ergebnis bleibt sichtbar)
.target c64
.basicstub start

start:  ldx #0
.next:  lda farben,x        ; Farbe Nr. X aus der Tabelle
        sta $d020
        inx
        cpx #4              ; vier Farben durch?
        bne .next
        rts

farben: .byte 2, 5, 6, 7    ; Rot, Grün, Blau, Gelb
```

> **Info:** Der Prozessor ist so schnell, dass du die ersten drei Farben nicht siehst. Nur die letzte (Gelb) bleibt sichtbar. Der Sinn des Beispiels ist das Muster: ein Zähler in X und eine Tabelle, die mit `lda tabelle,x` gelesen wird.

Die wichtigsten Direktiven auf einen Blick:

| Direktive | Wirkung |
|---|---|
| `.target c64` | Zielsystem des Programms |
| `.org $0801` | die folgenden Bytes beginnen bei dieser Adresse |
| `.basicstub label` | BASIC-Zeile `SYS …`, damit `RUN` das Programm startet |
| `.const NAME = wert` | benennt eine Zahl |
| `.byte a, b, c` | legt einzelne Bytes ab |
| `.word a, b` | legt 16-Bit-Zahlen ab (niedriges Byte zuerst) |
| `.screencode "text"` | Text als Bildschirmcodes |
| `.petscii "text"` | Text als PETSCII (mit Steuerzeichen wie `{clr}`) |
| `.include "datei.asm"` | bindet eine Quelldatei ein |
| `.include "graphics/hero.vcsprite"` | bindet ein Medium (Sprite, Zeichensatz, Song …) ein, siehe unten |
| `.incbin "datei.bin"` | bindet eine Binärdatei ein |

> **Tipp:** Pfade in `.include` und `.incbin` gelten relativ zur Datei, in der die Zeile steht, und werden mit `/` geschrieben. Welche Zeilen du schreiben kannst, fasst [Der Code-Editor](kapitel:editor) zusammen.

> **Eingebundene Dateien:** Eine Datei, die ein anderer Quelltext einbindet, prüft der Editor im Kontext dieser Datei (bevorzugt des Startprogramms) und mit dem noch nicht gespeicherten Text. Labels, Konstanten und Makros der einbindenden Datei gelten dort also als bekannt, und die Adressspalte stimmt auch in der eingebundenen Datei. Fehler der einbindenden Datei erscheinen in deren eigener Datei. Eine Bibliotheksdatei, die niemand einbindet, zeigt fehlende Symbole nur als Hinweis.

Alle Direktiven stehen in den Hilfeseiten [Direktiven](hilfe:asm-directives) und [Spickzettel und Fehlercodes](hilfe:asm-index).

## Medien einbinden: Sprites, Zeichensätze und Songs

Grafiken und Songs zeichnest und komponierst du in den Editoren (siehe [Grafik und Klang im Überblick](kapitel:grafik-ueberblick)); sie liegen im Projekt als **Mediendatei**, zum Beispiel `graphics/hero.vcsprite`. In deinen Quelltext bindest du sie mit dem Namen der Mediendatei ein, genau wie eine Quelldatei:

```asm
.target c64
.basicstub start

.include "graphics/hero.vcsprite"   ; das Sprite aus dem Projekt

start:  rts
```

Der Assembler behandelt das Medium wie eine **virtuelle Datei**: Er wandelt es beim Einbinden selbst in Assembler-Text um (Daten, Labels und Konstanten; bei Sprites mit Animationen folgen die Tabellen im selben Text). Du musst nichts vorher exportieren, und im Quelltext steht kein Pfad in den Ordner `build/`. Es gelten die Dateiendungen der Editoren: `.vcsprite`, `.vcpmg`, `.vcchar`, `.vcscreen`, `.vctiles`, `.vcpal`, `.vcsong` und `.vcplay`.

- **Auch mit `#include`.** `#include "graphics/hero.vcsprite"` bindet das Medium ebenfalls ein, aber nur einmal. Mit `as name` (`.include "graphics/hero.vcsprite" as hero`) liegen die Namen des Mediums in einem eigenen Namensraum, auf den du mit `hero.name` zugreifst.
- **Immer aktuell.** Ändert sich die Mediendatei, entsteht der Text beim nächsten Build neu. Auch die Prüfung im Editor kennt die Namen des Mediums; dabei legt sie nichts in deinem Projektordner ab.
- **Lesbare Kopie.** Den erzeugten Text findest du nach dem Build zum Nachlesen unter `build/.media-cache/` (`<name>.asm`). Du kannst den Ordner jederzeit löschen; er beschleunigt nur den Build.
- **Passendes Zielsystem.** Ein Medium gehört zu einem Zielsystem. Passt es nicht zum Ziel des Builds, meldet der Assembler den Fehler **E219** mit dem Grund, zum Beispiel „Medium graphics/hero.vcsprite ist für c64, das Ziel des Builds ist atari8“.
- **Alte Pfade.** Frühere Projekte binden `build/export/hero.asm` ein. Das läuft weiter, der Assembler warnt aber (**W208**) und nennt die Zeile, die du stattdessen schreibst. Auf der Kommandozeile stellt `vcc migrate includes` ein ganzes Projekt um (ohne `--apply` zeigt der Befehl nur, was sich ändern würde).

Fügst du eine Mediendatei in der Oberfläche ein (im Projektbaum Kontextmenü **Als Include einfügen**, siehe [Der Code-Editor](kapitel:editor)), sieht das so aus:

![Nach dem Einfügen steht eine Include-Zeile im Quelltext; unten rechts meldet ein Hinweis die eingefügte Zeile und dass Cmd/Strg+Z sie zurücknimmt.](bild:include-eingefuegt "Die eingefügte Zeile und der Hinweis zum Zurücknehmen.")

> **Info:** Aus BASIC bindest du Medien mit `#include` als `DATA`-Zeilen ein (siehe [BASIC in der IDE](kapitel:basic)). Brauchst du ein anderes Format oder eine feste Adresse, exportierst du das Medium im Editor von Hand (siehe [Grafik und Klang im Überblick](kapitel:grafik-ueberblick)).

## Assembler im BASIC-Programm: `#asm`

Der umgekehrte Weg geht auch: Ein BASIC-Programm bindet mit der Zeile `#asm "datei.asm"` Maschinencode ein, den der Assembler dabei übersetzt (optional mit `with "song.asm"` für einen Song dazu). Im BASIC rufst du den Code über seine Labels auf, geschrieben als `asm.name`, zum Beispiel `SYS asm.start`. Die ausführliche Beschreibung steht im Kapitel [BASIC in der IDE](kapitel:basic). Die frühere Schreibweise `#blob` gibt es nicht mehr; der Übersetzer meldet dann den Fehler B177 mit dem Hinweis auf `#asm`.

## Makros: Abkürzungen für mehrere Zeilen

Ein **Makro** ist eine benannte Abkürzung für mehrere Zeilen. Der Assembler setzt bei jedem Aufruf den Text des Makros ein, als hättest du ihn selbst getippt:

```asm
; Ein Makro setzt Rahmen- und Hintergrundfarbe
.target c64
.basicstub start

.macro farbe(c)
        lda #c
        sta $d020
        sta $d021
.endmacro

start:  farbe(0)
        farbe(6)
        rts
```

Das Makro heißt `farbe` und hat einen **Parameter** `c`. Beim Aufruf `farbe(6)` wird überall `c` durch `6` ersetzt. Das Listing zeigt, was daraus wird: bei jedem Aufruf stehen die drei Befehle neu im Programm.

> **Achtung:** Ein Makro ist **kein Unterprogramm**. Es gibt weder `jsr` noch `rts` dafür: Der Code steht bei jedem Aufruf neu im Programm. Das ist schnell, kostet aber Speicher. Mehr über Makros, Scopes und Strukturen steht in der Hilfeseite [Labels, Makros, Scopes, Strukturen](hilfe:asm-macros).

## Schritt für Schritt: Makros mit Parametern und Schleifen

Du arbeitest in einem C64-Assemblerprojekt (Vorlage **Assembler-Programm**) und ersetzt jeweils den Inhalt von `main.asm`.

> **Merke:** Ein Label in einem Makro beginnt mit `@`.

### Zwei Parameter

1. Trage dieses Programm ein:

```asm
; Makros mit zwei Parametern
.target c64
.basicstub start

.macro setze(adresse, wert)
        lda #wert
        sta adresse
.endmacro

start:  setze($d020, 2)
        setze($d021, 6)
        setze($0400, 1)
        setze($d800, 7)
        rts
```

2. Drücke **F5**. *Erwartet:* Der Rahmen wird rot, der Hintergrund blau, und oben links erscheint ein gelbes „A“.
3. Öffne nach dem Build die Datei `build/main.lst`. *Erwartet:* Die Zeilen `lda` und `sta` stehen viermal im Programm, jedes Mal mit anderen Bytes. Im Text des Listings stehen weiter die Parameternamen (`lda #wert`); was wirklich eingesetzt wurde, zeigen die Bytes links.

### Eine Schleife im Makro

Ein Makro darf Schleifen enthalten. Ein Label in einem Makro braucht dann ein `@` davor.

1. Trage ein:

```asm
; Ein Makro mit Schleife
.target c64
.basicstub start

.macro warte(n)
        ldx #n
.loop:  dex
        bne .loop
.endmacro

start:  warte(10)
        warte(200)
        rts
```

2. Drücke **F7**. *Erwartet:* Der Fehler **E204** „Symbol '.loop' doppelt definiert“. Das Makro steht zweimal im Programm, also gäbe es auch das Label zweimal.
3. Ersetze beide Stellen `.loop` durch `@loop` und starte den Build erneut. *Erwartet:* Der Build gelingt. Ein Label mit `@` bekommt bei jedem Aufruf einen eigenen Namen.
4. Ergänze vor `rts` eine Zeile, die nur `warte` enthält, und starte den Build. *Erwartet:* Der Fehler **E209**: Das Makro erwartet ein Argument und hat keines bekommen.
5. Soll das Argument fehlen dürfen, gib dem Parameter einen **Standardwert**: Schreibe `.macro warte(n=1)`. *Erwartet:* Der Build gelingt, der dritte Aufruf zählt von 1.

> **Achtung:** Parameter sind reine **Textersetzung**. Wer mit einem Parameter rechnet, setzt ihn in Klammern, zum Beispiel `.byte (a) * 2`.

## Die Systembibliothek: Namen statt Adressen

Statt Adressen wie `$d020` zu merken, bindest du fertige Namenslisten ein. Mit `#include <pfad>` holst du sie aus der **Systembibliothek** der IDE (Ordner `data/sys/`):

```asm
; Systembibliothek: Namen statt Adressen
.target c64
#include <c64/hardware.asm>
#include <c64/kernal.asm>
.basicstub start

start:  lda #COL_GREEN
        sta VIC_BORDERCOLOR     ; Rahmen grün
        ldx #0
.next:  lda text,x              ; nächstes Zeichen
        beq .done               ; 0 = Ende des Textes
        jsr CHROUT              ; KERNAL: Zeichen ausgeben
        inx
        bne .next
.done:  rts

text:   .textnull "{clr}hallo welt{ret}"
```

Hier stammen `COL_GREEN` und `VIC_BORDERCOLOR` aus `c64/hardware.asm`. `CHROUT` ist eine Routine des C64-Betriebssystems (**KERNAL**), die ein Zeichen auf dem Bildschirm ausgibt; ihr Name kommt aus `c64/kernal.asm`. `jsr` ruft ein Unterprogramm auf. `.textnull` legt einen Text ab und hängt ein Null-Byte als Endmarke an. Die Schleife liest den Text, bis sie auf diese Null trifft.

> **Verweis:** Alle Dateien und Namen: Hilfeseite [Systembibliotheken](hilfe:asm-library).

Für andere Systeme gibt es entsprechende Dateien, zum Beispiel `atari8bit/antic.asm` oder `mega65/hardware.asm`. Die Liste aller Dateien steht in der Hilfeseite [Systembibliothek](hilfe:asm-library).

## Schritt für Schritt: Mit der Systembibliothek arbeiten

1. Ersetze `main.asm` durch:

```asm
; Gelber Gruß auf schwarzem Grund, nur mit Namen aus der Bibliothek
.target c64
#include <c64/hardware.asm>
#include <c64/kernal.asm>
.basicstub start

start:  lda #COL_BLACK
        sta VIC_BORDERCOLOR
        sta VIC_BGCOLOR0
        ldx #0
.next:  lda text,x
        beq .done
        jsr CHROUT
        inx
        bne .next
.done:  rts

text:   .textnull "{clr}{yel}hallo bibliothek{ret}"
```

2. Drücke **F5**. *Erwartet:* Rahmen und Hintergrund werden schwarz, der Bildschirm wird gelöscht, und der Gruß erscheint in Gelb. `{clr}`, `{yel}` und `{ret}` sind Steuerzeichen: Bildschirm löschen, Schriftfarbe Gelb, neue Zeile.
3. Ändere `COL_BLACK` in `COL_GREEN` und starte erneut. *Erwartet:* Rahmen und Hintergrund sind grün.
4. Lösche die Zeile `#include <c64/hardware.asm>` und drücke **F7**. *Erwartet:* Der Fehler **E202** meldet jeden Namen, der jetzt fehlt, zum Beispiel `COL_GREEN` und `VIC_BORDERCOLOR`. `CHROUT` bleibt bekannt, es stammt aus der anderen Datei.
5. Nimm die Löschung mit **Cmd/Strg+Z** zurück.

Die Namen für den C64 liegen in `c64/hardware.asm` (Chips und Farben), `c64/kernal.asm` (Routinen des Betriebssystems) und `c64/basic.asm`.

## Eingabe, Zeit und Zufall: fertige Bausteine

Joystick und Tastatur abfragen, auf das nächste Bild warten und Zufallszahlen ziehen brauchen fast alle Programme. Dafür liegen in der Systembibliothek je System drei Dateien bereit, die du mit `#include <system/datei.asm>` einbindest (`c64`, `c128`, `mega65`, `plus4`, `vic20`, `atari8bit`):

| Datei | Inhalt |
|---|---|
| `input.asm` | `input_init`, `input_poll` (A = Maske aus `IN_UP`, `IN_DOWN`, `IN_LEFT`, `IN_RIGHT`, `IN_FIRE`, `IN_PAUSE`, `IN_ABORT`), `input_joy`, `input_key`, `input_paddle`, `input_char`, `input_wait_release`; Kurzmakros `joy_read`, `fire_pressed`, `wait_fire` |
| `timing.asm` | `wait_frame` (ein Bild warten), Makro `wait_raster zeile`, Makro `delay_frames n` |
| `random.asm` | `rnd8` (A = 0..255), `rnd16` (A niedrig, X hoch), `rnd_seed_frame` (Startwert aus Rasterzeile und Zeitgeber) |

```asm
; Eingabe, Zeit und Zufall mit der Systembibliothek (C64)
.target c64
.cpu 6510
.org $0801
.basicstub start

#include <c64/hardware.asm>
#include <c64/input.asm>
#include <c64/timing.asm>
#include <c64/random.asm>

start:  jsr input_init
        wait_fire               ; Titelbild: auf Feuer oder Leertaste warten
        jsr rnd_seed_frame      ; Startwert aus der Wartezeit
loop:   jsr wait_frame          ; ein Bild lang warten
        joy_read                ; A = Maske der Richtungen und des Feuers
        and #IN_LEFT
        beq weiter
        dec VIC_BORDERCOLOR     ; links gedrückt: Rahmenfarbe ändern
weiter: jsr rnd8                ; A = Zufallszahl 0..255
        and #15
        sta VIC_BGCOLOR0
        jmp loop
```

Am VC-20 gibt es weder `input_select` noch `input_paddle`. Jede Datei beginnt mit einem Kopfblock: wie du sie einbindest, welche Register die Aufrufe verändern und welche Zeropage-Adressen sie belegt (nur `input.asm`: vier Byte, mit `-D IN_ZP=…` verschiebbar). `input_poll` meldet Feuer nur beim Drücken (einmal je Tastendruck), alle anderen Bits solange sie gehalten werden. Die Zufallsfolge ist ohne `rnd_seed_frame` immer dieselbe, das hilft beim Testen. Alle Dateien sind MIT-0-lizenziert und damit frei in eigenen Programmen nutzbar. Sie sind im Emulator mit Tests geprüft (`vcc test`), aber **nicht am echten Gerät**. Nicht dabei sind Maus, Interrupt- und Musikbausteine, Sprites und Scrollen.

## Segmente, Bänke und Module

Dein Programm besteht aus Blöcken von Bytes an festen Adressen. Jeder Block heißt **Segment**: Jedes `.org` beginnt ein neues. Mit `.segment` gibst du einem Block einen **Namen** und einen **erlaubten Bereich**. Verlässt ein Byte diesen Bereich, bricht der Build mit der Meldung **E301** ab. So fängst du früh Fehler wie „Code läuft in meine Daten hinein“.

```asm
.target c64
.cpu 6510 { illegals = deny }

.segment "CODE", $0801, $0fff       ; Programm: muss zwischen $0801 und $0FFF bleiben
.org $0801
.basicstub start
start:  lda #5
        sta $d020
        jmp *

.segment "DATEN", $c000, $c0ff      ; Tabelle in ihrem eigenen Bereich
.org $c000
tabelle: .byte 1,2,3,4
```

Nach einem Build listet das rechte Panel **Maschine** unter **Letzter Build** die Segmente als Tabelle: Nummer, Anfangsadresse (**von**), Endadresse (**bis**) und **Länge**. Daneben stehen Quelle, Programm, Größe und die Startadresse (SYS). Das Panel blendest du mit **Cmd/Strg+Alt+B** ein und aus. Den Adressraum als Raster siehst du in der **Speicherkarte** (Hauptbereich **Daten**, Menü **Speicher**): 256 Seiten zu je 256 Byte, das Programm aus dem letzten Build darin eingezeichnet, mit **Filter** (Alle, Programm, RAM, ROM, E/A) und, wo das System es kennt, der **Bankumschaltung**. Die Karte entsteht erst nach einem Build (**F7**). Die Einzelheiten stehen in der Referenz [Memory Map](hilfe:memmap).

> **Merke:** Verlässt ein Byte seinen Bereich, bricht der Build mit **E301** ab.

![Das Panel „Maschine“ rechts neben dem Editor: System, Startziel und Zustand, die Knöpfe „Build“, „Starten“ und „Beenden“ und unter „Letzter Build“ Quelle, Programm, Größe und die Tabelle der vier Segmente mit Nummer, von, bis und Länge.](bild:segmente-baenke "Das Panel Maschine listet nach einem Build die Segmente mit Anfangs- und Endadresse und Länge.")

> **Achtung:** Beim C64-PRG-Format wird alles zu **einem** Block ab der niedrigsten Adresse; Lücken füllt der Assembler mit Nullbytes. Das obige Beispiel ergibt deshalb eine Datei von rund 47 KB, obwohl nur wenige Bytes Inhalt da sind. Beim Atari-XEX bleibt jedes Segment ein eigener Block.

### Schritt für Schritt: Einen Bereich bewachen

1. Ersetze `main.asm` durch das Beispiel oben und drücke **F7**. *Erwartet:* Der Build gelingt.
2. Ändere die zweite Adresse `.org $c000` in `.org $c0fe` und starte den Build erneut. *Erwartet:* Der Fehler **E301** „Segment 'DATEN' verlässt seinen Bereich $C000-$C0FF“: Die vier Bytes der Tabelle ragen über `$C0FF` hinaus.
3. Stelle `$c000` wieder her.

### Module und Bänke

Ein **Modul** (englisch *Cartridge*) ist ein Steckmodul mit Festwertspeicher (ROM): Der Rechner sieht seinen Inhalt sofort, das Programm startet beim Einschalten. Module sind oft größer als der Adressraum, den der Rechner dafür bereithält (beim C64 8 KB bei `$8000`). Der Rest steckt in weiteren **Bänken**; zur Laufzeit schaltet das Programm eine Bank ein, und ihr Inhalt erscheint an derselben Adresse.

- `.cartridge "typ", "NAME"` macht aus dem Programm ein Modulabbild (`.crt` beim C64, `.car` beim Atari).
- `.bank n` wählt die Bank (0 bis 1023). Jede Bank hat ihren eigenen Program Counter. Bänke gibt es nur in Modulformaten.

Alle Direktiven, Modultypen und Beispiele stehen in der Referenz [Segmente, Bänke, Module](hilfe:cartridges).

## Symbole für getrennt per Build erzeugte Blöcke

Manchmal besteht ein Programm aus mehreren Teilen, die du einzeln übersetzt (zum Beispiel ein Hauptprogramm und ein Block, der später in eine andere Bank geladen wird). Der Block muss dann die Adressen des Hauptprogramms kennen: Einsprünge, Tabellen, Variablen. Dafür schreibt `vcc asm` auf Wunsch eine Datei mit allen Symbolen:

```
vcc asm haupt.asm -o haupt.prg --export-symbols haupt.inc
```

`haupt.inc` enthält nur Zeilen der Form `.const name = $2001`, nach Namen sortiert, und gibt bei jedem Lauf dieselben Bytes aus. Lokale Labels (die mit einem Punkt beginnen) stehen nicht darin, denn sie gelten nur innerhalb ihres Abschnitts. Im Block bindest du die Datei ein:

```
#include "haupt.inc"
        jsr tabelle_init      ; Einsprung des Hauptprogramms
```

Heißt ein Symbol im Block genauso wie eines in der Datei, meldet der Assembler einen doppelten Namen: gib dem Block eigene Namen oder erzeuge die Datei nur mit den Teilen, die er braucht (ein eigener kleiner Quelltext). Eine eigene Syntax gibt es dafür nicht; die Option ändert nur, was `vcc asm` zusätzlich schreibt.

## Welche Version der Sprache ist das?

Die Assemblersprache hat eine eigene Versionsnummer, unabhängig von der Programmversion von VintageCoder: **VCASM 1.0**. Du siehst sie bei `vcc --version` (eigene Zeile „VCASM 1.0“) und im Info-Bereich der Einstellungen. Die Nummer steht nicht im Quelltext, es gibt dafür keine Anweisung. Sie ändert sich nur, wenn sich die Sprache ändert (neue Schreibweisen, Verschärfungen oder als veraltet gekennzeichnete Dinge); Werkzeug, Meldungen und Systembibliothek ändern sie nicht. Jede Änderung steht mit Version, Datum und Begründung in der Liste `docs/vcasm-aenderungen.md` im Quellverzeichnis von VintageCoder.

## Fehlermeldungen lesen

Der Assembler meldet Fehler auf der Seite **Probleme** der Ablage unter dem Editor und im Editor als unterstrichene Stelle (siehe [Der Code-Editor](kapitel:editor)). Eine Meldung hat immer die gleiche Form: Fehlercode, Beschreibung, Datei und Zeile, dazu die betroffene Zeile. Drei häufige:

**Unbekanntes Symbol** (E202): Du benutzt ein Label, das es nicht gibt.

```asm
.target c64
.basicstub start
start:  lda #2
        sta $d020
        jmp ende
```

```text
error[E202]: unbekanntes Symbol 'ende' in 'ende'
  --> fehler.asm:5
```

Lösung: Das Label `ende:` fehlt oder ist falsch geschrieben. Achte auch auf Groß- und Kleinschreibung, bei Labels zählt sie.

**Unbekannter Befehl** (E205): Das Wort ist kein Befehl. Hast du einen Tippfehler gemacht (`rtz` statt `rts`) oder bei einem Label den **Doppelpunkt vergessen** (`loop jmp loop`)? Dann hält der Assembler `loop` für einen Befehl:

```text
error[E205]: unbekannter Befehl 'LOOP'
```

**Wert außerhalb** (E203): Ein Byte passt nur von 0 bis 255.

```asm
start:  lda #300
```

```text
error[E203]: Wert 300 außerhalb -128..255
```

![Der Code-Bereich mit dem Quelltext jumprun.asm. Unter dem Editor zeigt die Ablage die Seite Probleme mit zwei roten Fehlern (E202 ungültige Hex-Zahl, E205 unbekannter Befehl) samt Zeilennummern und darunter zwei Hinweisen.](bild:asm-fehler "Die Seite Probleme listet Fehler mit Code, Beschreibung und Zeile.")

Ein Klick auf die Meldung auf der Seite **Probleme** springt zur Zeile. Alle Fehlercodes erklärt der [Spickzettel](hilfe:asm-index).

## Warnungen abschalten

Warnungen weisen auf Stellen hin, die oft ein Versehen sind, aber manchmal Absicht. Ist eine Warnung bei dir immer Absicht, schaltest du sie für das ganze Projekt ab. Im Projekt trägst du die Codes im Target der Projektdatei ein:

```
"targets": [ { "id": "mega65", "assembler": { "no_warn": ["W218", "W219"] } } ]
```

Auf der Kommandozeile gibt es dasselbe als `vcc asm … --no-warn W218,W219` und `vcc build --no-warn W218`. Die Codes stehen im [Spickzettel](hilfe:asm-index); zwei Beispiele: **W218** (große Lücke zwischen Segmenten, die mit Nullbytes gefüllt wird) und **W219** (nach `ldq` wird X, Y oder Z als Index oder Zähler weiterbenutzt, obwohl `ldq` sie überschrieben hat). **W221** meldet ein zweites `.else` im selben `.if` und ein `.elseif` nach `.else`: beide werden wie bisher ignoriert, ihr Zweig bleibt aus; ein späteres Sprachpaket macht daraus einen Fehler. Fehler lassen sich nie abschalten. Ein Code, den es nicht gibt (meist ein Tippfehler), ergibt die Warnung **W220**. Eine neue Syntax im Quelltext gibt es dafür nicht.

### Schritt für Schritt: Eine Warnung verstehen und abschalten

1. Ersetze `main.asm` durch:

```asm
; Eine weit entfernte Tabelle
.target c64
.basicstub start

start:  lda tabelle
        sta $d020
        rts

.org $c000
tabelle: .byte 2
```

2. Drücke **F7**. *Erwartet:* Der Build gelingt, meldet aber **W218**: eine große Lücke zwischen dem Programm und `$C000`, die in der PRG-Datei mit Nullbytes gefüllt wird. Die Datei ist dadurch rund 47 KB groß.
3. Überlege, ob die Lücke Absicht ist. Wenn nicht, entferne `.org $c000`; die Tabelle folgt dann direkt auf den Code.
4. Ist sie Absicht, schließe das Projekt, öffne die Projektdatei (`.vcprj`) in einem Texteditor und ergänze beim Target den Abschnitt `assembler`:

```json
"targets": [
  { "id": "c64", "system": "c64", "variant": "pal", "cpu": "6510", "illegals": "warn", "emulator": "vice",
    "assembler": { "no_warn": ["W218"] } }
]
```

5. Öffne das Projekt wieder und starte den Build. *Erwartet:* Die Warnung W218 erscheint nicht mehr, die Datei ist so groß wie vorher.
6. Gegenprobe: Schreibe statt `W218` den Code `W128`. *Erwartet:* **W220** (unbekannter Code im Warnungsfilter) und wieder W218.

Auf der Kommandozeile geht dasselbe ohne Änderung am Projekt: `vcc build --no-warn W218`.

## Fehlerfälle

- **Ein Label ohne Doppelpunkt.** `loop jmp loop` geht nicht; es muss `loop: jmp loop` heißen (E205).
- **`#` vergessen.** `lda 2` lädt den **Inhalt der Adresse 2**, nicht die Zahl 2. Für die Zahl selbst schreibst du `lda #2`.
- **Groß-/Kleinschreibung bei Labels.** `Start` und `start` sind verschiedene Namen. Befehle und Direktiven sind davon frei.
- **Mehrere Befehle in einer Zeile.** Das geht nicht; jede Zeile hat genau einen Befehl.
- **Das Programm kehrt nicht zurück.** Ohne `rts` am Ende läuft der Prozessor in den nächsten Speicher und stürzt ab. Eine Endlosschleife wie `ende: jmp ende` hält das Programm kontrolliert an.
- **Text erscheint als Kauderwelsch.** Der Bildschirmspeicher erwartet Bildschirmcodes (`.screencode`), die Ausgabe über `CHROUT` erwartet PETSCII (`.petscii` oder `.textnull`).
- **Alte und veraltete Namen in fremden Quelltexten.** Frühere Schreibweisen gelten weiter und liefern dieselben Bytes. **Veraltet** sind `.pseudopc`, `.endpseudopc`, `.realpc` (nimm `.relocate` … `.endrelocate`), `.rta` (`.retaddr`), `.lohifill` (`.lohitable`), `.screen` (`.screencode`), `.null`, `.ptext`, `.shift` (`.textnull`, `.textlen`, `.textshift`), `.page` (`.align n, skip`), `.dbyt` (`.be16`) und `.long` (`.dword`): sie sollten nicht mehr benutzt werden und können frühestens mit einer neuen Major-Version von VCASM entfallen. Nicht veraltet, sondern gleichwertig sind `.db`, `.dw`, `.addr`, `.equ` und `.next`. Der Editor streicht veraltete Namen durch, zeigt beim Daraufzeigen „Veraltet, nimm …“ und ersetzt sie mit dem Quick-Fix „Kanonischen Namen verwenden“; `vcc help directives` listet sie auf der Kommandozeile. Beim Build meldet der Assembler sie nur auf Wunsch mit **W222**: `vcc asm … --warn-deprecated`, `vcc build --warn-deprecated` oder im Projekt `"assembler": { "warn_deprecated": true }` im Target. Das gilt auch für die mit `#asm` in BASIC eingebundenen Quellen (einzeln: `vcc basic … --warn-deprecated`).
- Zwei Fallen: `.long` legt hier **vier** Byte ab (in anderen Assemblern oft drei), und `.align n` füllt auf, während `.align n, skip` springt (früher `.page`). `.petscii` und `.atascii` laufen auf jedem Ziel, auch dort, wo das Betriebssystem die Kodierung nicht kennt; der Assembler meldet das nicht.
- **Der Rahmen bleibt unverändert.** Prüfe, ob das Programm wirklich läuft: Tippe im Emulator `RUN`, falls der C64 bei „READY.“ steht.
- **E301 beim Build.** Ein Segment verlässt seinen Bereich oder überlappt ein anderes. Die Meldung nennt Segment und Adressen.
- **E204 bei einem Makro.** Ein Label im Makro entsteht bei jedem Aufruf neu: Schreibe es mit `@` davor.

## Wie geht es weiter?

Du kennst jetzt die Bausteine eines Assembler-Programms. Weiter geht es mit dem anderen Weg zu einem Programm, [BASIC in der IDE](kapitel:basic). Wie du den Build startest, die Meldungen liest und das Programm ausführst, steht im Kapitel [Build und Starten](kapitel:bauen-starten). Wenn dein Programm nicht tut, was du willst, hilft der [Debugger](kapitel:debugger). Zum Nachschlagen nutzt du die Hilfeseiten [Assembler](hilfe:assembler) und [Direktiven](hilfe:asm-directives).
