# BASIC: Direktiven, Dateien und Assets

Eine **Direktive** ist eine Anweisung an den Übersetzer, keine an das Gerät. Sie steht in einer eigenen Zeile und beginnt mit `#`. Im nativen BASIC gibt es sieben: `#include`, `#define`, `#if` mit `#else` und `#endif`, `#numbering`, `#dialect`, `#longnames` und `#asm`. Die Seite erklärt sie, dazu das Einbinden von Sprites, Zeichensätzen und Songs aus den Editoren, Maschinencode im BASIC-Programm und das, was es **nicht** gibt. Sie gehört zum [BASIC-Handbuch](help:basic).

## Übersicht

| Zeile | Wirkung |
|---|---|
| `#include "datei.bas"` | Fügt den Inhalt der Datei an dieser Stelle ein |
| `#include "graphics/hero.vcsprite"` | Bindet eine Mediendatei (Sprite, Zeichensatz, Bildschirm, Song) als DATA-Zeilen ein |
| `#define NAME wert` | Konstante: ersetzt `NAME` im Programm durch `wert` |
| `#if SYSTEM_C64` … `#else` … `#endif` | Übersetzt Zeilen nur für bestimmte Systeme oder Bedingungen |
| `#numbering start=N step=N` | Start und Schrittweite der Zeilennummern dieser Datei |
| `#dialect id` | BASIC-Dialekt dieser Datei (siehe [Dialekte](help:basic-dialects)) |
| `#longnames` | Erzwingt die Umsetzung langer Variablennamen (siehe [Lange Variablennamen](help:basic-names)) |
| `#asm "datei.asm"` oder `#asm name` … `#endasm` | Übersetzt Assembler und legt den Code zum Programm |
| `; text` | Kommentar für dich, kommt nicht ins Programm |

Direktiven schreibt man klein oder groß (`#INCLUDE` geht auch), sie stehen allein in der Zeile und haben **keine Zeilennummer**. Sie kosten weder Speicher noch Laufzeit. Eine Zeile, die mit `#` beginnt, aber keine dieser Direktiven ist, erkennt der Übersetzer nicht; er behandelt sie als gewöhnliche BASIC-Zeile.

### Konstanten: `#define`

```
#define NAME wert
```

Von der Zeile an ersetzt der Übersetzer jedes **ganze Wort** `NAME` durch `wert`, bevor er nummeriert. Das kostet weder eine Variable noch Laufzeit.

- Groß- und Kleinschreibung zählen: `RAHMEN` und `rahmen` sind zwei Namen.
- Nicht ersetzt wird in Zeichenketten, hinter `REM`, in `DATA`, hinter `@` (Labels) und in Zahlen wie `$FF`.
- Der Wert darf andere Namen enthalten, höchstens acht Stufen tief. Verweist ein Name auf sich selbst, meldet der Übersetzer **B176**.
- Es gibt **keine Makros mit Parametern**.
- Ein Schlüsselwort des Dialekts als Name meldet **B172**; ein Name aus anderen Zeichen als Buchstaben, Ziffern und `_` sowie ein zweites `#define` mit demselben Namen melden **B174**.
- Auf der Kommandozeile setzt `-D NAME=wert` eine Konstante, als stünde `#define NAME wert` am Anfang.

### Bedingte Übersetzung: `#if`

```
#if SYSTEM_C64
poke 53280, 0
#else
print "nur für den C64"
#endif
```

- Die Bedingung ist `SYSTEM_` plus die Kennung des Zielsystems in Großbuchstaben (`SYSTEM_C64`, `SYSTEM_PLUS4`, `SYSTEM_ATARI8` …), ein mit `#define` festgelegter Name (wahr, wenn sein Wert nicht `0` ist) oder eines von beiden mit vorangestelltem `!` (nicht).
- Beim Ziel Plus/4 / C16 gilt mit 16 KB Speicher `SYSTEM_C16`, mit 32 oder 64 KB `SYSTEM_PLUS4`.
- `#else` ist wahlfrei, `#endif` schließt ab. Verschachteln ist erlaubt.
- Ausgeschlossene Zeilen kommen nicht ins Programm. Meldungen zeigen trotzdem auf die richtige Zeile der Quelle.
- Fehler im Aufbau (`#else` oder `#endif` ohne `#if`, zweites `#else`, `#if` ohne `#endif`, nicht lesbare Bedingung) melden **B175**.

Die Befehle der Dialekte unterscheiden sich. Ein `#if` hilft darum vor allem dort, wo sich nur einzelne Zeilen je System unterscheiden. Für größere Unterschiede legst du je System eine Hauptdatei an (`main_c64.bas`, `main_plus4.bas`), jede als eigenes Programm im Projekt, und bindest gemeinsame Teile mit `#include` ein.

### Nummerierung und Dialekt je Datei

- `#numbering start=N step=N` legt fest, mit welcher Nummer die Zeilen ohne eigene Nummer beginnen und in welchem Abstand sie folgen (Standard 10 und 10). Die Zeile in der Datei geht den Werten des Projekts und der Kommandozeile (`--start`, `--step`) vor. Wer nur `start=` oder nur `step=` schreibt, ändert nur diesen Wert. Eine fehlerhafte Zeile meldet **B190**, eine Schrittweite unter 1 oder ein Start über der höchsten Nummer des Dialekts **B191**, und reichen die Nummern nicht für alle Zeilen, nennt **B192** eine kleinere Schrittweite.
- `#dialect id` stellt den Dialekt dieser einen Datei ein, zum Beispiel `#dialect turbo_basic_xl` für eine Datei mit Turbo BASIC XL in einem Atari-Projekt. Die Zeile in der Datei geht der Einstellung des Projekts vor. Eine unbekannte Kennung meldet **B178**, eine Kennung, die nicht zum Zielsystem passt, **B170**.

## Einbinden: `#include`

```
#include "pfad/datei.bas"
```

- Die Zeile wird beim Build **durch den Inhalt der Datei ersetzt**, als hättest du ihn dort getippt. Labels, Zeilennummern und lange Namen der Datei gelten für das ganze Programm.
- Der **Pfad** steht in Anführungszeichen und gilt **relativ zur Datei, die die Zeile enthält**. Eingebundene Dateien dürfen ihrerseits weitere einbinden, bis zu 8 Ebenen tief.
- Die Zeile darf keine Zeilennummer tragen und muss allein stehen.
- Zeilen der eingebundenen Datei ohne Nummer werden **mitnummeriert**, als ständen sie an der Stelle der `#include`-Zeile. Mit Nummer bleiben sie, wie sie sind.
- Fehler zeigen auf die **ursprüngliche Datei und Zeile**, nicht auf die zusammengesetzte.

Beispiel mit zwei Dateien (der Block mit `datei=` ist die Hilfsdatei, der zweite die Hauptdatei):

```basic datei=teile/ausgabe.bas
@zeig:
print "wert ="; w
return
```

```basic liste
w = 5
gosub @zeig
end
#include "teile/ausgabe.bas"
```

```text
10 w = 5
20 gosub 40
30 end
40 print "wert ="; w
50 return
```

Labels sind **für das ganze Programm eine einzige Namensliste**: `@zeig` aus der eingebundenen Datei ist auch in der Hauptdatei bekannt. Zwei Dateien dürfen deshalb nicht dasselbe Label festlegen (B111).

### Fehler beim Einbinden

| Code | Meldung | Ursache |
|---|---|---|
| B120 | `#include "x": Datei nicht gefunden …` | Pfad falsch, oder die Datei entsteht erst beim Build (alter Exportpfad, siehe unten) |
| B121 | `#include "x": zu tief verschachtelt oder zyklisch` | Eine Datei bindet sich (über andere) selbst ein, oder mehr als 8 Ebenen |

```basic fehler
print "a"
#include "gibtsnicht.bas"
```

```text
main.bas:2: error B120: #include "gibtsnicht.bas": Datei nicht gefunden (bei exportierten Dateien: erst den Build starten bzw. exportieren)
```

## Medien aus den Editoren einbinden

Sprites, Zeichensätze, Bildschirme und Songs entstehen in den Editoren (siehe [Sprite-Editor](help:sprite), [Zeichensatz-Editor](help:charset), [Bildschirm-Editor](help:screen)). Für BASIC gibt es sie als **DATA-Zeilen**. Du bindest die **Mediendatei selbst** mit `#include` ein und liest sie mit `READ`:

```
#include "graphics/hero.vcsprite"
```

Du musst nichts exportieren: Beim Build wandelt VintageCoder das Medium selbst in DATA-Zeilen um und setzt sie an die Stelle der `#include`-Zeile. Das Ergebnis liegt zur Beschleunigung im Zwischenspeicher `build/.media-cache/` (eine lesbare Kopie heißt dort `<name>.data.bas`); du kannst den Ordner jederzeit löschen. Die Mediendatei bleibt unverändert, auch wenn du das Programm in Labels oder Nummern umwandelst (siehe [Werkzeuge](help:basic-tools)).

- Ein Medium wird je Programm nur **einmal** eingebunden. Ein zweites `#include` desselben Mediums überspringt der Übersetzer ohne Meldung.
- Das Medium muss zum Zielsystem des Builds passen. Sonst, oder wenn die Datei fehlt oder kein Medium ist, meldet der Build **B193** mit dem Grund.
- Mehrere Medien nebeneinander: Jedes bekommt sein Label `@<name>:`. Wie du die Daten liest, hängt vom Dialekt ab (siehe unten).
- **Zeilennummer als Konstante:** Zu jedem Label `<name>` gibt es eine Konstante `<name>_line`, die beim Nummerieren durch die Zeilennummer des Labels ersetzt wird. Sie gilt nur, wenn mindestens ein Medium eingebunden ist, und nicht in Zeichenketten, `REM` und `DATA`. Bei Medien aus mehreren Teilen heißt sie `<medium>_<teil>_line` (zum Beispiel `font_chars_line`).
- Im reinen Nummernmodus muss die Zeile, die auf das Medium folgt, eine größere Nummer tragen als die letzte Zeile des Mediums; sonst meldet der Build **B100**.
- Ist das Programm samt Medien größer als der freie Speicher, warnt **B195** (geprüft für C64: 38911 Byte, VC-20 ohne Erweiterung: 3583 Byte, Plus/4 / C16: 12277, 28661 oder 60671 Byte je nach Speicher; andere Systeme sind nicht geprüft). Dann hilft Maschinencode mit `#asm` oder weniger DATA-Zeilen.

Den `#include`-Eintrag musst du nicht tippen. Im Export-Dialog (Cmd/Strg+Umschalt+E) fügt **Als Include einfügen** die Zeile in den geöffneten Quelltext ein. Ist das Format dort **BASIC DATA**, kopiert **In Quelltext kopieren** die Daten in den Quelltext, mit eingeschaltetem **Loader mitliefern** samt DATA-Loader.

![Der Export-Dialog über dem Sprite-Editor mit der Datei graphics/bit.vcsprite im Format BASIC DATA, dem Ziel hello_basic.bas, dem ausgeschalteten Schalter „Loader mitliefern“ und den Knöpfen „Als Include einfügen“ und „In Quelltext kopieren“.](bild:basic-medium-include "Der Export-Dialog fügt die Include-Zeile in den Quelltext ein.")

## DATA-Loader

> **Experimentell:** Der DATA-Loader ist neu und noch nicht an Geräten erprobt. Prüfe das Ergebnis im Emulator, bevor du dich darauf verlässt.

Mit dem Zusatz `loader` musst du keine Leseschleife schreiben. Der Build hängt ans Programmende ein `END`, den Loader und die `DATA`-Zeilen an:

```
GOSUB @load_hero
PRINT "LOS GEHT'S"
END
#include "graphics/hero.vcsprite" loader
```

- **Aufruf:** `GOSUB @load_<name>` lädt die Daten und zeigt sie an, in einem Programm mit Zeilennummern `GOSUB load_<name>_line`. Mit `noactivate` lädt der Aufruf nur, `GOSUB @show_<name>` zeigt später an.
- **Adresse:** Der Speicherplatz wird automatisch gewählt; mit `at=$3000` bestimmst du ihn selbst. Jedes System verlangt seine Ausrichtung; passt die Adresse nicht, nennt **B199** den Grund. Fahre mit der Maus über die `#include`-Zeile: Du siehst Ziel, Schutz, freien Speicher, Platz im Programm, Ladezeit und Aufruf.
- **Speicherschutz:** Liegt ein Ziel im BASIC-Speicher, hält der Loader es frei, je nach System mit einer tieferen Obergrenze, der Grafik-Reservierung, `MEM` oder `RAMTOP`. Rufe die Loader deshalb **am Programmanfang** auf, bevor Zeichenketten entstehen.
- **Variablen:** Der Loader benutzt `ZA` und `ZB`, auf dem Atari auch `ZS`. Eigene Variablen dieses Namens (in Commodore-BASIC zählen die ersten zwei Zeichen, zum Beispiel `ZAHL`) meldet der Build mit **B200**.
- **DATA-Zeiger:** Der Build setzt ihn selbst; nach dem Laden steht er wieder am Anfang (`RESTORE`), deine eigenen `DATA` liest du wie gewohnt.
- **Meldungen:** **B197** (Zusatz nicht verstanden), **B198** (System oder Art nicht vorhanden), **B199** (kein Platz, falsche Adresse, Programm reicht ins Ziel), **B201** (wenig freier Speicher).

### Was der Loader je System lädt

| System | Medien | Schutz |
| --- | --- | --- |
| C64 (BASIC V2) | Sprites (bis acht Dateien), Zeichensätze, Textbildschirme (40 × 25), Tile-Bänke, Tracker-Lieder | Obergrenze (`POKE 56`) |
| C128 (BASIC 7.0) | Sprites, Zeichensätze, Textbildschirme (40 × 25), Tile-Bänke | `GRAPHIC 1` |
| Plus/4 und C16 (BASIC 3.5) | Zeichensätze, Textbildschirme, Tile-Bänke | `GRAPHIC 1`, mit 16 KB die Obergrenze |
| VC-20 (BASIC V2) | Zeichensätze (64 Zeichen, nur ohne Erweiterung oder mit 3 KB), Textbildschirme (22 × 23) | Obergrenze (`POKE 56`) |
| MEGA65 (BASIC 65) | Sprites, Zeichensätze, Textbildschirme (40 Spalten), Paletten, Tile-Bänke, PLAY-Lieder | `MEM` |
| Atari BASIC und Turbo BASIC XL | Zeichensätze (128 Zeichen), Textbildschirme (40 × 24), ein Player/Missile-Medium, Tile-Bänke | `RAMTOP` (`POKE 106`) |

- **C128:** Bei Multicolor-Zeichensätzen setzt der Loader zusätzlich `POKE 216,255`; der Editor fasst den Videochip dann nicht mehr an.
- **Atari:** Der erste Aufruf kann das Bild neu öffnen (`GRAPHICS 0`). Ein späteres `GRAPHICS` setzt Zeichensatz und Player zurück; rufe danach `GOSUB @show_<name>` erneut auf.
- **Tile-Bänke:** Der Loader lädt den Zeichensatz, den der Build aus den Tiles zusammensetzt (bis zum höchsten benutzten Code), und zeigt den **ersten Screen** der Bank fertig an. Der Screen muss genau so breit wie der Textbildschirm des Systems und darf nicht höher sein, sonst meldet der Build einen Fehler; Zellen ohne Tile bekommen Code 0. Bei einem Zeichensatz, der größer ist als das System lädt (VC-20: 64 Zeichen), bricht der Build ab, statt zu kürzen. `at=` gilt für den Zeichensatz. Scrollen und weitere Screens sind Sache deines Programms.
- **Lieder:** Ein **Tracker-Lied** (C64) übersetzt der Build samt Abspielroutine für den gewählten Platz (Standard `$C000`); `GOSUB @load_<name>` lädt es und startet es per `SYS` als Rasterinterrupt, BASIC läuft weiter (Zeropage `$F7`–`$FA`, PAL-Tabelle; die Uhr `TI` läuft dabei im Bildtakt). Ein Stopp-Aufruf ist nicht vorgesehen. Ein **PLAY-Lied** (MEGA65) wird als BASIC-Zeilen (`ENVELOPE`, `TEMPO`, `PLAY`) ohne `DATA` eingefügt. PLAY-Lieder sind BASIC-Zeilen ohne `DATA`; der Export-Dialog erzeugt dafür keinen Loader. Lieder anderer Systeme lädt der Loader nicht (**B198**); kann ein Tracker-Lied für den Platz nicht übersetzt werden, meldet **B199** den Grund.
- **Nicht vorhanden:** PET. Dort meldet der Build **B198**.
- **Geprüft:** in VICE, Xemu und atari800, nicht an Geräten. Das Tracker-Lied ist in VICE bis zum laufenden Rasterinterrupt geprüft, der Klang selbst nicht; das PLAY-Lied nur als erzeugter Text.
- **Beispiel:** `bit_basic.bas` in den Beispielprojekten **figur** (C64, C128, MEGA65, Atari).

Im Export-Dialog gibt es dasselbe als Schalter **Loader mitliefern**; wo es keinen Loader gibt, steht dort **Einleseroutine mitliefern** (siehe [Export](help:export)).

### Der alte Weg über `build/export`

Früher hat der Build jedes Medium nach `build/export/<name>.data.bas` exportiert, und du hast diese Datei eingebunden. Das geht noch, ist aber veraltet: Der Build warnt mit **B194** und nennt die Mediendatei, die du stattdessen einbinden sollst. Die Kommandozeile stellt alte Projekte um: `vcc migrate includes` zeigt, was sich ändern würde, und `vcc migrate includes --apply` schreibt es.

### Aufbau der erzeugten DATA-Zeilen

- Der Text beginnt mit einer Kommentarzeile `REM erzeugt von VintageCoder: n Bytes` und dem Label `@<name>:`. Der Name ist der Name des Mediums (`hero`, `font`, `title`).
- Danach folgen `DATA`-Zeilen mit je 12 Werten von 0 bis 255.
- Besteht ein Medium aus mehreren Teilen, hat jeder Teil sein eigenes Label: Bildschirme `@<name>_chars:` und `@<name>_attrs:` (Zeichen und Farben), Songs `@<name>_order:`, `@<name>_patterns:`, `@<name>_ins:`.
- Das Einbinden macht daraus normale Programmzeilen: Sie sind nummeriert wie alle anderen, die Labels gelten im ganzen Programm.

### Sprite einlesen

Auf dem C64 gehört ein Sprite 64 Byte in einen Speicherblock. Der Block 13 liegt bei 832 (`$0340`), der Zeiger dafür bei 2040:

```basic ausgabe
#include "graphics/hero.vcsprite"
for i = 0 to 63 : read a : poke 832 + i, a : next i
poke 2040, 13
poke 53269, 1
poke 53248, 100 : poke 53249, 100
poke 53287, 1
@ende:
goto @ende
```

```text
hero                     Zeile 20
ende                     Zeile 180
```

`hero.vcsprite` ist eine Sprite-Datei deines Projekts (im Sprite-Editor angelegt).

### Die Reihenfolge der DATA-Zeilen: C64 und VC-20

Das BASIC V2 liest `DATA` **streng der Reihe nach** durch das ganze Programm. Es hat kein `RESTORE` mit Zeilennummer. Auf dem C64 und VC-20 bindest du darum die Dateien **in der Reihenfolge ein, in der du sie liest**:

```basic
#include "graphics/hero.vcsprite"
#include "graphics/font.vcchar"
for i = 0 to 63 : read a : poke 832 + i, a : next i
for i = 0 to 2047 : read a : poke 12288 + i, a : next i
```

`restore` ohne Zeile setzt den Lesezeiger auf das **erste** `DATA` zurück. Mehr braucht es bei einem einzigen Asset nicht.

### Auf C128, Plus/4, MEGA65 und Atari: `restore @name`

Diese Dialekte kennen `RESTORE zeile`, also geht auch das Label. Die Reihenfolge der Dateien ist dann egal:

```basic ausgabe system=c128
#include "graphics/hero.vcsprite"
#include "graphics/font.vcchar"
restore @font
for i = 0 to 7 : read a : print a; : next i
restore @hero
read a
```

```text
font
hero
```

Auch Atari BASIC kennt `restore` mit Zeile, also geht dort `restore @name` ebenso:

```basic system=atari8
restore @werte
read a
print a
end
@werte:
data 1, 2, 3
```

Wohin du die Werte schreibst (Sprite-Block, Zeichensatz), hängt vom System ab und steht in der Dokumentation des Zielsystems.

## Maschinencode im BASIC-Programm: `#asm`

Mit `#asm` legst du Maschinencode zum BASIC-Programm. Die Zeile nennt eine Assembler-Datei des Projekts oder eröffnet einen Block mit Assembler (früher hieß die Direktive `#blob`; der alte Name gilt nicht mehr und meldet **B177** mit dem Hinweis auf `#asm`). Diese Seite ist die Nachschlagereferenz; die Einführung mit Schritt-für-Schritt-Beispiel, Übersicht je System und Fehlertabelle steht im Handbuchkapitel [BASIC in der IDE](kapitel:basic).

```
#asm "player.asm"
#asm "player.asm" with "music/tune.vcsong"
```

Beim Build übersetzt VintageCoder die Datei mit dem Assembler und legt den Code so ab:

Die Assembler-Datei braucht eine Anfangsadresse, in der Regel `.org asm_base`: Diese Adresse setzt der Build passend zum System ein. Ohne `.org` meldet der Assembler **E300**.


- **Commodore (C64, VC-20, C128, Plus/4, C16):** hinter den BASIC-Text im Programm. Seine Adresse hängt von der Länge des Programms ab; der Build rechnet sie aus und wiederholt das, bis sie stabil ist (höchstens acht Durchgänge, sonst **B177**).
- **MEGA65 und Atari:** als **DATA-Zeilen** ab dem Label `@asm_data`. Das Programm lädt sie selbst an die feste Adresse (`RESTORE @asm_data`, dann lesen). Auf dem Atari liegt der Code unter `$A000` an einer Seitengrenze. Auf dem MEGA65 liegt er ab `$1800` (1792 Byte); ein größeres Programm setzt ein festes `.org` in `$8000`–`$BFFF`.

Im Programmtext nennst du die Labels des Assembler-Codes mit dem Vorsatz `asm.`, zum Beispiel `SYS asm.start`. Der Build setzt die Dezimaladresse ein (nicht in Zeichenketten, hinter `REM` und in `DATA`). Dazu gibt es `asm.base_addr` (Anfang des Codes) und `asm.base_page` (die Seite, zum Beispiel für `POKE 106` auf dem Atari). Setzt dein Code ein festes `.org`, nennen beide diese Adresse.

**Atari:** Eine Routine, die BASIC mit `USR` aufruft, muss zuerst mit `pla` die Anzahl der Argumente vom Stack holen (auch ohne Argumente), sonst stürzt der Rechner beim `rts` ab.

```
#asm "player.asm"
sys asm.start
```

Mit `with` gibst du weitere Dateien mit, zum Beispiel einen Song; die Namen gehen unverändert an den Assembler, ein Medium löst er selbst auf (siehe [Direktiven des Assemblers](help:asm-directives)).

Mehrere `#asm`-Zeilen sind erlaubt. Der Build legt die Dateien in der Reihenfolge der Zeilen nacheinander ab. Alle ihre Labels stehen als `asm.label` zur Verfügung; heißt ein Label in zwei Dateien gleich, gilt das der ersten. Eine `#asm`-Zeile in einer mit `#include` eingebundenen Datei gilt für das ganze Programm.

### Programme mit Namen: `as name`

Mit `as` gibst du einem Programm einen Namen. Dann hat es einen eigenen Namensraum und einen eigenen Loader:

```
#asm "movesprite.asm" as movesprite
#asm "player.asm" with "music/tune.vcsong" as player
GOSUB @asm_movesprite
GOSUB @asm_player
SYS asm.movesprite.links
SYS asm.player.play
```

- **Labels:** `asm.name.label`. Gleiche Labels in verschiedenen Programmen stören sich nicht. Dazu gibt es `asm.name.base_addr` und `asm.name.base_page`. Programme ohne Namen behalten `asm.label`; beides lässt sich mischen.
- **Loader:** `GOSUB @asm_name` ruft den Loader auf, einmal genügt. Auf **Commodore** steht der Code beim Laden schon im Speicher, der Aufruf tut nichts (damit dasselbe Programm überall läuft). Auf **MEGA65** und **Atari** liest der Loader die DATA-Zeilen des Programms (`@asm_name_data`) in den Speicher. Auf dem MEGA65 beginnt er mit `BANK 0`, das bleibt danach gesetzt.
- **Was der Build dafür anfügt:** Hinter den Programmtext kommt ein `END` (das Programm läuft so nicht in einen Loader hinein), dann je Programm der Loader. Er benutzt die Variablen `ZA`, `ZN`, `ZI` und `ZB` (auf dem C64 mit `data` auch `ZS$`) und stellt mit `RESTORE` die DATA-Zeiger neu; lies eigene DATA-Zeilen danach mit einem eigenen `RESTORE @label`.
- **Namen:** Buchstaben, Ziffern und `_`, nicht mit einer Ziffer am Anfang, ohne Unterschied zwischen Groß und Klein. Jeder Name nur einmal; sonst meldet der Build **B177**.

### Code als DATA-Zeilen auf dem C64: `data`

Auf dem C64 liegt der Code sonst unsichtbar hinter dem BASIC-Text. Mit `data` hinter der Zeile kommt er als **DATA-Zeilen** ins Programm, und ein Loader schreibt ihn beim Start in den Speicher. So siehst du ihn im Listing und kannst ihn später am echten Rechner ändern:

```
#asm "rahmen.asm" as rahmen data
GOSUB @asm_rahmen
SYS asm.rahmen.setzen
```

- **Ort:** ganz oben im BASIC-Speicher, unter `$A000` an einer Seitengrenze. Der Build rechnet die Adresse aus der Größe des Codes.
- **Loader:** `GOSUB @asm_name` senkt zuerst die Obergrenze des BASIC-Speichers ab (`$37/$38`) und den Zeiger der Zeichenketten (`$33/$34`), damit Variablen und Zeichenketten den Code nicht überschreiben. Dann liest er die DATA-Zeilen. Ruf ihn **am Programmanfang** auf, bevor das Programm Zeichenketten erzeugt. Ein `CLR` nutzt er nicht, `GOSUB` und `RETURN` bleiben also heil. Weil BASIC V2 kein `RESTORE zeile` kennt, sucht er seine Daten über eine Zeichenkette als Kennung im ersten DATA-Element; am Ende steht `RESTORE`, danach liest dein Programm seine DATA-Zeilen wieder von vorn.
- **Mehrere Programme:** Sobald eine `#asm`-Zeile `data` trägt, kommen alle Programme der Datei als DATA-Zeilen ins Programm; sie liegen nebeneinander unter `$A000`.
- **Programme ohne Namen** (`#asm "datei.asm" data`) bekommen keinen Loader, nur die DATA-Zeilen ab `@asm_data`; du lädst sie selbst und senkst die Obergrenze mit `asm.base_page` ab.
- **Systeme:** In dieser Version kennen C64, MEGA65 und Atari `data`. Auf MEGA65 und Atari ändert es nichts (dort sind DATA-Zeilen ohnehin der Normalfall). C128, Plus/4, C16 und VC-20 melden **B177** (noch nicht unterstützt).

### Assembler direkt im Text: `#asm name` … `#endasm`

Statt auf eine Datei zu verweisen, schreibst du den Assembler-Code in einen Block. Der Name ist Pflicht und wirkt wie bei `as name`:

```
#asm rahmen
setzen: lda farbe
        sta $d020
        rts
farbe:  .byte 0
#endasm
GOSUB @asm_rahmen
POKE asm.rahmen.farbe, 5
SYS asm.rahmen.setzen
```

- Im Block gilt der Assembler von VintageCoder. Ein `.org asm_base` setzt der Build selbst davor; du brauchst es nicht.
- Auch der Block versteht `data`: `#asm rahmen data`.
- Der Build ist derselbe wie mit der Datei-Form. Fehler im Block melden die Zeile im BASIC-Text.
- **Im Editor** ist der Block Assembler: Farben, Formatierer (Spalten für Label, Befehl und Kommentar), Karten (Befehle mit den Adressierungsarten des Prozessors, Direktiven, Zahlen, Labels des Blocks) und Faltung gelten dort; Umnummerieren und die Umwandlung zwischen Zeilennummern und Labels lassen den Block unberührt.
- Fehler: **B177** meldet einen fehlenden oder ungültigen Namen und ein fehlendes `#endasm`.

### Prüfung auf Konflikte

Auf C64 (mit `data`), MEGA65 und Atari prüft der Build, wo der Code liegt. Das Standardverfahren legt ihn selbst richtig ab. Ein festes `.org` im Code ist erlaubt, wenn es im freien Speicher des Systems liegt:

| System | erlaubt für Code als DATA-Zeilen |
|---|---|
| C64 | `$0334`–`$03FF` (Kassettenpuffer), `$0801`–`$9FFF`, `$C000`–`$CFFF` |
| MEGA65 | `$1800`–`$1EFF` (Standardplatz, 1792 Byte), `$8000`–`$BFFF` (Bank 0) |
| Atari | `$0600`–`$06FF`, `$4000`–`$9FFF` |

Liegt der Code woanders (Bildschirm, E/A, ROM, Zeropage, Stack) oder überlappt er ein anderes Programm, meldet der Build **B114** mit Adresse und erlaubten Bereichen. Reicht der BASIC-Text bis an den Code heran, meldet er auf C64 (mit `data`) und MEGA65 **B177**; auf dem Atari findet diese Prüfung nicht statt. Bei festem `.org` unterhalb der berechneten Adresse (C64 mit `data`) senkt der Loader die Obergrenze bis dorthin ab.

Fehler: **B177** meldet eine falsche Schreibweise (erwartet wird `#asm "datei.asm" [with "song.asm"] [as name] [data]`), ein Label `asm.name`, das der Code nicht festlegt, ein zu großes Programm samt Code (es endet über dem Speicher) und Code, der auf dem Atari nicht unter `$A000` passt. **B173** meldet, dass die Zeilennummern im Nummernmodus nicht für die DATA-Zeilen des Codes reichen. **B195** warnt, wenn das Programm nicht in den freien Speicher passt.

![Der Code-Editor mit der BASIC-Datei test.bas, die Zeilen mit #define, #if, #else, #endif und #asm mit der Datei code.asm enthält. In der letzten Zeile steht der Cursor hinter der gerade getippten Direktive #asm code.asm.](bild:basic-asm-direktive "Die Direktive #asm bindet eine Assembler-Datei in das BASIC-Programm ein.")

Daneben gibt es zwei ältere Wege:

1. **`DATA` + `POKE` + `SYS`.** Die Bytes des Codes stehen als `DATA`, das Programm schreibt sie an eine freie Adresse und ruft sie auf. Ein Beispiel für den C64: Der Code `lda #0 : sta $d020 : rts` besteht aus den Bytes `A9 00 8D 20 D0 60` (169, 0, 141, 32, 208, 96) und liegt ab 49152 (`$C000`):

```basic liste
for i = 0 to 5 : read b : poke 49152 + i, b : next i
sys 49152
data 169, 0, 141, 32, 208, 96
```

```text
10 for i = 0 to 5 : read b : poke 49152 + i, b : next i
20 sys 49152
30 data 169, 0, 141, 32, 208, 96
```

   Die Bytes lassen sich mit dem Assembler holen (`vcc asm code.asm --format bin`) und in `DATA`-Zeilen übertragen. Auf dem Atari ruft man mit `USR(adresse)` auf.

2. **Zwei Programme.** Der Maschinencode kommt als eigenes Programm (Assembler-Quelle im Projekt) auf dieselbe Diskette; das BASIC-Programm lädt ihn mit `LOAD "name",8,1` und startet ihn mit `SYS`. Siehe [Disketten](help:disks).

Und umgekehrt: Das Assembler-Programm trägt selbst eine BASIC-Zeile `SYS` (`.basicstub`, siehe [Direktiven des Assemblers](help:asm-directives)), und BASIC-Teile werden mit [basic2asm](help:basic-tools) in Assembler umgewandelt.

Achte bei den älteren Wegen darauf, dass der Code **nicht** im BASIC-Programmbereich oder in den Variablen liegt (C64: `$0801` bis zum Ende des Programms plus Variablen). Freie Bereiche auf dem C64 sind z. B. `$C000`–`$CFFF` oder der Kassettenpuffer ab `$033C` (828).

## Kommentare und leere Zeilen

- `; text` am **Zeilenanfang** ist ein Kommentar, der nicht ins Programm kommt. Ein `;` mitten in der Zeile ist kein Kommentar (in `PRINT` ist es das Anhängezeichen).
- `rem text` bleibt im Programm und belegt Speicher. Der Übersetzer lässt dabei den Text unverändert, `rem` darf also auch Sonderzeichen enthalten.
- Leere Zeilen werden übersprungen.
- Der Hochstrich `'` ist nur in Turbo BASIC XL ein Kommentarzeichen (siehe [Dialekte](help:basic-dialects)).
