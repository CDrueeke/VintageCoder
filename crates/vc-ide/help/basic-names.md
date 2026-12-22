# BASIC: Lange Variablennamen

Eine **Variable** ist ein benannter Speicherplatz. Auf dem C64, dem VC-20, dem C128, dem Plus/4 und dem MEGA65 unterscheidet das BASIC an einem Variablennamen nur die **ersten zwei Zeichen**. `punkte`, `punkt` und `pu` sind dort **dieselbe** Variable. Das ist eine der größten Fallen des klassischen BASIC. Du darfst trotzdem lange, sprechende Namen schreiben: Der Build erkennt das und macht daraus passende Kurznamen. Die Seite gehört zum [BASIC-Handbuch](help:basic).

## Das Problem im klassischen BASIC

Wo nur zwei Zeichen zählen, merkt man die Verwechslung erst, wenn das Programm falsch rechnet. In gedrängt geschriebenen Programmen bleibt das so:

```basic liste
punkte=10:punkt=5
fori=1to1:next
print punkte
```

```text
10 punkte=10:punkt=5
20 fori=1to1:next
30 print punkte
```

Auf dem C64 sind `punkte` und `punkt` hier beide `PU`; die Ausgabe ist 5, nicht 10.

Eine zweite Falle sind **Schlüsselwörter in Namen**. Das klassische BASIC erkennt Befehle auch mitten im Wort: In `total` steckt `TO`, in `score` steckt `OR`, in `form` steckt `FOR`. Das Gerät zerlegt den Namen in Befehle und meldet `?SYNTAX ERROR`. Auch Namen wie `status`, `time` und `error` bereiten Ärger: `ST`, `TI` und `ER` sind System-Variablen.

## Wann lange Namen gelten

Du musst nichts einschalten. Lange Namen gelten für das ganze Programm (auch für eingebundene Dateien), sobald

1. irgendwo ein Name mit **mehr als zwei Zeichen** (oder mit `_`) steht und
2. **nirgends ein Befehl klebt** (siehe „Wörter sind immer ganze Namen“).

Dann darf jeder Name aus **Buchstaben, Ziffern und `_`** bestehen, muss mit einem Buchstaben beginnen und kann beliebig lang sein:

```basic ausgabe
punkte = 10
punkt = 5
print punkte; punkt
```

```text
punkte                     →  PU         (Zahl)
punkt                      →  PN         (Zahl)
```

Der Build hat `punkte` zu `PU` gemacht und `punkt` zu `PN`, getrennte Variablen mit Namen, die das Gerät unterscheidet. Das fertige Programm sieht so aus:

```basic liste ausgabe
punkte = 10
punkt = 5
print punkte; punkt
```

```text
10 pu = 10
20 pn = 5
30 print pu; pn
```

Dass die Verwechslung ausgeschlossen ist, hat der Build mit einer **Warnung** (W313) gemeldet; mehr dazu weiter unten.

**Die Zeile `#longnames`** aus früheren Versionen darf stehen bleiben. Du brauchst sie nicht mehr; sie erzwingt lange Namen auch dann, wenn die Erkennung klassisch bliebe.

### Wie der Kurzname entsteht

Der Build vergibt die Kurznamen der Reihe nach, in der Reihenfolge, in der die langen Namen im Programm zuerst vorkommen:

1. Namen, die du schon kurz geschrieben hast (höchstens zwei Zeichen, ohne `_`), **bleiben unverändert** und sind belegt.
2. Ein langer Name bekommt zuerst seine **ersten zwei Zeichen** (ohne `_`). So entsteht dasselbe, was du im klassischen BASIC von Hand geschrieben hättest: `punkte` wird `PU`, `hero_x` wird `HE`.
3. Ist dieser Kurzname schon vergeben, nimmt der Build einen anderen mit demselben ersten Buchstaben und einem späteren Buchstaben des Namens (`punkt` wird `PN`), dann irgendeinen mit demselben ersten Buchstaben, zuletzt irgendeinen freien.
4. **Nie** werden Kurznamen vergeben, die ein Schlüsselwort ergeben oder enthalten (`TO`, `OR`, `IF`, `ON`, `GO`, `FN` und alle, die sonst mit einem Befehl beginnen) oder die das System reserviert (`ST`, `TI`, `DS`, `ER`, `EL`). `total` wird deshalb nicht `TO`, sondern `TT`; `status` wird nicht `ST`, sondern `SA`.

```basic ausgabe
score = 1 : total = 2 : form = 3 : status = 4 : tim = 5
print score; total; form; status; tim
```

```text
score                      →  SC         (Zahl)
total                      →  TT         (Zahl)
form                       →  FO         (Zahl)
status                     →  SA         (Zahl)
tim                        →  TM         (Zahl)
```

Das Ergebnis ist Byte für Byte das Programm, das du mit den Kurznamen von Hand geschrieben hättest. Es gibt keine Laufzeitkosten, keine Tabelle im Speicher des Geräts.

### Wörter sind immer ganze Namen

Bei langen Namen ist ein Wort **entweder genau ein Schlüsselwort oder ein ganzer Name**. Schreibe also `for i = 1 to 3`, `goto 100`, `if a then`. Jedes Leerzeichen belegt im Programm ein Byte, der Übersetzer entfernt keine.

Klebt dagegen irgendwo ein Befehl an einem Namen oder einer Zahl, wie man es von alten Listings kennt (`FORI=1TO3`, `GOTO100`, `PRINTA`), bleibt das **ganze Programm klassisch**: Dann zählen nur zwei Zeichen. Hat es trotzdem lange Namen, warnt der Build mit **B169** und nennt die Stelle. Auch `TIME` und `STATUS` (für `TI` und `ST`) gelten als klassische Schreibweise. Ein Name, der selbst wie ein geklebter Befehl aussieht (`printer`, `reading`), kann B169 auslösen; dann benenne ihn um oder setze `#longnames`.

Von selbst umgesetzt werden nur Namen, die irgendwo **einen Wert bekommen** (`name=`, `FOR`, `DIM`, `INPUT`, `READ`, `GET`, `DEF FN`). Andere Wörter, etwa ein Tippfehler (`pirnt`) oder ein Befehl eines anderen Dialekts, bleiben unverändert; der Build warnt mit **B179**. B179 kommt auch, wenn ein nie belegtes `co` im Gerät dieselbe Variable ist wie `count`. Mit `#longnames` wird jeder Name umgesetzt.

## Typen: `name`, `name%`, `name$`, `name(`

Zahl, Ganzzahl, Text und Feld sind im BASIC verschiedene Variablen, auch wenn der Name gleich ist. Das bleibt so: Sie teilen den Kurznamen, bleiben aber getrennt.

```basic ausgabe
dim feld(3)
zaehler% = 0
name$ = "hero"
name = 2
feld(1) = 5
print name$; name; zaehler%; feld(1)
```

```text
feld(…)                    →  FE(…)      (Zahl, Feld)
zaehler%                   →  ZA%        (Ganzzahl)
name$                      →  NA$        (Text)
name                       →  NA         (Zahl)
```

`name` und `name$` heißen auf dem Gerät `NA` und `NA$`: zwei Variablen. Ein Feld `feld(…)` ist wieder eine eigene Variable, also ist `feld` (ohne Klammer) eine andere als `feld(…)`.

## Funktionen: `def fn`

Namen von Funktionen (`def fn name(x) = …`) haben einen **eigenen Namensraum**. Ihre Kurznamen konkurrieren nicht mit denen der Variablen.

```basic liste
def fn quad(wert) = wert * wert
print fn quad(7)
```

```text
10 def fn qu(we) = we * we
20 print fn qu(7)
```

Ein Variablenname, der mit `fn` beginnt (`fnx`), wird als Funktionsaufruf gelesen, wie es auch das BASIC selbst tut. Nenne Variablen nicht so.

## Die Zuordnung sehen

Wo der Build Namen umsetzt, listet er die Zuordnung auf:

- im **Build-Protokoll** (Zeile „Lange Namen: n umgesetzt“ mit der Tabelle darunter),
- in der Datei **`build/<name>.vars.txt`**,
- bei `vcc basic` auf der Kommandozeile (Abschnitt `Lange Namen → Kurznamen:`),
- als `names` in der Zeilenkarte von [basic2asm](help:basic-tools),
- im **Editor**: Fährst du mit der Maus über einen langen Namen, zeigt ein Hinweis seinen Kurznamen.

Eine Zeile der Tabelle hat die Form `lang  →  KURZ  (Art)`; die Art ist `Zahl`, `Ganzzahl`, `Text`, `Funktion` oder `Zahl, Feld`. Namen, die du selbst kurz geschrieben hast, stehen nicht in der Tabelle. Auch wenn ein langer Name der Anfang eines kurzen ist, bleibt der kurze unverändert und der lange bekommt einen anderen:

```basic ausgabe
pu = 1
punkte = 2
print pu; punkte
```

```text
punkte                     →  PN         (Zahl)
```

## Kollisionen und Warnungen

Unterscheiden sich zwei lange Namen **erst nach den ersten zwei Zeichen**, bekommen sie getrennte Kurznamen, und der Build warnt mit **W313**. Die Warnung hilft dir, nicht auf ein BASIC ohne diese Umsetzung hereinzufallen:

```basic warnung
punkte = 1
punkt = 2
print punkte; punkt
```

```text
main.bas:2: warning W313: 'punkte', 'punkt' unterscheiden sich erst nach den ersten 2 Zeichen ('PU'); sie werden hier getrennt (PU, PN). Ein BASIC ohne diese Umsetzung sähe nur eine Variable
```

Die Warnung ist ein Hinweis, kein Fehler. Der Build und das Programm laufen richtig. Willst du sie loswerden, gib den Namen verschiedene Anfänge (`punktzahl`, `rest`).

Einen Fehler gibt es nur, wenn alle Kurznamen vergeben sind (**B131**, `Für den Namen 'x' ist kein freier Kurzname mehr übrig`). Das passiert erst bei Hunderten verschiedener Variablen, die das Gerät sowieso nicht mehr fasst.

Zeichen außer Buchstaben, Ziffern und `_` sind in Namen nicht erlaubt; ein Name beginnt nicht mit einer Ziffer.

## Was unberührt bleibt

Der Build setzt Namen nur dort um, wo sie Namen sind. **Nicht verändert** werden Zeichenketten (`"total"`), `REM`-Zeilen, `DATA`-Zeilen, `{…}`-Steuerzeichen, Zahlen (auch `$ff` und `%101` auf Systemen, die sie kennen) und Labels (`@name`).

```basic liste
total = 3
print "total:"; total
rem total ist die summe
data total, 5
```

```text
10 tt = 3
20 print "total:"; tt
30 rem total ist die summe
40 data total, 5
```

## Atari BASIC und Turbo BASIC XL

Atari BASIC kennt lange Namen schon selbst. Dort bleiben alle Namen **unverändert**. Anders ist es nur bei `_`, das Atari-Namen nicht erlauben. Sobald ein Name `_` enthält,

- **fällt `_` weg**: `hero_x` wird `herox`,
- hängt der Build eine Zahl an, wenn zwei Namen dadurch zusammenfallen: `hero_x` und `herox` ergeben `herox2` und `herox`,
- werden Namen vermieden, die so heißen wie ein Befehl oder eine Funktion.

```basic liste system=atari8
hero_x = 1
herox = 2
? hero_x; herox
```

```text
10 HEROX2=1
20 HEROX=2
30 ? HEROX2;HEROX
```

Die Grenzen: höchstens 128 verschiedene Variablen in Atari BASIC, 256 in Turbo BASIC XL (Fehler `mehr als 128 Variablen`).

## Typische Fehler im Überblick

| Symptom | Ursache | Abhilfe |
|---|---|---|
| Zwei Variablen verhalten sich wie eine | Namen unterscheiden sich erst nach Zeichen 2, das Programm ist klassisch (B169) | Befehle mit Leerzeichen trennen |
| `?SYNTAX ERROR` bei einem harmlosen Namen | Der Name enthält ein Schlüsselwort (`total`, `score`) | Befehle mit Leerzeichen trennen (lange Namen gelten dann von selbst) |
| `FOR` oder `GOTO` fehlt im Ergebnis | Schlüsselwort klebt an Namen oder Zahl (`fori`, `goto100`) | Leerzeichen setzen |
| W313 beim Build | Zwei lange Namen haben denselben Anfang | Hinweis lesen; nur umbenennen, wenn du es willst |
| B131 beim Build | Keine freien Kurznamen mehr | Variablen sparen, Felder statt Einzelvariablen |
| Hover zeigt keinen Kurznamen | Das Programm ist klassisch (B169), oder der Name ist schon kurz | Befehle trennen |

*Diese Funktion ist Birko und MaBa vom N3rdroom gewidmet.*
